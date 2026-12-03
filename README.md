# HTAH Adventure — Rust mobile rewrite

This branch is the native Rust rewrite of HTAH Adventure. The target platforms are **Android and iOS only**. Browser/WebAssembly support is intentionally out of scope.

## Project layout

- `Cargo.toml` — Rust application and mobile build metadata
- `src/main.rs` — native game entry point
- `src/game/` — gameplay code
- `assets/` — game art, audio, fonts and other runtime assets (to be migrated)

There is no nested `rust/` project directory. Rust is the project root.

## Current migration status

The native Macroquad app loop is in place, and core game-domain rules are now separated into Rust modules. Current coverage includes all nine character stat profiles; deterministic combat and boss damage rules; enemy/boss scaling; 400 generated passive skills plus 51 extra tiers; class ability metadata; run/profile/dungeon progression; drops, pets and shop purchases; equipment generation, enhancement, matching set bonuses and three-pass auto-equip scoring; a 200-slot inventory with potion use, gem sockets and sale transactions; rune chests, bonus aggregation, auto-equip and excess-rune sales; and achievement claims. The current CI run passed all 74 unit tests.

This is **not a playable feature-complete replacement yet**. The live scene remains a smoke-test screen. The real-time combat loop, active class ability actions, full boss attack/hazard AI, complete shop/NPC flows, summon and pet AI, procedural world, native HUD/UI, original art/audio, legacy save import, accounts/cloud, WebSocket and peer multiplayer are still outstanding. Keep the old HTML/Capacitor implementation until those systems are ported and verified.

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
