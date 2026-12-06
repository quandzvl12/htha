# HTAH Visual Parity Audit

> Audit baseline: `rust-native-migration` at `ba0ab0a896a97c2e4e968cd6dbf1d0680772381d`.
> Legacy source: `main/index.html`, blob `cec37c83ffaff1a4c3ba09e0bb4321fa9a117c85`.
> The same `index.html` blob is present on `rust-native-migration`; the migration branch has not replaced or edited the original game file.

## 1. Executive findings

- The legacy `index.html` contains 8,935 lines and 1,802,905 characters. Its main game view is a single `<canvas id="game">` using Canvas 2D.
- The original game renders most world art procedurally. There is no complete exported world/character sprite pack in the Rust branch: the recursive `assets/` tree contains only `shaders/basic.wgsl`. The root `icon.png` is an application icon, not a game atlas.
- The legacy application code contains 85 named game-level draw/render/UI functions in the audited range, plus lower-level Canvas path helpers, procedural scene generators, and optimization/cache wrappers. A whole-file regex also detects bundled/minified functions; that larger count must not be mistaken for 519 game-specific rendering features.
- Legacy class and enemy gameplay definitions are represented in Rust (9 classes and 8 enemy profiles). All 9 playable class IDs now have source-derived procedural player painters and all 8 enemy profiles have native painter dispatch; full screenshot parity and many world, hazard, projectile, and effect branches remain unfinished.
- Rust has a WGPU textured 2D pipeline, sprite/atlas/animation data structures, and camera support, but the game does not yet connect original artwork or animation clips to those systems.
- The Rust text path now supports runtime TrueType rasterization, a Unicode/Vietnamese glyph atlas, multiline layout, text measurement, and WGPU glyph batching. It falls back to the small 5×7 bitmap renderer if no font can be loaded; Android checks the system Roboto path, while iOS still needs an app-bundled licensed TTF.
- The original design is portrait-first (logical 360×640). At the audit baseline, Rust declared a 960×540 landscape reference and passed physical coordinates into game layout; the first G1 micro-stage has since introduced a portrait `ViewportLayout`, physical-to-logical pointer conversion, and a 360×640 initial reference.

**Conclusion:** gameplay data parity is ahead of visual parity. The native branch is a renderer smoke test, not a visual migration of HTAH. Do not add new gameplay systems until the audit is converted into working native visuals and the visual parity gates are met.

## 2. Legacy data inventory

### 2.1 Playable classes

The legacy `classes` definition and Rust `ClassId::ALL` / `CLASS_DEFINITIONS` contain the same nine classes:

| Key | Display name | Rust gameplay definition | Native artwork |
|---|---|---|---|
| `warrior` | Chiến Binh | Present | Source-derived painter |
| `archer` | Cung Thủ | Present | Source-derived painter |
| `mage` | Pháp Sư | Present | Source-derived painter |
| `hero` | Anh Hùng | Present | Source-derived painter |
| `summoner` | Triệu Hồi Sư | Present | Source-derived painter |
| `goon` | Tâm Goon | Present | Source-derived painter |
| `slime` | Slime | Present | Base-form painter; special modes pending |
| `hakaishin` | Thần Huỷ Diệt (Hakaishin) | Present | Source-derived painter; Hakai orbs/aura pending |
| `god` | Đấng Tối Cao | Present | Source-derived painter |

Legacy source: class definitions around lines 1206–1222. Rust source: `src/game/character.rs` and `src/render/actors/player.rs`. All nine `ClassId` values now dispatch to a separate procedural painter derived from the corresponding Canvas function. Slime's special transformation states and Hakaishin's separate Hakai aura/orbs are still pending; source-level painter presence does not yet mean pixel-perfect visual parity.

### 2.2 Enemy profiles

The following eight legacy profiles match Rust `EnemyKind` / `ENEMY_PROFILES`:

| Key | Display name | Rust profile | Native artwork |
|---|---|---|---|
| `duc` | Đức | Present | Missing |
| `tayhung` | Tày Hùng | Present | Missing |
| `dinhhanh` | Dinh Hành | Present | Missing |
| `quan` | Quân | Present | Missing |
| `duy` | Duy | Present | Missing |
| `tam` | Tâm | Present | Missing |
| `nghia` | Nghĩa | Present | Missing |
| `thanh` | Thành | Present | Missing |

Legacy source: `enemyProfiles` around lines 1196–1205. Rust source: `src/game/enemy.rs`. This table is the gameplay profile inventory, not the full visual variant inventory: legacy visual routines also include duck, pig/orc, turtle, snail, demon lord, zombie, and summon creature artwork.

### 2.3 World, environments, and stage progression

- World dimensions in the legacy game: `WW = 2600`, `WH = 2600`.
- Progression naming: 20 region names × 16 aspect names, with 300 dungeons and 10 stages per dungeon (up to 3,000 stages).
- Dungeon regions (20): `Rừng Cấm`, `Hầm Mộ`, `Hang Băng`, `Tháp Lửa`, `Vực Sâu`, `Pháo Đài`, `Sa Mạc Đỏ`, `Đầm Lầy`, `Cổng Hư Không`, `Điện Thờ`, `Mê Cung`, `Thành Phố Đổ Nát`, `Núi Tàn Tích`, `Đảo Sương`, `Biển Đen`, `Thung Lũng`, `Rạn Pha Lê`, `Hoang Mạc`, `Linh Sơn`, `Chiến Trường`.
- Dungeon aspects (16): `Huyết Nguyệt`, `Bóng Tối`, `Tro Tàn`, `Lôi Đình`, `Sương Giá`, `Hỏa Diệm`, `Hư Vô`, `Phong Ấn`, `Thần Thú`, `Linh Hồn`, `Cổ Long`, `Ma Vương`, `Vạn Kiếp`, `Hắc Nhật`, `Tinh Vân`, `Vĩnh Hằng`.
- Environment palettes: 12 procedural `THEMES` plus a separate `MARKET_THEME`.
- Prop kinds: `tree`, `deadtree`, `rock`, `crystal`, `mush`, `stone`, `pillar`, `brazier`.
- Ground/decor kinds: `grass`, `skull`, `bone`, `mush`, `rune`, `crack`, `puddle`, `ember`.
- The generator creates a tiled ground texture, randomized decorations and obstacles, a border, fog blobs, embers, and a market variant. Rendering includes camera following, viewport culling, world clipping, edge darkening, lights, fog, and a minimap.
- Market scene objects include NPCs, chests, and a portal.

The region and aspect name arrays are in the legacy source around lines 1191–1195. Theme, ground, prop, and scene generation are around lines 3490–3538.

### 2.4 Projectiles, summons, and effects

Projectile drawing branches in `drawShot` include: `bullet`, `blade`, `fireball`, `meteor`, `voidOrb`, `bossSlash`, `beam`, `dart`, `arrow`, `godhole`, `godverse`, `godgalaxy`, and `godmulti`.

Summon/companion visuals include `ally`, `servant`, `golem`, `skeleton`, `wolf`, `tiger`, and `phoenix`; special ally drawings include Artoria, Gilgamesh, and Enkidu. Pets have a separate drawing routine.

The effect inventory includes hazard kinds `blast`, `pool`, `bolt`, `beam`, `dash`, and `clone`; zone visuals (including `voidOrb`); projectile kinds listed above; melee arcs; particles with randomized velocity/lifetime/radius; float/damage/heal text; heart and loot/gem drops; player invulnerability/buff rings; `FX.dom`, `FX.aura`, `FX.hole`, and `FX.inv`; Hakai aura, orbiting orbs and seed trails; brazier/crystal/mushroom light blooms; drifting fog; border glow; embers; stage-dark overlays; vignette; and minimap layers. These are not currently reproduced by the Rust draw path.

## 3. Legacy draw/render/UI function inventory

The line numbers below refer to `main/index.html` at the audit baseline.

### 3.1 World generation, camera, and scene composition

| Legacy function | Line | Purpose | Proposed native destination |
|---|---:|---|---|
| `mkSprite` | 3490 | Procedural radial sprite generation | `render/procedural.rs` / texture cache |
| `buildGround` | 3491 | Procedural tiled ground texture | `game/world.rs` + GPU texture |
| `genWorld` | 3504 | Select theme and generate props/decor/fog/border | `game/world.rs` |
| `_pgBuild` | 3528 | Spatial buckets for props | `game/world.rs` spatial index |
| `pushOut` | 3532 | Resolve actor/prop overlap | `game/world.rs` |
| `updateCamera` | 3538 | Smooth camera following | `render/camera.rs` + scene state |
| `vis` | 3539 | Viewport visibility culling | `render/scene.rs` |
| `drawWorld` | 3540 | Ground, decor, clipping, edge vignette | `render/scene.rs` |
| `drawDecor` | 3554 | Ground decals, runes, mushrooms, cracks, embers | `render/world_art.rs` |
| `drawProp` | 3566 | Trees, rocks, crystals, pillars, braziers | `render/world_art.rs` |
| `drawBorderTree` | 3613 | World boundary objects | `render/world_art.rs` |
| `drawLights` | 3614 | Environmental light sprites | `render/effects.rs` |
| `drawFog` | 3619 | Animated fog | `render/effects.rs` |
| `drawBorderGlow` | 3624 | Boundary glow | `render/effects.rs` |
| `drawScreenFx` | 3625 | Full-screen visual overlays | `render/effects.rs` |
| `drawMinimap` | 3643 | Cached terrain + actor markers | `ui/minimap.rs` |
| `draw` | 3653 | Main scene painter and draw ordering | `game/scene.rs` |

### 3.2 Player and playable-class artwork

| Legacy function | Line | Purpose | Proposed native destination |
|---|---:|---|---|
| `drawPlayer` | 3672 | Player actor entry point | `render/actors/player.rs` |
| `drawHakaiEffects` | 3699 | Hakai class-specific aura/orbs (pending) | `render/actors/skill_effects.rs` |
| `drawHakaishin` | 3720 | Hakaishin character body | `render/actors/player.rs` |
| `drawFace` | 3739 | Shared face features | `render/actors/player.rs` |
| `drawWarrior` | 3747 | Warrior artwork | `render/actors/player.rs` |
| `drawArcher` | 3754 | Archer artwork | `render/actors/player.rs` |
| `drawMage` | 3762 | Mage artwork | `render/actors/player.rs` |
| `drawGod` | 3771 | God-class artwork and effects | `render/actors/player.rs` |
| `drawHero` | 3811 | Hero artwork | `render/actors/player.rs` |
| `drawSummoner` | 3835 | Summoner artwork | `render/actors/player.rs` |
| `drawSlime` | 3851 | Slime artwork/forms | `render/actors/player.rs` |
| `drawGenericHero` | 3898 | Shared hero fallback/composition | `render/actors/parts.rs` |
| `drawDragonKnight` | 3916 | Dragon-knight form/art | `render/actors/player.rs` |
| `drawGoon` | 3935 | Goon artwork | `render/actors/player.rs` |

### 3.3 Enemy and creature artwork

| Legacy function | Line | Purpose | Proposed native destination |
|---|---:|---|---|
| `drawWolfArt` | 3950 | Wolf summon/pet | `render/actors/creatures.rs` |
| `drawTigerArt` | 3963 | Tiger summon/pet | `render/actors/creatures.rs` |
| `drawPhoenixArt` | 3978 | Phoenix summon/pet | `render/actors/creatures.rs` |
| `drawGolemArt` | 3992 | Golem summon | `render/actors/creatures.rs` |
| `drawEnemy` | 4007 | Enemy drawing dispatch | `render/actors/enemies.rs` |
| `drawDuck` | 4020 | Duck creature artwork | `render/actors/enemies.rs` |
| `drawPigOrc` | 4041 | Pig/orc artwork | `render/actors/enemies.rs` |
| `drawTurtle` | 4059 | Turtle artwork | `render/actors/enemies.rs` |
| `drawSnail` | 4077 | Snail artwork | `render/actors/enemies.rs` |
| `drawDemonLord` | 4099 | Demon-lord/boss artwork | `render/actors/enemies.rs` |
| `drawTayHung` | 4150 | Tày Hùng artwork | `render/actors/enemies.rs` |
| `drawThanh` | 4183 | Thành artwork | `render/actors/enemies.rs` |
| `drawZombie` | 4227 | Zombie artwork | `render/actors/enemies.rs` |
| `drawEnemyArt` | 4260 | Enemy animation/art dispatch | `render/actors/enemies.rs` |

### 3.4 Combat, pickups, allies, and market objects

| Legacy function | Line | Purpose | Proposed native destination |
|---|---:|---|---|
| `drawPet` | 1978 | Equipped/following pet | `render/actors/pet.rs` |
| `drawHazard` | 2260 | Boss hazard/warning | `render/effects.rs` |
| `drawAlly` | 2590 | Ally actor | `render/actors/allies.rs` |
| `drawArtoria` | 2612 | Artoria ally artwork | `render/actors/allies.rs` |
| `drawGilgamesh` | 2693 | Gilgamesh ally artwork | `render/actors/allies.rs` |
| `drawEnkidu` | 2774 | Enkidu ally artwork | `render/actors/allies.rs` |
| `drawFx` | 2856 | Skill/impact effect dispatch | `render/effects.rs` |
| `drawShot` | 4296 | Player/enemy projectile artwork | `render/actors/projectiles.rs` |
| `drawZone` | 4364 | Persistent area/zone visuals | `render/effects.rs` |
| `drawHeart` | 4371 | Heart pickup | `render/items/drops.rs` |
| `drawMeleeFx` | 4376 | Melee slash arc | `render/effects.rs` |
| `drawSkeletonArt` | 4382 | Skeleton summon | `render/actors/creatures.rs` |
| `drawSummons` | 4392 | Summon/servant drawing dispatcher | `render/actors/allies.rs` |
| `drawDrop` | 4408 | Gem/XP-type drop | `render/items/drops.rs` |
| `drawLootDrop` | 4409 | Rarity-colored item drop | `render/items/drops.rs` |
| `drawNpc` | 4417 | Market NPCs | `render/actors/market.rs` |
| `drawChest` | 4450 | Market chest | `render/actors/market.rs` |
| `drawPortal` | 4461 | Stage portal | `render/actors/market.rs` |
| `drawAllyCircles` | 6747 | Multiplayer ally markers/overlays | `render/multiplayer.rs` |
| `drawWith` | 6781 | Multiplayer composite scene drawing | `game/scene.rs` / `render/multiplayer.rs` |

### 3.5 Text, particles, HUD, panels, and top-level UI renderers

| Legacy function | Line | Purpose | Proposed native destination |
|---|---:|---|---|
| `floatText` | 2270 | Floating damage/heal/status text | `render/effects.rs` + font |
| `addParticles` | 2272 | Particle creation | `game/effects.rs` |
| `renderLevelChoices` | 2305 | Level-up skill choices | `ui/level_up.rs` |
| `updateHud` | 3455 | HP/MP/XP, stage, currencies and skill states | `ui/hud.rs` |
| `loop` | 4471 | Legacy animation/game loop | `game/scene.rs` + native event loop |
| `renderPlayerProfile` | 1329 | Player profile panel | `ui/profile.rs` |
| `renderLeaderboard` | 1632 | Leaderboard panel | `ui/leaderboard.rs` |
| `renderAchv` | 1691 | Achievement panel | `ui/achievements.rs` |
| `renderSkillButtons` | 1888 | Dynamic skill button layout/content | `ui/hud.rs` |
| `renderShop` | 4663 | Shop tabs/cards | `ui/shop.rs` |
| `renderRevivePicker` | 4778 | Revive selection | `ui/revive.rs` |
| `renderEquipPanel` | 4855 | Equipment panel | `ui/inventory.rs` |
| `renderPetEquipPanel` | 4945 | Pet equipment panel | `ui/inventory.rs` |
| `renderBagSideStats` | 4981 | Inventory side stats | `ui/inventory.rs` |
| `renderBagStats` | 4997 | Inventory stats | `ui/inventory.rs` |
| `renderBag` | 5022 | Inventory/bag grid | `ui/inventory.rs` |
| `paintClearPanel` | 5667 | Stage-clear overlay painter | `ui/game_overlays.rs` |
| `labelSprite` | 5751 | Cached canvas text sprites | `render/font.rs` |
| `renderLobbyAdmin` | 6963 | Multiplayer lobby admin UI | `ui/multiplayer.rs` |
| `paintSfx` (arrow function) | 5636 | Update the sound-effects toggle icon/state | `ui/audio_controls.rs` |
| `renderRunePanel` | 7584 | Rune system panel | `ui/runes.rs` |
| `renderRuneEquipBoard` | 7603 | Rune equipment board | `ui/runes.rs` |
| `renderRuneBonus` | 7636 | Rune bonus display | `ui/runes.rs` |
| `renderRuneBag` | 7651 | Rune inventory | `ui/runes.rs` |
| `render` | 8857 | Render the owned-title list panel | `ui/titles.rs` |

Other named visual helpers that do not use the `draw`/`render` prefix: `pg` (polygon path), `el` (ellipse), `glowEye`, `aura`, `flames`, `glowLine`, `mkSprite`, `buildGround`, `genWorld`, `pushOut`, `updateCamera`, `vis`, `labelSprite`, `_mkSprite`, `_bake`, plus the quality-level sprite-cache/warm-up wrappers around `drawProp`, `drawDecor`, `drawEnemyArt`, and `drawShot`. These helpers are part of visual parity even though they are not separate top-level draw dispatchers.

## 4. HUD and UI inventory

### 4.1 In-game HUD and touch controls

The following legacy element IDs are the first-pass native HUD contract:

`hud`, `stage`, `stage-max`, `stageText`, `level`, `gems`, `coins`, `hp-bar`, `mana-bar`, `xp-bar`, `xp-label`, `xp-text`, `boss-hud`, `boss-hp-bar`, `boss-hp-text`, `skills`, `bottom-ui`, `upgrade-strip`, `power-btn`, `speed-btn`, `health-btn`, `joy-zone`, `joystick`, `stick`, `toast`, `npc-prompt`, `challenge-timer-pill`, `challenge-timer`, `gameover`.

Core panels and screens include login/register/guest, class selection, profile, shop, bag/inventory, equipment and item detail, rune panel/board/bag, achievements, leaderboard, multiplayer lobby/room/revive/overlays, admin and lobby admin, revive picker, level-up choices, stage-clear/game-over overlays, graphics quality controls, save export/import/restore, pet equipment, and challenge controls. These are separate UI surfaces; rendering only the basic class cards and battle HUD does not count as full UI parity.

### 4.2 Legacy HTML/CSS screen groups

The legacy interface is not just the canvas. HTML/CSS lays out app/login/class/profile layers, HUD and bottom controls, joystick touch area, buttons, inventory/shop/modals, multiplayer panels, and overlays around the single canvas. The native UI port must preserve their hierarchy, spacing, typography, colors, touch targets, and state transitions; do not replace them with a generic collection of rectangles.



### 4.3 Scene and screen-state inventory

The native migration must account for each independent visual state, not only the live combat canvas:

| Legacy state/surface | Visible content and visual systems |
|---|---|
| Login / account entry | Login, register, guest entry, validation messages, profile/session state |
| Class selection | Nine class cards, class descriptions/stats, locked/admin-only class state |
| Dungeon active play | Procedural ground, themed props/decor, player, enemies, drops, pets/allies, projectiles, HUD, joystick, skills, minimap |
| Boss encounter | Boss-specific art, boss HUD/health, warning hazards, beams/slashes, timers and boss effects |
| Level-up choice | Choice cards, skill icons/names, previewed stat differences, selection feedback |
| Market intermission | Market palette, four NPC roles (skill, weapon, armor, potion), chests, portal, shop prompt |
| Stage-clear wait | Clear countdown, progress bar, skip action, drops remaining in the field |
| Defeat / game over / revive | Defeat overlay, retry/continue controls, revive picker and revive choices |
| Player profile | Avatar, name, level progress, best stage, run count, kills, XP and unlocks |
| Shop / inventory / equipment | Shop tabs and item cards; bag filters/grid/pages; item detail; equipment/pet equipment; sell/upgrade/equip actions |
| Runes | Rune inventory, equipment board, bonus summary, opening/selling/auto actions |
| Achievements / leaderboard | Achievement progress and leaderboard body/rows |
| Multiplayer lobby / room | Create/join/leave, room code, class grid, player list, start/spectate, remote HUD, revive picker |
| Lobby administration | Admin panel and rune/item/currency/save controls |
| Titles and code redemption | Title list, redeem input/status, owned/active title chips |
| Graphics/audio/settings | Quality selection, FPS indicator, fullscreen, sound/music toggles and status |
| Challenge / special panels | Challenge timer/toggle, gem-sale confirmation, Slime-specific wishes/danger/offer panels |

### 4.4 Complete literal HTML ID inventory

A source scan found **252 distinct literal DOM IDs** in the legacy HTML. The groups below are exact ID values from the source; the runtime also creates some elements dynamically, so these literal IDs are not a complete inventory of dynamically generated nodes.

- **Core / other (16):** `app`, `choices`, `coins`, `game`, `gameover`, `gems`, `hkbg`, `hud`, `joystick`, `level`, `regenhud`, `skills`, `stage`, `stageText`, `stick`, `toast`.
- **Achievements (4):** `achv-body`, `achv-btn`, `achv-close`, `achv-panel`.
- **Admin skill controls (7):** `adm-addskill`, `adm-clearskills`, `adm-god`, `adm-heal`, `adm-inf`, `adm-skill`, `adm-skill-desc`.
- **Admin panel (7):** `admin-apply`, `admin-badge`, `admin-body`, `admin-btn`, `admin-close`, `admin-panel`, `admin-reset`.
- **Confirm dialogs (2):** `ao-no`, `ao-yes`.
- **Inventory / bag (26):** `bag-auto-equip`, `bag-auto-row`, `bag-auto-toggle`, `bag-btn`, `bag-category-tabs`, `bag-close`, `bag-filter`, `bag-filter-toggle`, `bag-grid`, `bag-pages`, `bag-panel`, `bag-sell-all`, `bag-sell-all-now`, `bag-sell-cancel`, `bag-sell-confirm`, `bag-sell-options`, `bag-sell-select`, `bag-sell-select-filtered`, `bag-sell-select-page`, `bag-sell-selection`, `bag-sell-selection-info`, `bag-side-more`, `bag-slots`, `bag-stats-page`, `bag-stats-side`, `bag-top-layout`.
- **Boss HUD (3):** `boss-hp-bar`, `boss-hp-text`, `boss-hud`.
- **Bottom HUD (1):** `bottom-ui`.
- **Challenge (3):** `challenge-timer`, `challenge-timer-pill`, `challenge-toggle`.
- **Class selection (1):** `class-screen`.
- **Stage-clear timer (2):** `clear-wait`, `clear-wait-row`.
- **Code redemption (4):** `code-box`, `code-input`, `code-status`, `code-submit`.
- **Other controls (1 each):** `continue-btn`, `download-html-btn`, `eq-panel`, `exit-btn`, `export-save-btn`, `fps-row`, `fullscreen-btn`, `guest-btn`, `health-btn`, `hp-bar`, `import-save-btn`, `import-save-file`, `item-detail`, `joy-zone`, `level-modal`, `logout-btn`, `mana-bar`, `npc-prompt`, `power-btn`, `q-desc`, `quality-row`, `refresh-skills-btn`, `register-btn`, `retry-btn`, `rr-gems`, `sfx-btn`, `skill-got`, `speed-btn`, `stage-max`, `title-list`.
- **Dialog/options (2):** `dp-desc`, `dp-opts`.
- **Game-over (1):** `gameover-text`.
- **Gem-sale flow (6):** `gem-sale-approve`, `gem-sale-cancel`, `gem-sale-confirm`, `gem-sale-items`, `gem-sale-summary`, `gem-sale-title`.
- **Graphics settings (4):** `gfx-badge`, `gfx-panel`, `gfx-status`, `gfx-toggle`.
- **Item detail fields (10):** `id-action`, `id-close`, `id-enhance`, `id-icon`, `id-name`, `id-rarity`, `id-sell`, `id-sell-quick`, `id-sockets`, `id-stats`.
- **Lobby admin panel (4):** `lobby-admin-body`, `lobby-admin-btn`, `lobby-admin-close`, `lobby-admin-panel`.
- **Lobby admin actions (19):** `la-apply-save`, `la-give-keys`, `la-give-keys-500`, `la-give-keys-9999`, `la-maxout`, `la-rune-blue1`, `la-rune-blue2`, `la-rune-blue3`, `la-rune-clear-bag`, `la-rune-clear-equip`, `la-rune-gold1`, `la-rune-gold2`, `la-rune-gold3`, `la-rune-red1`, `la-rune-red2`, `la-rune-red3`, `la-rune-set-full`, `la-storage-info`, `la-wipe-all`.
- **Leaderboard (4):** `leaderboard-body`, `leaderboard-btn`, `leaderboard-close`, `leaderboard-panel`.
- **Login (7):** `login-btn`, `login-msg`, `login-note`, `login-pass`, `login-pass2`, `login-screen`, `login-user`.
- **Multiplayer (21):** `mp-btn-row`, `mp-class-grid`, `mp-copy-btn`, `mp-count`, `mp-create-btn`, `mp-join-btn`, `mp-leave-btn`, `mp-overlay-hud`, `mp-player-list`, `mp-revive-cancel`, `mp-revive-list`, `mp-revive-picker`, `mp-room-code`, `mp-room-label`, `mp-room-section`, `mp-screen`, `mp-spectate`, `mp-spectate-info`, `mp-start-btn`, `mp-start-fx`, `mp-status`.
- **Pet equipment (2):** `pet-equip-change`, `pet-equip-panel`.
- **Player profile (18):** `profile-avatar-preview`, `profile-best-stage`, `profile-close`, `profile-history-list`, `profile-level-fill`, `profile-level-value`, `profile-level-xp`, `profile-name-input`, `profile-open`, `profile-open-avatar`, `profile-open-level`, `profile-open-name`, `profile-panel`, `profile-run-count`, `profile-save-btn`, `profile-total-kills`, `profile-total-xp`, `profile-unlocks`.
- **Revive controls (1):** `rd-btns`, `rd-do-close`, `rd-do-equip`, `rd-do-remove`, `rd-eff`, `rd-gem`, `rd-lv`, `rd-name`.
- **Rune system (19):** `rune-auto-bar`, `rune-auto-btn`, `rune-auto-desc`, `rune-bag-body`, `rune-body`, `rune-bonus-card`, `rune-btn`, `rune-close`, `rune-detail`, `rune-equip-board`, `rune-key-count`, `rune-open1`, `rune-open10`, `rune-panel`, `rune-result`, `rune-sell-bar`, `rune-sell-btn`, `rune-sell-desc`, `rune-unequip-all-btn`.
- **Shop (6):** `shop-body`, `shop-close`, `shop-gold`, `shop-panel`, `shop-tabs`, `shop-title`.
- **Slime-specific panels (3):** `slime-azathoth-offer`, `slime-danger-panel`, `slime-wish-panel`.
- **Sound-dom controls (3):** `stdom-back`, `stdom-cancel`, `stdom-fwd`.
- **Upgrade controls (2):** `upgrade-strip`, `upgrade-toggle`.
- **Wish/portal panel (4):** `wp-cancel`, `wp-submit`, `wp-text`, `wp-timer`.
- **XP (3):** `xp-bar`, `xp-label`, `xp-text`.

## 5. Current Rust implementation comparison

| Feature | Existing Rust source | Current state vs legacy |
|---|---|---|
| Nine class IDs and base stats | `src/game/character.rs`, `src/render/actors/player.rs` | Data and source-derived base painter present (9/9); runtime modes/pose fidelity still need visual comparison |
| Eight enemy profile models | `src/game/enemy.rs` | Data present (8/8); enemy art missing |
| Combat/session models | `src/game/runtime.rs` | Partial gameplay model; visual dispatch is separate |
| Main menu and battle frame | `src/game/mod.rs` | Minimal native class cards and a simple arena only |
| Main player | `src/game/mod.rs::draw_session`, `src/render/actors/player.rs` | Nine class-specific procedural painters are dispatched; screenshot parity and real-device appearance are not yet confirmed |
| Enemies | `src/game/mod.rs::draw_session`, `src/render/actors/enemies.rs` | Eight enemy profile painters are dispatched; boss variants, effects, and screenshot parity still need further work |
| Player/hostile shots | `src/game/mod.rs::draw_session`, `src/render/actors/projectiles.rs` | Archer auto-attack uses a source-derived arrow; non-Archer and hostile projectile variants remain simplified |
| Boss hazard | `src/game/mod.rs::draw_session` | Translucent circle/ring, not the original warning/attack design |
| World/map | `src/game/mod.rs` | Missing; the temporary grid has been removed, but world art/terrain/props are not ported |
| HUD | `src/game/mod.rs::draw_session` | Dungeon/level/currency, HP/Mana/EXP, boss bar, and skill buttons are present; God has a 15-slot horizontal strip (3 visible at once, 52×68, swipe paging, absolute-slot hit tests). Joystick, minimap, additional status overlays, and full legacy layout remain pending |
| Shop/inventory/profile/runes/multiplayer UI | `src/game/*`, `src/items/*` | Some gameplay/data modules exist; legacy UI is not ported |
| Sprite command | `src/render/frame.rs` | Primitive exists |
| Atlas mapping | `src/render/atlas.rs` | Region/UV utility exists; no legacy atlas is registered |
| Animation clock | `src/render/animation.rs` | Utility exists; not connected to player/enemy visuals |
| Texture loading/upload | `src/render/texture.rs`, `src/render/wgpu_renderer.rs` | PNG/JPEG texture path exists; no game art pack is loaded |
| Camera transform | `src/render/camera.rs`, `src/render/viewport.rs` | Portrait `ViewportLayout` camera is applied per frame; world-follow camera behavior remains unimplemented |
| Shapes/geometry | `src/render/geometry.rs` | Rectangle/circle/ring/sprite/text geometry only; no original path/gradient/effect feature set yet |
| Font | `src/render/font.rs`, `src/render/geometry.rs`, `src/render/wgpu_renderer.rs` | TrueType rasterization, Unicode/Vietnamese glyph atlas, text measurement/layout and WGPU batching are implemented; platform must provide a font file (Android checks system Roboto, iOS needs an app-bundled licensed TTF); bitmap remains fallback |
| Native host/input | `src/lib.rs`, `src/input.rs`, `src/render/viewport.rs` | G1 converts pointer/touch hit-tests to logical portrait coordinates and scales the touch-stick radius; real-device behavior still needs validation |
| UI geometry / safe area | `src/ui/layout.rs`, `src/ui/widgets.rs` | Reusable panel, button, progress-bar, and label primitives are integrated into class cards, skill buttons, HP/MP bars, and market/defeat/victory overlays; overlay buttons use the same `UiRect` for drawing and hit-testing. Platform safe-area values and the complete legacy component set remain unported |
| Logical reference size | `src/config.rs`, `src/render/viewport.rs` | G1 now uses portrait 360×640 and responsive physical/logical mapping; requires on-device orientation/safe-area verification |
| Game assets | `assets/` | Only `shaders/basic.wgsl`; original procedural art and UI assets not ported |

### 5.1 Exact current draw path

- At the audit baseline, `Game::build_frame` used the supplied dimensions directly and did not install a camera. G1 now builds the `ViewportLayout` camera for portrait logical coordinates.
- `draw_session` paints the expanded combat HUD, source-derived player and enemy painters, Archer arrow projectiles, class-specific skill effects, hazards, and simple market/defeat/victory panels. The God skill bar exposes all 15 starting skill slots through a horizontally swipeable three-button viewport; touch paging and pointer hit-testing resolve to the absolute skill slot. Several non-Archer/hostile projectile, boss-hazard, world, summon, pet, and screen-effect branches are still simplified or unported.
- `frame_batches` and `frame_vertices` in `src/render/geometry.rs` produce the geometry. When a platform TrueType font is available, text uses the Unicode glyph atlas; the 5×7 bitmap remains a fallback. `src/ui/layout.rs` provides shared logical rectangles/safe-area calculations, and `src/ui/widgets.rs` provides reusable panels, buttons, progress bars, and labels. These widgets are an initial foundation, not a full port of the legacy UI theme or screen hierarchy.
- `WgpuRenderer::render` in `src/render/wgpu_renderer.rs` submits the batches to a WGPU surface.
- `src/lib.rs::NativeApp::redraw` now converts physical pointer positions to logical game coordinates before hit-testing; the touch stick radius tracks the viewport scale.

### 5.2 Current missing renderer capabilities

The legacy painter uses paths, polygons, ellipses, gradients, shadow/glow, rotation/translation, clipping, per-command alpha, animated procedural details, cached offscreen sprites, and a large font/UI layout system. The current frame command vocabulary is limited to Rectangle, Circle, CircleOutline, Sprite, and Text. The first G1 pass must establish a portrait logical coordinate system and robust responsive layout; subsequent renderer increments can add path/ellipse/gradient/blend/clip primitives only when tied to audited legacy functions.

## 6. Legacy-to-native conversion map

The conversion is intentionally split into systems instead of mechanically translating each Canvas call one-for-one.

| Legacy area | Native owner to create/extend | Shared renderer feature required |
|---|---|---|
| Canvas size, DPR, resize/orientation | `render/viewport.rs`, `src/lib.rs` | Logical-to-physical transform, safe area/orientation handling |
| World camera and culling | `render/camera.rs`, `game/world.rs` | Camera matrix, clip/viewport culling |
| Ground/theme/props/decor | `game/world.rs`, `render/world_art.rs` | Texture upload, sprite cache, paths/ellipses, repeat sampling |
| Class art and animation | `render/actors/player.rs` | Atlas/sprite, frame animation, transform, alpha |
| Enemy art and bosses | `render/actors/enemies.rs` | Atlas/sprite, animation, glow, status overlays |
| Pet/ally/summon | `render/actors/allies.rs`, `render/actors/pet.rs` | Sprite animation, depth ordering |
| Projectiles and combat VFX | `render/actors/projectiles.rs`, `render/effects.rs` | Rotation, path/line, particles, gradients, blend |
| HUD/joystick/skill buttons | `ui/hud.rs`, `ui/controls.rs` | Layout constraints, nine-patch/panel, text measurement |
| Shop/bag/equipment/runes/profile | `ui/*` | Scrollable panels, icon grid, text/font, touch hitboxes |
| Lobby/multiplayer overlays | `ui/multiplayer.rs`, `render/multiplayer.rs` | Layered UI and remote actor rendering |
| Toast/level-up/clear/game-over | `ui/game_overlays.rs` | Modal layers, transitions, animated text |
| Text and labels | `render/font.rs` | UTF-8 glyph coverage, glyph metrics, kerning, batching |
| Procedural Canvas caches | `render/cache.rs` | Offscreen texture generation/cache invalidation |

## 7. G1 — Renderer and UI foundation plan

### G1.1 Portrait coordinate system (first micro-stage)

- Change the logical reference size to 360×640.
- For portrait devices, preserve 360 logical units of width and derive visible logical height from the actual aspect ratio; do not stretch the scene.
- For landscape/square windows, contain the 360×640 portrait view and center it, leaving explicit letterbox bars rather than distorting UI.
- Use one `ViewportLayout` for rendering and inverse pointer conversion. Camera transform and hit-tests must use the same logical coordinate space.
- Scale the virtual joystick radius with the physical/logical scale.
- Add tests for 360×640, tall portrait (for example 412×915), landscape, invalid dimensions, and physical↔logical round-trips.
- The temporary battle grid is removed. All nine player classes and eight enemy profiles have dedicated painter dispatch; remaining simplified world/effect/projectile paths must still be clearly tracked.

### G1.2 Typography

- Replace the 5×7 placeholder with the TrueType rasterization/atlas path in `src/render/font.rs` (completed in source; bitmap remains a fallback).
- Rasterize the full Latin Extended Additional range and Vietnamese precomposed codepoints, combining-mark ranges, digits, punctuation, and common Latin extensions.
- Reject candidate fonts that lack any Vietnamese alphabet/tone-mark glyph; omit missing glyph indices from the atlas so .notdef tofu boxes are not rendered.
- On Android, try Noto Sans Vietnamese, Noto Sans, then Roboto system font paths; log the exact accepted path.
- Provide text measurement, per-line alignment and baseline metrics so layout can avoid clipped/overlapping labels.
- Bundle a licensed font in the iOS app and confirm platform lookup on both mobile operating systems.
- Validate at small phone sizes and all 9 class names.

### G1.3 Sprite/scene foundation

- Register named textures/atlas regions through an asset manifest.
- Connect `SpriteAtlas` and `FrameAnimation` to draw commands/game visuals instead of leaving them unused.
- Establish actor/world/UI draw layers and deterministic draw ordering.
- Keep texture upload errors explicit; missing required art must be reported rather than silently replaced with colored circles.

### G1.4 Native UI layout foundation

- [x] Implement reusable panel, button, progress-bar, and label drawing primitives in `src/ui/widgets.rs`.
- [x] Integrate the shared widgets into class cards, skill buttons, HP/MP bars, and market/defeat/victory overlays.
- [x] Use the same logical `UiRect` for the state-overlay action button rendered bounds and pointer hit-test.
- [x] Restore the God class's 15-slot horizontal skill strip: three 52×68 buttons visible at a time, Android swipe paging, keyboard access to slots 1–15, and absolute-slot pointer/activation mapping.
- [ ] Add reusable rows, columns, icon buttons, scrollable lists, full modal composition, and complete HUD safe-area integration.
- [ ] Verify long Vietnamese strings, the smallest supported width, tall phones, and temporary landscape windows.

## 8. Completion gates

### G0 audit gate

- [x] Legacy source baseline and blob identity recorded.
- [x] Nine playable classes inventoried and compared.
- [x] Eight enemy profiles inventoried and compared.
- [x] World/theme/props/decor/progression inventory recorded.
- [x] Named drawing, effects, actor, market, and UI render functions listed.
- [x] Current Rust modules and placeholder draw path compared.
- [ ] Detailed per-function visual screenshots/reference captures attached (requires running the original game at representative class, enemy, boss, market, and UI states).
- [ ] Every dynamic Canvas branch / animation state is visually captured and matched to a native acceptance image.

The source-level inventory is complete for the named app rendering routines. Pixel-perfect acceptance still needs reference captures from the running original game; source inspection alone cannot prove the appearance of every runtime branch.

### G1 renderer/UI gate

- [x] Portrait 360×640 logical layout and responsive transform merged (`src/render/viewport.rs`).
- [x] Physical input converted back to the same logical space used for hit tests.
- [x] No grid lines in the native smoke scene.
- [x] TrueType rasterization, Vietnamese glyph atlas, text measurement, multiline layout and WGPU glyph batching implemented.
- [x] Reject Android/system font candidates that lack the full Vietnamese letter/tone inventory; missing glyph indices cannot become tofu boxes.
- [ ] Confirm a licensed app-bundled font is included/resolved on iOS and visually verify all Vietnamese labels on Android/iOS hardware.
- [ ] Confirm Android immersive-sticky mode hides status/navigation bars at launch and transient bars auto-hide after edge swipes on physical devices.
- [ ] Sprite atlas/animation APIs connected to a real asset manifest.
- [x] Basic UI rectangle/hit-test and safe-area geometry tests added in `src/ui/layout.rs`.
- [x] Reusable UI panel/button/progress-bar/label widgets added and initially integrated (`src/ui/widgets.rs`); widget geometry and overlay hit-target tests pass.
- [x] Viewport transform tests cover reference portrait, tall portrait, wider portrait, landscape letterboxing, round-trip mapping, and invalid sizes.
- [ ] Rendered layout test scene passes portrait, tall portrait, and landscape tests, including measured text/card overflow checks for all nine class cards.
- [ ] Android CI build succeeds; on-device Vulkan render is separately verified.
- [ ] iOS CI/build and real Metal device verification scheduled before platform parity claims.

**Do not mark Wave 1 complete while any required G0 or G1 checkbox is open.** A successful Rust CI or APK package alone is not visual parity.
