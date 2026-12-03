# HTAH Adventure — Rust mobile rewrite

This branch is the native Rust rewrite of HTAH Adventure. The target platforms are **Android and iOS only**. Browser/WebAssembly support is intentionally out of scope.

## Project layout

- `Cargo.toml` — Rust application and mobile build metadata
- `src/main.rs` — native game entry point
- `src/game/` — gameplay code
- `assets/` — game art, audio, fonts and other runtime assets (to be migrated)

There is no nested `rust/` project directory. Rust is the project root.

## Current migration status

The native Macroquad loop and foundational gameplay models are now in place. Rust modules currently cover the nine character stat profiles, deterministic combat calculations, enemy/boss spawn scaling, 400 generated level-up skills plus 51 extra skill tiers, class ability metadata, XP/profile/stage progression, drops and pet purchase rules, equipment/gems/enhancement, a 200-slot inventory, runes, and achievements. Most of these modules include unit tests.

This is **not a playable feature-complete replacement yet**. The live scene remains a smoke-test screen; combat update loops, actual class ability actions, boss attack/hazard AI, full shops/NPCs, item use/auto-equip, summon and pet AI, native UI/rendering/assets/audio, save compatibility, accounts/cloud and multiplayer are still outstanding. Keep the old HTML/Capacitor implementation until those parts are ported and device-tested.

## Automated checks

The `Rust migration checks` workflow runs formatting, Rust unit tests and an all-target desktop check on the `rust-native-migration` branch. Android and iOS packaging/device builds are still pending and are not implied by a passing desktop check.

## Build prerequisites

Install the Rust toolchain and the Android/iOS native build prerequisites for your operating system. iOS builds require macOS with Xcode.

### Desktop development preview

```sh
cargo run
```

### Android

Install the Android SDK/NDK and the Rust Android target/tooling required by Macroquad. Then build for the Android device target using the configured Android package metadata.

### iOS

On macOS, install Xcode and the Rust Apple targets. Build and sign the iOS app through an Xcode project/workspace configured to package the Rust binary and required assets. Signing and provisioning must use the developer's Apple account.

## Migration principles

1. Keep the existing game behavior and save compatibility wherever possible.
2. Port gameplay and UI into Rust modules; do not embed the old JavaScript in a WebView.
3. Replace browser storage with a native persistence layer.
4. Replace browser networking with native HTTP/WebSocket clients while preserving server protocols.
5. Keep Android and iOS as the only supported app targets.
6. Remove the legacy HTML, JavaScript and Capacitor files only after their functionality has been migrated and verified.
