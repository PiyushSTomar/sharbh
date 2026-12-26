# Sharbh 5-Minute Quickstart

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-26
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

Run Sharbh locally from a standalone clone with stable Rust `1.92.0+`. No Docker, no Git worktrees, no DCO setup, and no SSH signing keys are necessary.

## 1. Run One Offline Smoke Command

```sh
cargo run -p srx -- demo --json
```

`srx demo` aliases `srx verify drill`. It executes the deterministic four-layer security containment proof offline and prints structured JSON receipts.

## 2. Check Workspace Integrity (Optional)

Run the repository checks after you modify code or documentation:

```sh
cargo xtask docs check
cargo xtask validate
```

## AI-Assisted Contributors

Sharbh stores canonical agent rules and command prompts under `.agents/` and renders them across Claude Code, Codex, Cursor, Gemini CLI, OpenCode, and Antigravity.

1. Run `/start <slug>` to verify your local setup and pick owned files.
2. Run `/fix` for issue triage or `/review` for a cold check before you open a pull request.
3. Read [CONTRIBUTING.md](../CONTRIBUTING.md) before you commit.

## Next Steps

* Open the [Intern Handbook](./intern.md) to learn Sharbh terms and clean-room verdict tiers.
* Open [CONTRIBUTING.md](../CONTRIBUTING.md) to submit your first DCO pull request.
* Visit [sharbh.dev/learn/](https://sharbh.dev/learn/) for interactive browser labs.
