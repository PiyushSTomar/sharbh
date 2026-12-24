#![forbid(unsafe_code)]

//! Workstream 0 empirical benchmark gate for `srx-collab` `compute-mesh` (`design/mesh.md`).
//!
//! Run with:
//! `cargo test -p srx-collab --features compute-mesh --test mesh_bench -- --ignored --nocapture`

#[test]
fn mesh_bench_compiles_for_all_feature_sets() {
    // Verifies this integration test compiles both with and without `--features compute-mesh`.
}

#[cfg(feature = "compute-mesh")]
mod bench {
    use srx_collab::iroh::IrohBlobNode;
    use std::fs::{self, File};
    use std::io::Write;
    use std::path::Path;
    #[cfg(target_os = "macos")]
    use std::process::Command;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use tokio::net::UdpSocket;
    use tokio::sync::Mutex;

    const PAYLOAD_BYTES: u64 = 100 * 1024 * 1024;
    const CHUNK_BYTES: usize = 1024 * 1024;
    const CONCURRENT_STREAMS: usize = 4;
    const MAX_IDLE_RSS_MIB: f64 = 40.0;
    const MAX_CPU_SHARE_PCT: f64 = 5.0;
    const MAX_PROBE_P99_MS: f64 = 20.0;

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

    fn percentile_ms(samples: &mut [f64], pct: f64) -> f64 {
        if samples.is_empty() {
            return 0.0;
        }
        samples.sort_by(|a, b| a.total_cmp(b));
        let idx = (((samples.len() - 1) as f64) * pct).round() as usize;
        samples[idx.min(samples.len() - 1)]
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
        let dir_a = root.join("node-a");
        let dir_b = root.join("node-b");
        let stage_dir = root.join("staging");
        fs::create_dir_all(&stage_dir).map_err(|e| format!("create staging dir: {e}"))?;

        let node_a = IrohBlobNode::start(&dir_a)
            .await
            .map_err(|e| format!("start idle node_a: {e}"))?;
        tokio::time::sleep(Duration::from_millis(150)).await;
        let idle_rss_single_node_mib = read_rss_mib()
            .ok_or_else(|| "read RSS on supported platform (Linux/macOS)".to_owned())?;
        println!("WS0 idle_rss_single_node_mib={idle_rss_single_node_mib:.2}");

        let node_b = Arc::new(
            IrohBlobNode::start(&dir_b)
                .await
                .map_err(|e| format!("start node_b: {e}"))?,
        );
        let src_path = root.join("payload-100m.bin");
        write_deterministic_payload(&src_path, PAYLOAD_BYTES)?;
        let hash = node_a
            .import_file(&src_path)
            .await
            .map_err(|e| format!("import 100 MiB payload: {e}"))?;
        let addr_a = node_a.endpoint_addr();

        // Start a local <100 B UDP CapacityProbe echo loop to measure probe RTT during transfers.
        let echo_sock = UdpSocket::bind("127.0.0.1:0")
            .await
            .map_err(|e| format!("bind probe echo: {e}"))?;
        let echo_addr = echo_sock
            .local_addr()
            .map_err(|e| format!("probe echo addr: {e}"))?;
        let client_sock = UdpSocket::bind("127.0.0.1:0")
            .await
            .map_err(|e| format!("bind probe client: {e}"))?;
        let stop_probes = Arc::new(AtomicBool::new(false));
        let stop_echo = stop_probes.clone();
        let echo_task = tokio::spawn(async move {
            let mut buf = [0u8; 96];
            while !stop_echo.load(Ordering::Relaxed) {
                if let Ok(Ok((len, peer))) =
                    tokio::time::timeout(Duration::from_millis(50), echo_sock.recv_from(&mut buf))
                        .await
                {
                    let _ = echo_sock.send_to(&buf[..len], peer).await;
                }
            }
        });

        let rtts = Arc::new(Mutex::new(Vec::<f64>::new()));
        let rtts_writer = rtts.clone();
        let stop_client = stop_probes.clone();
        let probe_task = tokio::spawn(async move {
            let payload = [0x42u8; 64];
            let mut recv_buf = [0u8; 96];
            while !stop_client.load(Ordering::Relaxed) {
                let start = Instant::now();
                if client_sock.send_to(&payload, echo_addr).await.is_ok()
                    && let Ok(Ok(_)) = tokio::time::timeout(
                        Duration::from_millis(250),
                        client_sock.recv_from(&mut recv_buf),
                    )
                    .await
                {
                    rtts_writer
                        .lock()
                        .await
                        .push(start.elapsed().as_secs_f64() * 1000.0);
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        });

        // 1-stream loopback transfer.
        let stage_1 = stage_dir.join("stream-1.bin");
        let one_start = Instant::now();
        let bytes_1 = node_b
            .fetch_to_staging_slot(hash, addr_a.clone(), &stage_1)
            .await
            .map_err(|e| format!("1-stream transfer: {e}"))?;
        let one_elapsed = one_start.elapsed().as_secs_f64().max(1e-6);
        assert_eq!(bytes_1, PAYLOAD_BYTES);
        let one_stream_mib_s = (bytes_1 as f64 / (1024.0 * 1024.0)) / one_elapsed;

        // 4-stream concurrent loopback transfer with CPU share measurement.
        let cpu_before = read_cpu_secs().unwrap_or(0.0);
        let wall_before = Instant::now();
        let mut handles = Vec::with_capacity(CONCURRENT_STREAMS);
        for idx in 0..CONCURRENT_STREAMS {
            let nb = node_b.clone();
            let addr = addr_a.clone();
            let slot = stage_dir.join(format!("stream-4-{idx}.bin"));
            handles.push(tokio::spawn(async move {
                nb.fetch_to_staging_slot(hash, addr, &slot)
                    .await
                    .map_err(|e| format!("4-stream transfer {idx}: {e}"))
            }));
        }
        let mut four_total_bytes = 0u64;
        for h in handles {
            four_total_bytes += h.await.map_err(|e| format!("join transfer task: {e}"))??;
        }
        let four_elapsed = wall_before.elapsed().as_secs_f64().max(1e-6);
        let cpu_after = read_cpu_secs().unwrap_or(cpu_before);
        let cpu_delta = (cpu_after - cpu_before).max(0.0);
        let logical_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1) as f64;
        let cpu_share_pct = (cpu_delta / (four_elapsed * logical_cores)) * 100.0;
        let four_stream_mib_s = (four_total_bytes as f64 / (1024.0 * 1024.0)) / four_elapsed;

        stop_probes.store(true, Ordering::Relaxed);
        let _ = probe_task.await;
        let _ = echo_task.await;
        let mut sample_vec = rtts.lock().await.clone();
        let probe_p50_ms = percentile_ms(&mut sample_vec, 0.50);
        let probe_p99_ms = percentile_ms(&mut sample_vec, 0.99);

        let nb_owned =
            Arc::try_unwrap(node_b).map_err(|_| "node_b refcount still held".to_owned())?;
        let _ = nb_owned.shutdown().await;
        let _ = node_a.shutdown().await;
        let _ = fs::remove_dir_all(&root);

        let gate_pass = idle_rss_single_node_mib < MAX_IDLE_RSS_MIB
            && cpu_share_pct < MAX_CPU_SHARE_PCT
            && probe_p99_ms < MAX_PROBE_P99_MS;
        println!(
            "{{\"idle_rss_single_node_mib\":{idle_rss_single_node_mib:.2},\"one_stream_mib_s\":{one_stream_mib_s:.2},\"four_stream_mib_s\":{four_stream_mib_s:.2},\"cpu_share_pct\":{cpu_share_pct:.2},\"logical_cores\":{logical_cores:.0},\"probe_p50_ms\":{probe_p50_ms:.3},\"probe_p99_ms\":{probe_p99_ms:.3},\"probe_samples\":{},\"gate_pass\":{gate_pass}}}",
            sample_vec.len()
        );

        assert!(
            idle_rss_single_node_mib < MAX_IDLE_RSS_MIB,
            "idle RSS {idle_rss_single_node_mib:.2} MiB >= {MAX_IDLE_RSS_MIB:.1} MiB"
        );
        assert!(
            cpu_share_pct < MAX_CPU_SHARE_PCT,
            "CPU share {cpu_share_pct:.2}% >= {MAX_CPU_SHARE_PCT:.1}% (logical_cores={logical_cores:.0})"
        );
        assert!(
            probe_p99_ms < MAX_PROBE_P99_MS,
            "probe p99 {probe_p99_ms:.3} ms >= {MAX_PROBE_P99_MS:.1} ms"
        );
        Ok(())
    }
}
