# Feature Spec: Local Developer Voice (`srx-voice`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srx-voice`, `srx-onnx`, `srx-index`, `srx-icons`
* **References:** [Feature Matrix](./matrix.md) | [Collaboration](./collaboration.md) | [Surfaces](./surfaces.md) | [Collab Spec](../specs/collab.md) | [Agent Spec](../specs/agent.md) | [Iconography](../brand/ICONOGRAPHY.md)

Sharbh runs local push-to-talk dictation and concise audio briefings with zero cloud audio uploads. It uses zero `GPL-3.0` `espeak-ng` binaries.

---

## 1. Two-Process Isolation Architecture

```mermaid
flowchart LR
    Mic["Microphone (Hold Fn or RightAlt)"] --> Vad["srx-vad Parent (8-12 MB RSS, 10 s Pre-Roll Ring)"]
    Vad -->|"Onset or PTT"| Lease["srxd ResourceLeaseBroker (ResourceGrant)"]
    Lease --> Speech["Disposable srx-speech Child (SandboxTier 2, Zero Net)"]
    Speech --> Onnx["srx-onnx (ort =2.0.0-rc.15, SHA-256 Checked)"]
    Onnx --> Stt["Parakeet TDT 0.6B INT8 (at most 1.5 GB)"]
    Onnx --> Tts["Kokoro-82M INT8 + loqui-g2p 0.4 (at most 450 MB)"]
    Speech --> Vocab["VoiceVocab (at most 512 Terms + Phonetic Reranker)"]
    Vocab --> Draft["Draft Prompt Preview (Never Auto-Confirm)"]
    Draft --> Gate["Cedar Invariant 4 (ApprovalReceipt Required)"]
```

---

## 2. Activation Defaults and Four Unmistakable States

* **Default activation:** Bind push-to-talk to `Hold Fn` (macOS) or `Hold RightAlt` (Linux and Windows). Restrict bare `Space` strictly to the focused `VoiceConsole` modal.
* **Idle microphone privacy:** Keep the microphone closed at `0 MB` until activation. Close the microphone handle automatically after `5 min` of silence.
* **Four status glyphs:** Never show `mic-off` while `Silero VAD` captures audio. Map all four states in [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md): `Voice Off` (`mic-off`), `Voice VAD Standby` (`ear` / `audio-waveform`), `Voice Waking Model` (`loader-circle`), and `Voice Mic Live` (`mic`).
* **Hands-free opt-in:** Keep `VadHandsFree` opt-in for drafts only. Apply OS acoustic echo cancellation during TTS playback or audio calls.

---

## 3. Model Stack, Memory Discipline, and Zero-GPL G2P

* **Single `ort` pin:** Run `Silero VAD`, `Parakeet TDT 0.6B INT8`, and `Kokoro-82M INT8` directly over `srx-onnx` (`ort = "=2.0.0-rc.15"`). Cut default `sherpa-onnx` to prevent duplicate runtimes and `espeak-ng` linkage.
* **Zero-GPL phonemizer:** Adopt `loqui-g2p 0.4.0` (`MIT` code, `Apache-2.0` Misaki lexicons, neural OOV fallback). Disable `cpal 0.18.1` `realtime` and `realtime-dbus` features to block `MPL-2.0` `audio_thread_priority`.
* **16 GB laptop budget:** Run half-duplex single-slot `srx-speech` inside `SandboxTier 2` (zero network, `PR_SET_DUMPABLE=0`, `RLIMIT_CORE=0`, `ZeroizeOnDrop` PCM rings). Reclaim `100%` OS RSS in `<5 ms` via `ort::RunOptions::terminate()` and child exit (`0` crash strikes).
* **Consent sheet:** Prompt users with an opt-in 600 MB model download sheet and `CC-BY-4.0`/`Apache-2.0` attribution. Support offline model import inside `AirgapLocal`.
* **Code-accurate dictation:** Export a tiered `<= 512`-term `VoiceVocab` packet from open buffers, LSP diagnostics, workspace symbols, and `.srx/voice-vocab.toml` aliases. Apply a `<2 ms` pure-Rust phonetic reranker.
* **Low-latency barge-in:** Trigger `<= 150 ms` p99 barge-in via 2-frame (`64 ms`) onset detection plus `AtomicBool` output zero-fill. Default desktop `tts_mode = "off"` (`Briefing` on mobile and TV).

---

## 4. Safety Gate and Policy Invariants

* **No voice-only confirmation:** Voice transcripts never set `humanApproved = true`. Ban speaker-ID and voiceprint authentication.
* **Expanded `Cedar` Invariant 4:** Require UI or mobile hardware P-256 `srx-proto::ApprovalReceipt` for all `ActionRisk >= ExternalMutation` (`ExecCommand`, `InstallPlugin`, `EgressHttp`, `InjectSecret`, `ForcePush`, `PromoteTier`, `ConfirmDestructive`).
* **Canonical lease type:** Replace ad-hoc `VoiceLease` structs with `srx-proto::ResourceGrant` (`grant_id: [u8; 16]`, `ttl_ns: i64`).
* **Weight integrity:** Ignore untrusted `ORT_DYLIB_PATH`. Verify SHA-256 of `libonnxruntime` and every companion `.onnx.data` file via `O_NOFOLLOW` descriptor before load.

---

## 5. Verification Gates (`VOC-01` to `VOC-08`)

Full pass criteria live in [specs/collab.md](../specs/collab.md). Key gates test unplug resets (`VOC-01`), `ort::RunOptions::terminate()` reclaim (`VOC-02`), and tamper checks (`VOC-03`). They also test cross-OS loopback (`VOC-04`), barge-in (`VOC-05`), and `Miri` `ringbuf` (`VOC-06`). Final gates run G2P fuzz (`VOC-07`) and real-weight `Parakeet`/`Kokoro` checks (`VOC-08`).

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`10.1109/asru57964.2023.10389701`](https://doi.org/10.1109/asru57964.2023.10389701) | `adopt` | [voice](../research/voice.md) | Fast Conformer grounds low-latency local speech recognition (`Parakeet`). |
| [`2306.07691`](https://arxiv.org/abs/2306.07691) | `adopt` | [voice](../research/voice.md) | `StyleTTS 2` informs compact local neural speech synthesis pipelines. |
| [`10.1109/asru65441.2025.11433838`](https://doi.org/10.1109/asru65441.2025.11433838) | `validate` | [voice](../research/voice.md) | `Full-Duplex-Bench` validates barge-in and interactive turn-taking behavior. |
| [`10.1162/tacl.a.628`](https://doi.org/10.1162/tacl.a.628) | `validate` | [voice](../research/voice.md) | `VoiceBench` evaluates voice-assistant accuracy across spoken tasks. |
| [`10.21437/interspeech.2025-2660`](https://doi.org/10.21437/interspeech.2025-2660) | `validate` | [voice](../research/voice.md) | Triadic multi-party VAP validates `srx-vad` turn-taking across multiple speakers. |
| [`10.1109/vlhcc.2006.9`](https://doi.org/10.1109/vlhcc.2006.9) | `counterpoint` | [voice](../research/voice.md) | Empirical speech-programming friction favors high-level voice commands over character dictation. |
| [`2612.10316v1`](https://arxiv.org/abs/2612.10316v1) | `threat` | [voice](../research/voice.md) | Cloak acoustic jailbreaks require tagging voice transcripts as low-trust input. |
| [`2608.10405v1`](https://arxiv.org/abs/2608.10405v1) | `threat` | [voice](../research/voice.md) | Unbounded speech-generation DoS requires strict per-turn duration and wall-time caps. |
