use srx_brand::{check_brand, sync_brand, PillarKind};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_usage() {
    println!("Usage:");
    println!(
        "  srx-brand sync [--pillar sharbh|prangri|shulni] [--repo <path>] [--master <path>] [--skip-social-card]"
    );
    println!("  srx-brand check [--pillar sharbh|prangri|shulni] [--repo <path>]");
}

fn take_flag_value(args: &[String], idx: &mut usize, flag: &str) -> Result<String, String> {
    *idx += 1;
    args.get(*idx)
        .cloned()
        .ok_or_else(|| format!("Missing value for {flag}."))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return Err("Missing subcommand (expected sync or check).".to_owned());
    };
    if matches!(cmd, "help" | "-h" | "--help") {
        print_usage();
        return Ok(());
    }

    let mut pillar = PillarKind::Sharbh;
    let mut repo = PathBuf::from(".");
    let mut master: Option<PathBuf> = None;
    let mut skip_social_card = false;

    let mut i = 1;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--pillar" => {
                pillar = PillarKind::parse(&take_flag_value(&args, &mut i, "--pillar")?)?;
            }
            "--repo" => {
                repo = PathBuf::from(take_flag_value(&args, &mut i, "--repo")?);
            }
            "--master" => {
                master = Some(PathBuf::from(take_flag_value(&args, &mut i, "--master")?));
            }
            "--skip-social-card" => {
                skip_social_card = true;
            }
            other => {
                return Err(format!("Unknown argument '{other}'."));
            }
        }
        i += 1;
    }

    match cmd {
        "sync" => {
            let manifest = sync_brand(&repo, pillar, master.as_deref(), skip_social_card)?;
            println!(
                "OK: synced brand assets for {} ({} files, master_sha256={}).",
                manifest.pillar,
                manifest.assets.len(),
                manifest.master_sha256
            );
            Ok(())
        }
        "check" => {
            if master.is_some() || skip_social_card {
                return Err("--master and --skip-social-card apply only to sync.".to_owned());
            }
            let count = check_brand(&repo, pillar)?;
            println!(
                "OK: brand manifest verified for {} ({count} assets).",
                pillar.spec().slug
            );
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("Unknown subcommand '{other}'."))
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("ERROR: {msg}");
            ExitCode::FAILURE
        }
    }
}
