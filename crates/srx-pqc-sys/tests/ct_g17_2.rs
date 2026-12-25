#![forbid(unsafe_code)]

//! Pure-Rust `G17.2` constant-time Welch's t-test (`dudect`-style) verification harness
//! for `srx-pqc-sys` (`ADR-0010` §7).

use core::hint::black_box;
use std::time::Instant;

use srx_pqc_sys::{
    HOST_SLAB_SLOT_BYTES, HostOsSlab, MLKEM768_ENCAP_SEED_BYTES, MLKEM768_KEYGEN_SEED_BYTES,
    McuArch, McuStaticVault, ct_eq_slices, mlkem768_decapsulate, mlkem768_encapsulate,
    mlkem768_keypair,
};

const DEFAULT_SAMPLES_PER_CLASS: usize = 4_000;
const WARMUP_ITERS: usize = 256;
const TRIAL_COUNT: usize = 3;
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

fn measure_trial_t<FA, FB>(seed: u64, samples: usize, batch: usize, mut fa: FA, mut fb: FB) -> f64
where
    FA: FnMut(),
    FB: FnMut(),
{
    for i in 0..WARMUP_ITERS {
        if (i & 1) == 0 {
            fa();
        } else {
            fb();
        }
    }

    let mut rng = XorShift64(seed);
    let mut class_a = Vec::with_capacity(samples);
    let mut class_b = Vec::with_capacity(samples);
    let mut rem_a = samples;
    let mut rem_b = samples;

    while rem_a > 0 || rem_b > 0 {
        let choose_a = if rem_a == 0 {
            false
        } else if rem_b == 0 {
            true
        } else {
            rng.next_bool()
        };

        let start = Instant::now();
        if choose_a {
            for _ in 0..batch {
                fa();
            }
            let ns = start.elapsed().as_nanos() as u64;
            class_a.push(ns);
            rem_a -= 1;
        } else {
            for _ in 0..batch {
                fb();
            }
            let ns = start.elapsed().as_nanos() as u64;
            class_b.push(ns);
            rem_b -= 1;
        }
    }

    trimmed_welch_t(&mut class_a, &mut class_b)
}

fn median_abs_t<FA, FB>(label: &str, samples: usize, batch: usize, mut fa: FA, mut fb: FB) -> f64
where
    FA: FnMut(),
    FB: FnMut(),
{
    let mut abs_ts = Vec::with_capacity(TRIAL_COUNT);
    for trial in 0..TRIAL_COUNT {
        let seed = 0x5A17_0000_0001_u64.wrapping_add((trial as u64).wrapping_mul(0x9E37_79B9));
        let t = measure_trial_t(seed, samples, batch, &mut fa, &mut fb);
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
    let a = [0x5Au8; 4096];
    let b_same = a;
    let mut b_diff0 = a;
    b_diff0[0] ^= 0x01;

    let med = median_abs_t(
        "positive_control_early_exit",
        samples,
        32,
        || {
            let _ = black_box(leaky_early_exit_eq(black_box(&a), black_box(&b_same)));
        },
        || {
            let _ = black_box(leaky_early_exit_eq(black_box(&a), black_box(&b_diff0)));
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
    let a = [0x5Au8; 4096];
    let b_same = a;
    let mut b_diff0 = a;
    b_diff0[0] ^= 0x01;

    let med = median_abs_t(
        "ct_eq_slices_4096b",
        samples,
        32,
        || {
            let _ = black_box(ct_eq_slices(black_box(&a), black_box(&b_same)));
        },
        || {
            let _ = black_box(ct_eq_slices(black_box(&a), black_box(&b_diff0)));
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
    let Some((valid_ct, _)) = mlkem768_encapsulate(&ek, seed32) else {
        panic!("mlkem768_encapsulate failed");
    };
    let mut tampered_ct = valid_ct;
    tampered_ct[0] ^= 0x01;

    let med = median_abs_t(
        "mlkem768_decapsulate_implicit_reject",
        samples,
        4,
        || {
            let _ = black_box(mlkem768_decapsulate(black_box(&dk), black_box(&valid_ct)));
        },
        || {
            let _ = black_box(mlkem768_decapsulate(
                black_box(&dk),
                black_box(&tampered_ct),
            ));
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
    let mut diff0 = secret;
    diff0[0] ^= 0x01;
    let handle = match vault.alloc_secret(7, &secret) {
        Ok(h) => h,
        Err(e) => panic!("alloc_secret failed: {e:?}"),
    };

    let med = median_abs_t(
        "mcu_vault_ct_eq_secret_4096b",
        samples,
        32,
        || {
            let _ = black_box(vault.ct_eq_secret(black_box(&handle), black_box(&secret)));
        },
        || {
            let _ = black_box(vault.ct_eq_secret(black_box(&handle), black_box(&diff0)));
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
    let probe_same = secret;
    let mut probe_diff0 = secret;
    probe_diff0[0] ^= 0x01;
    let handle = match slab.alloc_secret(11, &secret) {
        Ok(h) => h,
        Err(e) => panic!("alloc_secret failed: {e:?}"),
    };
    let raw = handle.to_raw();
    assert!(slab.ct_eq_raw(raw, &probe_same));
    assert!(!slab.ct_eq_raw(raw, &probe_diff0));

    let med = median_abs_t(
        "host_os_slab_ct_eq_raw_4096b",
        samples,
        32,
        || {
            let _ = black_box(slab.ct_eq_raw(black_box(raw), black_box(&probe_same)));
        },
        || {
            let _ = black_box(slab.ct_eq_raw(black_box(raw), black_box(&probe_diff0)));
        },
    );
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
