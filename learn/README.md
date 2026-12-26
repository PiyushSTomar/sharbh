# Sharbh Learning Hub

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-26
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

Choose the entry door that matches your goal today.

## Three Entry Doors

| Goal | First Step | Next Link |
| :--- | :--- | :--- |
| **Run it in 5 minutes** | Run `cargo run -p srx -- demo --json` offline. | [quickstart.md](./quickstart.md) |
| **Submit your first PR** | Fork on GitHub, run `cargo xtask install-hooks`, and commit with `git commit -s`. | [CONTRIBUTING.md](../CONTRIBUTING.md) |
| **Work with an AI agent** | Open the repo in your agent runtime and run `/start <slug>`. | [.agents/doors/start.md](../.agents/doors/start.md) |

## Plain-English Key Terms

| Term | Meaning |
| :--- | :--- |
| **Trika** | Three standalone repos: `sharbh` (agent environment), `prangri` (GUI toolkit), and `shulni` (systems language). |
| **DCO (`Signed-off-by:`)** | Commit trailer confirming `Apache-2.0` contribution rights with zero CLA. |
| **Cedar** | Fail-closed policy engine (`cedar-policy`) enforcing allow and forbid rules on agent actions. |
| **CAS** | Content-Addressable Storage recording immutable files and agent snapshots by hash. |
| **ASD-STE100** | Simplified Technical English Issue 9 style standard for authored documentation. |
| **Stage-8 Arcade** | Existing 18 procedural WebGL2 triage games in `srx-arcade` (frozen in maintenance mode). |
| **Tier-2 Flagship** | Excluded clean-room WebGL2 PBR multi-genre games defined in [design/flagship.md](../design/flagship.md). |

## Role Handbooks

| Guide | Audience | Focus |
| :--- | :--- | :--- |
| [quickstart.md](./quickstart.md) | New users and evaluators | One offline smoke command in under 5 minutes. |
| [intern.md](./intern.md) | New contributors | Local-first mental model, verdict tiers, and safe fork PR loop. |
| [developer.md](./developer.md) | Runtime and policy engineers | Prompt budgets, `/undo` checkpoints, and Cedar policy rules. |
| [architect.md](./architect.md) | Systems architects | Four-plane isolation, IPC contracts, ADRs, and blind relay. |
| [manager.md](./manager.md) | Product and engineering leads | Release roadmap, crate partition, and license boundaries. |

## Sibling Trika Repositories (Active Pointers)

* **Prangri (`pn` GUI toolkit):** [SharbhDev/prangri](https://github.com/SharbhDev/prangri) | [prangri.dev/learn/](https://prangri.dev/learn/)
* **Shulni (`sn` systems language):** [SharbhDev/shulni](https://github.com/SharbhDev/shulni) | [shulni.dev/learn/](https://shulni.dev/learn/)
