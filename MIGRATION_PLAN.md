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
- [ ] Continue detailed formula/data-table extraction alongside each gameplay port.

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
Port formulas and state transitions with deterministic tests before visual effects.

### Phase 4 — Items, economy, stages and long-term progression
Port inventory, equipment, gems, runes, pets, shops, drops, achievements and challenge mode.

### Phase 5 — Native UI, rendering, assets and audio
Replace DOM/canvas/WebAudio with native Rust UI/rendering/audio and migrated assets.

### Phase 6 — Accounts, cloud and multiplayer
Implement HTTP, WebSocket and peer networking against the audited server contracts.

### Phase 7 — Save compatibility and optimization
Import legacy saves, verify crash-safe writes, then profile memory, CPU and GPU on devices.

### Phase 8 — Android/iOS release and legacy removal
Only remove HTML/JavaScript/Capacitor after all feature checks pass and both mobile builds have been tested.

## Current status

The current Rust code is only a startup/input/rendering scaffold. It is not a playable port and has not yet been compiled in this environment because a Rust toolchain is unavailable here. The old HTML and Capacitor workflow are intentionally retained as migration references.


## Rust implementation checkpoint — 2026-12-03

The following domain logic has now been added to the migration branch:

- game/character.rs: all nine base class stat profiles and class lookup keys.
- game/combat.rs: deterministic critical damage, enemy damage application, lifesteal/mana-on-hit, boss regeneration, incoming damage reduction, dodge and revive calculations.
- game/enemy.rs: original enemy profiles, stage scaling constants, true-boss and hidden-boss multipliers, elite scaling and boss-tier properties.
- game/skills.rs: generated 400-skill catalog, 51 extra-skill tiers, source scaling and passive modifier application.
- game/class_skills.rs: initial class ability slots, labels, mana costs and cooldown metadata (not yet the abilities' runtime actions).
- game/progression.rs: run XP with fractional precision, profile XP, 800-level cap, 3,000-stage cap, market/boss floor checks and dungeon labels.
- game/economy.rs: kill rewards, normal/elite/boss drop rules, rarity roll and pet ownership/purchase.
- items/equipment.rs: rarity multipliers, generated weapon/armor stats, set metadata, gems, sockets, value formula and enhancement.
- items/inventory.rs: 200-slot inventory, potion definitions and gem socket/unsocket transactions.
- items/runes.rs: all 15 rune definitions, level probabilities and equipped bonus aggregation.
- game/achievements.rs: 16 achievement definitions and one-time claim/reward handling.

The rules above are isolated as domain code; they are not all connected to the live game loop yet. The next integration work must connect them to player/enemy runtime state, implement class ability actions and boss attack/hazard behavior, then cover market/shop transactions, item consumption/auto-equip, pet/summon AI and end-to-end progression. A green CI run only proves the current Rust sources format, compile and pass their unit tests; it does not prove parity or Android/iOS device readiness.

### Current gates still open

1. Integrate the domain modules into real gameplay instead of the placeholder test scene.
2. Port and test every active skill, class-specific ability, boss action and enemy AI.
3. Finish shop/NPC interactions, items and rune-chest workflows, auto-equip, drops and pet/summon behavior.
4. Port procedural world rendering, UI, assets and original embedded audio.
5. Port native storage with legacy save import/export, then accounts, server APIs, WebSocket presence and PeerJS/WebRTC-compatible multiplayer.
6. Build, sign and test on actual Android and iOS devices before removing any legacy files.
