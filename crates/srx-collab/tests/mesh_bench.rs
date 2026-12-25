#![forbid(unsafe_code)]

//! Workstream 0 empirical benchmark gate for `srx-collab` `compute-mesh` (`design/mesh.md`).
//!
//! Run with:
//! `cargo test -p srx-collab --features compute-mesh --test mesh_bench -- --ignored --nocapture`
//!
//! The gate follows `design/mesh.md` Workstream 0:
//! * Idle RSS of one mesh-enabled `IrohBlobNode` (`< 40 MiB`).
//! * `100 MiB` `BLAKE3` loopback transfers at `1` and `4` concurrent streams. Each phase starts new transfers for
//!   `10 s` and lets the last transfer complete, so a phase lasts at least `10 s`. Each transfer goes to a new receiver
//!   node with an empty store, so every transfer moves the full payload over the network.
//! * CPU is a share of all logical cores (`< 5%`) for each phase; the gate uses the larger share. The window holds the
//!   whole test process: the sender, each receiver (start, download, export to the staging slot, shutdown), the
//!   directory cleanup, and the prober. This makes the CPU check stricter than a measurement of the sender alone.
//! * `CapacityProbe` frames over `sharbh/mesh/1` on node_a's endpoint during both phases (the JSON frame is about
//!   `148 B`). A probe without a reply within `250 ms` counts as a `250 ms` sample, and the prober then reconnects.
//!   The gate fails at p99 `>= 20 ms`, with fewer than `100` samples, or on any failed probe exchange.

#[test]
fn mesh_bench_compiles_for_all_feature_sets() {
    // Verifies this integration test compiles both with and without `--features compute-mesh`.
}

/// Scoring rules for the gate. They hold no I/O, so plain unit tests cover them.
#[cfg_attr(not(feature = "compute-mesh"), allow(dead_code))]
mod score {
    /// Probe timeout from `design/mesh.md` (`CapacityProbe`, `250 ms`).
    pub const PROBE_TIMEOUT_MS: f64 = 250.0;
    /// Minimum probe samples (answered plus timed out) for a valid p99.
    pub const MIN_PROBE_SAMPLES: usize = 100;

    /// Nearest-rank percentile of `answered` RTTs, with each timeout counted as one `PROBE_TIMEOUT_MS` sample.
    /// Returns `None` when there are fewer than `MIN_PROBE_SAMPLES` samples.
    pub fn probe_percentile_ms(answered: &[f64], timeouts: usize, pct: f64) -> Option<f64> {
        let total = answered.len() + timeouts;
        if total < MIN_PROBE_SAMPLES {
            return None;
        }
        let mut all: Vec<f64> = answered.to_vec();
        all.extend(std::iter::repeat_n(PROBE_TIMEOUT_MS, timeouts));
        all.sort_by(|a, b| a.total_cmp(b));
        let rank = ((pct * total as f64).ceil() as usize).clamp(1, total);
        Some(all[rank - 1])
    }

    /// CPU share of all logical cores, in percent.
    pub fn cpu_share_pct(cpu_secs: f64, wall_secs: f64, logical_cores: f64) -> Option<f64> {
        let valid =
            cpu_secs.is_finite() && cpu_secs >= 0.0 && wall_secs > 0.0 && logical_cores >= 1.0;
        if !valid {
            return None;
        }
        Some(cpu_secs / (wall_secs * logical_cores) * 100.0)
    }

    /// Returns the failed gate checks; empty means pass.
    pub fn gate_failures(
        idle_rss_mib: f64,
        cpu_share_pct: Option<f64>,
        probe_p99_ms: Option<f64>,
        bytes_moved: u64,
        min_bytes: u64,
    ) -> Vec<String> {
        let mut failures = Vec::new();
        if idle_rss_mib.is_nan() || idle_rss_mib >= 40.0 {
            failures.push(format!("idle RSS {idle_rss_mib:.2} MiB >= 40.0 MiB"));
        }
        match cpu_share_pct {
            Some(c) if c < 5.0 => {}
            Some(c) => failures.push(format!("CPU share {c:.2}% >= 5.0%")),
            None => failures.push("CPU share not measured".to_owned()),
        }
        match probe_p99_ms {
            Some(p) if p < 20.0 => {}
            Some(p) => failures.push(format!("probe p99 {p:.3} ms >= 20.0 ms")),
            None => failures.push(format!("fewer than {MIN_PROBE_SAMPLES} probe samples")),
        }
        if bytes_moved < min_bytes {
            failures.push(format!("moved {bytes_moved} bytes < {min_bytes} bytes"));
        }
        failures
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn too_few_samples_give_no_percentile() {
            assert_eq!(probe_percentile_ms(&[], 0, 0.99), None);
            assert_eq!(probe_percentile_ms(&[1.0; 99], 0, 0.99), None);
            assert!(probe_percentile_ms(&[1.0; 100], 0, 0.99).is_some());
        }

        #[test]
        fn timeouts_count_as_slow_samples() {
            // 98 fast answers and 2 timeouts: p99 is a timeout, not a fast answer.
            assert_eq!(
                probe_percentile_ms(&[2.0; 98], 2, 0.99),
                Some(PROBE_TIMEOUT_MS)
            );
            assert_eq!(probe_percentile_ms(&[2.0; 99], 1, 0.99), Some(2.0));
            assert_eq!(probe_percentile_ms(&[], 120, 0.99), Some(PROBE_TIMEOUT_MS));
        }

        #[test]
        fn cpu_share_rejects_invalid_input() {
            assert_eq!(cpu_share_pct(1.0, 10.0, 10.0), Some(1.0));
            assert_eq!(cpu_share_pct(f64::NAN, 10.0, 10.0), None);
            assert_eq!(cpu_share_pct(-1.0, 10.0, 10.0), None);
            assert_eq!(cpu_share_pct(1.0, 0.0, 10.0), None);
        }

        #[test]
        fn gate_fails_closed() {
            assert!(gate_failures(10.0, Some(1.0), Some(5.0), 200, 100).is_empty());
            assert_eq!(gate_failures(10.0, None, Some(5.0), 200, 100).len(), 1);
            assert_eq!(gate_failures(10.0, Some(1.0), None, 200, 100).len(), 1);
            assert_eq!(gate_failures(10.0, Some(1.0), Some(5.0), 0, 100).len(), 1);
            assert_eq!(
                gate_failures(f64::NAN, Some(1.0), Some(5.0), 200, 100).len(),
                1
            );
            assert_eq!(gate_failures(41.0, Some(6.0), Some(25.0), 0, 100).len(), 4);
        }
    }
}

#[cfg(feature = "compute-mesh")]
mod bench {
    use super::score::{PROBE_TIMEOUT_MS, cpu_share_pct, gate_failures, probe_percentile_ms};
    use iroh::RelayMode;
    use srx_collab::compute::{
        DefaultMeshFrameHandler, MeshFrame, MeshLeaseTracker, MeshProtocolHandler, read_mesh_frame,
        write_mesh_frame,
    };
    use srx_collab::iroh::IrohBlobNode;
    use srx_proto::{CapacityProbeReq, CapacityProbeResp, MeshFrameKind};
    use std::collections::BTreeSet;
    use std::fs::{self, File};
    use std::io::Write;
    use std::path::{Path, PathBuf};
    #[cfg(target_os = "macos")]
    use std::process::Command;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use tokio::sync::Mutex;

    const PAYLOAD_BYTES: u64 = 100 * 1024 * 1024;
    const CHUNK_BYTES: usize = 1024 * 1024;
    const CONCURRENT_STREAMS: usize = 4;
    const DEFAULT_PHASE_SECS: u64 = 10;
    const PROBE_INTERVAL: Duration = Duration::from_millis(10);
    const PROBE_ID: [u8; 16] = [0x5A; 16];

    /// Removes the bench directory on every exit path.
    struct RootGuard(PathBuf);

    impl Drop for RootGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn read_rss_mib() -> Option<f64> {
        #[cfg(target_os = "linux")]
        {
            let status = fs::read_to_string("/proc/self/status").ok()?;
            for line in status.lines() {
                if let Some(rest) = line.strip_prefix("VmRSS:") {
                    let kb: f64 = rest.split_whitespace().next()?.parse().ok()?;
                    return Some(kb / 1024.0);
                }
            }
            None
        }
        #[cfg(target_os = "macos")]
        {
            let output = Command::new("ps")
                .args(["-o", "rss=", "-p", &std::process::id().to_string()])
                .output()
                .ok()?;
            if !output.status.success() {
                return None;
            }
            let kb: f64 = String::from_utf8_lossy(&output.stdout)
                .trim()
                .parse()
                .ok()?;
            Some(kb / 1024.0)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            None
        }
    }

    #[cfg(target_os = "macos")]
    fn parse_ps_cputime_secs(raw: &str) -> Option<f64> {
        let trimmed = raw.trim();
        let parts: Vec<&str> = trimmed.split(':').collect();
        match parts.as_slice() {
            [secs] => secs.parse::<f64>().ok(),
            [mins, secs] => {
                let m = mins.parse::<f64>().ok()?;
                let s = secs.parse::<f64>().ok()?;
                Some(m * 60.0 + s)
            }
            [hours, mins, secs] => {
                let h = hours.parse::<f64>().ok()?;
                let m = mins.parse::<f64>().ok()?;
                let s = secs.parse::<f64>().ok()?;
                Some(h * 3600.0 + m * 60.0 + s)
            }
            _ => None,
        }
    }

    fn read_cpu_secs() -> Option<f64> {
        #[cfg(target_os = "linux")]
        {
            let stat = fs::read_to_string("/proc/self/stat").ok()?;
            let after_comm = stat.rsplit_once(')')?.1;
            let fields: Vec<&str> = after_comm.split_whitespace().collect();
            let utime: f64 = fields.get(11)?.parse().ok()?;
            let stime: f64 = fields.get(12)?.parse().ok()?;
            Some((utime + stime) / 100.0)
        }
        #[cfg(target_os = "macos")]
        {
            let output = Command::new("ps")
                .args(["-o", "cputime=", "-p", &std::process::id().to_string()])
                .output()
                .ok()?;
            if !output.status.success() {
                return None;
            }
            parse_ps_cputime_secs(&String::from_utf8_lossy(&output.stdout))
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            None
        }
    }

    /// Reads process CPU time off the async workers (`ps` runs a blocking subprocess on macOS).
    async fn cpu_secs(label: &str) -> Result<f64, String> {
        tokio::task::spawn_blocking(read_cpu_secs)
            .await
            .ok()
            .flatten()
            .ok_or_else(|| format!("read CPU time {label}"))
    }

    fn write_deterministic_payload(path: &Path, total_bytes: u64) -> Result<(), String> {
        let mut file = File::create(path).map_err(|e| format!("create payload file: {e}"))?;
        let mut buf = vec![0u8; CHUNK_BYTES];
        let mut written: u64 = 0;
        let mut seed: u64 = 0x5A5A_1234_9E37_79B9;
        while written < total_bytes {
            let chunk_len = ((total_bytes - written).min(CHUNK_BYTES as u64)) as usize;
            for byte in &mut buf[..chunk_len] {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                *byte = (seed >> 56) as u8;
            }
            file.write_all(&buf[..chunk_len])
                .map_err(|e| format!("write payload chunk: {e}"))?;
            written += chunk_len as u64;
        }
        file.sync_all()
            .map_err(|e| format!("sync payload file: {e}"))
    }

    fn phase_secs() -> u64 {
        std::env::var("SRX_MESH_BENCH_PHASE_SECS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .filter(|v| *v > 0)
            .unwrap_or(DEFAULT_PHASE_SECS)
    }

    /// One transfer into a new receiver node with an empty store, so the full payload crosses the network.
    /// Returns the exported bytes and the seconds spent in the download and export.
    async fn fresh_transfer(
        work: &Path,
        hash: [u8; 32],
        addr: iroh::EndpointAddr,
    ) -> Result<(u64, f64), String> {
        let recv_dir = work.join("recv");
        let node = IrohBlobNode::start(&recv_dir)
            .await
            .map_err(|e| format!("start receiver: {e}"))?;
        let slot = work.join("slot.bin");
        let fetch_start = Instant::now();
        let moved = node
            .fetch_to_staging_slot(hash, addr, &slot)
            .await
            .map_err(|e| format!("transfer: {e}"));
        let fetch_secs = fetch_start.elapsed().as_secs_f64();
        let _ = node.shutdown().await;
        let _ = tokio::fs::remove_dir_all(work).await;
        moved.map(|m| (m, fetch_secs))
    }

    /// Repeats fresh transfers until `deadline`; the transfer in flight at the deadline completes.
    async fn transfer_until(
        base: PathBuf,
        hash: [u8; 32],
        addr: iroh::EndpointAddr,
        deadline: Instant,
    ) -> Result<(u64, u64, f64), String> {
        let (mut bytes, mut count, mut fetch_secs) = (0u64, 0u64, 0.0f64);
        while count == 0 || Instant::now() < deadline {
            let (moved, secs) =
                fresh_transfer(&base.join(format!("t{count}")), hash, addr.clone()).await?;
            fetch_secs += secs;
            if moved != PAYLOAD_BYTES {
                return Err(format!(
                    "transfer moved {moved} bytes, expected {PAYLOAD_BYTES}"
                ));
            }
            bytes += moved;
            count += 1;
        }
        Ok((bytes, count, fetch_secs))
    }

    #[derive(Default)]
    struct ProbeLog {
        // (phase, rtt_ms) for answered probes.
        answered: Mutex<Vec<(u8, f64)>>,
        timeouts: [AtomicU64; 3],
        errors: AtomicU64,
        reconnects: AtomicU64,
    }

    /// True when `frame` is a `CapacityProbe` reply that echoes `PROBE_ID`.
    fn is_probe_reply(frame: &MeshFrame) -> bool {
        frame.kind == MeshFrameKind::CapacityProbe
            && frame.flags == 1
            && serde_json::from_slice::<CapacityProbeResp>(&frame.payload)
                .is_ok_and(|r| r.probe_id == PROBE_ID)
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "Workstream 0 empirical benchmark gate; run via `cargo xtask mesh bench`"]
    async fn workstream0_iroh_mesh_idle_rss_and_throughput_gate() -> Result<(), String> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root =
            std::env::temp_dir().join(format!("srx-mesh-ws0-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&root).map_err(|e| format!("create bench dir: {e}"))?;
        let _root_guard = RootGuard(root.clone());
        let phase_len = Duration::from_secs(phase_secs());

        // 1. Idle RSS of one mesh-enabled node (blobs + `sharbh/mesh/1` on one endpoint).
        let handler = MeshProtocolHandler::new(
            Arc::new(MeshLeaseTracker::new()),
            Some(BTreeSet::new()),
            Arc::new(DefaultMeshFrameHandler),
        );
        let node_a = IrohBlobNode::start_with_mesh(
            &root.join("node-a"),
            handler.clone(),
            RelayMode::Disabled,
        )
        .await
        .map_err(|e| format!("start idle node_a: {e}"))?;
        tokio::time::sleep(Duration::from_millis(150)).await;
        let idle_rss_single_node_mib = read_rss_mib()
            .ok_or_else(|| "read RSS on supported platform (Linux/macOS)".to_owned())?;
        println!("WS0 idle_rss_single_node_mib={idle_rss_single_node_mib:.2}");

        let src_path = root.join("payload-100m.bin");
        write_deterministic_payload(&src_path, PAYLOAD_BYTES)?;
        let hash = node_a
            .import_file(&src_path)
            .await
            .map_err(|e| format!("import 100 MiB payload: {e}"))?;
        let addr_a = node_a.endpoint_addr();

        // 2. Paired prober: real `CapacityProbe` frames over `sharbh/mesh/1` on node_a's endpoint.
        let prober = Arc::new(
            IrohBlobNode::start(&root.join("prober"))
                .await
                .map_err(|e| format!("start prober: {e}"))?,
        );
        handler.allow_peer(*prober.endpoint_id().as_bytes());
        let first_conn = prober
            .connect_mesh(addr_a.clone())
            .await
            .map_err(|e| format!("connect_mesh prober: {e}"))?;
        let probe_req = serde_json::to_vec(&CapacityProbeReq {
            probe_id: PROBE_ID,
            want_compute: true,
            want_infer: false,
            model_id: None,
            prefix_hash: None,
        })
        .map_err(|e| format!("encode CapacityProbeReq: {e}"))?;
        let log = Arc::new(ProbeLog::default());
        // Phase index: 0 = before transfers (not scored), 1 = one stream, 2 = four streams.
        let phase = Arc::new(AtomicU8::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let probe_task = {
            let (log, phase, stop) = (log.clone(), phase.clone(), stop.clone());
            let (prober, addr) = (prober.clone(), addr_a.clone());
            tokio::spawn(async move {
                let mut conn = first_conn;
                while !stop.load(Ordering::Relaxed) {
                    let ph = phase.load(Ordering::Relaxed);
                    let start = Instant::now();
                    let (c, req) = (conn.clone(), probe_req.clone());
                    let outcome = tokio::time::timeout(
                        Duration::from_millis(PROBE_TIMEOUT_MS as u64),
                        async move {
                            let (mut send, mut recv) =
                                c.open_bi().await.map_err(|e| e.to_string())?;
                            write_mesh_frame(
                                &mut send,
                                &MeshFrame {
                                    kind: MeshFrameKind::CapacityProbe,
                                    flags: 0,
                                    payload: req,
                                },
                            )
                            .await
                            .map_err(|e| e.to_string())?;
                            let _ = send.finish();
                            read_mesh_frame(&mut recv).await.map_err(|e| e.to_string())
                        },
                    )
                    .await;
                    let failed = match outcome {
                        Ok(Ok(frame)) if is_probe_reply(&frame) => {
                            let rtt = start.elapsed().as_secs_f64() * 1000.0;
                            log.answered.lock().await.push((ph, rtt));
                            false
                        }
                        Ok(_) => {
                            log.errors.fetch_add(1, Ordering::Relaxed);
                            true
                        }
                        Err(_) => {
                            log.timeouts[usize::from(ph.min(2))].fetch_add(1, Ordering::Relaxed);
                            true
                        }
                    };
                    // A dropped stream can end the server loop for the connection; use a new one.
                    if failed && let Ok(c) = prober.connect_mesh(addr.clone()).await {
                        conn = c;
                        log.reconnects.fetch_add(1, Ordering::Relaxed);
                    }
                    tokio::time::sleep(PROBE_INTERVAL).await;
                }
            })
        };

        // 3. One-stream phase: fresh transfers for `phase_len`.
        phase.store(1, Ordering::Relaxed);
        let logical_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1) as f64;
        let one_cpu_before = cpu_secs("before the 1-stream phase").await?;
        let one_start = Instant::now();
        let (one_bytes, one_transfers, one_fetch_secs) = transfer_until(
            root.join("one"),
            hash,
            addr_a.clone(),
            one_start + phase_len,
        )
        .await?;
        let one_secs = one_start.elapsed().as_secs_f64();
        let one_cpu_secs = cpu_secs("after the 1-stream phase").await? - one_cpu_before;

        // 4. Four-stream phase: four concurrent loops of fresh transfers, CPU measured over the phase.
        phase.store(2, Ordering::Relaxed);
        let four_cpu_before = cpu_secs("before the 4-stream phase").await?;
        let four_start = Instant::now();
        let deadline = four_start + phase_len;
        let mut handles = Vec::with_capacity(CONCURRENT_STREAMS);
        for idx in 0..CONCURRENT_STREAMS {
            handles.push(tokio::spawn(transfer_until(
                root.join(format!("four-{idx}")),
                hash,
                addr_a.clone(),
                deadline,
            )));
        }
        let (mut four_bytes, mut four_transfers, mut four_fetch_secs) = (0u64, 0u64, 0.0f64);
        for h in handles {
            let (b, n, f) = h.await.map_err(|e| format!("join transfer task: {e}"))??;
            four_bytes += b;
            four_transfers += n;
            four_fetch_secs += f;
        }
        let four_secs = four_start.elapsed().as_secs_f64();
        let four_cpu_secs = cpu_secs("after the 4-stream phase").await? - four_cpu_before;
        let one_share = cpu_share_pct(one_cpu_secs, one_secs, logical_cores);
        let four_share = cpu_share_pct(four_cpu_secs, four_secs, logical_cores);
        // Gate on the larger share; a missing share fails the gate.
        let cpu_share = match (one_share, four_share) {
            (Some(a), Some(b)) => Some(a.max(b)),
            _ => None,
        };

        stop.store(true, Ordering::Relaxed);
        let _ = probe_task.await;
        let answered = log.answered.lock().await.clone();
        let scored: Vec<f64> = answered
            .iter()
            .filter(|(p, _)| *p >= 1)
            .map(|(_, r)| *r)
            .collect();
        let timeouts_scored = (log.timeouts[1].load(Ordering::Relaxed)
            + log.timeouts[2].load(Ordering::Relaxed)) as usize;
        let probe_p50_ms = probe_percentile_ms(&scored, timeouts_scored, 0.50);
        let probe_p99_ms = probe_percentile_ms(&scored, timeouts_scored, 0.99);
        let probe_errors = log.errors.load(Ordering::Relaxed);
        let probe_reconnects = log.reconnects.load(Ordering::Relaxed);

        if let Ok(p) = Arc::try_unwrap(prober) {
            let _ = p.shutdown().await;
        }
        let _ = node_a.shutdown().await;

        let min_bytes = PAYLOAD_BYTES * (1 + CONCURRENT_STREAMS as u64);
        let mut failures = gate_failures(
            idle_rss_single_node_mib,
            cpu_share,
            probe_p99_ms,
            one_bytes + four_bytes,
            min_bytes,
        );
        if probe_errors > 0 {
            failures.push(format!("{probe_errors} CapacityProbe exchanges failed"));
        }
        let mib = 1024.0 * 1024.0;
        let fmt_opt = |v: Option<f64>| v.map_or_else(|| "null".to_owned(), |x| format!("{x:.3}"));
        println!(
            "{{\"idle_rss_single_node_mib\":{idle_rss_single_node_mib:.2},\"phase_secs_target\":{},\"one_stream_secs\":{one_secs:.3},\"one_stream_fetch_secs\":{one_fetch_secs:.3},\"one_stream_transfers\":{one_transfers},\"one_stream_mib_s\":{:.2},\"one_stream_cpu_secs\":{one_cpu_secs:.3},\"one_stream_cpu_share_pct\":{},\"four_stream_secs\":{four_secs:.3},\"four_stream_fetch_secs\":{four_fetch_secs:.3},\"four_stream_transfers\":{four_transfers},\"four_stream_mib_s\":{:.2},\"four_stream_cpu_secs\":{four_cpu_secs:.3},\"four_stream_cpu_share_pct\":{},\"cpu_share_pct\":{},\"logical_cores\":{logical_cores:.0},\"probe_answered\":{},\"probe_timeouts\":{timeouts_scored},\"probe_errors\":{probe_errors},\"probe_reconnects\":{probe_reconnects},\"probe_p50_ms\":{},\"probe_p99_ms\":{},\"gate_pass\":{}}}",
            phase_len.as_secs(),
            one_bytes as f64 / mib / one_secs.max(1e-6),
            fmt_opt(one_share),
            four_bytes as f64 / mib / four_secs.max(1e-6),
            fmt_opt(four_share),
            fmt_opt(cpu_share),
            scored.len(),
            fmt_opt(probe_p50_ms),
            fmt_opt(probe_p99_ms),
            failures.is_empty()
        );
        assert!(
            failures.is_empty(),
            "mesh gate failed: {}",
            failures.join("; ")
        );
        Ok(())
    }
}
