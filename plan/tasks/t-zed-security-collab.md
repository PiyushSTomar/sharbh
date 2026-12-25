<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-1002-7000-8000-000000000499"
key = "t-zed-security-collab"
kind = "task"
title = "Harden Zed security boundaries, PDF action scan, and Multiplayer Threads"
status = "done"
priority = "p0"
epic = "e-cp0h-zed-parity"
labels = ["v0.1.0", "zed", "security", "collab"]

[ext]
checkpoint = "0H"
crates = ["srx-policy", "srx-kit", "srx-proto", "srx-collab", "srx-webview", "srx-ui", "srxd", "srx-xtask"]
freeze = ["FF-105", "FF-155", "FF-156", "FF-157", "FF-158", "FF-159", "FF-160", "FF-161", "FF-162", "FF-163", "FF-164", "FF-165", "FF-166", "FF-204", "FF-205", "FF-206", "FF-207"]
milestone = "v0.1.0"
spec = "design/zed.md"
```

# Harden Zed security boundaries, PDF action scan, and Multiplayer Threads

## Scope

Close the Phase 1 and Phase 2 security, PDF, and collaboration work defined in [design/zed.md](../../design/zed.md).

* Share one RFC-3986 relay-authority and SSRF validator in `srx-policy` across `srx-ui`, `srxd`, and `srx-collab`.
* Enforce fail-closed `workspace_trusted` (`false`), committed-`HEAD` `.zed/` clamping, `LinearSecretMatcher` Bearer redaction, and BiDi `Cf` rejection.
* Scan PDF streams with `miniz_oxide` inside bounded limits for hidden forbidden actions and hex escapes.
* Allocate `CapFlags::COLLAB_LIVE_V1 = 1 << 31` and disjoint `CMD_COLLAB_*` opcodes (`0x00D0..=0x00D4`).
* Ship clean-room `Apache-2.0` `srx-collab-worker` behind `collab-live = ["blob-iroh"]` without `loro` or `str0m` license violations.
* Update Multiplayer Thread labels, the hidden-by-default compact titlebar pill, and the bounded LRU line-decoration cache.
* Extend `cargo xtask gui wall` to forbid `iroh`, `loro`, `str0m`, and `webview2-com` in surfaces and check `srxd`.

## Acceptance Criteria

* Refuse `delta.dev`, `zed.dev`, `zed.industries`, subdomains, loopback, RFC1918, CGNAT, link-local, and `::ffff:*` relay URLs.
* Reject PDF zip bombs, chained filters, `/ObjStm` hidden `/JS`, and `/URI` actions within `2 MiB`/`8 MiB` limits.
* Block `AirgapLocal` joins, suppress ICE local-IP candidates, deny `RemotePeer` local execution, and exit after idle TTL.
* Keep `srx-collab --features collab-live` free of `aws-lc-rs`, `imbl` (`MPL-2.0+`), and `xxhash-rust` (`BSL-1.0`).
* Keep `cargo xtask gui wall`, `cargo xtask docs check`, `cargo xtask backlog check`, and `cargo xtask version check` green.

## Verification

* Phase 1 (`f853a985b`): passed `rustfmt --check`, `docs check`, `gui wall`, `srx-webview --test pdf_security` (`4/4`), `srxd --test zed_delta_rpc` (`3/3`), `srx-ui --features gpui-native --test hardening` (`11/11`), and `--test zed_delta_workbench` (`1/1`).
* Phase 2 (`7fc212bf5`): passed `srx-proto` tests, `srx-collab --features collab-live --test lazy_collab_worker` (`3/3`), `zed_live_collab` (`3/3`), `srx-ui --features gpui-native --lib` (`126/126`), clippy across all touched crates, and `cargo xtask gui wall` including `srxd`.
