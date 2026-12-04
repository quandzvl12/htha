# HTAH Adventure — Rust mobile rewrite

This branch is the native Rust rewrite of HTAH Adventure. The target platforms are **Android and iOS only**. Browser/WebAssembly support is intentionally out of scope.

## Graphics architecture

- **Android:** WGPU using Vulkan only.
- **iPhone/iOS:** WGPU using Metal only.
- **Application/game logic:** Rust.
- **Window and lifecycle host:** Winit.
- **Rendering:** a native WGPU surface/device/pipeline with a small WGSL shader. Frame commands are tessellated into triangle geometry on the CPU and submitted through a WGPU vertex buffer.
- **Text:** the smoke-test renderer uses a built-in 5×7 bitmap glyph set, so it does not depend on a browser font or a platform text service.

The Macroquad application loop and draw adapter have been replaced in the compiled application path. The native host creates the Winit window, requests a WGPU adapter compatible with its surface, creates the device/queue and renders the scene through WGPU. Android backend selection is strict Vulkan; iOS selection is strict Metal, with no implicit mobile GLES fallback.

**Verification boundary:** CI verifies Rust formatting, tests and desktop compilation. It does not prove successful Android/iOS cross-compilation, application packaging, GPU initialization on real phones, device-driver compatibility, app lifecycle behavior or production performance. Those require Android SDK/NDK and an iOS/macOS/Xcode environment plus physical-device tests.

## Project layout

- Cargo.toml — Rust application and native rendering dependencies
- src/main.rs — Winit application host and native event loop
- src/game/ — gameplay code and game state
- src/render/ — backend policy, frame commands, geometry tessellation and WGPU renderer
- assets/shaders/basic.wgsl — WGPU vertex/fragment shader
- assets/ — game art, audio, fonts and other runtime assets (to be migrated)

There is no nested rust/ project directory. Rust is the project root.

## Current migration status

The Rust application has a native Winit host and a WGPU rendering path for its smoke-test scene. The renderer currently supports rectangles, circles, ring outlines and basic ASCII bitmap text. The application is not yet a playable feature-complete game. Real-time combat, enemy AI, active class ability actions, boss attacks/hazards, complete shop/NPC flows, summon and pet AI, procedural world rendering, original art/audio, legacy save import, accounts/cloud, WebSocket and peer multiplayer remain outstanding.

The isolated game-domain modules cover all nine character stat profiles; deterministic combat and boss damage rules; enemy/boss scaling; 400 generated passive skills plus 51 extra tiers; class ability metadata; run/profile/dungeon progression; drops, pets and shop purchases; equipment generation, enhancement, matching set bonuses and three-pass auto-equip scoring; a 200-slot inventory with potion use, gem sockets and sale transactions; rune chests, bonus aggregation, auto-equip and excess-rune sales; and achievement claims.

Keep the old HTML/Capacitor implementation as a reference until save compatibility, all gameplay systems, assets, networking and mobile packaging have been migrated and verified. The legacy HTML files have not been deleted.

## Automated checks

The Rust migration workflow runs formatting, unit tests and an all-target desktop check on the rust-native-migration branch. A successful desktop build is not a substitute for Android Vulkan and iOS Metal device testing.

## Build prerequisites

Install Rust and the native prerequisites for your platform. Android builds need the Android SDK/NDK and Android Rust target. iOS builds need macOS, Xcode and the Apple Rust targets.

### Desktop development preview

    cargo run

### Android

The selected WGPU backend is Vulkan. Build and package using an Android native activity host, then verify GPU initialization and lifecycle on physical Android devices.

### iOS

The selected WGPU backend is Metal. Package and sign through Xcode, then verify rendering, resizing/orientation, suspension and resume on physical iPhone/iPad devices.

## Migration principles

1. Preserve original game behavior and legacy save compatibility wherever possible.
2. Keep gameplay independent of Vulkan/Metal-specific renderer code.
3. Do not embed the old JavaScript in a WebView.
4. Replace browser storage with a native persistence layer.
5. Replace browser networking with native HTTP/WebSocket clients while preserving server protocols.
6. Keep Android and iOS as the only supported app targets.
7. Remove legacy HTML, JavaScript and Capacitor only after their functionality has been migrated and verified.
