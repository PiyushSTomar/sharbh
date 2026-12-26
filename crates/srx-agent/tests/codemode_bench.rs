#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Offline pure-Rust token and round-trip benchmark gate for hybrid `srx-ptc` (`FF-039`).

use serde::Deserialize;
use srx_agent::{approx_tokens, zone0_tools_json};

#[derive(Debug, Deserialize)]
struct CodemodeFixture {
    name: String,
    catalog_tool_count: u32,
    catalog_tokens_per_tool: u32,
    baseline_round_trips: u32,
    baseline_tool_result_bytes: Vec<u32>,
    codemode_round_trips: u32,
    codemode_discovery_tokens: u32,
    codemode_script: String,
    codemode_summary_bytes: u32,
    is_small_core: bool,
}

const FIXTURES: [&str; 7] = [
    include_str!("fixtures/codemode/multi_read.json"),
    include_str!("fixtures/codemode/mcp60_filter.json"),
    include_str!("fixtures/codemode/log_agg.json"),
    include_str!("fixtures/codemode/dep_chain.json"),
    include_str!("fixtures/codemode/small_core.json"),
    include_str!("fixtures/codemode/multi_edit_checkpoint.json"),
    include_str!("fixtures/codemode/rollback_guard.json"),
];

#[test]
fn codemode_benchmark_gate_meets_50pct_reduction_and_small_core_parity()
-> Result<(), Box<dyn std::error::Error>> {
    let zone0_tokens = approx_tokens(&zone0_tools_json());
    let mut rows = Vec::new();

    for raw in FIXTURES {
        let fx: CodemodeFixture = serde_json::from_str(raw)?;
        let baseline_schema_tokens = fx
            .catalog_tool_count
            .saturating_mul(fx.catalog_tokens_per_tool);
        let baseline_result_tokens: u32 = fx
            .baseline_tool_result_bytes
            .iter()
            .map(|b| b.div_ceil(4))
            .sum();
        // Each baseline round-trip re-sends the tool schema prefix plus accumulated context.
        let baseline_total_tokens = if fx.is_small_core {
            zone0_tokens
                .saturating_mul(fx.baseline_round_trips)
                .saturating_add(baseline_result_tokens)
        } else {
            baseline_schema_tokens
                .saturating_mul(fx.baseline_round_trips)
                .saturating_add(baseline_result_tokens.saturating_mul(2))
        };

        let script_tokens = approx_tokens(&fx.codemode_script);
        let summary_tokens = fx.codemode_summary_bytes.div_ceil(4);
        let codemode_total_tokens = zone0_tokens
            .saturating_mul(fx.codemode_round_trips)
            .saturating_add(fx.codemode_discovery_tokens)
            .saturating_add(script_tokens)
            .saturating_add(summary_tokens);

        let token_ratio =
            f64::from(codemode_total_tokens) / f64::from(baseline_total_tokens.max(1));
        let rt_ratio =
            f64::from(fx.codemode_round_trips) / f64::from(fx.baseline_round_trips.max(1));
        println!(
            "fixture={} baseline_tokens={} codemode_tokens={} token_ratio={token_ratio:.3} baseline_rt={} codemode_rt={} rt_ratio={rt_ratio:.3}",
            fx.name,
            baseline_total_tokens,
            codemode_total_tokens,
            fx.baseline_round_trips,
            fx.codemode_round_trips,
        );
        rows.push(serde_json::json!({
            "name": fx.name,
            "baseline_tokens": baseline_total_tokens,
            "codemode_tokens": codemode_total_tokens,
            "token_ratio": token_ratio,
            "baseline_round_trips": fx.baseline_round_trips,
            "codemode_round_trips": fx.codemode_round_trips,
            "round_trip_ratio": rt_ratio,
            "is_small_core": fx.is_small_core,
        }));

        if fx.is_small_core {
            assert!(
                codemode_total_tokens <= baseline_total_tokens,
                "{}: small_core codemode tokens {codemode_total_tokens} exceeded baseline {baseline_total_tokens}",
                fx.name
            );
            assert!(
                fx.codemode_round_trips <= fx.baseline_round_trips,
                "{}: small_core round trips exceeded baseline",
                fx.name
            );
        } else {
            assert!(
                codemode_total_tokens * 2 <= baseline_total_tokens,
                "{}: codemode tokens {codemode_total_tokens} did not achieve >=50% reduction vs baseline {baseline_total_tokens}",
                fx.name
            );
            assert!(
                fx.codemode_round_trips * 2 <= fx.baseline_round_trips,
                "{}: codemode round trips {} did not achieve >=50% reduction vs baseline {}",
                fx.name,
                fx.codemode_round_trips,
                fx.baseline_round_trips
            );
        }
    }

    println!(
        "codemode_bench_json={}",
        serde_json::json!({
            "zone0_tokens": zone0_tokens,
            "fixtures": rows,
        })
    );
    Ok(())
}
