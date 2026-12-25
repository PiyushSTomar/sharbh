# Security Policy

## Supported Versions

<!-- srx:sync:start:security_versions -->
Sharbh is at version `0.0.1`. Security reports apply to `0.0.1`, `main`, and active architecture specifications.

| Version | Supported |
| :--- | :--- |
| `main` (`0.0.1`) | Yes |
<!-- srx:sync:end:security_versions -->

## Report a Vulnerability

Do not open a public issue for a security vulnerability. Use one of these private channels:

* **GitHub Security Advisories:** Submit a private report at `https://github.com/SharbhDev/sharbh/security/advisories/new`.
* **Maintainer email:** Send encrypted or plain-text details to `sarvex.jatasra@gmail.com` with subject `[SECURITY] Sharbh`.

Include these details in your report:

* Affected file, specification, or component name.
* Steps that reproduce the issue or proof of concept.
* Security impact and suggested fix, if known.

## Response Timeline

* **Acknowledgment:** Within `48 hours` of receipt.
* **Initial triage:** Within `7 days` with severity and next steps.
* **Coordinated disclosure:** Within `90 days` after a fix lands, or earlier by mutual agreement.

## Security Scope

Reports on these boundaries receive top priority:

* `srxd` Unix-socket peer credentials and inherited capability tokens.
* `srx-sandbox` `Cedar` policy evaluation, `ScopedReverseProxy` / `OptInLocalCaMitm`, and SSRF guards.
* `srx-oracle` separate mount-namespace isolation and `srx-oracle.db` budget rules.
* `WASI 0.3` AOT sandbox escapes inside `srx-wasm`.
* `BEP 27` `private=1` swarm isolation and `Egress Tier` leak paths in `BlobSwarm`.
* Supply-chain or license violations against the Cargo allowlist in [AGENTS.md](./AGENTS.md).
* Plaintext credential leaks in SQLite tables, logs, or child process environments.

## Historical Commit Provenance and Signing

* **Maintainer SSH signing key fingerprints:** `SHA256:WwQ2rJYJd1x9u6KG1Fe/2yxGG1XXIxbY4cH+xewWaSQ` and `SHA256:WJJJhe2BpwfB08UfMJWYwkeg7WxATwK17Uess1e0F8A` (`.srx/allowed_signers`, ED25519).
* **Org CI file-signing key fingerprint:** `SHA256:vvuveqj20Vy/qoFvVnAXWcQRAJhBMaN4GwdG2GHWD3k` (`.srx/allowed_signers`, ED25519, `file` namespace only).
* **Preserved founding commits:** Pushed founding commits `25aefaa0` and `adb75978` in `sharbh` (plus `8abe6a2` in `shulni` and `6ccb536` in `prangri`) carry `sarvex@ethara.ai` author metadata. Sharbh keeps those pushed commits untouched to avoid history rewriting or discovery spoliation. Offline employer IP waiver review is tracked under `OQ-S3` in [design/sovereignty.md](./design/sovereignty.md).
