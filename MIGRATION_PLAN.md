# HTAH Rust migration audit and plan

## Scope and source baseline

- Target platforms: Android and iOS only. Browser/WebAssembly is out of scope.
- Migration branch: `rust-native-migration`; keep `main` unchanged.
- Legacy source inspected: root `index.html` (8,935 lines, approximately 1.8 MB).
- The HTML file contains the application UI, gameplay, rendering, audio, account/save logic and bundled networking code. It is not a small page that can be replaced by a generic game loop.
- The source has roughly 515 JavaScript function declarations when vendor code is included. This count is an inventory aid, not a count of 515 game features: the file also embeds third-party PeerJS/WebRTC/adapter code.
- The UI currently exposes approximately 255 DOM IDs.
- Existing artwork is largely drawn procedurally in JavaScript/canvas functions; the root also contains `icon.png`. Audio data is embedded in the HTML and must be extracted and checked during asset migration rather than discarded.
- Existing server paths found in the client: `/api/login`, `/api/register`, `/api/me`, `/api/save`, and `/ws?token=...`. Preserve the actual request/response formats until the server is audited.

## Existing systems mapped to Rust modules

| Existing behavior / source symbols | Planned Rust destination | Migration notes |
|---|---|---|
| Startup, screen flow, `enterClassScreen`, `setGameUI`, `loop` | `app.rs`, `game/state.rs`, `ui/` | Preserve screen transitions and pause/game-over behavior. |
| Character profile: `normalizePlayerProfile`, `renderPlayerProfile`, `savePlayerProfile`, `awardProfileXP`, `recordProfileMatch` | `profile/` | Preserve profile XP, unlock levels, history and profile save keys. |
| Class saves: `allClassSaves`, `getClassSave`, `writeClassSave`, `deleteClassSave`, `reloadSaveFromStorage` | `storage/`, `game/character.rs` | Multiple class saves and legacy save migration are required. |
| Authentication: `doAuth`, `resumeSession`, `applyRemote`, `doGuest`, `api` | `account/`, `network/http.rs` | Local account and server account modes both exist; do not silently merge them. |
| Game progression: `startStage`, `jumpStages`, `advanceFromMarket`, `gainXP`, `openLevelUp`, `chooseSkill` | `game/progression.rs`, `game/stage.rs` | Keep stage limits, XP thresholds, rewards and level-up choice rules. |
| Combat: `calcDamage`, `meleeAttack`, `autoAttack`, `shoot`, `damageEnemy`, `hurt`, `killEnemy`, `healFromDamage`, `doThorns` | `game/combat.rs` | Port formulas and ordering exactly before balancing or refactoring. |
| Enemies and bosses: `spawnEnemy`, `bossCast`, `bossCastNew`, `updateHazards`, `bossImmune` | `game/enemy.rs`, `game/boss.rs` | Includes boss skills, hazards, immunity windows and stage-specific behavior. |
| Skills and class-specific abilities: `skillEffect`, `applyCatalogSkill`, `useSkill`, `newSkill`, `rebuildActiveSkillsWithExtras` | `game/skills.rs`, `game/class_skills.rs` | Catalog metadata and passive modifier application are ported; active class actions, boss skills and special character skill trees remain. |
| Summons, pets and allies: `spawnSummon`, `updateSummons`, `updatePet`, `allyAI`, `makeAlly` | `game/summon.rs`, `game/pet.rs` | Preserve AI, cooldowns, target selection and summon caps. |
| Inventory and equipment: `invAdd`, `invRemove`, `genWeapon`, `genArmor`, `enhanceItem`, `socketGem`, `unsocketGem`, `autoEquipBest` | `items/`, `game/inventory.rs` | Includes rarity, tiers, enhancement, sockets, set bonuses and auto-equip comparison. |
| Runes: `loadRuneData`, `generateRune`, `getRuneBonuses`, `applyRuneBonuses`, `openRuneChest`, `autoEquipRunes`, `sellExcessRunes` | `items/runes.rs` | Separate rune save data, color groups, bonuses, chest keys and sell rules. |
| Shop, NPC, drops and events: `openShop`, `buyEquip`, `buyPet`, `rollLoot`, `updateZones`, `updateMarket` | `game/economy.rs`, `game/events.rs` | Preserve prices, drop tables, market stage behavior and interaction ranges. |
| Achievements and leaderboard: `ACHIEVEMENTS`, `claimAchv`, `submitScore`, `renderLeaderboard` | `game/achievements.rs`, `network/leaderboard.rs` | Achievement catalog and local claim/reward logic are ported; local/server leaderboard behavior remains. |
| Challenge mode: `challengeMode`, `challengeElapsed`, `submitScore` | `game/challenge.rs` | Preserve score calculation and submission validation. |
| Rendering/world: `genWorld`, `buildGround`, `drawWorld`, `drawPlayer`, `drawEnemy`, `drawShot`, `drawZone`, `drawMinimap` | `render/`, `world/` | Port procedural art and camera/world rules; do not replace with placeholder shapes. |
| Audio: `musicFor`, `tone`, `noise`, embedded MP3 payloads | `audio/`, `assets/audio/` | Extract original audio payloads and verify playback/licensing/format before conversion. |
| Graphics/performance: `updateGfxUI`, `fxTick`, `_bake`, `warm`, `bake`, `gfxBadgeText` | `render/quality.rs`, `render/cache.rs` | Preserve quality presets and adaptive effects without carrying browser-specific APIs over. |
| Save export/import: `exportSave`, `importSave`, `openRestorePicker` | `storage/export.rs` | Must validate imported data and support old save format. |
| WebSocket presence: `Net.start`, `Net.sendPos`, `/ws?token=` | `network/presence.rs` | Keep server WebSocket protocol and auth token behavior. |
| Peer lobby/co-op: `hostCreate`, `guestJoin`, `buildSnapshot`, `hostSend`, `guestHandleData`, `hostTick` | `network/multiplayer/` | This is a separate PeerJS/WebRTC path; audit its message schema and authority model. |
| Admin and lobby admin: `adminApply`, `adminAddSkill`, `renderLobbyAdmin`, `lobbyAdminShow` | `admin/` | Keep admin-only checks server-authoritative; never trust client-only flags. |
| Slime/special transformations: `togglePredator`, `absorbEnemy`, `castStolenSkill`, `castAzathoth`, `castSoulGluttony`, etc. | `game/classes/slime.rs` (or equivalent) | Large feature family; preserve gates, timers, stolen skills and special UI. |

## Persistence and protocol facts found

Current browser storage keys include:

- `hanhTrinhAnhHungSave`
- `hanhTrinhAnhHungStats`
- `htahSession`
- `htahToken`
- `htahAutoEquip`
- `htahFps`
- `htahPerf`
- `htahQ`
- `htahSfxMuted`
- `htahUpHide`

There are also dynamically generated account/profile/rune keys and a separate guest multi-class save map. The initial HTML contains an IndexedDB mirror for selected `hanhTrinh` / `htah` localStorage keys. This durability behavior must be replaced by an explicit native transactional save strategy.

## Risks and items requiring dedicated audit

1. The current HTML contains bundled vendor networking code as well as game code. Vendor functions must not be mistaken for original game mechanics.
2. The game uses both a server WebSocket presence channel and a PeerJS/WebRTC lobby/co-op path. They are not interchangeable.
3. Account behavior has local and server modes. Password hashing, token storage, guest saves and remote save reconciliation need a security review before porting.
4. The source includes an admin surface. Authorization must be enforced by the server, not merely hidden in the native UI.
5. Some sound data is embedded in the HTML. Removing the HTML before extraction would lose source assets.
6. The old `.github/workflows/build.yml` is a Capacitor/WebView build workflow. It is not evidence of a native Rust Android/iOS build. Its `APP_ID` (`com.hanhtrinhanhhung.game`) also differs from the app ID in the checked-in Capacitor config and Rust metadata (`com.htah.adventure`); settle one canonical ID before native packaging.
7. The repository currently contains a legacy `debug.keystore`. It must not be treated as a production signing identity or copied into the Rust release pipeline.
8. A successful Rust compile is not feature parity. Each ported system needs behavior tests against the original rules and save fixtures.

## Work sequence and completion gates

### Phase 1 — Source audit and feature map
- [x] Inspect the complete legacy HTML source and identify major code families.
- [x] Record persistence keys, server routes, UI surface and networking paths.
- [x] Create this migration map as the source-of-truth checklist.
- [x] Extract initial character, combat, XP, enemy scaling, skill, equipment, pet, rune and reward formulas alongside their Rust ports.
- [ ] Continue extracting remaining boss-AI (tier-9+ and hidden-boss special skills), stage-event, challenge-mode and runtime interaction rules. The first named Dinh Hanh boss baseline is now connected and documented below.

**Gate:** no major subsystem is intentionally omitted from the migration checklist.

### Phase 2 — Rust native foundation
- [x] Keep the Rust project at repository root; no nested `rust/` directory.
- [x] Separate app configuration, platform identification, input polling and screen state.
- [x] Add an automated Rust formatting/test workflow for the migration branch.
- [x] Pass GitHub Actions formatting, unit-test and all-target desktop check on Ubuntu (Rust stable).
- [ ] Validate Android and iOS target builds with their SDKs and real devices.
- [ ] Add verified Android and iOS packaging/signing workflows after selecting and testing the packaging path.

**Gate:** desktop scaffold compiles and tests in CI. Native Android/iOS packaging and device verification remain open; the migration is not yet mobile-build complete.

### Phase 3 — Character, progression and combat
- [x] Port all nine base class stat profiles and stable class keys.
- [x] Port deterministic critical damage, enemy damage, lifesteal, mana-on-hit, boss regeneration, incoming damage, defensive reduction, dodge and revive calculations.
- [x] Port normal/elite/boss enemy profiles, stage scaling, boss tier properties, hidden-boss modifiers and deterministic spawn positions.
- [x] Port 400 base passive-skill definitions and 51 extra-skill tiers, including modifier application.
- [x] Record class-specific starting ability metadata (names, mana costs and cooldowns).
- [x] Port run XP, profile XP, level caps, stage/dungeon progression and boss/market floor rules.
- [x] Connect character stats, combat rules, enemy spawning/scaling, kill rewards, XP and stage state to a live single-player GameSession.
- [x] Add a native class-selection screen for all nine classes with base-stat previews.
- [x] Add an analog touch joystick with movement-finger tracking, dead zone and bounded direction; retain WASD/arrow controls.
- [x] Add basic real-time movement, enemy pursuit/attacks, automatic target selection and player attacks.
- [x] Add the stage 9 market transition and stage 10 boss wave to the live runtime.
- [x] Add the first ranged basic-attack path: straight-travelling projectiles, finite lifetime and swept collision checks; keep melee attacks direct.
- [ ] Match every original class's complete attack/projectile mechanics, hit effects and animation.
- [x] Connect a first-pass three-slot active-skill runtime with mana/cooldown validation, touch buttons and 1/2/3 keyboard activation; effect mapping is still provisional.
- [x] Connect the first named Dinh Hanh boss-AI slice: boss HP cap, blink, slash fan, tier-gated meteor/void shots, Time Stop, skill lock, pull, black-hole pool, enrage, hostile projectiles and hazard damage.
- [x] Add source-shaped warning/active painters for all six legacy boss hazard families (`blast`, `bolt`, `dash`, `clone`, `beam`, `pool`), including the rotating gravity-pool vortex and directional telegraphs.
- [x] Connect the tier-9 `Phán Quyết Địa Ngục` cast to the runtime: three radius-52 blast warnings, 1.1-second telegraph, source-scaled damage and one-hit impact resolution.
- [x] Connect the tier-10 `Thiên Lôi Phạt` cast to the runtime: three full-height vertical lightning lanes, 22px half-width, 1.0-second telegraph, source-scaled damage and X-axis lane collision.
- [x] Connect tier-11 `Vòng Vây Tử Thần`: 22 ring slots with a three-slot gap, 19 inward-moving pink void-orbs, radius 6, speed 85, source-scaled damage and 3.3-second lifetime; add the source-shaped `voidOrb` painter.
- [x] Connect tier-12 `Đầm Độc Vĩnh Cửu`: three radius-48 toxic pools, 0.8-second warning, 7-second lifetime, source-scaled periodic damage every 0.4 seconds and no gravity pull; separate its painter from the gravity-pool vortex.
- [x] Connect tier-13 `Tia Hủy Diệt Quét Ngang`: boss-origin beam, 1.0-second stationary warning, 0.7 rad/s rotation after activation, 2.4-second active life, source-scaled damage and 0.2-second directional hit checks.
- [x] Connect tier-14 `Lời Nguyền Suy Kiệt`: 8-second vulnerability (+25% incoming damage) and curse (-20% outgoing damage), with 22 purple particles and a 1-second floating message; activate after the boss's base cast hit.
- [x] Connect tier-15 `Gọi Hồn Quân Đoàn`: summon `min(4, 2 + floor((tier-15)/4))` regular enemies using the shared source-scaled spawn function and stop at six living non-boss enemies.
- [x] Connect tier-16 `Lưỡi Hái Quay Vòng`: five boss-aimed lavender slashes, 0.28-rad fan spacing, 210 speed, radius 10, 0.9 × catalog damage and a 1.9-second outbound phase before reversing for the remaining lifetime; split frame-crossing movement at the turnaround and use a dedicated glow painter.
- [x] Connect tier-17 `Tường Đao`: one horizontal row of vertical red orbs at 26px spacing, a randomized 84px safe gap, spawn line at y=90, speed 150, radius 7, `0.7 × catalog scale` damage and 5-second lifetime; reuse the legacy glowing-orb painter with red tint.
- [x] Connect tier-19 `Xoắn Ốc · Hỏa Ngục`: 28 source-ordered spiral orbs, speeds 100–194.5, radius 5, `0.6 × catalog scale` damage and 4-second lifetime; use per-projectile elemental metadata and a matching orange glow orb painter.
- [ ] Port the remaining tier-20–100 mechanics/elements, special/apex effect bodies, hidden-boss casts, elemental hazard debuffs, boss immunity windows and advanced hit effects.

**Gate:** nine-class selection, basic touch movement, melee/ranged basic attacks, first-pass active-skill controls, the named Dinh Hanh boss baseline, six hazard-family painters, tier-9–17 attacks and the tier-19 fire spiral are connected and desktop-tested. Exact visual parity, remaining tier-20+ effects, hidden-boss behavior, class-skill parity, full gameplay UI and other combat behaviors remain open.

### Phase 4 — Items, economy, stages and long-term progression
- [x] Port rarity multipliers, weapon/armor generation, item values, set metadata, gem definitions and socket counts.
- [x] Port enhancement costs, +1..+10 stat/value changes and matching set-bonus detection.
- [x] Port three-pass auto-equip scoring with a full-loadout evaluator for set/class/item synergies.
- [x] Port the 200-slot inventory, potion consumption, gem socket/unsocket, equipment/gem/potion sale values and pet sale protection.
- [x] Port rune definitions, chest costs, rune bonus aggregation, auto-equip and excess-rune sale.
- [x] Port kill rewards, drop/rarity rolls, pet purchases, shop-skill catalog/purchases and 16 achievement claims.
- [x] Connect enemy kills to live gold, gem and XP rewards; connect stage completion to market/boss progression.
- [ ] Connect item generation, inventory, equipment, runes, shops, drops and achievements to live gameplay state and UI.
- [ ] Build the full market/shop/NPC interactions, auto-equip-on-pickup/save behavior, challenge mode and remaining event transitions.
- [ ] Port pet/summon/ally combat AI and persistent ownership/equipment effects.

**Gate:** basic kill rewards and stage transitions are connected; inventory/equipment/runes, drops and full shop/economy workflows remain open.

### Phase 5 — Native UI, rendering, assets and audio
Replace DOM/canvas/WebAudio with native Rust UI/rendering/audio and migrated assets.

- [x] Native Winit host and WGPU surface pipeline for the live gameplay prototype.
- [x] Textured vertex pipeline, PNG/JPEG decode and RGBA8 GPU texture upload.
- [x] Sprite commands, named atlas regions, regular sprite-sheet UV calculation and consecutive-texture batching.
- [x] Renderer-independent 2D camera transform and deterministic sprite-sheet animation helper.
- [ ] Connect Android APK and iOS bundled-resource loading through a native asset provider.
- [ ] Migrate original game sprites, UI art and audio; connect animation state to live game entities.
- [ ] Replace bitmap smoke-test text with a proper glyph/font atlas; add clipping, layers and quality controls.
- [ ] Profile and optimize vertex-buffer reuse, texture uploads, draw submissions and device performance.

### Phase 6 — Accounts, cloud and multiplayer
Implement HTTP, WebSocket and peer networking against the audited server contracts.

### Phase 7 — Save compatibility and optimization
Import legacy saves, verify crash-safe writes, then profile memory, CPU and GPU on devices.

### Phase 8 — Android/iOS release and legacy removal
Only remove HTML/JavaScript/Capacitor after all feature checks pass and both mobile builds have been tested.

## Current status

The Rust app launches into a native nine-class selection screen and a first live single-player arena. The Winit host routes touch input to an analog movement joystick and keeps keyboard movement for desktop. Character stats, enemy pursuit/attacks, melee basic attacks, first-pass ranged projectiles, kill rewards, XP and the stage 9 market/stage 10 boss transition are connected to the runtime. Three active-skill slots have native touch and 1/2/3 keyboard input with mana/cooldown enforcement and provisional class effects. The named Dinh Hanh boss has a first AI/runtime slice with HP cap, blink, a separate ranged basic-attack cadence inside 380px, slash/meteor/void projectile patterns, Time Stop, skill lock, pull, a warned black-hole hazard and enrage. On 2026-12-04, CI run `47305260522` passed formatting, all-target unit tests (**134 passed, 0 failed**) and desktop `cargo check --all-targets`. This remains a prototype slice, not feature parity. Tier-9+ and hidden-boss mechanics, exact class skill parity, Android/iOS target builds, packaging and physical-device tests remain open. The old HTML and Capacitor files remain as migration references.



## Live single-player runtime checkpoint — 2026-12-04

Implemented on the migration branch:

- src/game/runtime.rs adds a live GameSession that owns the player, combat state, stage progression, enemy wave, currencies, XP and deterministic random state.
- The player can move using the existing normalized input snapshot. Enemies pursue the player and attack at contact range.
- The player automatically attacks the nearest enemy within class range. The runtime calls the existing combat rules for damage, critical rolls, boss mitigation/reflection and incoming damage.
- Enemy defeats award the existing gold/gem/XP rewards and update kill/progression state.
- Completing stage 9 enters a market continuation state; continuing advances to stage 10 and spawns its boss. Other cleared stages advance to the next wave, with a stage-clear heal.
- src/game/mod.rs replaces the two-state shape-only smoke test with a menu and a live arena HUD that shows the player, enemies, health bars, stage, level and currencies.

### Validation

- cargo fmt --all -- --check: passed.
- cargo test --all-targets: 112 passed, 0 failed.
- cargo check --all-targets: passed.
- CI run: https://github.com/quandzvl12/htha/actions/runs/47292820775

### Deliberate limits of this checkpoint

This is only the first playable vertical slice. It uses a default Warrior, keyboard movement, placeholder arena geometry and automatic basic attacks. It does not yet reproduce the original complete combat loop, class selection, projectiles, active abilities, boss casts/hazards, level-up choices, drops into inventory, shops, pets/summons, native touch controls, original sprites/audio, save compatibility, networking or Android/iOS device builds. Do not interpret the green desktop CI as mobile device validation.

## Rust implementation checkpoint — 2026-12-03

The following domain logic had been added to the migration branch by this checkpoint and was covered by the then-current 75-test CI run:

- game/character.rs: all nine base class stat profiles and class lookup keys.
- game/combat.rs: deterministic critical damage, enemy damage application, lifesteal/mana-on-hit, boss regeneration, incoming damage reduction, dodge and revive calculations.
- game/enemy.rs: original enemy profiles, stage scaling constants, true-boss and hidden-boss multipliers, elite scaling and boss-tier properties.
- game/skills.rs: generated 400-skill catalog, 51 extra-skill tiers, source scaling and passive modifier application.
- game/class_skills.rs: initial class ability slots, labels, mana costs and cooldown metadata (not yet the abilities' runtime actions).
- game/progression.rs: run XP with fractional precision, profile XP, 800-level cap, 3,000-stage cap, market/boss floor checks and dungeon labels.
- game/economy.rs: kill rewards, normal/elite/boss drop rules, rarity roll and pet ownership/purchase.
- game/shop.rs: shop-skill metadata, one-time skill purchases and legacy item-purchase ordering.
- items/equipment.rs: rarity multipliers, generated weapon/armor stats, set metadata, gems, sockets, value formula, enhancement, matching set detection and three-pass auto-equip scoring.
- items/inventory.rs: 200-slot inventory, potion definitions/use, gem socket/unsocket, pet slots, item sale values and wallet transactions.
- items/runes.rs: all 15 rune definitions, level probabilities, chest purchases, equipped bonus aggregation, auto-equip and excess-rune sale.
- game/achievements.rs: 16 achievement definitions and one-time claim/reward handling.

The rules above are isolated as domain code; they are not all connected to the live game loop yet. At this historical checkpoint, the green CI run verified formatting, desktop compilation and the then-current unit-test suite; it did not prove feature parity or Android/iOS device readiness. The next integration work must connect these systems to player/enemy runtime state, implement active class ability actions and boss attack/hazard behavior, then complete UI-driven market/shop transactions, auto-equip-on-pickup, pet/summon AI and end-to-end progression.

### Current gates still open

1. Connect source-faithful per-class movement/passives, active abilities and special transformations; the nine-class picker and first-pass basic attacks are in place.
2. Complete source-faithful enemy/boss AI, boss casts/hazards, richer projectile types, hit effects and class-specific combat mechanics.
3. Connect equipment, passive skills, runes, drops, inventory, shops, NPCs, pets and summons to the live player state and UI.
4. Port the original procedural world, HUD, menus, sprites, fonts and embedded audio.
5. Expand touch controls into the complete native action/skill/shop UI; add native asset providers, persistent storage and legacy save import/export.
6. Port accounts, server APIs, WebSocket presence and PeerJS/WebRTC-compatible multiplayer.
7. Build, sign and test Android Vulkan and iOS Metal on physical devices before removing legacy files.


## Graphics renderer decision — 2026-12-04

The selected mobile graphics APIs are fixed:

- Android uses Vulkan through WGPU.
- iPhone/iOS uses Metal through WGPU.
- The game and renderer-facing frame descriptions remain Rust and graphics-API-independent.
- Mobile backend selection is intentionally strict: no implicit OpenGL ES fallback. If the selected API is unavailable, initialization must return a visible, actionable error.

### Renderer migration checkpoint

- [x] Add WGPU as the planned graphics backend dependency.
- [x] Add platform backend policy and tests: Android → Vulkan, iOS → Metal.
- [x] Add a renderer-neutral frame command buffer for rectangles, circles, outlines and text.
- [x] Move the smoke-test scene's drawing decisions into renderer-neutral frame generation.
- [x] Confine temporary Macroquad drawing calls to src/render/macroquad_compat.rs.
- [x] Create the WGPU instance, compatible adapter, device, queue, surface and presentation configuration.
- [x] Replace the Macroquad window/event loop with a native Winit host and handle native resize/focus/suspend events.
- [x] Implement WGPU triangle pipeline, WGSL shaders, solid geometry and bitmap smoke-test text.
- [x] Add sampled textures, sprite/atlas UVs, consecutive-texture batches, a 2D camera transform and sprite-sheet animation timing.
- [ ] Complete native Android/iOS packaged-asset lookup and cross-compile/package both targets.
- [ ] Verify Vulkan/Metal on physical devices and profile the renderer.
- [x] Remove Macroquad from the compiled application dependency path. The legacy compatibility source may remain as an uncompiled reference until final cleanup.

**Important status:** this is a real WGPU renderer validated on desktop CI. The smoke-test is not yet the original playable game; mobile package/device validation, original assets and full gameplay rendering remain open.


## Native WGPU renderer and Winit host — 2026-12-04

### Implemented in this checkpoint

- [x] Remove Macroquad from the compiled application dependency path.
- [x] Replace Macroquad input polling with Winit keyboard, mouse and touch events.
- [x] Add Winit application lifecycle handling, resize, redraw, focus loss and Android suspend/resume surface recreation.
- [x] Create a WGPU instance using the selected platform backend.
- [x] Create a surface compatible adapter, WGPU device and queue.
- [x] Select a supported surface format, present mode and alpha mode, then configure the surface.
- [x] Add a triangle-list render pipeline and WGSL vertex/fragment shader.
- [x] Tessellate rectangles, filled circles and circle outlines into GPU vertices.
- [x] Render smoke-test text using a small built-in 5x7 bitmap glyph set.
- [x] Handle surface lost/outdated/timeout and out-of-memory cases.
- [x] Replace the Macroquad main loop with the Winit native event loop.

### Remaining verification and renderer work

- [x] Run cargo fmt, all unit tests and desktop cargo check on the final renderer commit (88 tests passed; CI run 47289316587).
- [ ] Cross-compile Android with the Android NDK and verify NativeActivity packaging.
- [ ] Cross-compile iOS on macOS with Xcode and verify app packaging/signing.
- [ ] Test Vulkan initialization and surface recreation on real Android hardware.
- [ ] Test Metal initialization, orientation/resize and suspend/resume on real iOS hardware.
- [ ] Profile GPU upload cost and CPU tessellation; introduce reusable vertex buffers and improve batching/texture-switch costs before the full world renderer.
- [ ] Replace the temporary bitmap font with a proper atlas/font pipeline.
- [x] Add the initial texture-sampling, sprite, atlas-UV, camera-transform and animation helper path.
- [ ] Add clipping, render layers, camera follow/dead zones and quality settings.
- [ ] Connect filesystem texture loading to Android/iOS packaged assets and load original game art.

**Verification note:** a successful desktop CI run only proves the desktop target compiles and the CPU-side tests pass. It does not prove that Vulkan or Metal initializes on a physical phone or that either native app is packaged and signed correctly.


### Desktop CI verification — 2026-12-04

The native WGPU/Winit renderer checkpoint passed the repository CI workflow on commit `ad4099a4e6a226f8b2b97165d90a7cbd82ee37ae`:

- Rust formatting: passed.
- Unit tests: 88 passed, 0 failed.
- Desktop `cargo check --all-targets`: passed.

This verifies the desktop build and CPU-side renderer tests only. Android Vulkan and iOS Metal cross-compilation, app packaging/signing and physical-device tests remain unverified and are still release gates.


## Textured sprites, atlas, camera and animation — 2026-12-04

Implemented on the migration branch in commit `70ccabac191b221b7cb008cb6dd025bef229c551`:

- `render/frame.rs`: renderer-neutral sprite draw commands, normalized UV rectangles and per-frame camera settings.
- `render/texture.rs`: validated RGBA8 image data and PNG/JPEG decoding.
- `render/atlas.rs`: named pixel regions converted to normalized UVs, plus regular row-major sprite-sheet frame selection.
- `render/animation.rs`: deterministic frame timing, looping/non-looping playback, completion state and reset.
- `render/camera.rs`: world-to-screen transform with position, zoom and screen offset.
- `render/geometry.rs`: sprite quad tessellation, UV propagation, camera transforms and consecutive-texture batching.
- `render/wgpu_renderer.rs` and `assets/shaders/basic.wgsl`: GPU texture upload/bind groups, nearest-neighbour sampling, tinted sprites, PNG/JPEG file loading and a built-in white texture for solid geometry.

### Validation for this checkpoint

- Rust formatting: passed.
- Unit tests: 106 passed, 0 failed.
- Desktop `cargo check --all-targets`: passed.
- CI run: 47290741710.

### Limitations still open

- The smoke-test game does not yet load the original art or use the animation helper on player/enemy entities.
- The file-path image loader is not yet connected to Android APK assets or iOS bundle resources; a native asset-provider abstraction is still required.
- The font is still the temporary 5×7 bitmap renderer, not a proper glyph atlas.
- The current renderer allocates vertex buffers per batch per frame; reusable/dynamic buffers and profiling remain future optimization work.
- Android Vulkan and iOS Metal compilation, packaging/signing and physical-device rendering/lifecycle tests remain unverified.


## Native class selection, touch movement and ranged basic attacks — 2026-12-04

Implemented on `rust-native-migration`:

- `src/game/mod.rs`: a nine-class picker with base HP, damage and range previews; selected class becomes the run's character.
- `src/input.rs`: finite input sanitization and a reusable analog `TouchStick` with finger-ID tracking, a dead zone and circular movement cap.
- `src/main.rs`: native Winit cursor/touch routing; a lower-left gameplay touch begins movement, and WASD/arrow input remains available for desktop testing. Focus loss and Android suspension clear held input.
- `src/game/runtime.rs`: melee classes keep direct basic hits; ranged classes launch projectiles toward the selected target. Projectiles move independently, expire after a bounded lifetime, use swept-circle collision checks and apply the existing combat/reflection rules.
- `src/game/mod.rs`: projectile positions are emitted as renderer-neutral draw commands for the WGPU renderer.

### Validation

- CI run: https://github.com/quandzvl12/htha/actions/runs/47297607200
- `cargo fmt --all -- --check`: passed.
- `cargo test --all-targets`: 119 passed, 0 failed.
- `cargo check --all-targets`: passed.

### Scope boundary

This does not yet implement the original full class-specific skill actions, boss casts/hazards, advanced projectile variants, combat impact animations or the full touch button layout. The picker and projectile art are first-pass native UI/prototype implementations. Android Vulkan/iOS Metal cross-compilation, packaging/signing and physical-device testing remain unverified.

## Active skill controls and first Dinh Hanh boss-AI slice — 2026-12-04

Implemented on `rust-native-migration` through commit `8d106524fa1c20803709b335cd2db4c38580a957`:

- `src/input.rs` and `src/main.rs`: one-shot skill activation input; native keyboard slots 1/2/3 and touch input are routed to the game.
- `src/game/mod.rs`: three visible skill buttons display cooldown/mana state; boss HUD shows Dinh Hanh tier/health and Time Stop or skill-disabled status.
- `src/game/runtime.rs`: active skills validate the slot, availability, mana and cooldown, then run provisional area, projectile-burst, damage-boost, fortify and restore effects. Temporary invulnerability is separated from movement lock so it does not immobilize the player.
- `src/game/runtime.rs`: Dinh Hanh gets a first source-guided AI slice: boss spawn HP cap, blink-to-range behavior, slash fan, tier-gated meteor and void projectile patterns, Time Stop, skill disable, player pull, black-hole pool warning/damage, and tier-18 enrage.
- Boss ranged basic attacks have their own cooldown, fire when the player is inside 380px and apply the source-guided damage/speed/nudge behavior independently of contact damage and large skill casts.
- Hostile boss projectiles use swept collision; the black-hole pool warns before applying repeated damage. These threats and warning zones are drawn through the existing renderer-neutral WGPU frame path.

### Validation

- CI run: https://github.com/quandzvl12/htha/actions/runs/47305260522
- `cargo fmt --all -- --check`: passed.
- `cargo test --all-targets`: 134 passed, 0 failed.
- `cargo check --all-targets`: passed.

### Scope and parity boundary

This is not yet an exact port of every legacy class ability or the complete boss system. The first three skill slots are exposed for all classes; the God class's additional slots are not in the UI. Skill effects are provisional first-pass handlers rather than verified replicas of `newSkill` / `useSkill` behaviors. The named Dinh Hanh boss baseline is present, but hidden-boss patterns, tier-9+ `BOSS_NEW` skills, elemental variants, full debuff/immunity interactions and boss skill-lock timers still need a source-by-source port. Normal boss ranged attacks, complete combat feedback/animations and all class-specific projectile variants also remain open. CI verifies desktop formatting/tests/build only; Android Vulkan and iOS Metal device validation is still outstanding.


## Boss ranged basic-attack cadence — 2026-12-04

Implemented on `rust-native-migration` through commit `f1bedd694deed88e1979592da4813fd35091c275`:

- `RuntimeEnemy` now keeps a separate ranged-attack cooldown alongside the contact-attack and boss-skill cooldowns.
- Dinh Hanh fires a basic projectile when the player is within 380px, with a source-guided 120px/s travel speed, 0.7x outgoing damage and a small boss recoil/spacing nudge.
- The normal ranged attack is processed independently of the boss's slash/meteor/void skill cast, so one timer no longer suppresses or resets the other.
- Added a runtime test asserting the projectile direction and cooldown are applied inside the attack radius.

### Validation

- CI run: https://github.com/quandzvl12/htha/actions/runs/47305964804
- `cargo fmt --all -- --check`: passed.
- `cargo test --all-targets`: 135 passed, 0 failed.
- `cargo check --all-targets`: passed.

The remaining boss parity work is still open: hidden-boss patterns, tier-9+ `BOSS_NEW` skills, source-faithful immunity/debuff interactions and advanced effects have not been implemented. Android Vulkan and iOS Metal target/device validation also remain open.


## Delivery roadmap — six waves and twelve stages

The delivery schedule is organized into six two-stage waves. The existing technical phases below remain the detailed engineering checklist; this table is the user-facing execution order.

| Wave | Stage A | Stage B | Exit gate |
|---|---|---|---|
| 1 | Legacy source audit and parity map | WGPU renderer reliability and frame pipeline | Source gaps are explicit; renderer is stable and tested |
| 2 | Native asset/audio pipeline and animation | Source-faithful nine-class combat | Original visual assets and class actions are connected |
| 3 | World, enemy and boss behavior | Items, economy and rewards | Core game loop and progression are integrated |
| 4 | Complete native UI and input | Save format and legacy import | Complete playable UI and durable compatible saves |
| 5 | Accounts and networking | Android/iOS packaging and device validation | Required network modes and real-device builds work |
| 6 | Full parity/regression/performance testing | Remove legacy HTML/JavaScript/Capacitor | No required legacy feature or data path remains |

## Renderer reliability pass — 2026-12-04

The WGPU renderer already had a native surface, strict mobile instance backend filters, a textured pipeline, alpha blending, texture upload, resize handling and surface-loss reconfiguration. This pass hardens the existing path rather than replacing it:

- [x] Verify the concrete WGPU adapter returned for Android/iOS matches the strict Vulkan/Metal policy; fail initialization if it does not.
- [x] Reuse per-batch GPU vertex buffers across frames and grow capacity only when required, instead of allocating every batch on every frame.
- [x] Check frame geometry inputs for non-finite coordinates, sizes, colors, camera transforms and viewport dimensions before tessellation.
- [x] Bound clear-color channels to finite normalized values before creating the render pass.
- [x] Keep draw order intact; only adjacent commands with the same texture are batched, avoiding transparency/order changes.
- [ ] Add device-loss recovery/recreation and verify suspend/resume behavior on physical Android/iOS devices.
- [ ] Add mobile APK/bundle asset providers, original assets, a real font atlas, clipping/layers and live animation integration.
- [ ] Profile frame allocations, GPU submissions and texture memory on representative mobile devices.

## Phase 1 audit items still open

The source inventory and subsystem map exist, but the following source-to-Rust behavior work is deliberately not marked complete until each legacy rule has been read, ported and covered by parity tests:

- [x] Extract the tier-9+ boss skill catalog and unlock schedule into `src/game/boss.rs`: 9 early casts, 82 tier-19–100 mechanic/element entries, 22 special entries and 176 tier-101–300 apex entries (289 executable catalog entries total).
- [x] Port the tier-9 `Phán Quyết Địa Ngục` blast body and its warning/impact timing into the runtime; add the native six-family hazard painter.
- [x] Port the tier-10 `Thiên Lôi Phạt` vertical lightning-lane body, full-height collision and warning timing.
- [x] Port the tier-11 `Vòng Vây Tử Thần` projectile ring and the original `voidOrb` look, with tests for the three-projectile gap and inward flight.
- [x] Port the tier-12 `Đầm Độc Vĩnh Cửu` toxic pools, non-gravity collision and 0.4-second damage ticks; keep ordinary pool art visually distinct from the gravity vortex.
- [x] Port the tier-13 rotating beam, including post-warning rotation, directional collision, and repeated 0.2-second damage ticks; verify painter geometry remains fixed while warning and rotates once active.
- [x] Port tier-14 `Lời Nguyền Suy Kiệt` as two independent 8-second statuses, apply the curse outgoing-damage multiplier in the central enemy-damage path, render the 22 purple motes and floating text, and test status/damage/visual expiry.
- [x] Port tier-15 `Gọi Hồn Quân Đoàn` using native `spawn_enemy()` scaling and normal enemy painters; verify the exact two-minion tier-15 count and six-living-minion cap.
- [x] Port tier-16 `Lưỡi Hái Quay Vòng` as five directional hostile slashes with source timing and damage; verify spread, radius, speed, damage, lifetime, and the exact 1.9-second turnaround including a frame that crosses the reversal threshold.
- [x] Port tier-17 `Tường Đao` as a viewport-width grid of falling red orbs with a single randomized safe gap; derive the grid from the live logical viewport and verify the full gap remains contiguous.
- [x] Add `BossElement` metadata and all eight source element mappings (names/colors/effects), attach the element to native hostile projectiles, apply on collision only when the player is not invulnerable or just revived, and test burn/slow/stun/vulnerability/curse/skill-lock/mana-loss effects.
- [x] Port tier-19 `Xoắn Ốc · Hỏa Ngục` including exact 28-shot spiral count, 0.38-rad spacing, speed ramp, damage, radius and lifetime; include native element-colored orb and status text painters.
- [ ] Port the effect body for each remaining catalog entry, elemental hazard status application, hidden-boss casts, immunity windows, hazard timing and special boss transitions.
- [ ] Extract stage-specific events, market/NPC interaction conditions, challenge-mode timing/scoring and score-submission validation.
- [ ] Extract the full special-class transformation family, including gates, timers, absorbed/stolen abilities and associated UI state.
- [ ] Specify server WebSocket presence messages separately from PeerJS/WebRTC lobby and co-op snapshots, including reconnect and authority rules.
- [ ] Complete the procedural world/rendering inventory, including minimap, quality presets, effect caches and all procedural drawing helpers.
- [ ] Trace every persistent key and profile/class/rune save variant into explicit migration fixtures and data validation rules.

These are audit/feature-parity tasks, not permission to simplify or omit the legacy behavior. The original HTML remains the reference until the corresponding Rust replacement passes its checks.


## Detailed legacy-rule audit — 2026-12-04

The following facts were verified against the corresponding functions in the legacy `index.html` on `main`. They are source references for future ports; they are not claims that these systems are already present in Rust.

### Boss catalog and hazards

- The `bossCast` path has a separate `hiddenBoss` branch. It emits a tier-scaled fan of up to 13 projectiles, then uses a distinct dash hazard for the `tayhung` hidden boss or a curse plus delayed pool hazard for the other hidden-boss path. It calls `bossCastNew` from tier 9 onward.
- `BOSS_NEW` has nine executable early casts at tiers 9–17. Its tier-18 `Huyết Cuồng` entry has no `f` cast function; it is an enrage threshold, not a selectable catalog entry. Tiers 19–100 add 82 rotating mechanism/element entries using 11 mechanism names and 8 element names.
- The executable `BOSS_SPECIAL_2` array contains **22** entries (tier 20–100). Its nearby source comment says 20, but the array itself contains 22.
- The executable `BOSS_APEX_MECH` array also contains **22** mechanisms, not 20. Combined with 8 elements it creates **176** apex unlock entries distributed over tiers 101–300 using `101 + floor(index * 199 / 175)`.
- The complete executable `BOSS_NEW` catalog therefore contains **289** entries: 9 early + 82 rotating tier entries + 22 special + 176 apex. The source-derived unlock metadata and deterministic cast limits are represented in `src/game/boss.rs`; tier 9–12 effect bodies are now connected, while the other individual skill effect bodies remain unported.
- `bossCastNew` always includes the newest unlocked entry, then chooses additional entries from the unlocked pool. It chooses up to four concurrent entries below tier 101 and up to five from tier 101; its damage/effect scale is capped at 6. Tier 18+ bosses enrage below 50% HP, increasing speed by 1.5× and outgoing damage by 1.25×.
- The legacy `bossImmune` predicate is true for bosses when `stage >= 700`. It must be preserved as a separate stage gate and reconciled with the source's other boss damage rules; do not replace it with a generic all-boss immunity flag.
- `updateHazards` handles at least six distinct hazard families: `blast`, `bolt`, `dash`, `clone`, `beam` and `pool`. It also updates vulnerability, curse, slow and periodic burn state. Each family has its own warning, active lifetime, collision or periodic behavior and must be ported separately.

### Random events and Challenge Mode

- Non-market, non-boss stages can receive a chest at stage creation (22% roll in the current source path). Opening it grants `round(150 + stage * 2.4)` gold and one generated weapon or armor item.
- The first random meteor event check is scheduled after a random 14–22 seconds. A meteor event lasts 5.5 seconds, emits 9–13 warning/impact hazards at 0.5-second intervals, then the next event is scheduled 32–50 seconds later. Meteor impacts use neutral blast hazards and damage based on player max HP.
- Heart drops are independently scheduled on a random 16–30 second cadence.
- Challenge Mode is an infinite-survival mode. `challengeElapsed` accumulates elapsed game time only while the mode is active. The score is `round(challengeElapsed) + stage * 8 + kills * 2`; submission is guarded so it happens once and the local leaderboard keeps the top 20 entries under `hanhTrinhAnhHungLeaderboard`. The entry records name, avatar, profile level, score/time, stage, kills, class and timestamp.

### Multiplayer protocol boundary

- Peer lobby/co-op is a separate PeerJS reliable data-connection path, not the server WebSocket presence path. Host rooms reject new connections once five guests are connected or a run is active; guests join with the short room code.
- Host-side message types observed in `hostHandleData`: `join`, `startAck`, `ready`, `pos`, `dmg`, `dead` and `reviveRequest`.
- Guest-side message types observed in `guestHandleData`: `welcome`, `lobby`, `start`, `snap`, `stage`, `revive`, `hurt`, `kill` and `gameover`.
- The host builds per-guest snapshots. The snapshot includes player state, nearby enemies (with a separate boss inclusion rule), enemy shots, hostile hazards and friendly shots, each with its own spatial distance and item cap. Snapshot cadence is controlled by `SNAP_DT`; this cadence and all list caps need to become explicit protocol constants and tests in Rust.
- The separate `/ws?token=...` channel remains a distinct presence/position protocol and must not be folded into PeerJS co-op.

### Special-class and rendering/audio facts

- Slime/special-class behavior includes Predator mode (a toggle with a 30%-of-max-mana activation cost), enemy absorption, up to five stored absorbed forms, a 1.5% non-boss stolen-skill chance, a 10-second absorbed-form activation with a 1.5× damage buff, and an Azathoth cast that selects among six named effects. Soul Gluttony creates a 50-second player-following zone that deals periodic damage and returns part of that damage as HP and mana. These are separate mechanics, not a single generic transform skill.
- `buildGround` produces a repeating 512×512 procedural canvas texture with layered ground ellipses, specks, cracks and glow marks. `drawWorld` clips the playfield, draws decor and adds edge shading; `drawMinimap` caches its terrain/prop base and overlays player/enemy/boss markers and the camera viewport. Replacing these with a flat grid would lose visible source behavior.
- At the audited source point `musicFor()` is a no-op and background music is commented out; the sound-effects subsystem uses WebAudio synthesis. The audio port should therefore distinguish real active SFX behavior from dormant music hooks rather than inventing a soundtrack.

### Audit coverage still open

- [ ] Read and catalogue every individual `BOSS_NEW` / `BOSS_SPECIAL_2` / `BOSS_APEX_MECH` effect body and its elemental modifier, then create per-mechanic parity fixtures.
- [ ] Trace the complete host/guest message payload schemas and authority/validation rules, not just the message type names.
- [ ] Finish extracting all event timing, chest interaction, heart/drop rules and stage transition edge cases into tests.
- [ ] Trace every special-class effect and its timers/cooldowns into separate Rust behaviors.


## Renderer micro-stage — safe, copy-free texture upload

- [x] Calculate expected RGBA8 byte length with checked arithmetic.
- [x] Reject zero dimensions, overflow and short/extra pixel data before allocating a GPU texture.
- [x] Check device texture dimension limits before validating or copying pixel data.
- [x] Upload an existing `TextureData` slice directly; do not clone its pixel vector for the renderer.
- [x] Check the per-row RGBA8 byte count before passing it to WGPU.
- [x] Add CPU unit tests for valid length, zero dimensions, arithmetic overflow and wrong pixel lengths.
- [ ] Exercise uploads against actual Vulkan and Metal devices; desktop CI cannot prove mobile-driver behavior.

This is a completed CPU-side validation micro-stage. It does not claim that original game assets or mobile asset-packaging providers have been integrated.
