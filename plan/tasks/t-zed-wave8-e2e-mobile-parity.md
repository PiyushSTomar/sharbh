<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-0009-7000-8000-000000000009"
key = "t-zed-wave8-e2e-mobile-parity"
kind = "task"
title = "Zed Delta Persistence, Live CLI/TUI/GPUI/Web RPCs, and Apple/Android Parity"
status = "done"
priority = "p0"
epic = "e-cp0h-zed-parity"
depends_on = ["t-zed-wave7-live-parity"]
labels = ["checkpoint-0h", "zed-parity", "zed-delta", "wave-8"]

[ext]
checkpoint = "0H"
crates = ["srxd", "srx", "srx-tui", "srx-ui", "srx-web"]
freeze = ["FF-204", "FF-205", "FF-206", "FF-207"]
milestone = "v0.1.0"
spec = "design/zed.md"
```

# Zed Delta Persistence, Live CLI/TUI/GPUI/Web RPCs, and Apple/Android Parity

## Scope

* Persist `DeltaDaemonState` atomically to `delta_state.json` (`0600`, `O_NOFOLLOW`, `O_NONBLOCK`, keyed HMAC key only) inside `srxd`.
* Add live `srxd` RPC subcommands (`status`, `log`, `blame`, `fork`, `switch`, `rewind`, `comment`) to `srx delta`.
* Wire live `srxd` write-through for TUI `/delta` commands and add GPUI `switch worktree`, `rewind worktree`, and remote `blame` fallback.
* Add authenticated `POST /api/v1/daemon/delta/switch` and `/blame` endpoints plus the `Virtual Worktrees` SSR list on `GET /delta`.
* Add native SwiftUI (`app/apple`) and Jetpack Compose (`app/android`) Zed Delta DTOs, client methods, kiosk guards, cloud refusals, and views.

## Acceptance Criteria

* All touched crate clippy (`-D warnings`), live round-trip tests, `swift test` (when available), `docs check`, and `backlog check` pass.
* All commits are DCO-signed and SSH-signed, rebased, and pushed to `origin/main` while `VERSION` stays `0.0.1`.
