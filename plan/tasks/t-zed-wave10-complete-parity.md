<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-000b-7000-8000-00000000000b"
key = "t-zed-wave10-complete-parity"
kind = "task"
title = "Complete 8/8 Delta RPC Write-Through, Kiosk Hardening, Player Colors, and CLI/Web Parity"
status = "done"
priority = "p0"
epic = "e-cp0h-zed-parity"
depends_on = ["t-zed-wave9-ux-schemas-polish"]
labels = ["checkpoint-0h", "zed-parity", "zed-delta", "wave-10"]

[ext]
checkpoint = "0H"
crates = ["srx-ui", "srx", "srx-web", "srx-site"]
freeze = ["FF-204", "FF-205", "FF-206", "FF-207"]
milestone = "v0.1.0"
spec = "design/zed.md"
```

# Complete 8/8 Delta RPC Write-Through, Kiosk Hardening, Player Colors, and CLI/Web Parity

## Scope

* Wire `CMD_DELTA_RECORD_OP` (`0x00B9`) and live comment resolve write-through in `srx-ui`, add `Switch`/`Rewind` to the GPUI thread bar, fix TV kiosk guards in `thread.rs` and `palette.rs`, and render Zed theme `players` hex colors for peer cursors.
* Add `srx zed audit` and `srx delta {record,worktrees,comments}` to `srx` CLI and test full round-trip persistence against live `srxd`.
* Add `POST /api/v1/daemon/delta/record` (completing 8/8 Web RPCs) and zero-JS `?thread=` filtering on `/delta` and `/delta/thread` in `srx-web`.
* Refresh `/zed/`, `/migrate/zed/`, and `design/zed.md` to record full 8/8 parity.

## Acceptance Criteria

* Formatting checks on owned files, clippy (`-D warnings`), and targeted tests pass for `srx-ui`, `srx`, `srx-web`, and `srx-site`.
* `docs check` and `backlog check` pass with `VERSION` at `0.0.1`.
* All commits carry DCO `Signed-off-by:` trailers and SSH signatures on `origin/main`.
