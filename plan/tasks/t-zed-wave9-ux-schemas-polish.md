<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-000a-7000-8000-00000000000a"
key = "t-zed-wave9-ux-schemas-polish"
kind = "task"
title = "GPUI Delta Inspector Controls, Zero-JS Web Filters, and Zed/Delta JSON Schemas"
status = "done"
priority = "p0"
epic = "e-cp0h-zed-parity"
depends_on = ["t-zed-wave8-e2e-mobile-parity"]
labels = ["checkpoint-0h", "zed-parity", "zed-delta", "wave-9"]

[ext]
checkpoint = "0H"
crates = ["srx-ui", "srx-web", "srx-site"]
freeze = ["FF-204", "FF-205", "FF-206", "FF-207"]
milestone = "v0.1.0"
spec = "design/zed.md"
```

# GPUI Delta Inspector Controls, Zero-JS Web Filters, and Zed/Delta JSON Schemas

## Scope

* Fix the TV kiosk trust guard and add `Switch`, `Rewind`, `Blame`, and `Sync` controls to the GPUI Zed/Delta inspector.
* Add workspace navigation links to `/delta` plus zero-JS `?worktree=` and `?blame=` filters with strict path validation in `srx-web`.
* Publish static Draft 2020-12 JSON schemas at `/schema/zed-settings.json` and `/schema/delta-rpc.json` in `srx-site`.
* Link both schemas from `/config/`, `/zed/`, and `/migrate/zed/`, and refresh `/migrate/zed/` and `design/zed.md`.

## Acceptance Criteria

* Clippy (`-D warnings`), formatting checks on owned files, and targeted tests pass for `srx-ui`, `srx-web`, and `srx-site`.
* `docs check` and `backlog check` pass with `VERSION` at `0.0.1`.
* All commits carry DCO `Signed-off-by:` trailers and SSH signatures on `origin/main`.
