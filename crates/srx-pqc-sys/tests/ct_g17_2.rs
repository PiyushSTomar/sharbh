#![forbid(unsafe_code)]

//! Pure-Rust `G17.2` constant-time Welch's t-test (`dudect`-style) verification harness
//! for `srx-pqc-sys` (`ADR-0010` §7).

use core::hint::black_box;
use std::time::Instant;

use srx_pqc_sys::{
    COMPSIG_KEYGEN_SEED_BYTES, COMPSIG_RAND_BYTES, COMPSIG_SIGN_RAND_BYTES, HOST_SLAB_SLOT_BYTES,
    HostOsSlab, MLDSA65_SIG_BYTES, MLKEM768_ENCAP_SEED_BYTES, MLKEM768_KEYGEN_SEED_BYTES, McuArch,
    McuStaticVault, XWING_COMPONENT_BYTES, compsig_keypair, compsig_sign, compsig_verify,
    ct_eq_slices, mlkem768_decapsulate, mlkem768_encapsulate, mlkem768_keypair, xwing_combine,
};

const DEFAULT_SAMPLES_PER_CLASS: usize = 4_000;
const WARMUP_ITERS: usize = 256;
const TRIAL_COUNT: usize = 5;
const T_THRESHOLD: f64 = 4.5;

fn samples_per_class() -> usize {
    std::env::var("SRX_PQC_CT_SAMPLES")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|&n| n >= 200)
        .unwrap_or(DEFAULT_SAMPLES_PER_CLASS)
}

#[derive(Clone, Copy)]
struct XorShift64(u64);

impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn next_bool(&mut self) -> bool {
        (self.next_u64() & 1) == 1
    }
}

/// Welford online mean and variance accumulator (`f64` nanoseconds).
#[derive(Default)]
struct Welford {
    count: u64,
    mean: f64,
    m2: f64,
}

impl Welford {
    fn push(&mut self, value: f64) {
        self.count += 1;
        let n = self.count as f64;
        let delta = value - self.mean;
        self.mean += delta / n;
        let delta2 = value - self.mean;
        self.m2 += delta * delta2;
    }

    fn variance(&self) -> f64 {
        if self.count < 2 {
            0.0
        } else {
            self.m2 / ((self.count - 1) as f64)
        }
    }
}

/// Trims symmetric top/bottom 5% outliers from each class and computes Welch's `t`-statistic.
fn trimmed_welch_t(samples_a: &mut [u64], samples_b: &mut [u64]) -> f64 {
    samples_a.sort_unstable();
    samples_b.sort_unstable();

    let trim_a = samples_a.len() / 20;
    let trim_b = samples_b.len() / 20;
    let slice_a = &samples_a[trim_a..samples_a.len().saturating_sub(trim_a)];
    let slice_b = &samples_b[trim_b..samples_b.len().saturating_sub(trim_b)];

    let mut wa = Welford::default();
    for &x in slice_a {
        wa.push(x as f64);
    }
    let mut wb = Welford::default();
    for &x in slice_b {
        wb.push(x as f64);
    }

    let se2 = wa.variance() / (wa.count.max(1) as f64) + wb.variance() / (wb.count.max(1) as f64);
    if se2 <= 0.0 {
        let diff = wa.mean - wb.mean;
        if diff == 0.0 {
            0.0
        } else {
            diff.signum() * f64::INFINITY
        }
    } else {
        (wa.mean - wb.mean) / se2.sqrt()
    }
}

fn measure_trial_t<S, P, F>(
    seed: u64,
    samples: usize,
    batch: usize,
    state: &mut S,
    mut prepare: P,
    mut op: F,
) -> f64
where
    P: FnMut(&mut S, bool),
    F: FnMut(&mut S),
{
    for i in 0..WARMUP_ITERS {
        prepare(state, (i & 1) == 0);
        op(state);
    }

    let mut rng = XorShift64(seed);
    let mut class_a = Vec::with_capacity(samples);
    let mut class_b = Vec::with_capacity(samples);
    for _ in 0..samples {
        let a_first = rng.next_bool();
        for choose_a in [a_first, !a_first] {
            prepare(state, choose_a);
            let start = Instant::now();
            for _ in 0..batch {
                op(state);
            }
            let ns = start.elapsed().as_nanos() as u64;
            if choose_a {
                class_a.push(ns);
            } else {
                class_b.push(ns);
            }
        }
    }

    trimmed_welch_t(&mut class_a, &mut class_b)
}

fn median_abs_t<S, P, F>(
    label: &str,
    samples: usize,
    batch: usize,
    state: &mut S,
    mut prepare: P,
    mut op: F,
) -> f64
where
    P: FnMut(&mut S, bool),
    F: FnMut(&mut S),
{
    let mut abs_ts = Vec::with_capacity(TRIAL_COUNT);
    for trial in 0..TRIAL_COUNT {
        let seed = 0x5A17_0000_0001_u64.wrapping_add((trial as u64).wrapping_mul(0x9E37_79B9));
        let t = measure_trial_t(seed, samples, batch, state, &mut prepare, &mut op);
        abs_ts.push(t.abs());
    }
    abs_ts.sort_by(|a, b| a.total_cmp(b));
    let med = abs_ts[TRIAL_COUNT / 2];
    eprintln!(
        "G17.2 {label}: samples={samples} batch={batch} trials={abs_ts:?} median_|t|={med:.3}"
    );
    med
}

#[inline(never)]
fn leaky_early_exit_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0usize;
    while i < a.len() {
        if black_box(a[i]) != black_box(b[i]) {
            return false;
        }
        i += 1;
    }
    true
}

#[test]
fn welch_t_math_identical_and_shifted_distributions() {
    let mut same_a = vec![100u64; 100];
    let mut same_b = vec![100u64; 100];
    assert_eq!(trimmed_welch_t(&mut same_a, &mut same_b), 0.0);

    let mut shift_a: Vec<u64> = (0..200).map(|i| 100 + (i % 5)).collect();
    let mut shift_b: Vec<u64> = (0..200).map(|i| 150 + (i % 5)).collect();
    assert!(trimmed_welch_t(&mut shift_a, &mut shift_b).abs() > T_THRESHOLD);

    // Extreme single-burst outliers inside the outer 5% tails must not trigger false positives.
    let mut noisy_a: Vec<u64> = (0..100).map(|i| 100 + (i % 3)).collect();
    let mut noisy_b: Vec<u64> = (0..100).map(|i| 100 + (i % 3)).collect();
    noisy_a[0] = 1_000_000_000;
    noisy_b[99] = 1;
    assert!(trimmed_welch_t(&mut noisy_a, &mut noisy_b).abs() < 1.0);
}

#[test]
#[ignore = "G17.2 release constant-time Welch t-test; run via cargo xtask pqc ct"]
fn g17_2_positive_control_detects_early_exit_leak() {
    let samples = samples_per_class();
    let mut state = ([0x5Au8; 4096], [0x5Au8; 4096]);

    let med = median_abs_t(
        "positive_control_early_exit",
        samples,
        32,
        &mut state,
        |(_, b), is_a| {
            b[0] = if is_a { 0x5A } else { 0x5B };
        },
        |(a, b)| {
            let _ = black_box(leaky_early_exit_eq(black_box(a), black_box(b)));
        },
    );
    assert!(
        med > T_THRESHOLD,
        "G17.2 positive control failed to detect early-exit timing leak (median |t|={med:.3})"
    );
}

#[test]
#[ignore = "G17.2 release constant-time Welch t-test; run via cargo xtask pqc ct"]
fn g17_2_ct_eq_constant_time() {
    let samples = samples_per_class();
    let mut state = ([0x5Au8; 4096], [0x5Au8; 4096]);

    let med = median_abs_t(
        "ct_eq_slices_4096b",
        samples,
        32,
        &mut state,
        |(_, b), is_a| {
            b[0] = if is_a { 0x5A } else { 0x5B };
        },
        |(a, b)| {
            let _ = black_box(ct_eq_slices(black_box(a), black_box(b)));
        },
    );
    assert!(
        med < T_THRESHOLD,
        "G17.2 ct_eq_slices exceeded constant-time threshold |t| < {T_THRESHOLD} (median |t|={med:.3})"
    );
}

#[test]
#[ignore = "G17.2 release constant-time Welch t-test; run via cargo xtask pqc ct"]
fn g17_2_mlkem768_implicit_reject_constant_time() {
    let samples = samples_per_class();
    let seed64 = [0x11u8; MLKEM768_KEYGEN_SEED_BYTES];
    let seed32 = [0x22u8; MLKEM768_ENCAP_SEED_BYTES];
    let (ek, dk) = mlkem768_keypair(seed64);
    let Some((ct, _)) = mlkem768_encapsulate(&ek, seed32) else {
        panic!("mlkem768_encapsulate failed");
    };
    let orig_ct0 = ct[0];
    let mut state = (dk, ct, orig_ct0);

    let med = median_abs_t(
        "mlkem768_decapsulate_implicit_reject",
        samples,
        4,
        &mut state,
        |(_, ct_buf, orig0), is_a| {
            ct_buf[0] = if is_a { *orig0 } else { *orig0 ^ 0x01 };
        },
        |(dk_buf, ct_buf, _)| {
            let _ = black_box(mlkem768_decapsulate(black_box(dk_buf), black_box(ct_buf)));
        },
    );
    assert!(
        med < T_THRESHOLD,
        "G17.2 mlkem768_decapsulate exceeded constant-time threshold |t| < {T_THRESHOLD} (median |t|={med:.3})"
    );
}

#[test]
#[ignore = "G17.2 release constant-time Welch t-test; run via cargo xtask pqc ct"]
fn g17_2_mcu_vault_ct_eq_constant_time() {
    let samples = samples_per_class();
    let mut vault = match McuStaticVault::new(McuArch::CortexM33Thumb2, true) {
        Ok(v) => v,
        Err(e) => panic!("McuStaticVault::new failed: {e:?}"),
    };
    let secret = [0xA5u8; 4096];
    let handle = match vault.alloc_secret(7, &secret) {
        Ok(h) => h,
        Err(e) => panic!("alloc_secret failed: {e:?}"),
    };
    let mut probe = [0xA5u8; 4096];
    assert_eq!(vault.ct_eq_secret(&handle, &probe), Ok(true));
    probe[0] = 0xA4;
    assert_eq!(vault.ct_eq_secret(&handle, &probe), Ok(false));

    let mut state = (vault, handle, probe);
    let med = median_abs_t(
        "mcu_vault_ct_eq_secret_4096b",
        samples,
        32,
        &mut state,
        |(_, _, probe_buf), is_a| {
            probe_buf[0] = if is_a { 0xA5 } else { 0xA4 };
        },
        |(v, h, probe_buf)| {
            let _ = black_box(v.ct_eq_secret(black_box(h), black_box(probe_buf)));
        },
    );
    assert!(
        med < T_THRESHOLD,
        "G17.2 McuStaticVault::ct_eq_secret exceeded constant-time threshold |t| < {T_THRESHOLD} (median |t|={med:.3})"
    );
}

#[test]
#[ignore = "G17.2 release constant-time Welch t-test; run via cargo xtask pqc ct"]
fn g17_2_host_os_slab_ct_eq_constant_time() {
    let samples = samples_per_class();
    let mut slab = match HostOsSlab::new(2) {
        Ok(s) => s,
        Err(e) => panic!("HostOsSlab::new failed: {e:?}"),
    };
    let secret = [0x5Cu8; HOST_SLAB_SLOT_BYTES];
    let handle = match slab.alloc_secret(11, &secret) {
        Ok(h) => h,
        Err(e) => panic!("alloc_secret failed: {e:?}"),
    };
    let raw = handle.to_raw();
    let mut probe = [0x5Cu8; HOST_SLAB_SLOT_BYTES];
    assert!(slab.ct_eq_raw(raw, &probe));
    probe[0] = 0x5D;
    assert!(!slab.ct_eq_raw(raw, &probe));

    let mut state = (slab, raw, probe);
    let med = median_abs_t(
        "host_os_slab_ct_eq_raw_4096b",
        samples,
        32,
        &mut state,
        |(_, _, probe_buf), is_a| {
            probe_buf[0] = if is_a { 0x5C } else { 0x5D };
        },
        |(s, raw_h, probe_buf)| {
            let _ = black_box(s.ct_eq_raw(black_box(*raw_h), black_box(probe_buf)));
        },
    );
    let (mut slab, _, _) = state;
    let revoked = match slab.revoke(handle) {
        Ok(r) => r,
        Err(e) => panic!("revoke failed: {e:?}"),
    };
    if let Err(e) = slab.finish_drain_and_zeroize(revoked) {
        panic!("finish_drain_and_zeroize failed: {e:?}");
    }
    assert!(
        med < T_THRESHOLD,
        "G17.2 HostOsSlab::ct_eq_raw exceeded constant-time threshold |t| < {T_THRESHOLD} (median |t|={med:.3})"
    );
}

#[test]
#[ignore = "G17.2 release constant-time Welch t-test; run via cargo xtask pqc ct"]
fn g17_2_ct_eq_32b_tag_constant_time() {
    let samples = samples_per_class();
    let mut state = ([0x5Au8; 32], [0x5Au8; 32]);

    let med = median_abs_t(
        "ct_eq_slices_32b_tag",
        samples,
        128,
        &mut state,
        |(_, b), is_a| {
            b[0] = if is_a { 0x5A } else { 0x5B };
        },
        |(a, b)| {
            let _ = black_box(ct_eq_slices(black_box(a), black_box(b)));
        },
    );
    assert!(
        med < T_THRESHOLD,
        "G17.2 ct_eq_slices (32B tag) exceeded constant-time threshold |t| < {T_THRESHOLD} (median |t|={med:.3})"
    );
}

#[test]
#[ignore = "G17.2 release constant-time Welch t-test; run via cargo xtask pqc ct"]
fn g17_2_xwing_combine_constant_time() {
    let samples = samples_per_class();
    let mut state = (
        [0x00u8; XWING_COMPONENT_BYTES],
        [0x00u8; XWING_COMPONENT_BYTES],
        [0x33u8; XWING_COMPONENT_BYTES],
        [0x44u8; XWING_COMPONENT_BYTES],
    );

    let med = median_abs_t(
        "xwing_combine",
        samples,
        32,
        &mut state,
        |(ss_m, ss_x, _, _), is_a| {
            ss_m.fill(if is_a { 0x00 } else { 0xA5 });
            ss_x.fill(if is_a { 0x00 } else { 0x5A });
        },
        |(ss_m, ss_x, ct_x, pk_x)| {
            let _ = black_box(xwing_combine(
                black_box(ss_m),
                black_box(ss_x),
                black_box(ct_x),
                black_box(pk_x),
            ));
        },
    );
    assert!(
        med < T_THRESHOLD,
        "G17.2 xwing_combine exceeded constant-time threshold |t| < {T_THRESHOLD} (median |t|={med:.3})"
    );
}

#[test]
#[ignore = "G17.2 release constant-time Welch t-test; run via cargo xtask pqc ct"]
fn g17_2_compsig_verify_non_short_circuit_constant_time() {
    const C_TILDE_OFFSET: usize = COMPSIG_RAND_BYTES;
    const ED_S_OFFSET: usize = COMPSIG_RAND_BYTES + MLDSA65_SIG_BYTES + 32;

    let samples = samples_per_class();
    let seed64 = [0x51u8; COMPSIG_KEYGEN_SEED_BYTES];
    let rand64 = [0x62u8; COMPSIG_SIGN_RAND_BYTES];
    let ctx = b"sharbh.g17.2.ct";
    let msg = [0x55u8; 64];

    let Some((vk, sk)) = compsig_keypair(seed64) else {
        panic!("compsig_keypair failed");
    };
    let Some(sig) = compsig_sign(&sk, &msg, ctx, rand64) else {
        panic!("compsig_sign failed");
    };
    assert!(compsig_verify(&vk, &msg, ctx, &sig));

    let mut sig_bad_mldsa = sig;
    sig_bad_mldsa[C_TILDE_OFFSET] ^= 0x01;
    assert!(!compsig_verify(&vk, &msg, ctx, &sig_bad_mldsa));

    let mut sig_bad_ed = sig;
    sig_bad_ed[ED_S_OFFSET] ^= 0x01;
    assert!(!compsig_verify(&vk, &msg, ctx, &sig_bad_ed));

    let orig_c0 = sig[C_TILDE_OFFSET];
    let orig_ed_s0 = sig[ED_S_OFFSET];
    let mut state = (vk, msg, ctx, sig, orig_c0, orig_ed_s0);

    let med = median_abs_t(
        "compsig_verify_non_short_circuit",
        samples,
        1,
        &mut state,
        |(_, _, _, sig_buf, c0, ed_s0), is_a| {
            sig_buf[C_TILDE_OFFSET] = if is_a { *c0 ^ 0x01 } else { *c0 };
            sig_buf[ED_S_OFFSET] = if is_a { *ed_s0 } else { *ed_s0 ^ 0x01 };
        },
        |(vk_buf, msg_buf, ctx_buf, sig_buf, _, _)| {
            let _ = black_box(compsig_verify(
                black_box(vk_buf),
                black_box(msg_buf),
                black_box(*ctx_buf),
                black_box(sig_buf),
            ));
        },
    );
    assert!(
        med < T_THRESHOLD,
        "G17.2 compsig_verify non-short-circuit check exceeded constant-time threshold |t| < {T_THRESHOLD} (median |t|={med:.3})"
    );
}

#[cfg(feature = "rustls-provider")]
#[test]
#[ignore = "G17.2 release constant-time Welch t-test; run via cargo xtask pqc ct"]
fn g17_2_x25519mlkem768_decap_implicit_reject_constant_time() {
    use srx_pqc_sys::rustls_provider::X25519MLKEM768;

    let client = match X25519MLKEM768.start() {
        Ok(c) => c,
        Err(e) => panic!("X25519MLKEM768::start failed: {e}"),
    };
    let server = match X25519MLKEM768.start_and_complete(client.pub_key()) {
        Ok(s) => s,
        Err(e) => panic!("X25519MLKEM768::start_and_complete failed: {e}"),
    };
    let client_ss = match client.complete(&server.pub_key) {
        Ok(ss) => ss,
        Err(e) => panic!("X25519MLKEM768::complete failed: {e}"),
    };
    assert_eq!(client_ss.secret_bytes(), server.secret.secret_bytes());

    let client2 = match X25519MLKEM768.start() {
        Ok(c) => c,
        Err(e) => panic!("X25519MLKEM768::start (tamper) failed: {e}"),
    };
    let server2 = match X25519MLKEM768.start_and_complete(client2.pub_key()) {
        Ok(s) => s,
        Err(e) => panic!("X25519MLKEM768::start_and_complete (tamper) failed: {e}"),
    };
    let mut tampered = server2.pub_key.clone();
    tampered[0] ^= 0x01;
    let ss2 = match client2.complete(&tampered) {
        Ok(ss) => ss,
        Err(e) => panic!("X25519MLKEM768 implicit reject returned error: {e}"),
    };
    assert_ne!(ss2.secret_bytes(), server2.secret.secret_bytes());

    let samples = samples_per_class();
    let mut state: (Option<Box<dyn rustls::crypto::ActiveKeyExchange>>, Vec<u8>) =
        (None, Vec::new());

    let med = median_abs_t(
        "x25519mlkem768_decap_implicit_reject",
        samples,
        1,
        &mut state,
        |(client_slot, share_buf), is_a| {
            let client = match X25519MLKEM768.start() {
                Ok(c) => c,
                Err(e) => panic!("X25519MLKEM768::start failed: {e}"),
            };
            let server = match X25519MLKEM768.start_and_complete(client.pub_key()) {
                Ok(s) => s,
                Err(e) => panic!("X25519MLKEM768::start_and_complete failed: {e}"),
            };
            let mut share = server.pub_key;
            if !is_a {
                share[0] ^= 0x01;
            }
            *client_slot = Some(client);
            *share_buf = share;
        },
        |(client_slot, share_buf)| {
            let Some(client) = client_slot.take() else {
                panic!("missing active X25519MLKEM768 exchange");
            };
            let _ = black_box(client.complete(black_box(share_buf.as_slice())));
        },
    );
    assert!(
        med < T_THRESHOLD,
        "G17.2 x25519mlkem768_decap_implicit_reject exceeded constant-time threshold |t| < {T_THRESHOLD} (median |t|={med:.3})"
    );
}
