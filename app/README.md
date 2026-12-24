# Sharbh Native Mobile Companion Shells (`app/`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

## Overview

This directory holds the two thin native companion shells over the frozen 8-symbol `srx_mobile.h` C-ABI (`ADR-0001`).

- **Apple (`app/apple/`):** Swift Package with `CSrxMobile`, `SrxMobileKit`, `SrxMobileUI` (SwiftUI for iOS, iPadOS, and TV kiosk), and `SrxNotificationService` (`<= 12 MiB` zero-secret iOS NSE).
- **Android (`app/android/`):** Kotlin and Jetpack Compose client with a minimal C JNI bridge (`srx_jni.c`), StrongBox/Keystore P-256 keys, `BiometricPrompt`, and Android TV Leanback support.
- **Web (`srx-web` and `srx-site`):** Remains 100% pure Rust outside `app/`.
- **Theme parity:** Both shells implement all 22 canonical schema v2 theme slugs with CVD-safe signal colors and legacy aliases.

## Build and Verify Commands

Build the Rust core static library first:

```text
cargo build --release -p srx-mobile
```

Verify the Apple Swift package on macOS:

```text
swift test --package-path app/apple
```

Verify Android unit tests with JDK 17 and Gradle:

```text
gradle -p app/android :app:testDebugUnitTest
```

Package native mobile artifacts:

```text
cargo xtask package --target mobile --dry-run
cargo xtask package --target tv --dry-run
```

Android packaging enforces `minSdk = 26`, `arm64-v8a` and `x86_64` ABIs, `useLegacyPackaging = false`, and 16 KB ELF page-size alignment.
