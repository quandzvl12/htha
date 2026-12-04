# HTAH Adventure — Rust mobile rewrite

This branch is the native Rust rewrite of HTAH Adventure. The target platforms are **Android and iOS only**. Browser/WebAssembly support is intentionally out of scope.

## Graphics decision

- **Android:** Vulkan through WGPU.
- **iPhone/iOS:** Metal through WGPU.
- **Game and rendering logic:** Rust. Gameplay emits renderer-neutral frame commands so platform graphics APIs do not leak into game rules.
- **No mobile API fallback:** Android is configured Vulkan-only and iOS Metal-only. A device that cannot initialize its required backend must report a clear error rather than silently switching to OpenGL ES or another API.

WGPU's platform backend policy and the renderer-neutral frame command layer are now in the codebase. The current smoke-test screen is still displayed through a temporary Macroquad compatibility adapter; the WGPU surface, device, swapchain/presentation path, shaders and mobile lifecycle are **not wired yet**. Therefore this checkpoint does not claim that the app is already rendering with Vulkan or Metal. Macroquad will be removed after the WGPU renderer replaces this adapter and target builds have been verified.

## Project layout

- Cargo.toml — Rust application and mobile build metadata
- src/main.rs — native game entry point
- src/game/ — gameplay code and game state
- src/render/ — renderer-neutral frame commands and platform backend policy
- assets/ — game art, audio, fonts and other runtime assets (to be migrated)

There is no nested rust/ project directory. Rust is the project root.

## Current migration status

The native Rust app loop and core game-domain modules are in place. Current domain coverage includes all nine character stat profiles; deterministic combat and boss damage rules; enemy/boss scaling; 400 generated passive skills plus 51 extra tiers; class ability metadata; run/profile/dungeon progression; drops, pets and shop purchases; equipment generation, enhancement, matching set bonuses and three-pass auto-equip scoring; a 200-slot inventory with potion use, gem sockets and sale transactions; rune chests, bonus aggregation, auto-equip and excess-rune sales; and achievement claims. The renderer now accepts graphics-API-independent frames, and tests cover the platform backend policy and frame command buffer.

This is **not a playable feature-complete replacement yet**. The live scene remains a smoke-test screen. The real-time combat loop, active class ability actions, full boss attack/hazard AI, complete shop/NPC flows, summon and pet AI, procedural world, native HUD/UI, original art/audio, legacy save import, accounts/cloud, WebSocket and peer multiplayer are still outstanding. Keep the old HTML/Capacitor implementation until those systems are ported and verified.

## Automated checks

The Rust migration checks workflow runs formatting, Rust unit tests and an all-target desktop check on the rust-native-migration branch. Android and iOS target builds, GPU initialization and device tests are still pending and are not implied by a passing desktop check.

## Build prerequisites

Install the Rust toolchain and the Android/iOS native build prerequisites for your operating system. iOS builds require macOS with Xcode.

### Desktop development preview

    cargo run

### Android

Install the Android SDK/NDK and the Rust Android target/tooling required by the final WGPU application host. The selected WGPU backend is Vulkan. Native package generation and a real-device Vulkan test are still pending.

### iOS

On macOS, install Xcode and the Rust Apple targets. The selected WGPU backend is Metal. Native app packaging, signing, provisioning and a real-device Metal test are still pending.

## Migration principles

1. Keep the existing game behavior and save compatibility wherever possible.
2. Port gameplay and UI into Rust modules; do not embed the old JavaScript in a WebView.
3. Keep the game simulation independent of Vulkan/Metal-specific rendering code.
4. Replace browser storage with a native persistence layer.
5. Replace browser networking with native HTTP/WebSocket clients while preserving server protocols.
6. Keep Android and iOS as the only supported app targets.
7. Remove the legacy HTML, JavaScript, Capacitor and temporary Macroquad compatibility code only after their functionality has been migrated and verified.
