# HTAH Phase 0–1 checkpoint

> Updated: 2026-12-09
> Branch: `rust-native-migration`
> Base source: root `index.html` (blob `cec37c83ffaff1a4c3ba09e0bb4321fa9a117c85`)
> Scope: Android/Vulkan and iOS/Metal. Do not modify `main`.

This checkpoint supplements, rather than duplicates, `MIGRATION_PLAN.md` and `VISUAL_PARITY_AUDIT.md`. Those remain the detailed source-to-Rust inventories.

## Current repository snapshot

- The legacy HTML source is 8,935 lines / 1,802,905 characters. It includes the Canvas 2D game, DOM/CSS screens, WebAudio effects, storage, HTTP/WebSocket, and PeerJS/WebRTC code.
- The legacy UI contains 255 literal DOM IDs. A whole-file scan sees around 515 JavaScript function declarations, including bundled/minified vendor code; that is not 515 game features.
- The existing audit catalogues the named world, actor, enemy, projectile, effect, HUD, panel and screen render functions. It also separates the WebSocket presence channel from the PeerJS/WebRTC co-op path.
- The Rust branch already contains the native Winit host, WGPU renderer, strict Android Vulkan/iOS Metal backend selection, portrait viewport transform, camera, Canvas-like geometry, texture upload, atlas/sprite-sheet helpers, a TrueType/Vietnamese font atlas, base UI widgets, nine player-class painters, eight enemy-profile painters, and a first playable single-player runtime.
- Domain modules already cover substantial combat, progression, skill catalog, inventory, equipment, gem, rune, shop, pet, drop and achievement rules. Their presence does not mean all are connected to the live UI/game loop.
- The recursive `assets/` tree currently has the WGSL shader and a font README, but no migrated original character/world/effect/UI sprite or audio asset pack. `icon.png` is only the app icon.
- Current UI state is still only the class-selection screen and the basic in-game HUD/arena flow. The full HTML screen hierarchy is not ported.
- `FrameAnimation`, `SpriteAtlas` and `SpriteSheet` exist as helpers; the game has not yet connected all legacy animation states and clips to live entities.

## Phase 0 — Audit status

| Audit item | Status | Evidence / next action |
|---|---|---|
| Legacy source identity and size | Done | Recorded in `VISUAL_PARITY_AUDIT.md`. |
| Nine playable classes | Done for data and base painter inventory | Still need exact pose/state visual comparisons. |
| Eight enemy profiles | Done for data and base painter inventory | Trace the other legacy visual variants and companion creatures. |
| World themes, ground, props, decor, camera and minimap | Inventory recorded | Native world generation and renderer are still missing. |
| Named draw/render/FX/UI functions | Inventory recorded | Dynamic branches and each animation state still need acceptance captures. |
| Current Rust modules and live draw path | Compared | Placeholder/fallback paths are explicitly listed. |
| Boss catalog and hazard families | Catalog + six visual families + tier-9 blast connected | `src/game/boss.rs` models 289 unlock entries; `src/render/actors/boss_hazards.rs` paints all six warning/active hazard families; `src/game/runtime.rs` runs tier-9 `Phán Quyết Địa Ngục` as three one-hit blast warnings. Higher tiers, hidden bosses, elemental states and source-vs-native screenshot parity remain open. |
| Random events and challenge mode | Partial | Event timing, interactions, score and submission edge cases need fixtures. |
| Special-class states | Partial | Slime/Hakaishin behavior needs source-to-runtime verification, including persistence and all special abilities. |
| Network protocols | Partial | Capture complete host/guest payload schemas and authority/reconnect rules separately for WebSocket and WebRTC. |
| Persistence | Partial | Build fixtures for all static and generated account/profile/class/rune keys and legacy IndexedDB mirror behavior. |
| Visual reference captures | Open | Capture original-vs-native images at the same viewport/state after the native render path can represent those scenes. |

**Phase 0 is not marked fully complete.** The source/function inventory is in place, but parity-sensitive branches and screenshot evidence remain open.

## Phase 1 — Renderer/UI foundation status

| Item | Current status | Remaining work |
|---|---|---|
| 360×640 portrait logical coordinate system | Implemented and unit-tested | Add rendered layout/text overflow checks at representative device sizes. |
| Physical pointer to logical coordinate mapping | Implemented and unit-tested | Verify live device touch target alignment. |
| Camera transform and geometry pipeline | Implemented | Add clipping/layers and verify the complete legacy draw order. |
| WGPU strict backend selection | Implemented in code | Validate a real Android Vulkan device and iOS Metal device. |
| Texture validation/upload and reusable frame buffers | Implemented and CPU-tested | Exercise on mobile drivers and measure memory/submission costs. |
| Sprite atlas/sprite-sheet helpers | Implemented | Add manifest, native resource provider, migrated original art and entity integration. |
| Vietnamese TrueType atlas | Implemented as a runtime loader | Android asset resolution and licensed iOS-bundled TTF are not yet wired/verified. No font binary is currently checked into `assets/fonts/`. |
| Base UI panel/button/progress/label | Implemented and unit-tested | Add rows/columns, icon buttons, scrolling, modals, complete safe-area-aware HUD and remaining screens. |
| Android immersive mode | Applied at Android entry and on resume | Re-apply when window focus returns; verify transient-bar auto-hide on actual devices. |
| Device screenshots and visual parity | Not verified | Requires legacy and native captures at identical states and dimensions. |

### Code change in this checkpoint

- `src/lib.rs`: changed the focus event handling so Android immersive-sticky mode is re-applied when the native window regains focus. The existing behavior that clears held input on focus loss is retained.
- This is a targeted code change for the previously reported system-navigation-bar problem. It still requires Android device verification; the code change alone is not proof the bar behavior is fixed on every Android build.

## Boss catalog extraction update — 2026-12-09

A direct count of the executable arrays in legacy `index.html` corrected two stale source comments:

- `BOSS_SPECIAL_2` has 22 executable entries, not 20.
- `BOSS_APEX_MECH` has 22 executable mechanisms, producing 176 mechanism/element combinations, not 160.
- The complete executable tier-9+ catalog has 289 entries: 9 early casts, 82 tier-19–100 rotating entries, 22 special entries and 176 tier-101–300 apex entries. The tier-18 enrage marker has no cast function and is not counted.
- Rust metadata and tests now live in `src/game/boss.rs`. This is catalog/unlock parity only; the skill effect bodies and hidden-boss runtime are still open.

## Visual-effect/runtime checkpoint — 2026-12-09

- Added `src/render/actors/boss_hazards.rs` with warning and active render paths for `blast`, horizontal/vertical `bolt`, `dash`, `clone`, rotating `beam`, normal `pool` and gravity `pool`.
- Added per-hazard animation clocks and an explicit `BossHazardKind` so visual kind, collision policy and color are not inferred from a single circle.
- Connected tier-9 `Phán Quyết Địa Ngục`: three radius-52 blast areas, 1.1-second warnings, damage multiplier 1.6 × catalog scale, and one impact per blast.
- Connected tier-10 `Thiên Lôi Phạt`: three full-height vertical lightning lanes, 22px half-width, 1.0-second warnings, damage multiplier 1.4 × catalog scale and X-axis lane collision.
- Connected tier-11 `Vòng Vây Tử Thần`: 22 ring slots with three consecutive gaps and 19 inward-moving pink void-orbs, radius 6, speed 85, damage multiplier 0.7 × catalog scale and 3.3-second lifetime. Added a native void-orb painter matching the legacy filled orb, colored glow and white highlight.
- Connected tier-12 `Đầm Độc Vĩnh Cửu`: three radius-48 toxic pools, 0.8-second warnings, 7-second lifetime, damage multiplier 0.35 × catalog scale, periodic damage every 0.4 seconds and no pull. The normal pool painter avoids the gravity vortex/core reserved for `g=1` pools.
- Connected tier-13 `Tia Hủy Diệt Quét Ngang`: boss-origin beam, initial angle `AIM - 0.85`, stationary 1.0-second warning, then 0.7 rad/s rotation, 2.4-second active life, damage multiplier 0.6 × catalog scale and directional hit checks repeated every 0.2 seconds. The painter uses the same active-time angle so the beam does not rotate during its warning phase.
- Connected tier-14 `Lời Nguyền Suy Kiệt`: curse and vulnerability each last 8 seconds; incoming damage is amplified by 25%, outgoing player damage is reduced by 20%, and the cast emits 22 purple particles plus a 1-second floating message. The status applies after the boss's base cast hit, matching the source order.
- Connected tier-15 `Gọi Hồn Quân Đoàn`: spawn count is `min(4, 2 + floor((tier-15)/4))`, normal enemy types are chosen from the same seven-profile order, and spawning stops when six living non-boss enemies exist. The spawned actors use the existing native enemy profile painter and runtime pursuit/attack systems.
- Connected tier-16 `Lưỡi Hái Quay Vòng`: five boss-origin lavender slashes fan around AIM at offsets -0.56, -0.28, 0, +0.28 and +0.56 radians; speed 210, radius 10, damage `0.9 × catalog scale`, lifetime 3.8 seconds. Each slash reverses velocity at 1.9 seconds, and frame updates that cross the turnaround split movement into outbound and return segments for correct swept collision.
- Added a dedicated directional slash painter with a lavender core and glow.
- Connected tier-17 `Tường Đao`: a row of vertical red orbs begins at y=90, one orb every 26px across the logical viewport, leaving a single randomized 84px safe gap. Each orb falls at speed 150, radius 7, damage `0.7 × catalog scale`, and lifetime 5 seconds. The renderer reuses the source glow/highlight orb shape with a red tint.
- Connected the tier-19–100 elemental status foundation: `BossElement` maps all eight original Vietnamese element names and colors; hostile projectiles retain their element and apply the effect only after a hit when the player is not invulnerable or just revived. Hellfire/Blood damage ticks every 0.5 seconds for 1.2% max HP; Frost slows movement by 35% for 3 seconds; Lightning applies a 0.7-second stop below stage 90 with a 4-second FX cooldown; Poison applies vulnerability for 4 seconds; Shadow applies the 4-second damage curse; Holy locks skills for 2.5 seconds; Void drains 25 mana.
- Connected tier-19 `Xoắn Ốc · Hỏa Ngục`: 28 spiral orbs, starting at a randomized angle and spaced 0.38 radians; speed rises from 100 by 3.5 per projectile, radius 5, damage `0.6 × catalog scale`, lifetime 4 seconds. The native painter uses the Hellfire orange glow orb; the element name floats for 0.7 seconds.
- Burn refreshes preserve the current 0.5-second tick phase, matching the legacy shared `player.bt` timer; tests cover reapplication and the elemental immunity gate.
- The live runtime also retains the earlier gravity-pool hazard. Other tier-20–300 attack bodies, elemental hazard status application, and hidden-boss mechanics remain unported; this is not full boss-skill parity.
- CI for commit `7afd84d743df9076e695f9709a8a2fc181137e59` (run `49125446944`) passed formatting, **256 tests passed / 0 failed**, and `cargo check --all-targets`.

## CI evidence

- Before this checkpoint, commit `4db6b7acb28ffcf8c13ad23abdb1ceca242e5a56` had a successful `Rust migration checks` run: `48308411347`. Formatting, Rust tests and `cargo check --all-targets` all passed.
- The Android focus-restoration change passed CI at commit `3cfe914116fa739b009e87671fc0ff4657b3b107` (run `48311784683`).
- The boss catalog metadata and tests passed at commit `ec789dbeb8ba19d5a5c202397471505d56856e35` (run `48313653342`): `cargo fmt --all -- --check` passed, **225 tests passed / 0 failed**, and `cargo check --all-targets` passed.
- The hazard painter + tier-9 runtime checkpoint passed at commit `c4ca4fa8f948aa05218de35d61150e33b43e0d8b` (run `48316749154`): formatting passed, **231 tests passed / 0 failed**, and `cargo check --all-targets` passed.
- Tier-10 lightning-lane runtime and collision tests passed at commit `c16f1a29c7eb512b4ed782e3a05a66a0f97d2023` (run `48317832009`): formatting passed, **232 tests passed / 0 failed**, and `cargo check --all-targets` passed.
- Tier-11 void-orb ring and tier-12 toxic-pool runtime/rendering passed at commit `742a522f5b908e628646fab784bcf35c7ddd6462` (run `48325393288`): formatting passed, **238 tests passed / 0 failed**, and `cargo check --all-targets` passed.
- Tier-13 rotating beam runtime and active-phase painter tests passed at commit `7b4b3935e14e6cb7e3f6d5c8991da52720be0a8a` (run `48327014376`): formatting passed, **241 tests passed / 0 failed**, and `cargo check --all-targets` passed.
- Tier-14 curse status, damage modifiers, particles and visual expiry passed at commit `2699b54951c3d2cdaf8146fecffa1fc37d3fdc9f` (run `48329488897`): formatting passed, **244 tests passed / 0 failed**, and `cargo check --all-targets` passed.
- Tier-15 legion summon and six-living-minion cap passed at commit `de1dbfd97bb4ef7115d2e386f269f6134de81045` (run `48330309661`): formatting passed, **246 tests passed / 0 failed**, and `cargo check --all-targets` passed.
- Tier-16 returning scythe fan and turnaround collision path passed at commit `5a8b23ef52b4d931fc026bc56c78d73f0821c00e` (run `49123371837`): formatting passed, **249 tests passed / 0 failed**, and `cargo check --all-targets` passed.
- Tier-17 sword-wall projectile grid, red-orb painter mapping and safe-gap/fall tests passed at commit `d7f7ea8df38772629d18e875d8e0c1610d196d34` (run `49123990560`): formatting passed, **251 tests passed / 0 failed**, and `cargo check --all-targets` passed.
- Desktop CI does not establish Android APK signing/installability, Vulkan device startup, iOS cross-compilation, Metal rendering, font availability or lifecycle correctness.
- Tier-19 elemental spiral and all-eight-element status rules passed at commit `7afd84d743df9076e695f9709a8a2fc181137e59` (run `49125446944`): formatting passed, **256 tests passed / 0 failed**, and `cargo check --all-targets` passed.

## Next implementation order

1. Complete the remaining G0 source extraction with exact legacy line/function references and parity fixtures for boss/event/special-class/network/save behavior. Keep screenshot capture as an explicit gate, not an assumed completion.
2. Finish G1 reliability: run CI for the focus-restoration patch; make the mobile font/resource resolution contract concrete; add rendered layout/overflow checks; verify input, safe area, resize and lifecycle on devices.
3. Build the native asset provider and manifest before porting more art. Do not add placeholder sprite assets to claim visual progress.
4. Start the world renderer (ground/theme/props/decor/culling/depth/light/fog/minimap) and connect it to the live frame.
5. Continue tier-20–100 mechanic bodies using the elemental projectile/status foundation; next port the `Long Tức · Băng Hà` fan and Frost slow, then the remaining rotating mechanic/element pairs. Connect actor animation clips only after the world/asset pipeline can load and present real game resources.

## Acceptance rule

No user-facing APK test is requested by this checkpoint. Do not trigger the manual Android preview workflow until the native class UI, characters, enemies, skills, animations and core combat effects have passed the agreed legacy-versus-native visual review.