# OpenCode Mobile (`anomalyco/opencode-mobile`)

* **Category:** Track 11 — Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (also cross-cuts Track 16A Collaboration & Remote Control)
* **Source / Distribution:** [anomalyco/opencode-mobile](https://github.com/anomalyco/opencode-mobile)
* **Access & License:** Open-source, **MIT** (consolidates legacy `anomalyco/opencode-android`)
* **Language / Stack:** Native iOS (`ios/`: Swift, SwiftUI, TCA, Tuist `Project.swift`); Native Android (`android/`: Kotlin, Jetpack Compose, Material 3 Expressive); `relay/` (Cloudflare Workers / Bun `APNs` and `FCM` push relay); `packages/voice-logs/` (TypeScript)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenCode Mobile (`anomalyco/opencode-mobile`)**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode-mobile` | SPDX `MIT` | release `android/v0.9.13` | stars `117` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Host pairing runs `opencode pair`, `opencode pair --remote`, and `opencode service set remote true`. |
| **TUI** | None | Mobile native clients only; desktop hosts display terminal QR codes. |
| **Desktop GUI** | Partial | Pairing trigger exposed inside OpenCode Desktop under Settings / Pairing. |
| **IDE** | None | Supervises remote sessions rather than acting as an IDE plugin. |
| **Web** | None | Push relay runs headless on Cloudflare Workers; mobile UIs are native. |
| **Mobile** | Full | Native `SwiftUI`/`TCA` iOS (`ios/`) and `Jetpack Compose` Material 3 Expressive Android (`android/`). |
| **Tablet** | Partial | Native iOS/Android layouts scale up without dedicated desktop split panes. |
| **TV** | None | No TV client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Remote pairing toggle:** `opencode pair --remote` starts `@opentunnel/client`; `opencode service set remote true` enables persistent reachability.
* **Alternative transports:** Users may substitute `Tailscale`, `Cloudflare Tunnels`, or custom reverse proxies.
* **Build manifests:** iOS uses `Tuist` (`Project.swift`); Android uses `Jetpack Compose` Material 3 Expressive.
* **Consolidated repo:** Replaces and merges legacy `anomalyco/opencode-android`.

---

## Core Concepts & Technical Mechanisms

OpenCode Mobile (`android/v0.9.11`) is a thin native `iOS` and `Android` supervision console steering desktop OpenCode sessions over `HTTP` + `SSE` without local mobile agents.

* **Zero local agent runtime:** Runs no `LLM` loops or tool calls on phones; acts solely as a remote control plane.
* **Live session and diff streaming:** Monitors parallel coding sessions, tool output streams, and `diffs` in real time.
* **Remote permission approvals:** Approves or rejects blocked shell-command and file-edit prompts away from the desk.
* **QR code pairing (`opencode pair`):** Renders an expiring `~5`-minute terminal `QR` code carrying bootstrap auth metadata.
* **Blind-TLS tunneling (`opencode pair --remote`):** Uses `@opentunnel/client` outbound `WebSocket`/`TLS` `SNI` relays (`<route>.<id>.opentunnel.xyz`) to bypass `NAT`.
* **End-to-end auth separation:** Relay sees encrypted `TLS`/`SNI` frames while access still requires the host server password.
* **Push notification relay (`relay/`):** Uses `Cloudflare Workers` and `Bun` to forward completion alerts to `APNs` and `FCM`.
* **Voice-log capture (`packages/voice-logs/`):** Records voice instructions and calls mapped onto active coding sessions.
* **Dual native UI stacks:** Maintains separate `SwiftUI`/`TCA` (`ios/`) and `Jetpack Compose` (`android/`) codebases.
* **Shared-wire risk:** Separate `Swift` and `Kotlin` parsers drift without one shared native `Rust` C-ABI core (`libsrx_mobile`).

```mermaid
flowchart LR
  Host["Sharbh srxd (OS Keyring Ed25519 NodeID)"] --> P2P["iroh QUIC P2P + Encrypted Mailbox"]
  P2P --> Relay["Pure-Rust Blind-TLS Port-443 Fallback"]
  Relay --> ABI["libsrx_mobile C-ABI (srx_mobile.h, postcard)"]
  ABI --> iOS["iOS SwiftUI Companion (P-256 Biometric)"]
  ABI --> And["Android Compose Companion (P-256 Biometric)"]
  iOS --> Cedar["Attenuated Cedar Delegation Token"]
```

---

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Repo consolidation** | Merged legacy `anomalyco/opencode-android` into `opencode-mobile`. | Unified iOS (`Tuist`/`TCA`) and Android (`Compose`) under `MIT`. |
| **`android/v0.9.11` (pushed `2026-12-20`)** | Current verified tag at `110` GitHub stars (`MIT`). | Active remote supervision client backed by `@opentunnel/client` and Cloudflare/Bun relay. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Command | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `opencode pair` / `--remote` | Host CLI | Generates ~5-minute QR pairing code for LAN or OpenTunnel access. |
| `opencode service set remote true` | Host CLI | Enables persistent remote reachability across restarts. |
| `ios/Project.swift` | Build-time | `Tuist` manifest generating iOS Xcode workspaces. |
| **Mobile push config** | `relay/` | Cloudflare Workers / Bun credentials for `APNs` and `FCM`. |

---

## Developer Workflow Analysis

1. **Start pairing:** Operator runs `opencode pair` (or `--remote`) on the host desktop to display a ~5-minute QR code.
2. **Scan from phone:** Native iOS/Android app binds to the host session using LAN or `@opentunnel/client`.
3. **Monitor live runs:** Developer watches streaming tool logs and file diffs while away from keyboard.
4. **Approve or reject prompts:** User taps approve/deny on blocked shell or edit prompts; push relay notifies completion.
5. **Send voice follow-ups:** Operator dictates short follow-up instructions via `voice-logs`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `110` GitHub stars, release `android/v0.9.11`, pushed `2026-12-20`, SPDX `MIT` (`anomalyco/opencode-mobile`).
* **Pairing TTL:** QR pairing links expire after roughly `5` minutes.
* **Reconnect & battery vs. `iroh`:** No measured comparison between `@opentunnel/client` WebSocket relays and `iroh` QUIC hole-punching exists (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Plaintext tunnel keys:** OpenTunnel writes `token` and `private-key.pem` to XDG plaintext files instead of the OS keyring.
* **Public CT-log leakage:** Subdomain TLS certificates expose base hostnames in public Certificate Transparency logs.
* **Coarse bearer-token auth:** Shared HTTP passwords lack attenuated `Cedar` capability scopes (`view`, `approve-edit`, `deny-force-push`).
* **Dual native stack drift:** Independent Swift and Kotlin parsers drift without one shared Rust C-ABI wire crate.
* **External relay coupling:** Push notifications rely on Cloudflare Workers + Bun (`relay/`) outside the host daemon.
* **CVE record:** No verified CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Crisp native SwiftUI/Compose remote supervision; 5-min QR pairing; diff viewing; blocked-prompt approvals; zero mobile LLM battery burn; `MIT`. |
| **Weaknesses** | Plaintext XDG tunnel keys; CT-log leaks; coarse bearer passwords; Swift/Kotlin parser drift; Cloudflare/Bun push relay coupling. |
| **Opportunities** | Developers strongly want pocket approvals and live diff triage with hardware-biometric step-up security. |
| **Threats** | Sharbh's first-party mobile companion atop `iroh` P2P + `libsrx_mobile` C-ABI removes CT leaks, plaintext PEMs, and parser drift. |

### Strategic Takeaways

* Pair zero-local-runtime native mobile clients with one shared 8-symbol `extern "C"` Rust wire core (`srx_mobile.h`, `postcard`).
* Upgrade flat bearer passwords to attenuated `Srx::Peer` `Cedar` tokens with hardware P-256 `BiometricAssertion` step-up checks.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **`opencode-mobile` (`v0.9.11`)** | `MIT` SwiftUI + Compose + CF/Bun relay | Thin client; `@opentunnel/client` relay; LAN offline | Zero license fee; Cloudflare/Bun relay ops cost |
| **SSH mobile clients** | Mixed OSS/paid | Raw terminal only; poor diff/approval UX | High mobile typing friction |
| **Sharbh Mobile + `srx-relay`** | Pure-Rust **`MIT`** C-ABI core | `iroh` QUIC P2P + port-443 SNI fallback; OS keyring | Zero SaaS cost; zero CT-log leaks or parser drift |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **On-the-go developer** | Approve blocked agent prompts and review diffs away from desk. | Low switching cost: pair via `srxd` QR code directly into `iroh` E2EE. |
| **Security-minded engineer** | Avoid plaintext tunnel PEMs, CT-log leaks, and flat passwords. | Strong pull toward OS-keyring Ed25519 NodeIDs + `Cedar` device scopes. |
| **Mobile client maintainer** | Prevent Swift/Kotlin wire-schema drift across rapid daemon updates. | High relief consolidating parsers behind frozen 8-symbol `libsrx_mobile`. |

---

## STRIDE Threat Model

| Threat | Mechanism in OpenCode Mobile | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Shared host passwords lack per-device revocation or hardware attestation. | Issue `Srx::Peer { device_id, revoked }` with P-256 `BiometricAssertion`. |
| **Tampering** | Dual Swift/Kotlin parsers risk diverging on message validation. | Share one `postcard` wire core via `libsrx_mobile` (`srx_mobile.h`). |
| **Repudiation** | Remote approvals lack biometric-bound `ChangeId` receipts. | Log device ID + biometric signature in `srx-audit.db`. |
| **Information Disclosure** | Public CT logs expose base tunnel hostnames; XDG stores plaintext PEMs. | Use OS-keyring Ed25519 NodeIDs over `iroh` P2P (zero CT leaks). |
| **Denial of Service** | Relay outages break notifications and remote session attach. | Prefer direct `iroh` QUIC hole-punching + encrypted offline mailboxes. |
| **Elevation of Privilege** | Flat password grants full host powers to any paired phone. | Enforce attenuated `Cedar` delegation scopes per action tier. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Lost phone keeps full host access** | Critical | Medium | Revocation list | Instant `Srx::Peer` revocation + P-256 step-up for `Tier 3`. |
| **Plaintext XDG PEM key stolen** | High | Medium | Key storage audit | Store Ed25519 NodeIDs solely in OS keyring. |
| **Swift/Kotlin parser breaks on update** | Medium | High | Wire schema test | Use single frozen 8-symbol `libsrx_mobile` C-ABI. |
| **Corporate firewall blocks UDP P2P** | Low | High | Fallback probe | Fall back cleanly to pure-Rust blind-TLS port-443 SNI relay. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | On-the-go `OpenCode` developers wanting native iOS and Android remote session supervision, diff checks, and blocked-prompt approvals. |
| **Positioning & Messaging** | Zero-local-runtime `MIT` SwiftUI and Jetpack Compose pocket console (`android/v0.9.13`, `117` stars) paired via 5-minute QR codes. |
| **Distribution & Acquisition Channels** | `anomalyco/opencode-mobile` GitHub repo, `Tuist` iOS and Compose Android builds, `opencode pair --remote`, and Cloudflare Workers/Bun push `relay/`. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source clients; relay hosting costs on Cloudflare Workers or Tailscale remain user-borne and `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Desktop `OpenCode` users run `opencode pair`, scan the terminal QR code, and supervise active runs via push alerts and `voice-logs`. |
| **Ecosystem, Partnerships & Moats** | Native Material 3 Expressive and SwiftUI/TCA ergonomics plus shared desktop pin order (`DrawerPinDrag.swift`) drive companion stickiness. |
| **Retention, Expansion & Risks** | Plaintext XDG tunnel keys, public CT-log hostname leaks, coarse bearer passwords, dual Swift/Kotlin drift, and `Unmeasured` battery impact limit trust. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target security-conscious mobile operators and client maintainers exhausted by CT-log hostname leaks, plaintext XDG PEMs, and Swift/Kotlin wire drift.
* **Migration and proof-of-value:** Pair SwiftUI and Jetpack Compose shells over the frozen 8-symbol `libsrx_mobile` C-ABI (`srx_mobile.h`, `postcard`), OS-keyring Ed25519 NodeIDs, `iroh` QUIC P2P + Rust port-443 fallback, and `Cedar` `Srx::Peer` P-256 `BiometricAssertion` scopes (`ADR-0001`–`ADR-0008`, `FF-MOB-002`).
* **Counter-messaging:** Keep zero mobile LLM battery burn while removing Cloudflare/Bun push relays, plaintext tunnel keys, and flat bearer passwords completely.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Native `SwiftUI`/`TCA` and `Jetpack Compose` clients deliver zero-local-runtime remote supervision, 5-minute QR pairing, diff inspection, and blocked-prompt approvals.
* Practical outbound blind-TLS tunneling UX removes manual router port forwarding.

### How Sharbh Outperforms or Uses It

* **First-party companion on `iroh` + Rust relay:** Uses direct `iroh` QUIC hole-punching and encrypted mailboxes first, falling back to a pure-Rust blind-TLS port-443 SNI relay with zero Cloudflare/Bun dependency (`ADR-0001`, `ADR-0002`, `FF-MOB-002`).
* **OS-keyring keys & attenuated `Cedar` delegation:** Stores Ed25519 NodeIDs in OS keyrings (zero plaintext PEMs, zero CT leaks) and issues `Srx::Peer { device_id, revoked }` tokens with P-256 `BiometricAssertion` step-up (`ADR-0004`, `ADR-0006`, `ADR-0007`).
* **Frozen 8-symbol C-ABI core:** Exports `srx_mobile.h` (`postcard` wire format, `libsrx_mobile.{a,so}`, zero banned `MPL-2.0` `UniFFI`) to both SwiftUI and Jetpack Compose (`ADR-0003`, `ADR-0005`, `ADR-0008`).
* **Shipped `v0.1.0` mobile parity (`FF-235`–`FF-236`, `VER-SURF-93`):** Uses `Authorization: Bearer` SSE v2, dual-lane `libsrx_mobile` (`64`-cap coalesced deltas plus non-droppable `ApprovalReady`), `OSC 52` strip, and `0600` temp media wipe on `SuspendNow` or `DeviceRevoked`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never store plaintext XDG PEM tunnel keys, leak hostnames in CT logs, or depend on Cloudflare/Bun push relays.
* Never use flat bearer passwords lacking per-action `Cedar` attenuation and instant device revocation.
* Never duplicate non-Rust protocol parsers drifting from `srxd` wire schemas.

---

## Primary Sources

* [anomalyco/opencode-mobile GitHub repository](https://github.com/anomalyco/opencode-mobile)
* [OpenCode official documentation](https://opencode.ai/docs)
* [OpenTunnel client integration](https://github.com/anomalyco/opentunnel)

---

## Cross-References

* [OpenCode Core](../opencode/README.md)
* [OpenCode Desktop](../opencode-desktop/README.md)
* [OpenTunnel](../opentunnel/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 11, 16A, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
