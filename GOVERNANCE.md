# Governance

## Governance Model

<!-- srx:sync:start:governance_status -->
Sharbh operates under a lead maintainer model at version `0.0.1` (`44` workspace crate(s); `44` planned crates). As runtime crates mature, governance expands into a Core Maintainers team.
<!-- srx:sync:end:governance_status -->

## Roles

* **Lead Maintainer:** Sets architecture direction, approves ADRs, enforces clean-room license boundaries, and stewards the Sharbh brand.
* **Contributors:** Submit documentation, dossiers, ADRs, specifications, tests, and code through pull requests.
* **Cold Reviewers:** Perform fresh-context reviews for architectural decisions and security-sensitive changes. Human cold review is distinct from automated LLM review and is required for `main` ruleset changes, legal files, and release workflows.

## Decision Process

* **Minor changes (typos, links, wording):** Approve via lazy consensus and passing verification checks.
* **Subsystem specs and dossiers:** Require review against [AGENTS.md](./AGENTS.md), license rules, and ASD-STE100 Issue 9 standards.
* **Architecture, security, or core-principle changes:** Require an ADR in [adr/README.md](./adr/README.md), a fresh-context review, and Lead Maintainer approval. Core principles live in [principles/README.md](./principles/README.md).
* **Releases:** Keep `0.0.1` (`0.0.x`) during pre-ADE work, reserve `0.1.0` for the first usable ADE, and sign tags (`vMAJOR.MINOR.PATCH` or prerelease tags) with SSH.

## Brand and Clean-Room Stewardship

All brand assets and visual rules follow [brand/ICONOGRAPHY.md](./brand/ICONOGRAPHY.md) and [TRADEMARKS.md](./TRADEMARKS.md). All core source code remains licensed under `Apache-2.0` (`LICENSE`) with `DCO` 1.1 sign-off (`Signed-off-by:`, zero CLA) on open-source pull requests. Commercial offerings live in a separate repository with a one-way boundary described in [design/business.md](./design/business.md).

## Contact

Direct governance questions or maintainer nominations to `sarvex.jatasra@gmail.com`.
