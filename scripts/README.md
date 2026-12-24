# Cross-Platform Packaging and Pure-Rust Automation

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1` (SemVer `MAJOR.MINOR.BUGFIX`, source: [VERSION](../VERSION))
* **Status:** Active (Pre-Code Design Freeze)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Surfaces Spec](../features/surfaces.md) | [README](../README.md) | [ADRs](../adr/README.md)

<!-- srx:sync:start:scripts_index_summary -->
* **Version:** `0.0.1` | **Pure-Rust Tooling and Manifests:** 2 (`crates/srx-xtask`, `sharbh.wxs`)
<!-- srx:sync:end:scripts_index_summary -->

Sharbh runs all repository automation and packaging through pure Rust in `crates/srx-xtask` (`cargo xtask`). Shell and PowerShell scripts are forbidden under `scripts/`. Only the WiX XML manifest [sharbh.wxs](./sharbh.wxs) remains in this directory.

> **Release Note:** Run `cargo xtask release dist --publish` locally to build every target and publish via `gh` with zero CI minutes. Push a signed `v*` tag to run the free-tier GitHub Actions workflow (`.github/workflows/release.yml`).

---

## Release Pipeline

```mermaid
flowchart LR
    Ver["VERSION + Signed v* Tag"] --> Dist["cargo xtask release dist"]
    Dist --> Mac["macOS (arm64, x64, universal .pkg/.dmg)"]
    Dist --> Lin["Linux (.tar.zst, .deb, .rpm, .pkg.tar.zst)"]
    Dist --> Win["Windows (.zip, .msi, .msix)"]
    Dist --> Rel["Relay (srx-relay + Containerfile.relay)"]
    Dist --> Fonts["Fonts (sharbh-fonts archive)"]
    Mac --> Asm["cargo xtask release assemble"]
    Lin --> Asm
    Win --> Asm
    Rel --> Asm
    Fonts --> Asm
    Asm --> Man["Homebrew, Scoop, WinGet, AUR, Chocolatey, Nix"]
    Asm --> Sum["release-manifest.yaml + SHA256SUMS + SSHSIG"]
    Man --> Gh["GitHub Release + Optional Tap/Bucket/crates.io"]
    Sum --> Gh
```

---

## Command Catalog

| Command | Interface / OS | Formats Produced | Required Host Tooling (Non-Dry-Run) |
| :--- | :--- | :--- | :--- |
| `cargo xtask release dist` | Dual-mode release orchestrator | All buildable archives, native installers, manifests, `SHA256SUMS`; optional `--publish` | `cargo`, optional `zig`/`cargo-zigbuild`, `cargo-xwin`, `zstd`, `gzip`, `wix`, `gh` |
| `cargo xtask release doctor` | Local toolchain audit | Ready or missing status for all 6 triples, packagers, and `gh` | `cargo`, `srx-xtask` (zero external crates) |
| `cargo xtask release readiness` | Usable-ADE and working-code gate | Checks usable-ADE crates and tasks for `0.1.0-alpha.N+`; checks backlog and smoke tests for stable `0.1.0+` | `cargo`, `srx-xtask` (zero external crates) |
| `cargo xtask release publish` | Zero-CI-minute release upload | Manifest bundle, notes, and GitHub Release via free `gh` CLI | `gh`, `tar`, `srx-xtask` (zero external crates) |
| `cargo xtask release assemble` | Manifest and checksum assembly | Homebrew, Scoop, WinGet, AUR, Chocolatey, Nix, `SHA256SUMS`; `--bundle` stages archive and top-level copies | `cargo`, `srx-xtask` (zero external crates) |
| `cargo xtask release verify` | Pure-Rust release verification | Verifies `SHA256SUMS`, archive magic bytes, optional `--strict-all`, and optional `SSHSIG` | `cargo`, `srx-xtask` (zero external crates), optional `ssh-keygen` |
| `cargo xtask release notes` | Release notes extraction | Markdown release notes from `CHANGELOG.md` | `cargo`, `srx-xtask` (zero external crates) |
| `cargo xtask version` | Version source and parity | Shows, verifies, or syncs `VERSION` across manifests, lockfiles, docs, and backlog | `cargo`, `srx-xtask` (zero external crates) |
| `cargo xtask release prepare` | Guarded SemVer release helper | Updated `VERSION`, `Cargo.toml`, `CHANGELOG.md`, lockfiles, dry-run report | `cargo`, `git`, `srx-xtask` (zero external crates) |
| `cargo xtask package` | Per-target packager | `SHA256SUMS` (pure Rust) and optional `SSHSIG` | `cargo`, optional `ssh-keygen` |
| `cargo xtask package --target cli` | CLI and TUI (`6` triples) | `.tar.gz`, `.tar.zst`, `.zip`, all manifests | `cargo`, `tar`, `zip`, optional `zstd` |
| `cargo xtask package --target macos` | macOS (`arm64`, `x86_64`, universal) | `.pkg`, `.dmg`, `Sharbh.app` (when `srx-ui` exists) | `cargo`, `lipo`, `hdiutil`, `pkgbuild` |
| `cargo xtask package --target macos-universal` | macOS universal merge | Lean 8-binary CLI archives, plus `Sharbh.app`, `.pkg`, `.dmg` when desktop crates exist | `lipo`, `tar`, `hdiutil`, `pkgbuild`, optional `sips`, `iconutil` |
| `cargo xtask package --target linux` | Linux (`x86_64`, `aarch64`) | Pure-Rust `.deb` and `.rpm`, `.pkg.tar.zst`, `.tar.zst`, optional `.AppImage` | `cargo`, `gzip`, optional `zstd`, `rpmbuild`, `appimagetool` |
| `cargo xtask package --target windows` | Windows (`x64`, `arm64`) | `.zip`, `.msi` ([sharbh.wxs](./sharbh.wxs)), `.msix`, `winget` v1.6.0 | `cargo` (or `cargo-xwin`), `zip`, optional WiX v4, `makeappx` |
| `cargo xtask package --target web` | Web (`wasm32`) | `sharbh-web-v<VERSION>.tar.gz` (`<= 2.0 MiB` payload), `Containerfile` | `cargo`, `trunk` or `wasm-bindgen`, `wasm-opt` (`>= 119`), `gzip` |
| `cargo xtask package --target mobile` | Universal Mobile and Tablet | `SrxMobile.xcframework` zip, `16 KB` ELF `cdylib` tar | `cargo-ndk` (`-P 26`), `xcodebuild` (macOS), `zip`, `llvm-readelf` |
| `cargo xtask package --target tv` | TV (Kiosk, `Android TV`, `tvOS`) | Kiosk `.tar.gz`, Leanback tar, gated `tvOS` (`>= 1.95.0`) | `cargo-ndk`, `xcodebuild` (macOS), web toolchain, `tar` |
| `cargo xtask package --target relay` | Self-hosted `srx-relay` | `sharbh-relay-v<VERSION>*.tar.gz`, `Containerfile.relay` | `cargo`, `tar` |
| `cargo xtask package --target fonts` | Sharbh `MIT` Nerd Fonts | `sharbh-fonts-v<VERSION>.tar.gz`, optional `.zip`, Homebrew font cask | `cargo`, `tar`, optional `zip`, `srx-font` |
| `cargo xtask docs` | Docs sync and checks | Synced `<!-- srx:sync:* -->` blocks, validation report | `cargo`, `srx-docgen` (zero external crates) |
| `cargo xtask design` | Design dossier front-door | Research depth audit, refresh queue, metadata snapshots | `cargo`, `srx-dossier` (zero external crates) |
| `cargo xtask site` | Pure-HTML/CSS static portal | `dist/gh-pages` (`.nojekyll`) and `dist/website` (`_headers`) | `cargo`, `srx-site` |
| `cargo xtask track` | Feature and pain-point tracker | `features/ledger.yaml`, `features/unified.md`, approval queue | `cargo`, `srx-track` (zero external crates) |
| `cargo xtask flow` | Worktrees, Refinery queue, doors | `~/Knowledge/worktrees/sharbh-<slug>`, 6 runtime doors | `git`, `cargo`, `srx-flow` (zero external crates) |
| `cargo xtask backlog` | Git-native `plan/` backlog | `plan/epics/*.md`, `plan/tasks/*.md`, synced `plan/README.md` | `cargo`, `srx-xtask` (zero external crates) |
| `cargo xtask research` | Academic research engine | `research/catalog.yaml`, `receipts.jsonl`, 12 domain briefs | `cargo`, `srx-research` (zero external crates), `curl` |
| `cargo xtask gui` | GUI wall, swatches, workloads, Tier 0 | `K-INV-15` wall, 22-theme base and CVD swatches, `W1`-`W4` and `VER-SURF` JSON | `cargo`, `srx-xtask` (zero external crates) |
| `cargo xtask validate` | Pure-Rust repository check | Rejects `.sh`/`.ps1` under `scripts/`; checks TOML, WiX, SVGs, hooks | `cargo`, `srx-xtask` (zero external crates) |
| `cargo xtask install-hooks` | Git hook setup | Sets `core.hooksPath=.githooks` and mode `0755` | `git`, `cargo` |
| `cargo xtask install-tools` | Local tool install | Builds and installs `srx-*` binaries into `~/.local/bin` | `cargo` |

---

## Single-Command Release Usage

Check the working-code gate before a stable `MINOR` or `MAJOR` release:

```bash
cargo xtask release readiness --version 0.1.0
```

Check local cross-compilers, packagers, and `gh` before you build:

```bash
cargo xtask release doctor
```

Build every target available on this host into `dist/v<VERSION>/`:

```bash
cargo xtask release dist
```

Build and publish straight to GitHub Releases with zero Actions minutes:

```bash
cargo xtask release dist --publish
```

Pass repeatable `--triple` flags to build selected targets in one run:

```bash
cargo xtask release dist --triple x86_64-unknown-linux-gnu --triple aarch64-unknown-linux-gnu
```

Build only the current host triple:

```bash
cargo xtask release dist --host-only
```

Preview the full release plan without file writes:

```bash
cargo xtask release dist --dry-run
```

Assemble manifests, top-level copies, bundle tarball, and checksums from downloaded CI artifacts:

```bash
cargo xtask release assemble --out dist/v<VERSION> --bundle
```

Verify checksums, archive headers, and manifest hashes before upload:

```bash
cargo xtask release verify --out dist/v<VERSION> --strict-all
```

Upload an assembled directory to GitHub Releases with free `gh`:

```bash
cargo xtask release publish --out dist/v<VERSION>
```

Sign generated checksums with an SSH key:

```bash
SHARBH_SIGNING_KEY="$HOME/.ssh/id_ed25519" cargo xtask release dist --host-only
```

Cut a release on the GitHub Free Tier workflow:

```bash
git tag -s v<VERSION> -m "Release v<VERSION>"
git push origin v<VERSION>
```

---

## GitHub Free Tier Controls

* **Consolidated cross-build:** One `ubuntu-22.04` job builds Linux (`x64`, `arm64`) and Windows (`x64`, `arm64`) zips at `1x` minutes.
* **Single macOS job:** One cached `macos-15` job builds `arm64`, `x86_64`, and universal `.pkg`/`.dmg` bundles. Pass `skip_macos=true` to save minutes on private repos.
* **Public-only extras:** Native WiX v4 `.msi` jobs and `actions/attest-build-provenance` run automatically on public repos. Pass `include_windows_msi=true` on private repos when needed.
* **Storage cap safety:** Every artifact upload sets `retention-days: 7` to stay within the `500 MB` free-tier cap.
* **Zero paid certificates:** Releases use `SHA256SUMS` and SSH signatures (`SHARBH_SIGNING_KEY` or `SHARBH_RELEASE_SSH_KEY`) checked against `.srx/allowed_signers`.

---

## Package Manager Outputs

`cargo xtask release assemble` writes all manifests inside `<out>/manifests/` and copies top-level files for release downloads:

| Ecosystem | Generated Files | Notes |
| :--- | :--- | :--- |
| **Homebrew** | `sharbh.rb`, `manifests/homebrew/sharbh.rb` | Covers macOS and Linux on ARM64 and x86_64. |
| **Homebrew Cask** | `sharbh-cask.rb`, `manifests/homebrew/Casks/sharbh.rb` | Installs universal `Sharbh.app` on macOS Sonoma or newer. |
| **Scoop** | `sharbh.json`, `manifests/scoop/sharbh.json` | Includes `64bit`, `arm64`, `checkver`, and `autoupdate`. |
| **WinGet** | `dev.sharbh.srx.yaml`, `manifests/winget/dev.sharbh.srx.yaml` | Schema `v1.6.0`; emits `.msi` or portable `.zip` entries. |
| **AUR** | `manifests/aur/PKGBUILD`, `manifests/aur/.SRCINFO` | Installs all 8 `sharbh-bin` binaries and licenses. |
| **Chocolatey** | `manifests/chocolatey/sharbh.nuspec`, `tools/chocolateyinstall.ps1` | Staged under `dist/`, never under `scripts/`. |
| **Nix** | `manifests/nix/sharbh.nix`, `manifests/nix/flake.nix` | Supports macOS and Linux on ARM64 and x86_64. |
| **`cargo-binstall`** | `[package.metadata.binstall]` in `crates/srx/Cargo.toml` | Points directly at GitHub Release archives. |
| **Inventory** | `release-manifest.yaml`, `SHA256SUMS`, optional `SHA256SUMS.sig` | Records byte sizes and SHA-256 digests. |

---

## Packaging Invariants

* **Pure-Rust tooling:** Keep all automation and packaging inside zero-dependency `crates/srx-xtask`. Keep `.githooks/*` as 4-line POSIX trampolines.
* **Three isolated Cargo passes:** Build `srxd`, `srx-sandbox --bins --features proxy,jail`, and pass-3 binaries separately to block feature unification.
* **Pure-Rust `.deb`, `.rpm`, and Arch packages:** `package/deb.rs` writes `.deb` and `.pkg.tar.zst` archives. `package/rpm.rs` writes `.rpm` packages with gzip CPIO payloads when `rpmbuild` is absent.
* **Usable-ADE and working-code gates:** `release readiness` checks usable-ADE crates and tasks for `0.1.0-alpha.N+`. `release prepare` and `release publish` also block stable `0.1.0+` until milestone tasks close and smoke tests pass.
* **macOS universal bundles:** `merge_universal` emits lean 8-binary CLI archives and builds `Sharbh.app` (13 universal binaries) when desktop crates exist.
* **macOS signing:** Use inside-out `codesign` with `--timestamp`. Never pass `--deep`.
* **Linux checks:** Verify `GLIBC <= 2.35` and confirm `ldd` lists zero `libwebkit*`, `libgtk*`, or `libssl*`.
* **Windows packaging:** Pass numeric `MAJOR.MINOR.PATCH.REV` versions to WiX v4. Stage CLI-only `.wxs` manifests outside `scripts/`.
* **Web payload cap:** Assert zero `wgpu`, `naga`, or `vello` dependencies and enforce `<= 2.0 MiB` gzip cap on `*.wasm`, `*.js`, and `*.html`.
* **Signed website handoff:** `release.yml` and `release publish` stamp `SHARBH_PUBLISHED_AT`, verify `SHA256SUMS.sig` against `.srx/allowed_signers`, and feed `website.yml`.
* **Registry publishing:** `.github/workflows/release.yml` pushes Homebrew, Scoop, and stable `crates.io` updates only when repository secrets exist.
