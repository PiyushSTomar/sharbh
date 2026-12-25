#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated `srx-collab-worker` binary (`required-features = ["collab-live"]`).
//!
//! Runs Sharbh's clean-room `Apache-2.0` CRDT and AV signaling engine outside `srxd`
//! and `srx-ui`. Fails closed under `airgap-local` or forbidden cloud/SSRF relay URLs
//! and exits cleanly with `0 MiB` RSS after `--idle-timeout-s`.

use srx_collab::worker::{
    CollabLiveEngine, DEFAULT_WORKER_IDLE_TTL_SECS, MAX_WORKER_IDLE_TTL_SECS,
};
use srx_proto::EgressTier;
use std::process::ExitCode;
use std::time::{Duration, Instant};

struct WorkerCli {
    egress: EgressTier,
    relay_url: Option<String>,
    room_id: String,
    idle_timeout_s: u64,
}

fn is_invisible_or_control(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

fn validate_clean_arg(raw: &str, flag: &str) -> Result<(), String> {
    if raw.is_empty() || raw.len() > 2048 || raw.chars().any(is_invisible_or_control) {
        return Err(format!("invalid {flag} value"));
    }
    Ok(())
}

fn print_help() {
    println!("srx-collab-worker - Isolated pure-Rust live collaboration worker");
    println!();
    println!("USAGE:");
    println!(
        "  srx-collab-worker [--egress airgap-local|lan-vpn-mesh|internet-relay] [--relay-url <url>] [--room-id <id>] [--idle-timeout-s <secs>]"
    );
    println!("  srx-collab-worker --help");
    println!("  srx-collab-worker --version");
}

fn parse_args() -> Result<Option<WorkerCli>, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut egress = EgressTier::AirgapLocal;
    let mut relay_url: Option<String> = None;
    let mut room_id = "default".to_owned();
    let mut idle_timeout_s = DEFAULT_WORKER_IDLE_TTL_SECS;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print_help();
                return Ok(None);
            }
            "--version" | "-V" => {
                println!("srx-collab-worker {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "--egress" => {
                let val = args.get(i + 1).ok_or("missing value for --egress")?;
                validate_clean_arg(val, "--egress")?;
                egress = match val.as_str() {
                    "airgap-local" => EgressTier::AirgapLocal,
                    "lan-vpn-mesh" => EgressTier::LanVpnMesh,
                    "internet-relay" => EgressTier::InternetRelay,
                    other => return Err(format!("unknown --egress tier: {other}")),
                };
                i += 2;
            }
            "--relay-url" => {
                let val = args.get(i + 1).ok_or("missing value for --relay-url")?;
                validate_clean_arg(val, "--relay-url")?;
                relay_url = Some(val.clone());
                i += 2;
            }
            "--room-id" => {
                let val = args.get(i + 1).ok_or("missing value for --room-id")?;
                validate_clean_arg(val, "--room-id")?;
                room_id = val.clone();
                i += 2;
            }
            "--idle-timeout-s" => {
                let val = args
                    .get(i + 1)
                    .ok_or("missing value for --idle-timeout-s")?;
                let parsed = val
                    .parse::<u64>()
                    .map_err(|_| "invalid --idle-timeout-s integer".to_owned())?;
                if parsed == 0 || parsed > MAX_WORKER_IDLE_TTL_SECS {
                    return Err(format!(
                        "--idle-timeout-s must be in 1..={MAX_WORKER_IDLE_TTL_SECS}"
                    ));
                }
                idle_timeout_s = parsed;
                i += 2;
            }
            other => return Err(format!("unexpected argument: {other}")),
        }
    }

    Ok(Some(WorkerCli {
        egress,
        relay_url,
        room_id,
        idle_timeout_s,
    }))
}

fn main() -> ExitCode {
    let cli = match parse_args() {
        Ok(Some(c)) => c,
        Ok(None) => return ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("srx-collab-worker: {msg}");
            return ExitCode::from(2);
        }
    };

    let mut engine = CollabLiveEngine::new([1u8; 32], cli.egress);
    if let Err(err) = engine.join_room(&cli.room_id, cli.relay_url.as_deref(), cli.egress) {
        eprintln!("srx-collab-worker: join refused: {err}");
        return ExitCode::from(1);
    }

    let deadline = Instant::now() + Duration::from_secs(cli.idle_timeout_s);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    engine.leave_room();
    ExitCode::SUCCESS
}
