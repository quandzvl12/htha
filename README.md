# HTAH Adventure — Rust mobile rewrite

This branch is the native Rust rewrite of HTAH Adventure. The target platforms are **Android and iOS only**. Browser/WebAssembly support is intentionally out of scope.

## Graphics architecture

- **Android:** WGPU using Vulkan only.
- **iPhone/iOS:** WGPU using Metal only.
- **Application/game logic:** Rust.
- **Window and lifecycle host:** Winit.
- **Rendering:** a native WGPU surface/device/pipeline with WGSL shaders. Renderer-neutral frame commands are tessellated into GPU vertices.
- **Textures and sprites:** upload PNG/JPEG or RGBA8 data, sample textures in the fragment shader, address named sprite-atlas regions through normalized UV coordinates, and group consecutive commands using the same texture.
- **Texture upload safety:** validate dimensions and exact RGBA8 byte counts before GPU allocation; existing decoded pixel data is uploaded by borrowing its slice, without a redundant CPU-side clone.
- **Frame buffers:** reuse per-batch GPU vertex buffers between frames and grow them only when a larger batch is required; skip invalid non-finite geometry before upload.
- **Mobile API verification:** after adapter selection, verify that Android actually receives a Vulkan adapter and iOS receives a Metal adapter; fail initialization on a mismatch.
- **Camera and animation:** a renderer-independent 2D camera transform and deterministic sprite-sheet frame animation helper.
- **Text:** runtime TrueType rasterization, a Unicode/Vietnamese glyph atlas, multiline layout, text measurement and WGPU glyph batching are implemented in `src/render/font.rs`; the built-in 5×7 bitmap path remains a fallback when no suitable platform font loads. Android probes system font paths; iOS still needs a licensed app-bundled TTF and device verification.

The compiled application path uses the native Winit event loop and WGPU renderer, not Macroquad or a WebView. Android backend selection is strict Vulkan; iOS selection is strict Metal, with no implicit mobile GLES fallback.

**Asset packaging boundary:** the renderer can decode PNG/JPEG from a filesystem path and can upload RGBA8 pixel data. Android APK asset-manager access and iOS bundled-resource lookup have not yet been wired into a shared mobile asset provider. The current arena still uses placeholder geometry rather than the original game sprites, and FrameAnimation is not yet connected to live entities.

**Verification boundary:** CI verifies Rust formatting, unit tests and desktop compilation. It does not prove successful Android/iOS cross-compilation, application packaging, GPU initialization on real phones, device-driver compatibility, app lifecycle behavior or production performance. Those require Android SDK/NDK and an iOS/macOS/Xcode environment plus physical-device tests.

## Project layout

- Cargo.toml — Rust application and native rendering dependencies
- src/main.rs — Winit application host and native event loop
- src/game/ — gameplay code and game state
- src/render/ — backend policy, renderer-neutral frames, 2D camera, sprite atlas/sheet, animation, texture decoding, geometry batches and WGPU renderer
- assets/shaders/basic.wgsl — WGPU textured vertex/fragment shader
- assets/ — game art, audio, fonts and other runtime assets (to be migrated)

There is no nested rust/ project directory. Rust is the project root.

## Current migration status

See [PHASE_0_1_CHECKPOINT.md](PHASE_0_1_CHECKPOINT.md) for the 2026-12-09 audit/renderer checkpoint and the remaining Phase 0–1 gates.

The Rust application now has a native Winit host, WGPU renderer and a first playable single-player arena slice. A native class-selection screen exposes all nine class profiles; a Winit touch joystick provides analog movement on mobile, while WASD/arrows remain available on desktop. Enemies pursue and attack. Melee classes use direct basic attacks, while ranged classes launch visible straight-travelling projectiles with swept collision checks. Three visible active-skill slots are wired to touch and 1/2/3 keyboard input, with mana/cooldown checks and first-pass class effect handlers. The named Dinh Hanh boss has a first AI pass with blink, a separate ranged basic-attack cadence inside 380px, slash fan, tier-gated meteor/void shots, Time Stop, skill lock, pull, black-hole pool hazards and enrage. Boss projectiles/hazards, boss HP/tier and combat status are rendered through renderer-neutral WGPU frame commands. The live scene still uses placeholder circles and grid lines rather than the original artwork.

The application is still not feature-complete and the current combat loop is an early vertical slice, not full behavior parity with the legacy HTML game. Active skills and Dinh Hanh boss behavior are first-pass prototypes: skill effects do not yet reproduce every original class mechanic, only three skill slots are exposed (the God class has more), and the tier-9+ boss skill catalog, hidden-boss casts, full elemental/debuff rules and boss-specific immunity windows are not ported. Advanced projectile/hit effects, integrated item/drop/shop/NPC flows, pet/summon AI, procedural world rendering, original art/audio, native asset packaging, legacy save import, accounts/cloud, WebSocket and peer multiplayer remain outstanding.

The isolated game-domain modules cover all nine character stat profiles; deterministic combat and boss damage rules; enemy/boss scaling; 400 generated passive skills plus 51 extra tiers; class ability metadata; run/profile/dungeon progression; drops, pets and shop purchases; equipment generation, enhancement, matching set bonuses and three-pass auto-equip scoring; a 200-slot inventory with potion use, gem sockets and sale transactions; rune chests, bonus aggregation, auto-equip and excess-rune sales; and achievement claims.

Keep the old HTML/Capacitor implementation as a reference until save compatibility, all gameplay systems, assets, networking and mobile packaging have been migrated and verified. The legacy HTML files have not been deleted.

## Automated checks

The latest gameplay workflow run (`47305964804`, commit `f1bedd694deed88e1979592da4813fd35091c275`) passed `cargo fmt --all -- --check`, `cargo test --all-targets` (**135 passed, 0 failed**) and `cargo check --all-targets` on `rust-native-migration`. This is desktop CI evidence only, not Android Vulkan or iOS Metal device certification.

## Build prerequisites

Install Rust and the native prerequisites for your platform. Android builds need the Android SDK/NDK and Android Rust target. iOS builds need macOS, Xcode and the Apple Rust targets.

### Desktop development preview

    cargo run

### Android

The selected WGPU backend is Vulkan. Before release, connect texture loading to Android packaged assets, build/package through the Android native activity host, and verify GPU initialization, rendering and lifecycle on physical Android devices.

### iOS

The selected WGPU backend is Metal. Before release, connect texture loading to iOS bundled resources, package/sign through Xcode, and verify rendering, orientation/resize, suspension and resume on physical iPhone/iPad devices.

## Migration principles

1. Preserve original game behavior and legacy save compatibility wherever possible.
2. Keep gameplay independent of Vulkan/Metal-specific renderer code.
3. Do not embed the old JavaScript in a WebView.
4. Replace browser storage with a native persistence layer.
5. Replace browser networking with native HTTP/WebSocket clients while preserving server protocols.
6. Keep Android and iOS as the only supported app targets.
7. Remove legacy HTML, JavaScript and Capacitor only after their functionality has been migrated and verified.
