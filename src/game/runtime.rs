//! Live single-player runtime that connects the existing domain rules.
//!
//! This is the first playable vertical slice: movement, enemy spawning and pursuit,
//! automatic attacks, incoming damage, rewards, XP and stage transitions. Boss
//! special casts, active abilities, drops as inventory items and market UI are
//! deliberately left for the next migration checkpoints.

use super::{
    character::{Character, ClassId},
    class_skills::skills_for_level,
    combat::{damage_enemy, hurt_player, DamageTaken, EnemyCombatState, PlayerCombatState},
    economy::KillReward,
    enemy::{spawn_enemy, Enemy, Position, SpawnRolls, WorldBounds},
    progression::{LevelProgress, StageProgress, MAX_STAGES},
};
use crate::input::FrameInput;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    Active,
    Market,
    Defeated,
    Victory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillUseResult {
    Used,
    InvalidSlot,
    Unavailable,
    OnCooldown,
    InsufficientMana,
    SkillLocked,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SkillEffect {
    AreaDamage {
        radius: f64,
        multiplier: f64,
        disable_seconds: f64,
        pull_distance: f64,
    },
    ProjectileBurst {
        count: usize,
        multiplier: f64,
        speed: f64,
    },
    DamageBoost {
        multiplier: f64,
        duration: f64,
    },
    Fortify {
        reduction: f64,
        duration: f64,
        invulnerable_seconds: f64,
        heal_fraction: f64,
    },
    Restore {
        hp_fraction: f64,
        mana_fraction: f64,
    },
    HakaiAura,
    HakaiOrbs,
    HakaiSeeds,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeEnemy {
    pub model: Enemy,
    pub combat: EnemyCombatState,
    pub attack_cooldown: f64,
    pub disabled_seconds: f64,
    pub boss_skill_cooldown: f64,
    ranged_attack_cooldown: f64,
    pub enraged: bool,
    hakai_seed_fall_remaining: f64,
    hakai_seed_damage: f64,
    hakai_seed_hit_count: u32,
}

impl RuntimeEnemy {
    fn from_model(model: Enemy) -> Self {
        let mut combat = EnemyCombatState::new(model.hp as f64);
        combat.damage_taken_multiplier = model.damage_taken_multiplier;
        combat.is_boss = model.is_boss;
        combat.boss_tier = model.boss_tier.min(u8::MAX as u32) as u8;
        combat.reflect = model.reflect;
        Self {
            attack_cooldown: (model.last_attack / 1000.0).max(0.0),
            disabled_seconds: 0.0,
            boss_skill_cooldown: if model.is_boss { 4.0 } else { f64::INFINITY },
            ranged_attack_cooldown: (model.last_attack / 1000.0).max(0.0),
            enraged: false,
            hakai_seed_fall_remaining: 0.0,
            hakai_seed_damage: 0.0,
            hakai_seed_hit_count: 0,
            model,
            combat,
        }
    }

    pub fn health_fraction(&self) -> f32 {
        if self.combat.max_hp <= 0.0 {
            0.0
        } else {
            (self.combat.hp / self.combat.max_hp).clamp(0.0, 1.0) as f32
        }
    }

    pub fn hakai_seed_fall_progress(&self) -> Option<f32> {
        (self.hakai_seed_fall_remaining > 0.0)
            .then(|| (1.0 - self.hakai_seed_fall_remaining / 0.36).clamp(0.0, 1.0) as f32)
    }
}

/// A straight-travelling player attack used by classes with ranged basic attacks.
#[derive(Clone, Debug, PartialEq)]
pub struct Projectile {
    pub position: Position,
    velocity_x: f64,
    velocity_y: f64,
    pub damage: f64,
    critical_roll: f64,
    pub radius: f64,
    remaining_seconds: f64,
    elapsed_seconds: f64,
}

impl Projectile {
    pub fn remaining_seconds(&self) -> f64 {
        self.remaining_seconds.max(0.0)
    }

    /// Direction of travel in radians, used by the source-matched projectile painter.
    pub fn direction_angle(&self) -> f32 {
        self.velocity_y.atan2(self.velocity_x) as f32
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlimeAbsorbedForm {
    pub name: &'static str,
    pub color: &'static str,
    pub radius: f64,
    pub max_hp: f64,
    pub is_boss: bool,
}

/// One orbiting Hakai sphere; gameplay owns the angle and world position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HakaiOrb {
    pub position: Position,
    angle: f64,
    radius: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostileProjectileKind {
    Standard,
    VoidOrb,
    BossSlash,
    RedOrb,
    ElementOrb,
}

/// Elemental status/debuff carried by tier-19+ boss projectiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossElement {
    Hellfire,
    Frost,
    Lightning,
    Poison,
    Shadow,
    Holy,
    Void,
    Blood,
}

impl BossElement {
    pub fn from_source_name(name: &str) -> Option<Self> {
        match name {
            "Hỏa Ngục" => Some(Self::Hellfire),
            "Băng Hà" => Some(Self::Frost),
            "Lôi Điện" => Some(Self::Lightning),
            "Độc Dược" => Some(Self::Poison),
            "Bóng Đêm" => Some(Self::Shadow),
            "Thánh Quang" => Some(Self::Holy),
            "Hư Không" => Some(Self::Void),
            "Huyết Sắc" => Some(Self::Blood),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Hellfire => "Hỏa Ngục",
            Self::Frost => "Băng Hà",
            Self::Lightning => "Lôi Điện",
            Self::Poison => "Độc Dược",
            Self::Shadow => "Bóng Đêm",
            Self::Holy => "Thánh Quang",
            Self::Void => "Hư Không",
            Self::Blood => "Huyết Sắc",
        }
    }

    pub const fn color(self) -> [u8; 3] {
        match self {
            Self::Hellfire => [255, 106, 42],
            Self::Frost => [143, 228, 255],
            Self::Lightning => [255, 242, 122],
            Self::Poison => [125, 255, 74],
            Self::Shadow => [154, 92, 255],
            Self::Holy => [255, 233, 160],
            Self::Void => [208, 75, 255],
            Self::Blood => [255, 42, 74],
        }
    }
}

/// A hostile projectile emitted by boss attacks. Collision uses the same swept
/// segment test as player projectiles so a fast shot cannot skip a narrow target.
#[derive(Clone, Debug, PartialEq)]
pub struct HostileProjectile {
    pub kind: HostileProjectileKind,
    pub position: Position,
    pub(crate) velocity_x: f64,
    pub(crate) velocity_y: f64,
    pub damage: f64,
    pub radius: f64,
    pub(crate) remaining_seconds: f64,
    pub(crate) boomerang_remaining: Option<f64>,
    pub element: Option<BossElement>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BossHazardKind {
    /// One-shot circular impact with a telegraphed warning.
    Blast,
    /// Full-height lightning lane; collision is based on its X coordinate.
    BoltVertical { length: f64 },
    /// Persistent gravity well that pulls and periodically damages the player.
    GravityPool,
    /// Persistent toxic pool that periodically damages without pulling.
    ToxicPool,
    /// Rotating directional beam; its angle advances only after the warning ends.
    Beam {
        angle_radians: f64,
        angular_speed: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct BossHazard {
    pub kind: BossHazardKind,
    pub position: Position,
    pub radius: f64,
    pub warning_seconds: f64,
    pub warning_duration_seconds: f64,
    pub elapsed_seconds: f64,
    pub remaining_seconds: f64,
    pub damage: f64,
    pub(crate) tick_seconds: f64,
    pub(crate) has_hit_player: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BossCurseParticle {
    pub position: Position,
    pub age_seconds: f64,
    pub lifetime_seconds: f64,
    pub radius: f64,
    velocity_x: f64,
    velocity_y: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameSession {
    pub character: Character,
    pub combat: PlayerCombatState,
    pub position: Position,
    /// Last meaningful movement/attack direction; legacy player starts facing down.
    pub facing: Position,
    pub progression: StageProgress,
    pub level: LevelProgress,
    pub coins: u64,
    pub gems: u64,
    pub kills: u64,
    pub enemies: Vec<RuntimeEnemy>,
    pub projectiles: Vec<Projectile>,
    pub hostile_projectiles: Vec<HostileProjectile>,
    pub boss_hazards: Vec<BossHazard>,
    curse_particles: Vec<BossCurseParticle>,
    curse_remaining: f64,
    vulnerability_remaining: f64,
    curse_message_remaining: f64,
    curse_message_position: Position,
    burn_remaining: f64,
    burn_tick_remaining: f64,
    burn_tick_flash_remaining: f64,
    slow_remaining: f64,
    stun_effect_cooldown_remaining: f64,
    element_text_remaining: f64,
    element_text_cooldown_remaining: f64,
    element_text: Option<BossElement>,
    element_text_position: Position,
    pub state: RunState,
    world: WorldBounds,
    game_time: f64,
    time_stop_remaining: f64,
    skill_disabled_remaining: f64,
    shared_time_stop_cooldown: f64,
    player_attack_cooldown: f64,
    skill_cooldowns: Vec<f64>,
    damage_boost_remaining: f64,
    damage_boost_multiplier: f64,
    damage_reduction_remaining: f64,
    damage_reduction: f64,
    invulnerability_remaining: f64,
    /// Legacy drawPlayer flash: rendered at 50% alpha for 0.18 seconds after a hit.
    damage_flash_remaining: f64,
    hakai_aura_remaining: f64,
    hakai_seed_remaining: f64,
    hakai_seed_next: f64,
    hakai_orbs: Vec<HakaiOrb>,
    slime_predator_active: bool,
    slime_beelzebuth_active: bool,
    slime_predator_tick: f64,
    slime_absorbed_forms: Vec<SlimeAbsorbedForm>,
    slime_active_form: Option<SlimeAbsorbedForm>,
    slime_form_remaining: f64,
    stage_clear_delay: f64,
    spawn_index: usize,
    rng_state: u64,
}

impl GameSession {
    pub fn new(class: ClassId, viewport: [f32; 2], seed: u64) -> Self {
        let world = WorldBounds {
            width: f64::from(viewport[0].max(320.0)),
            height: f64::from(viewport[1].max(240.0)),
        };
        let character = Character::new(class);
        let combat = PlayerCombatState::new(character.hp, character.mana);
        let mut session = Self {
            character,
            combat,
            position: Position {
                x: world.width * 0.5,
                y: world.height * 0.58,
            },
            facing: Position { x: 0.0, y: 1.0 },
            progression: StageProgress::default(),
            level: LevelProgress::default(),
            coins: 0,
            gems: 0,
            kills: 0,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            hostile_projectiles: Vec::new(),
            boss_hazards: Vec::new(),
            curse_particles: Vec::new(),
            curse_remaining: 0.0,
            vulnerability_remaining: 0.0,
            curse_message_remaining: 0.0,
            curse_message_position: Position { x: 0.0, y: 0.0 },
            burn_remaining: 0.0,
            burn_tick_remaining: 0.0,
            burn_tick_flash_remaining: 0.0,
            slow_remaining: 0.0,
            stun_effect_cooldown_remaining: 0.0,
            element_text_remaining: 0.0,
            element_text_cooldown_remaining: 0.0,
            element_text: None,
            element_text_position: Position { x: 0.0, y: 0.0 },
            state: RunState::Active,
            world,
            game_time: 0.0,
            time_stop_remaining: 0.0,
            skill_disabled_remaining: 0.0,
            shared_time_stop_cooldown: 0.0,
            player_attack_cooldown: 0.0,
            skill_cooldowns: vec![0.0; skills_for_level(class, 1).len()],
            damage_boost_remaining: 0.0,
            damage_boost_multiplier: 1.0,
            damage_reduction_remaining: 0.0,
            damage_reduction: 0.0,
            invulnerability_remaining: 0.0,
            damage_flash_remaining: 0.0,
            hakai_aura_remaining: 0.0,
            hakai_seed_remaining: 0.0,
            hakai_seed_next: 0.0,
            hakai_orbs: Vec::new(),
            slime_predator_active: false,
            slime_beelzebuth_active: false,
            slime_predator_tick: 0.0,
            slime_absorbed_forms: Vec::new(),
            slime_active_form: None,
            slime_form_remaining: 0.0,
            stage_clear_delay: 0.0,
            spawn_index: 0,
            rng_state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        };
        session.spawn_wave();
        session
    }

    pub fn update(&mut self, dt: f32, input: FrameInput) {
        let dt = if dt.is_finite() {
            f64::from(dt.max(0.0))
        } else {
            0.0
        };
        if self.state != RunState::Active || dt == 0.0 {
            return;
        }

        self.game_time += dt;
        self.update_curse_visuals(dt);
        self.damage_flash_remaining = (self.damage_flash_remaining - dt).max(0.0);
        self.time_stop_remaining = (self.time_stop_remaining - dt).max(0.0);
        self.skill_disabled_remaining = (self.skill_disabled_remaining - dt).max(0.0);
        self.shared_time_stop_cooldown = (self.shared_time_stop_cooldown - dt).max(0.0);
        self.update_ability_timers(dt);

        // Invulnerability prevents incoming damage but must not freeze movement.
        // Only the boss's explicit Time Stop effect suspends player movement.
        if self.time_stop_remaining <= 0.0 {
            let movement_x = f64::from(input.movement[0]);
            let movement_y = f64::from(input.movement[1]);
            if movement_x.hypot(movement_y) > 0.1 {
                self.facing = Position {
                    x: movement_x,
                    y: movement_y,
                };
            }
            let slow_multiplier = if self.slow_remaining > 0.0 { 0.65 } else { 1.0 };
            let movement_speed = self.character.move_speed * slow_multiplier;
            self.position.x = (self.position.x + movement_x * movement_speed * dt)
                .clamp(24.0, (self.world.width - 24.0).max(24.0));
            self.position.y = (self.position.y + movement_y * movement_speed * dt).clamp(
                90.0_f64.min(self.world.height - 24.0),
                (self.world.height - 24.0).max(24.0),
            );
        }

        self.combat.mana =
            (self.combat.mana + self.character.mana_regen * dt).min(self.combat.max_mana);
        if self.character.class == ClassId::Slime {
            self.combat.hp =
                (self.combat.hp + self.combat.max_hp * 0.10 * dt).min(self.combat.max_hp);
        }
        let attack_rate_multiplier = if self.combat.hakaishin_aura_active {
            100.0
        } else {
            1.0
        };
        self.player_attack_cooldown =
            (self.player_attack_cooldown - dt * attack_rate_multiplier).max(0.0);
        let incoming_damage_reduction = self.active_damage_reduction();

        let player_position = self.position;
        let mut attack_rolls = Vec::with_capacity(self.enemies.len());
        for _ in 0..self.enemies.len() {
            attack_rolls.push([self.next_random(), self.next_random(), self.next_random()]);
        }

        let mut defeated_player = false;
        for (index, enemy) in self.enemies.iter_mut().enumerate() {
            if enemy.combat.dead {
                continue;
            }
            enemy.disabled_seconds = (enemy.disabled_seconds - dt).max(0.0);
            if enemy.disabled_seconds > 0.0 {
                continue;
            }

            let dx = player_position.x - enemy.model.position.x;
            let dy = player_position.y - enemy.model.position.y;
            let distance = (dx * dx + dy * dy).sqrt();
            let contact_distance = enemy.model.radius + 20.0;

            if distance > contact_distance && distance > f64::EPSILON {
                let travel = (enemy.model.speed * dt).min(distance - contact_distance);
                enemy.model.position.x += dx / distance * travel;
                enemy.model.position.y += dy / distance * travel;
            } else {
                if self.character.class == ClassId::Slime {
                    // The legacy pure form is immune to physical contact attacks.
                    enemy.attack_cooldown = (enemy.model.attack_rate_ms / 1000.0).max(0.2);
                    continue;
                }
                enemy.attack_cooldown -= dt;
                if enemy.attack_cooldown <= 0.0 {
                    let rolls = attack_rolls[index];
                    let incoming = enemy.model.damage as f64 * enemy.model.damage_out_multiplier;
                    let result = hurt_player(
                        &mut self.combat,
                        incoming,
                        0.0,
                        incoming_damage_reduction,
                        rolls[0],
                        rolls[1],
                        rolls[2],
                    );
                    if matches!(
                        result,
                        DamageTaken::Survived { .. }
                            | DamageTaken::Revived { .. }
                            | DamageTaken::Defeated { .. }
                    ) {
                        self.damage_flash_remaining = 0.18;
                    }
                    enemy.attack_cooldown = (enemy.model.attack_rate_ms / 1000.0).max(0.2);
                    defeated_player |= matches!(result, DamageTaken::Defeated { .. });
                }
            }
        }

        if self.update_slime_skills(dt) || self.update_hakai_effects(dt) {
            self.state = RunState::Defeated;
            self.sync_character_resources();
            return;
        }

        if defeated_player {
            self.state = RunState::Defeated;
            self.sync_character_resources();
            return;
        }

        if self.update_bosses(dt) {
            self.state = RunState::Defeated;
            self.sync_character_resources();
            return;
        }

        if self.update_projectiles(dt) {
            self.state = RunState::Defeated;
            self.sync_character_resources();
            return;
        }

        if self.update_hostile_projectiles(dt) || self.update_boss_hazards(dt) {
            self.state = RunState::Defeated;
            self.sync_character_resources();
            return;
        }

        if self.update_elemental_statuses(dt) {
            self.state = RunState::Defeated;
            self.sync_character_resources();
            return;
        }

        if self.player_attack_cooldown <= 0.0 {
            let target = self
                .enemies
                .iter()
                .enumerate()
                .filter(|(_, enemy)| !enemy.combat.dead)
                .map(|(index, enemy)| {
                    let dx = enemy.model.position.x - self.position.x;
                    let dy = enemy.model.position.y - self.position.y;
                    (index, (dx * dx + dy * dy).sqrt(), enemy.model.radius)
                })
                .filter(|(_, distance, radius)| *distance <= self.character.range + *radius)
                .min_by(|left, right| left.1.total_cmp(&right.1))
                .map(|(index, _, _)| index);

            if let Some(target_index) = target {
                let critical_roll = self.next_random();
                if self.character.uses_melee_auto_attack() {
                    // Legacy autoAttack() turns melee classes toward the target.
                    let target_position = self.enemies[target_index].model.position;
                    let facing_x = target_position.x - self.position.x;
                    let facing_y = target_position.y - self.position.y;
                    if facing_x.hypot(facing_y) > f64::EPSILON {
                        self.facing = Position {
                            x: facing_x,
                            y: facing_y,
                        };
                    }
                    let result = self.apply_enemy_damage(
                        target_index,
                        self.current_attack_damage(),
                        critical_roll,
                    );
                    if result.reflected_damage > 0.0
                        && self.apply_reflected_damage(result.reflected_damage)
                    {
                        self.state = RunState::Defeated;
                        self.sync_character_resources();
                        return;
                    }
                } else {
                    self.launch_projectile(target_index, critical_roll);
                }
                let aura_rate = if self.combat.hakaishin_aura_active {
                    100.0
                } else {
                    1.0
                };
                self.player_attack_cooldown =
                    (self.character.attack_rate_ms / 1000.0 / aura_rate).max(0.005);
            }
        }

        self.collect_defeated_enemies();
        if self.enemies.is_empty() {
            if self.stage_clear_delay <= 0.0 {
                self.stage_clear_delay = 1.0;
            } else {
                self.stage_clear_delay -= dt;
                if self.stage_clear_delay <= 0.0 {
                    self.finish_stage();
                }
            }
        }
        self.sync_character_resources();
    }

    fn toggle_slime_predator(&mut self) {
        if self.slime_predator_active {
            self.slime_predator_active = false;
            return;
        }
        let cost = self.combat.max_mana * 0.30;
        self.combat.mana = (self.combat.mana - cost).max(0.0);
        self.slime_beelzebuth_active = false;
        self.slime_predator_active = true;
        self.slime_predator_tick = 0.0;
    }

    fn toggle_slime_beelzebuth(&mut self) {
        if self.slime_beelzebuth_active {
            self.slime_beelzebuth_active = false;
            return;
        }
        let cost = self.combat.max_mana * 0.40;
        self.combat.mana = (self.combat.mana - cost).max(0.0);
        self.slime_predator_active = false;
        self.slime_beelzebuth_active = true;
    }

    fn activate_slime_form(&mut self) -> bool {
        let Some(form) = self.slime_absorbed_forms.first().cloned() else {
            return false;
        };
        self.slime_absorbed_forms.remove(0);
        self.slime_active_form = Some(form);
        self.slime_form_remaining = 10.0;
        self.damage_boost_multiplier = self.damage_boost_multiplier.max(1.0) * 1.5;
        self.damage_boost_remaining = self.damage_boost_remaining.max(10.0);
        true
    }

    fn cast_slime_uriel(&mut self) {
        // First native approximation of the source Uriel branches: prison + barrier.
        let player_position = self.position;
        if let Some(target) = self
            .enemies
            .iter_mut()
            .filter(|enemy| !enemy.combat.dead)
            .min_by(|left, right| {
                let ldx = left.model.position.x - player_position.x;
                let ldy = left.model.position.y - player_position.y;
                let rdx = right.model.position.x - player_position.x;
                let rdy = right.model.position.y - player_position.y;
                ldx.hypot(ldy).total_cmp(&rdx.hypot(rdy))
            })
        {
            target.disabled_seconds = target.disabled_seconds.max(20.0);
        }
        self.invulnerability_remaining = self.invulnerability_remaining.max(15.0);
        self.combat.invulnerable = true;
    }

    fn cast_slime_shub(&mut self) {
        // Temporary native whole-map strike; source wish-panel is not ported yet.
        let radius = self.world.width.hypot(self.world.height);
        self.cast_area_skill(radius, 4.0, 0.0, 0.0);
    }

    fn update_slime_skills(&mut self, dt: f64) -> bool {
        if self.character.class != ClassId::Slime {
            return false;
        }

        if self.slime_predator_active {
            let drain = self.combat.max_mana * 0.04 * dt;
            self.combat.mana = (self.combat.mana - drain).max(0.0);
            if self.combat.mana <= 0.0 || self.level.level >= 50 {
                self.slime_predator_active = false;
            } else {
                self.slime_predator_tick -= dt;
                if self.slime_predator_tick <= 0.0 {
                    self.slime_predator_tick = 0.5;
                    let player_position = self.position;
                    let target_index = self
                        .enemies
                        .iter()
                        .enumerate()
                        .filter(|(_, enemy)| !enemy.combat.dead)
                        .map(|(index, enemy)| {
                            let dx = enemy.model.position.x - player_position.x;
                            let dy = enemy.model.position.y - player_position.y;
                            (index, dx.hypot(dy))
                        })
                        .filter(|(_, distance)| *distance <= 120.0)
                        .min_by(|left, right| left.1.total_cmp(&right.1))
                        .map(|(index, _)| index);

                    if let Some(index) = target_index {
                        let enemy = &mut self.enemies[index];
                        if self.slime_absorbed_forms.len() < 5 {
                            self.slime_absorbed_forms.push(SlimeAbsorbedForm {
                                name: enemy.model.name,
                                color: enemy.model.color,
                                radius: enemy.model.radius,
                                max_hp: enemy.combat.max_hp,
                                is_boss: enemy.model.is_boss,
                            });
                        }
                        enemy.combat.hp = 0.0;
                        enemy.combat.dead = true;
                        enemy.model.hp = 0;
                    }
                }
            }
        }

        if self.slime_beelzebuth_active {
            let drain = self.combat.max_mana * 0.025 * dt;
            self.combat.mana = (self.combat.mana - drain).max(0.0);
            if self.combat.mana <= 0.0 {
                self.slime_beelzebuth_active = false;
            } else {
                let player_position = self.position;
                let base_damage = self.current_attack_damage();
                let mut pending_damage = Vec::new();

                for (index, enemy) in self.enemies.iter_mut().enumerate() {
                    if enemy.combat.dead {
                        continue;
                    }
                    let dx = player_position.x - enemy.model.position.x;
                    let dy = player_position.y - enemy.model.position.y;
                    let distance = dx.hypot(dy).max(1.0);
                    let pull_speed = if enemy.model.is_boss { 30.0 } else { 80.0 };
                    enemy.model.position.x += dx / distance * pull_speed * dt;
                    enemy.model.position.y += dy / distance * pull_speed * dt;

                    if distance < 200.0 {
                        pending_damage
                            .push((index, (200.0 - distance) / 200.0 * base_damage * 0.3 * dt));
                    }
                    let contact = enemy.model.radius + 30.0;
                    if !enemy.model.is_boss && distance < contact {
                        enemy.combat.hp = 0.0;
                        enemy.combat.dead = true;
                        enemy.model.hp = 0;
                    } else if enemy.model.is_boss && distance < contact + 4.0 {
                        pending_damage.push((index, base_damage * 2.0 * dt));
                    }
                }

                for (index, damage) in pending_damage {
                    if index >= self.enemies.len() || self.enemies[index].combat.dead {
                        continue;
                    }
                    let roll = self.next_random();
                    let result = self.apply_enemy_damage(index, damage, roll);
                    if result.reflected_damage > 0.0
                        && self.apply_reflected_damage(result.reflected_damage)
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn cast_hakai_aura(&mut self) {
        self.hakai_aura_remaining = 20.0;
        self.combat.hakaishin_aura_active = true;

        // Match the source TP-Aura blink: move beside the living enemy with the lowest HP ratio.
        if let Some(target) = self
            .enemies
            .iter()
            .filter(|enemy| !enemy.combat.dead && enemy.combat.hp > 0.0)
            .min_by(|left, right| {
                let left_fraction = left.combat.hp / left.combat.max_hp.max(1.0);
                let right_fraction = right.combat.hp / right.combat.max_hp.max(1.0);
                left_fraction.total_cmp(&right_fraction)
            })
        {
            let dx = self.position.x - target.model.position.x;
            let dy = self.position.y - target.model.position.y;
            let distance = dx.hypot(dy);
            let (unit_x, unit_y) = if distance > f64::EPSILON {
                (dx / distance, dy / distance)
            } else {
                (1.0, 0.0)
            };
            let blink_distance = target.model.radius + 30.0;
            self.position.x = (target.model.position.x + unit_x * blink_distance)
                .clamp(40.0, (self.world.width - 40.0).max(40.0));
            self.position.y = (target.model.position.y + unit_y * blink_distance)
                .clamp(40.0, (self.world.height - 40.0).max(40.0));
            self.facing = Position {
                x: target.model.position.x - self.position.x,
                y: target.model.position.y - self.position.y,
            };
        }
        self.player_attack_cooldown = 0.0;
    }

    fn cast_hakai_orbs(&mut self) {
        let per_orb_mana = (self.combat.max_mana / 15.0).max(1.0);
        let capacity = 15_usize.saturating_sub(self.hakai_orbs.len());
        let available = (self.combat.mana / per_orb_mana).floor() as usize;
        let count = capacity.min(available);
        for _ in 0..count {
            let index = self.hakai_orbs.len();
            self.hakai_orbs.push(HakaiOrb {
                position: self.position,
                angle: -std::f64::consts::FRAC_PI_2 + index as f64 * std::f64::consts::TAU / 15.0,
                radius: 68.0 + (index % 2) as f64 * 8.0,
            });
        }
        self.combat.mana = (self.combat.mana - per_orb_mana * count as f64).max(0.0);
    }

    /// Advances long-lived Hakaishin skills: orbit spheres, then resolving seed strikes.
    fn update_hakai_effects(&mut self, dt: f64) -> bool {
        let mut orbiting = Vec::with_capacity(self.hakai_orbs.len());
        for mut orb in std::mem::take(&mut self.hakai_orbs) {
            orb.angle = (orb.angle + dt * 1.65).rem_euclid(std::f64::consts::TAU);
            orb.position = Position {
                x: self.position.x + orb.angle.cos() * orb.radius,
                y: self.position.y + orb.angle.sin() * orb.radius * 0.78,
            };

            let hit = self.enemies.iter_mut().find(|enemy| {
                if enemy.combat.dead || enemy.combat.hp <= 0.0 {
                    return false;
                }
                let dx = enemy.model.position.x - orb.position.x;
                let dy = enemy.model.position.y - orb.position.y;
                dx.hypot(dy) <= enemy.model.radius + 13.0
            });
            if let Some(enemy) = hit {
                // The source routes an orb contact through killEnemy(), bosses included.
                enemy.combat.hp = 0.0;
                enemy.combat.dead = true;
                enemy.model.hp = 0;
            } else {
                orbiting.push(orb);
            }
        }
        self.hakai_orbs = orbiting;

        let mut seed_damage = Vec::new();
        for (index, enemy) in self.enemies.iter_mut().enumerate() {
            if enemy.hakai_seed_fall_remaining <= 0.0 {
                continue;
            }
            enemy.hakai_seed_fall_remaining = (enemy.hakai_seed_fall_remaining - dt).max(0.0);
            if enemy.hakai_seed_fall_remaining <= 0.0
                && !enemy.combat.dead
                && enemy.hakai_seed_damage > 0.0
            {
                seed_damage.push((index, enemy.hakai_seed_damage));
                enemy.hakai_seed_damage = 0.0;
            }
        }
        for (index, damage) in seed_damage {
            if index >= self.enemies.len() || self.enemies[index].combat.dead {
                continue;
            }
            let critical_roll = self.next_random();
            let result = self.apply_enemy_damage(index, damage, critical_roll);
            if result.reflected_damage > 0.0 && self.apply_reflected_damage(result.reflected_damage)
            {
                return true;
            }
        }

        self.hakai_seed_remaining = (self.hakai_seed_remaining - dt).max(0.0);
        if self.hakai_seed_remaining > 0.0 {
            self.hakai_seed_next -= dt;
            let mut pulses = 0;
            while self.hakai_seed_next <= 0.0 && self.hakai_seed_remaining > 0.0 && pulses < 3 {
                self.hakai_seed_next += 1.0;
                pulses += 1;
                for enemy in &mut self.enemies {
                    if enemy.combat.dead || enemy.combat.hp <= 0.0 {
                        continue;
                    }
                    let base = (enemy.combat.max_hp * 0.01).max(10.0);
                    let multiplier = 2.0_f64.powi(enemy.hakai_seed_hit_count.min(40) as i32);
                    enemy.hakai_seed_damage = (base * multiplier).min(f64::MAX / 4.0);
                    enemy.hakai_seed_hit_count = enemy.hakai_seed_hit_count.saturating_add(1);
                    enemy.hakai_seed_fall_remaining = 0.36;
                }
            }
        } else {
            self.hakai_seed_next = 0.0;
        }
        false
    }

    fn apply_enemy_damage(
        &mut self,
        target_index: usize,
        amount: f64,
        critical_roll: f64,
    ) -> super::combat::DamageResult {
        let result = {
            let enemy = &mut self.enemies[target_index];
            let curse_scale = if self.curse_remaining > 0.0 { 0.8 } else { 1.0 };
            let result = damage_enemy(
                &mut self.combat,
                &mut enemy.combat,
                amount * curse_scale,
                critical_roll,
                false,
                false,
            );
            enemy.model.hp = enemy.combat.hp.max(0.0).min(u64::MAX as f64) as u64;
            result
        };
        result
    }

    fn apply_reflected_damage(&mut self, damage: f64) -> bool {
        let rolls = [self.next_random(), self.next_random(), self.next_random()];
        let result = hurt_player(
            &mut self.combat,
            damage,
            0.0,
            0.0,
            rolls[0],
            rolls[1],
            rolls[2],
        );
        if matches!(
            result,
            DamageTaken::Survived { .. }
                | DamageTaken::Revived { .. }
                | DamageTaken::Defeated { .. }
        ) {
            self.damage_flash_remaining = 0.18;
        }
        matches!(result, DamageTaken::Defeated { .. })
    }

    fn launch_projectile(&mut self, target_index: usize, critical_roll: f64) {
        let target = &self.enemies[target_index].model.position;
        let dx = target.x - self.position.x;
        let dy = target.y - self.position.y;
        let distance = (dx * dx + dy * dy).sqrt();
        if distance <= f64::EPSILON {
            let result =
                self.apply_enemy_damage(target_index, self.current_attack_damage(), critical_roll);
            if result.reflected_damage > 0.0 && self.apply_reflected_damage(result.reflected_damage)
            {
                self.state = RunState::Defeated;
            }
            return;
        }

        let speed = match self.character.class {
            ClassId::Archer => 620.0,
            ClassId::Mage => 420.0,
            ClassId::Summoner => 340.0,
            ClassId::Goon => 700.0,
            ClassId::God => 820.0,
            _ => 500.0,
        };
        let direction_x = dx / distance;
        let direction_y = dy / distance;
        let lifetime = ((self.character.range + self.enemies[target_index].model.radius) / speed
            + 0.35)
            .clamp(0.3, 3.0);
        self.launch_projectile_direction(
            direction_x,
            direction_y,
            self.current_attack_damage(),
            critical_roll,
            speed,
            lifetime,
            6.0,
        );
    }

    fn launch_projectile_direction(
        &mut self,
        direction_x: f64,
        direction_y: f64,
        damage: f64,
        critical_roll: f64,
        speed: f64,
        lifetime: f64,
        radius: f64,
    ) {
        let length = (direction_x * direction_x + direction_y * direction_y).sqrt();
        if !length.is_finite() || length <= f64::EPSILON {
            return;
        }
        let direction_x = direction_x / length;
        let direction_y = direction_y / length;
        self.projectiles.push(Projectile {
            position: Position {
                x: self.position.x + direction_x * 18.0,
                y: self.position.y + direction_y * 18.0,
            },
            velocity_x: direction_x * speed.max(1.0),
            velocity_y: direction_y * speed.max(1.0),
            damage,
            critical_roll,
            radius: radius.max(1.0),
            remaining_seconds: lifetime.max(0.05),
            elapsed_seconds: 0.0,
        });
    }

    /// Advances every projectile and performs swept-circle collision tests so
    /// fast attacks cannot tunnel through enemies between rendered frames.
    fn update_projectiles(&mut self, dt: f64) -> bool {
        let pending = std::mem::take(&mut self.projectiles);
        let mut in_flight = Vec::with_capacity(pending.len());

        for mut projectile in pending {
            let start = projectile.position;
            projectile.position.x += projectile.velocity_x * dt;
            projectile.position.y += projectile.velocity_y * dt;
            projectile.remaining_seconds -= dt;
            projectile.elapsed_seconds += dt;
            let end = projectile.position;

            let hit = self
                .enemies
                .iter()
                .enumerate()
                .filter(|(_, enemy)| !enemy.combat.dead && enemy.combat.hp > 0.0)
                .find(|(_, enemy)| {
                    let hit_radius = projectile.radius + enemy.model.radius;
                    point_segment_distance_squared(enemy.model.position, start, end)
                        <= hit_radius * hit_radius
                })
                .map(|(index, _)| index);

            if let Some(target_index) = hit {
                let result = self.apply_enemy_damage(
                    target_index,
                    projectile.damage,
                    projectile.critical_roll,
                );
                if result.reflected_damage > 0.0
                    && self.apply_reflected_damage(result.reflected_damage)
                {
                    self.projectiles = in_flight;
                    return true;
                }
            } else if projectile.remaining_seconds > 0.0 {
                in_flight.push(projectile);
            }
        }

        self.projectiles = in_flight;
        false
    }

    /// Elapsed simulation time for deterministic renderer-side animation.
    pub fn game_time_seconds(&self) -> f32 {
        self.game_time as f32
    }

    pub fn available_skills(&self) -> Vec<super::class_skills::StartingSkill> {
        let mut skills = skills_for_level(self.character.class, self.level.level);
        if self.character.class == ClassId::Slime
            && self.slime_active_form.is_none()
            && !self.slime_absorbed_forms.is_empty()
        {
            skills.push(super::class_skills::StartingSkill {
                icon: "🔄",
                name: "Hóa Hình",
                mana_cost: 0.0,
                cooldown_seconds: 0.0,
            });
        }
        skills
    }

    pub fn slime_mode(&self) -> u8 {
        if self.slime_beelzebuth_active {
            2
        } else if self.slime_predator_active {
            1
        } else {
            0
        }
    }

    pub fn slime_predator_active(&self) -> bool {
        self.slime_predator_active
    }

    pub fn slime_beelzebuth_active(&self) -> bool {
        self.slime_beelzebuth_active
    }

    pub fn slime_absorbed_form_count(&self) -> usize {
        self.slime_absorbed_forms.len()
    }

    pub fn slime_active_form(&self) -> Option<&SlimeAbsorbedForm> {
        self.slime_active_form.as_ref()
    }

    pub fn slime_form_remaining(&self) -> f64 {
        self.slime_form_remaining.max(0.0)
    }

    pub fn hakai_aura_active(&self) -> bool {
        self.hakai_aura_remaining > 0.0
    }

    pub fn hakai_orbs(&self) -> &[HakaiOrb] {
        &self.hakai_orbs
    }

    pub fn hakai_seed_remaining(&self) -> f64 {
        self.hakai_seed_remaining.max(0.0)
    }

    pub fn damage_flash_active(&self) -> bool {
        self.damage_flash_remaining > 0.0
    }

    pub fn curse_particles(&self) -> &[BossCurseParticle] {
        &self.curse_particles
    }

    pub fn curse_text_visual(&self) -> Option<(Position, f32)> {
        (self.curse_message_remaining > 0.0).then_some((
            self.curse_message_position,
            self.curse_message_remaining as f32,
        ))
    }

    pub fn curse_remaining_seconds(&self) -> f64 {
        self.curse_remaining.max(0.0)
    }

    pub fn vulnerability_remaining_seconds(&self) -> f64 {
        self.vulnerability_remaining.max(0.0)
    }

    pub fn burn_remaining_seconds(&self) -> f64 {
        self.burn_remaining.max(0.0)
    }

    pub fn slow_remaining_seconds(&self) -> f64 {
        self.slow_remaining.max(0.0)
    }

    pub fn element_text_visual(&self) -> Option<(Position, BossElement, f32)> {
        self.element_text
            .map(|element| {
                (
                    self.element_text_position,
                    element,
                    self.element_text_remaining as f32,
                )
            })
            .filter(|(_, _, remaining)| *remaining > 0.0)
    }

    pub fn burn_tick_visual(&self) -> Option<(Position, f32)> {
        (self.burn_tick_flash_remaining > 0.0)
            .then_some((self.position, self.burn_tick_flash_remaining as f32))
    }

    pub fn buff_visual_active(&self) -> bool {
        self.damage_boost_remaining > 0.0 || self.damage_reduction_remaining > 0.0
    }

    pub fn skills_locked(&self) -> bool {
        self.skill_disabled_remaining > 0.0 && self.time_stop_remaining <= 0.0
    }

    pub fn time_stop_remaining(&self) -> f64 {
        self.time_stop_remaining.max(0.0)
    }

    pub fn skill_cooldown_remaining(&self, slot: usize) -> Option<f64> {
        self.skill_cooldowns
            .get(slot)
            .copied()
            .map(|value| value.max(0.0))
    }

    pub fn use_skill(&mut self, slot: usize) -> SkillUseResult {
        if self.state != RunState::Active {
            return SkillUseResult::Unavailable;
        }
        if self.skills_locked() {
            return SkillUseResult::SkillLocked;
        }
        let current_skills = self.available_skills();
        let Some(skill) = current_skills.get(slot).copied() else {
            return SkillUseResult::InvalidSlot;
        };
        if skill.name == "---" {
            return SkillUseResult::Unavailable;
        }
        if self
            .skill_cooldowns
            .get(slot)
            .is_some_and(|remaining| *remaining > 0.0)
        {
            return SkillUseResult::OnCooldown;
        }
        if self.combat.mana + f64::EPSILON < skill.mana_cost {
            return SkillUseResult::InsufficientMana;
        }
        if self.character.class == ClassId::Slime && skill.name == "Hóa Hình" {
            if !self.activate_slime_form() {
                return SkillUseResult::Unavailable;
            }
            self.skill_cooldowns
                .resize(self.available_skills().len(), 0.0);
            self.sync_character_resources();
            return SkillUseResult::Used;
        }
        if self.character.class == ClassId::Slime {
            let activation_cost = match (slot, self.level.level) {
                (1, level) if level >= 50 && !self.slime_beelzebuth_active => {
                    self.combat.max_mana * 0.40
                }
                (1, level) if (10..50).contains(&level) && !self.slime_predator_active => {
                    self.combat.max_mana * 0.30
                }
                (2, level) if level >= 100 => self.combat.max_mana * 0.70,
                (3, level) if level >= 300 => self.combat.max_mana,
                _ => 0.0,
            };
            if self.combat.mana + f64::EPSILON < activation_cost {
                return SkillUseResult::InsufficientMana;
            }
        }
        if self.character.class == ClassId::Hakaishin && slot == 1 {
            if self.hakai_orbs.len() >= 15 {
                return SkillUseResult::Unavailable;
            }
            let per_orb_mana = (self.combat.max_mana / 15.0).max(1.0);
            if self.combat.mana + f64::EPSILON < per_orb_mana {
                return SkillUseResult::InsufficientMana;
            }
        }

        self.combat.mana = (self.combat.mana - skill.mana_cost).max(0.0);
        if let Some(cooldown) = self.skill_cooldowns.get_mut(slot) {
            *cooldown = skill.cooldown_seconds.max(0.0);
        }

        if self.character.class == ClassId::Slime {
            match slot {
                0 => {}
                1 if self.level.level >= 50 => self.toggle_slime_beelzebuth(),
                1 => self.toggle_slime_predator(),
                2 if self.level.level >= 100 => {
                    self.combat.mana = (self.combat.mana - self.combat.max_mana * 0.70).max(0.0);
                    self.cast_slime_uriel();
                }
                3 if self.level.level >= 300 => {
                    self.combat.mana = (self.combat.mana - self.combat.max_mana).max(0.0);
                    self.cast_slime_shub();
                }
                _ => return SkillUseResult::Unavailable,
            }
            self.sync_character_resources();
            return SkillUseResult::Used;
        }

        match skill_effect(self.character.class, slot) {
            SkillEffect::AreaDamage {
                radius,
                multiplier,
                disable_seconds,
                pull_distance,
            } => self.cast_area_skill(radius, multiplier, disable_seconds, pull_distance),
            SkillEffect::ProjectileBurst {
                count,
                multiplier,
                speed,
            } => self.cast_projectile_burst(count, multiplier, speed),
            SkillEffect::DamageBoost {
                multiplier,
                duration,
            } => {
                self.damage_boost_multiplier = multiplier.max(1.0);
                self.damage_boost_remaining = duration.max(0.0);
            }
            SkillEffect::Fortify {
                reduction,
                duration,
                invulnerable_seconds,
                heal_fraction,
            } => {
                self.damage_reduction = reduction.clamp(0.0, 0.75);
                self.damage_reduction_remaining = duration.max(0.0);
                self.invulnerability_remaining = invulnerable_seconds.max(0.0);
                self.combat.invulnerable = self.invulnerability_remaining > 0.0;
                self.combat.hp = (self.combat.hp
                    + self.combat.max_hp * heal_fraction.clamp(0.0, 1.0))
                .min(self.combat.max_hp);
            }
            SkillEffect::Restore {
                hp_fraction,
                mana_fraction,
            } => {
                self.combat.hp = (self.combat.hp
                    + self.combat.max_hp * hp_fraction.clamp(0.0, 1.0))
                .min(self.combat.max_hp);
                self.combat.mana = (self.combat.mana
                    + self.combat.max_mana * mana_fraction.clamp(0.0, 1.0))
                .min(self.combat.max_mana);
            }
            SkillEffect::HakaiAura => self.cast_hakai_aura(),
            SkillEffect::HakaiOrbs => self.cast_hakai_orbs(),
            SkillEffect::HakaiSeeds => {
                self.hakai_seed_remaining = 20.0;
                self.hakai_seed_next = 0.0;
            }
        }
        self.sync_character_resources();
        SkillUseResult::Used
    }

    fn active_damage_reduction(&self) -> f64 {
        if self.damage_reduction_remaining > 0.0 {
            self.damage_reduction
        } else {
            0.0
        }
    }

    fn current_attack_damage(&self) -> f64 {
        self.character.damage
            * if self.damage_boost_remaining > 0.0 {
                self.damage_boost_multiplier
            } else {
                1.0
            }
    }

    fn update_ability_timers(&mut self, dt: f64) {
        for cooldown in &mut self.skill_cooldowns {
            *cooldown = (*cooldown - dt).max(0.0);
        }
        self.damage_boost_remaining = (self.damage_boost_remaining - dt).max(0.0);
        if self.damage_boost_remaining == 0.0 {
            self.damage_boost_multiplier = 1.0;
        }
        self.curse_remaining = (self.curse_remaining - dt).max(0.0);
        self.vulnerability_remaining = (self.vulnerability_remaining - dt).max(0.0);
        self.combat.vulnerable = self.vulnerability_remaining > 0.0;
        self.slow_remaining = (self.slow_remaining - dt).max(0.0);
        self.stun_effect_cooldown_remaining = (self.stun_effect_cooldown_remaining - dt).max(0.0);
        self.element_text_cooldown_remaining = (self.element_text_cooldown_remaining - dt).max(0.0);
        if self.slime_active_form.is_some() {
            self.slime_form_remaining = (self.slime_form_remaining - dt).max(0.0);
            if self.slime_form_remaining == 0.0 {
                self.slime_active_form = None;
                self.skill_cooldowns
                    .resize(self.available_skills().len(), 0.0);
            }
        }
        self.damage_reduction_remaining = (self.damage_reduction_remaining - dt).max(0.0);
        if self.damage_reduction_remaining == 0.0 {
            self.damage_reduction = 0.0;
        }
        self.invulnerability_remaining = (self.invulnerability_remaining - dt).max(0.0);
        self.combat.invulnerable = self.invulnerability_remaining > 0.0;
        self.hakai_aura_remaining = (self.hakai_aura_remaining - dt).max(0.0);
        self.combat.hakaishin_aura_active = self.hakai_aura_remaining > 0.0;
    }

    fn cast_area_skill(
        &mut self,
        radius: f64,
        multiplier: f64,
        disable_seconds: f64,
        pull_distance: f64,
    ) {
        let radius_squared = radius.max(0.0).powi(2);
        let base_damage = self.current_attack_damage() * multiplier.max(0.0);
        let mut reflected = Vec::new();

        for index in 0..self.enemies.len() {
            if self.enemies[index].combat.dead || self.enemies[index].combat.hp <= 0.0 {
                continue;
            }
            let dx = self.enemies[index].model.position.x - self.position.x;
            let dy = self.enemies[index].model.position.y - self.position.y;
            let distance_squared = dx * dx + dy * dy;
            if distance_squared > radius_squared {
                continue;
            }

            if disable_seconds > 0.0 && !self.enemies[index].model.freeze_resist {
                self.enemies[index].disabled_seconds =
                    self.enemies[index].disabled_seconds.max(disable_seconds);
            }
            if pull_distance > 0.0 && distance_squared > f64::EPSILON {
                let distance = distance_squared.sqrt();
                let pull = pull_distance.min((distance - 30.0).max(0.0));
                self.enemies[index].model.position.x -= dx / distance * pull;
                self.enemies[index].model.position.y -= dy / distance * pull;
            }

            let critical_roll = self.next_random();
            let result = self.apply_enemy_damage(index, base_damage, critical_roll);
            if result.reflected_damage > 0.0 {
                reflected.push(result.reflected_damage);
            }
        }

        for damage in reflected {
            if self.apply_reflected_damage(damage) {
                self.state = RunState::Defeated;
                break;
            }
        }
        self.collect_defeated_enemies();
    }

    fn cast_projectile_burst(&mut self, count: usize, multiplier: f64, speed: f64) {
        if count == 0 {
            return;
        }
        let damage = self.current_attack_damage() * multiplier.max(0.0);
        let lifetime = (self.character.range / speed.max(1.0) + 0.4).clamp(0.3, 3.5);
        for index in 0..count {
            let angle = std::f64::consts::TAU * index as f64 / count as f64;
            let critical_roll = self.next_random();
            self.launch_projectile_direction(
                angle.cos(),
                angle.sin(),
                damage,
                critical_roll,
                speed.max(1.0),
                lifetime,
                5.5,
            );
        }
    }

    /// Drives the named Dinh Hanh boss timers and source-ported boss cast effects.
    /// Tier-nine Hell Judgment is the first tier-9+ damaging hazard; the remaining
    /// catalog entries and hidden-boss casts are still separate parity tasks.
    fn update_bosses(&mut self, dt: f64) -> bool {
        for index in 0..self.enemies.len() {
            if self.enemies[index].combat.dead || !self.enemies[index].model.is_boss {
                continue;
            }

            let tier = self.enemies[index].model.boss_tier;

            // The legacy boss has a separate ranged basic attack timer as well
            // as its skill cast timer and contact attack cooldown.
            let boss_position = self.enemies[index].model.position;
            let dx = self.position.x - boss_position.x;
            let dy = self.position.y - boss_position.y;
            let distance = (dx * dx + dy * dy).sqrt();
            self.enemies[index].ranged_attack_cooldown -= dt;
            if distance < 380.0
                && distance > f64::EPSILON
                && self.enemies[index].ranged_attack_cooldown <= 0.0
            {
                let damage = self.enemies[index].model.damage as f64
                    * 0.7
                    * self.enemies[index].model.damage_out_multiplier;
                let angle = dy.atan2(dx);
                self.spawn_hostile_projectile(boss_position, angle, 120.0, 8.0, damage, 3.0);
                self.enemies[index].ranged_attack_cooldown =
                    self.enemies[index].model.attack_rate_ms / 1000.0;

                let world = self.world;
                let boss = &mut self.enemies[index].model;
                boss.position.x = (boss.position.x - dx / distance * 8.0)
                    .clamp(40.0, (world.width - 40.0).max(40.0));
                boss.position.y = (boss.position.y - dy / distance * 8.0)
                    .clamp(40.0, (world.height - 40.0).max(40.0));
            }

            if tier >= 18
                && !self.enemies[index].enraged
                && self.enemies[index].combat.hp <= self.enemies[index].combat.max_hp * 0.5
            {
                self.enemies[index].enraged = true;
                self.enemies[index].model.speed *= 1.5;
                self.enemies[index].model.damage_out_multiplier *= 1.25;
            }

            self.enemies[index].boss_skill_cooldown -= dt;
            if self.enemies[index].boss_skill_cooldown <= 0.0 {
                self.cast_boss_skill(index);
                if self.state == RunState::Defeated {
                    return true;
                }
                let enraged = self.enemies[index].enraged;
                let interval = (7.0 - tier as f64 * 0.03).max(2.5);
                self.enemies[index].boss_skill_cooldown =
                    interval * if enraged { 0.65 } else { 1.0 };
            }

            let teleport_due = self.tick_optional_enemy_timer(index, 0, dt);
            if teleport_due {
                self.boss_blink(index, 230.0);
                self.enemies[index].model.teleport_timer = Some(15.0);
            }

            let time_stop_due = self.tick_optional_enemy_timer(index, 1, dt);
            if time_stop_due {
                self.enemies[index].model.time_stop_timer = Some(10.0);
                if tier < 9 && self.shared_time_stop_cooldown <= 0.0 {
                    self.time_stop_remaining = self.time_stop_remaining.max(3.0);
                    self.shared_time_stop_cooldown = 60.0;
                }
            }

            let black_hole_due = self.tick_optional_enemy_timer(index, 2, dt);
            if black_hole_due {
                let position = self.position;
                let damage = self.enemies[index].model.damage as f64 * 0.5;
                self.boss_hazards.push(BossHazard {
                    kind: BossHazardKind::GravityPool,
                    position,
                    radius: 150.0,
                    warning_seconds: 0.8,
                    warning_duration_seconds: 0.8,
                    elapsed_seconds: 0.0,
                    remaining_seconds: 3.0,
                    damage,
                    tick_seconds: 0.0,
                    has_hit_player: false,
                });
                self.enemies[index].model.black_hole_timer = Some(20.0);
            }
        }
        false
    }

    /// timer_kind: 0 teleport, 1 time stop, 2 black hole.
    fn tick_optional_enemy_timer(&mut self, index: usize, timer_kind: u8, dt: f64) -> bool {
        let timer = match timer_kind {
            0 => &mut self.enemies[index].model.teleport_timer,
            1 => &mut self.enemies[index].model.time_stop_timer,
            _ => &mut self.enemies[index].model.black_hole_timer,
        };
        let Some(remaining) = *timer else {
            return false;
        };
        let next = remaining - dt;
        *timer = Some(next.max(0.0));
        next <= 0.0
    }

    fn boss_blink(&mut self, index: usize, keep_distance: f64) {
        let boss_position = self.enemies[index].model.position;
        let dx = self.position.x - boss_position.x;
        let dy = self.position.y - boss_position.y;
        let distance = (dx * dx + dy * dy).sqrt();
        if distance <= keep_distance || distance <= f64::EPSILON {
            return;
        }

        let jitter = self.next_random() * 50.0 - 25.0;
        let travel = (distance - keep_distance + jitter).max(0.0);
        let world = self.world;
        let boss = &mut self.enemies[index].model;
        boss.position.x =
            (boss.position.x + dx / distance * travel).clamp(40.0, (world.width - 40.0).max(40.0));
        boss.position.y =
            (boss.position.y + dy / distance * travel).clamp(40.0, (world.height - 40.0).max(40.0));
    }

    fn spawn_boss_minions(&mut self, tier: u32) {
        let requested = (2 + tier.saturating_sub(15) / 4).min(4) as usize;
        let mut alive = self
            .enemies
            .iter()
            .filter(|enemy| !enemy.model.is_boss && !enemy.combat.dead && enemy.combat.hp > 0.0)
            .count();

        for _ in 0..requested {
            if alive >= 6 {
                break;
            }

            let kind_index = (self.next_random() * 7.0).floor() as usize;
            let rolls = SpawnRolls {
                angle: self.next_random(),
                distance: self.next_random(),
                elite: self.next_random(),
                last_attack: self.next_random() * 1000.0,
            };
            let (model, _) = spawn_enemy(
                self.progression.stage,
                false,
                kind_index,
                None,
                self.position,
                self.world,
                self.world,
                rolls,
            );
            self.enemies.push(RuntimeEnemy::from_model(model));
            self.spawn_index += 1;
            alive += 1;
        }
    }

    fn cast_boss_skill(&mut self, index: usize) {
        self.boss_blink(index, 230.0);
        let boss_position = self.enemies[index].model.position;
        let tier = self.enemies[index].model.boss_tier;
        let damage = self.enemies[index].model.damage as f64;
        let dx = self.position.x - boss_position.x;
        let dy = self.position.y - boss_position.y;
        let aim = dy.atan2(dx);

        if (2..9).contains(&tier) && self.shared_time_stop_cooldown <= 0.0 {
            self.time_stop_remaining = self.time_stop_remaining.max(5.0);
            self.shared_time_stop_cooldown = 60.0;
        }
        if tier >= 4 {
            self.skill_disabled_remaining = self.skill_disabled_remaining.max(5.0);
        }
        if tier >= 6 {
            self.position.x = self.position.x * 0.55 + boss_position.x * 0.45;
            self.position.y = self.position.y * 0.55 + boss_position.y * 0.45;
        }

        let ray_count = 6 + (tier / 2).min(10) as usize;
        for ray in 0..ray_count {
            let offset = (ray as f64 - (ray_count - 1) as f64 * 0.5) * 0.16;
            let angle = aim + offset;
            self.spawn_hostile_projectile(boss_position, angle, 190.0, 7.0, damage * 0.8, 4.0);
        }

        if tier >= 2 {
            let meteor_count = (4 + tier / 3).min(12) as usize;
            for _ in 0..meteor_count {
                let x = (self.position.x + self.next_random() * 340.0 - 170.0)
                    .clamp(40.0, (self.world.width - 40.0).max(40.0));
                let y = (self.position.y - 150.0 - self.next_random() * 80.0)
                    .clamp(40.0, (self.world.height - 40.0).max(40.0));
                let angle = (self.position.y - y).atan2(self.position.x - x);
                self.spawn_hostile_projectile(
                    Position { x, y },
                    angle,
                    150.0,
                    10.0,
                    damage * 0.95,
                    4.0,
                );
            }
        }

        if tier >= 3 {
            let orb_count = (8 + tier / 4).min(18) as usize;
            for orb in 0..orb_count {
                let angle =
                    orb as f64 * std::f64::consts::TAU / orb_count as f64 + self.game_time * 0.2;
                self.spawn_hostile_projectile(boss_position, angle, 115.0, 6.0, damage * 0.65, 4.0);
            }
        }

        // Source port: tier 9's latest BOSS_NEW entry is "Phán Quyết Địa Ngục".
        // It emits one centered blast plus two displaced blast warnings at tier 9.
        // The painter and runtime share this hazard descriptor; damage resolves only
        // once when the 1.1-second warning expires.
        let mut apply_curse_after_base_cast = false;
        if tier >= 9 {
            if let Some(rules) = super::boss::cast_rules(tier) {
                match rules.mandatory_latest_skill.name {
                    "Phán Quyết Địa Ngục" => {
                        let count = (3 + ((tier - 9) / 2) as usize).min(9);
                        let blast_damage = damage * 1.6 * rules.damage_scale;
                        for blast_index in 0..count {
                            let angle = self.next_random() * std::f64::consts::TAU;
                            let distance = if blast_index == 0 {
                                0.0
                            } else {
                                20.0 + self.next_random() * 100.0
                            };
                            let position = Position {
                                x: (self.position.x + angle.cos() * distance)
                                    .clamp(40.0, (self.world.width - 40.0).max(40.0)),
                                y: (self.position.y + angle.sin() * distance)
                                    .clamp(40.0, (self.world.height - 40.0).max(40.0)),
                            };
                            self.boss_hazards.push(BossHazard {
                                kind: BossHazardKind::Blast,
                                position,
                                radius: 52.0,
                                warning_seconds: 1.1,
                                warning_duration_seconds: 1.1,
                                elapsed_seconds: 0.0,
                                remaining_seconds: 0.25,
                                damage: blast_damage,
                                tick_seconds: 0.0,
                                has_hit_player: false,
                            });
                        }
                    }
                    "Thiên Lôi Phạt" => {
                        let count = (3 + ((tier - 10) / 2) as usize).min(8);
                        let bolt_damage = damage * 1.4 * rules.damage_scale;
                        for bolt_index in 0..count {
                            let x = if bolt_index == 0 {
                                self.position.x
                            } else {
                                (self.position.x - self.world.width * 0.5
                                    + self.next_random() * self.world.width)
                                    .clamp(30.0, (self.world.width - 30.0).max(30.0))
                            };
                            self.boss_hazards.push(BossHazard {
                                kind: BossHazardKind::BoltVertical {
                                    length: self.world.height,
                                },
                                position: Position {
                                    x,
                                    y: self.position.y,
                                },
                                radius: 22.0,
                                warning_seconds: 1.0,
                                warning_duration_seconds: 1.0,
                                elapsed_seconds: 0.0,
                                remaining_seconds: 0.25,
                                damage: bolt_damage,
                                tick_seconds: 0.0,
                                has_hit_player: false,
                            });
                        }
                    }
                    "Vòng Vây Tử Thần" => {
                        const PROJECTILE_COUNT: usize = 22;
                        let gap_start = (self.next_random() * PROJECTILE_COUNT as f64) as usize;
                        let projectile_damage = damage * 0.7 * rules.damage_scale;
                        for projectile_index in 0..PROJECTILE_COUNT {
                            if (projectile_index + PROJECTILE_COUNT - gap_start) % PROJECTILE_COUNT
                                < 3
                            {
                                continue;
                            }
                            let angle = projectile_index as f64 * std::f64::consts::TAU
                                / PROJECTILE_COUNT as f64;
                            let origin = Position {
                                x: self.position.x + angle.cos() * 170.0,
                                y: self.position.y + angle.sin() * 170.0,
                            };
                            self.spawn_hostile_projectile_with_kind(
                                origin,
                                angle + std::f64::consts::PI,
                                85.0,
                                6.0,
                                projectile_damage,
                                3.3,
                                HostileProjectileKind::VoidOrb,
                            );
                        }
                    }
                    "Đầm Độc Vĩnh Cửu" => {
                        let pool_damage = damage * 0.35 * rules.damage_scale;
                        for _ in 0..3 {
                            let position = Position {
                                x: (self.position.x + self.next_random() * 220.0 - 110.0)
                                    .clamp(40.0, (self.world.width - 40.0).max(40.0)),
                                y: (self.position.y + self.next_random() * 220.0 - 110.0)
                                    .clamp(40.0, (self.world.height - 40.0).max(40.0)),
                            };
                            self.boss_hazards.push(BossHazard {
                                kind: BossHazardKind::ToxicPool,
                                position,
                                radius: 48.0,
                                warning_seconds: 0.8,
                                warning_duration_seconds: 0.8,
                                elapsed_seconds: 0.0,
                                remaining_seconds: 7.0,
                                damage: pool_damage,
                                tick_seconds: 0.0,
                                has_hit_player: false,
                            });
                        }
                    }
                    "Tia Hủy Diệt Quét Ngang" => {
                        // Source AIM is evaluated after the tier-6+ player pull.
                        let aim = (self.position.y - boss_position.y)
                            .atan2(self.position.x - boss_position.x);
                        self.boss_hazards.push(BossHazard {
                            kind: BossHazardKind::Beam {
                                angle_radians: aim - 0.85,
                                angular_speed: 0.7,
                            },
                            position: boss_position,
                            radius: 16.0 / 2.2,
                            warning_seconds: 1.0,
                            warning_duration_seconds: 1.0,
                            elapsed_seconds: 0.0,
                            remaining_seconds: 2.4,
                            damage: damage * 0.6 * rules.damage_scale,
                            tick_seconds: 0.0,
                            has_hit_player: false,
                        });
                    }
                    "Lời Nguyền Suy Kiệt" => apply_curse_after_base_cast = true,
                    "Gọi Hồn Quân Đoàn" => self.spawn_boss_minions(tier),
                    "Lưỡi Hái Quay Vòng" => {
                        // The tier-6+ player pull is complete before this AIM is sampled.
                        let aim = (self.position.y - boss_position.y)
                            .atan2(self.position.x - boss_position.x);
                        for index in -2..=2 {
                            let angle = aim + index as f64 * 0.28;
                            self.spawn_hostile_projectile_with_behavior(
                                boss_position,
                                angle,
                                210.0,
                                10.0,
                                damage * 0.9 * rules.damage_scale,
                                3.8,
                                HostileProjectileKind::BossSlash,
                                Some(1.9),
                            );
                        }
                    }
                    "Tường Đao" => {
                        let gap_center = 60.0 + self.next_random() * (self.world.width - 120.0);
                        let wall_damage = damage * 0.7 * rules.damage_scale;
                        for x_step in 0.. {
                            let x = 16.0 + x_step as f64 * 26.0;
                            if x >= self.world.width {
                                break;
                            }
                            if (x - gap_center).abs() < 42.0 {
                                continue;
                            }
                            self.spawn_hostile_projectile_with_kind(
                                Position { x, y: 90.0 },
                                std::f64::consts::FRAC_PI_2,
                                150.0,
                                7.0,
                                wall_damage,
                                5.0,
                                HostileProjectileKind::RedOrb,
                            );
                        }
                    }
                    "Xoắn Ốc" => {
                        if let Some(element) = rules
                            .mandatory_latest_skill
                            .element
                            .and_then(BossElement::from_source_name)
                        {
                            let count = (28 + (tier.saturating_sub(19) / 4) as usize).min(48);
                            let start_angle = self.next_random() * std::f64::consts::TAU;
                            for index in 0..count {
                                let angle = start_angle + index as f64 * 0.38;
                                let speed = 100.0 + index as f64 * 3.5;
                                self.spawn_element_hostile_projectile(
                                    boss_position,
                                    angle,
                                    speed,
                                    5.0,
                                    damage * 0.6 * rules.damage_scale,
                                    4.0,
                                    element,
                                );
                            }
                        }
                    }
                    "Long Tức" => {
                        if let Some(element) = rules
                            .mandatory_latest_skill
                            .element
                            .and_then(BossElement::from_source_name)
                        {
                            // AIM is evaluated after bossBlink and the tier-6+ player pull.
                            let angle_to_player = (self.position.y - boss_position.y)
                                .atan2(self.position.x - boss_position.x);
                            for speed in [130.0, 170.0, 210.0] {
                                for offset_index in -5..=5 {
                                    let angle =
                                        angle_to_player + offset_index as f64 * 0.065;
                                    self.spawn_element_hostile_projectile(
                                        boss_position,
                                        angle,
                                        speed,
                                        5.0,
                                        damage * 0.65 * rules.damage_scale,
                                        3.0,
                                        element,
                                    );
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        if tier >= 5 {
            let incoming = (self.combat.max_hp * 0.06).min(6.0 + tier as f64);
            let reduction = self.active_damage_reduction();
            let rolls = [self.next_random(), self.next_random(), self.next_random()];
            let result = hurt_player(
                &mut self.combat,
                incoming,
                0.0,
                reduction,
                rolls[0],
                rolls[1],
                rolls[2],
            );
            if matches!(
                result,
                DamageTaken::Survived { .. }
                    | DamageTaken::Revived { .. }
                    | DamageTaken::Defeated { .. }
            ) {
                self.damage_flash_remaining = 0.18;
            }
            if matches!(result, DamageTaken::Defeated { .. }) {
                self.state = RunState::Defeated;
            }
        }

        // bossCastNew runs after the base boss hit in the legacy runtime.
        if apply_curse_after_base_cast {
            self.apply_boss_curse();
        }
    }

    fn apply_boss_curse(&mut self) {
        self.curse_remaining = 8.0;
        self.vulnerability_remaining = 8.0;
        self.combat.vulnerable = true;
        self.curse_message_remaining = 1.0;
        self.curse_message_position = Position {
            x: self.position.x,
            y: self.position.y - 40.0,
        };

        for _ in 0..22 {
            let lifetime_seconds = 0.22 + self.next_random() * 0.33;
            let radius = 1.6 + self.next_random() * 2.4;
            let velocity_x = self.next_random() * 140.0 - 70.0;
            let velocity_y = self.next_random() * 140.0 - 70.0;
            self.curse_particles.push(BossCurseParticle {
                position: self.position,
                age_seconds: 0.0,
                lifetime_seconds,
                radius,
                velocity_x,
                velocity_y,
            });
        }
    }

    fn update_curse_visuals(&mut self, dt: f64) {
        self.curse_message_remaining = (self.curse_message_remaining - dt).max(0.0);
        self.element_text_remaining = (self.element_text_remaining - dt).max(0.0);
        self.burn_tick_flash_remaining = (self.burn_tick_flash_remaining - dt).max(0.0);
        for particle in &mut self.curse_particles {
            particle.age_seconds += dt;
            particle.position.x += particle.velocity_x * dt;
            particle.position.y += particle.velocity_y * dt;
        }
        self.curse_particles
            .retain(|particle| particle.age_seconds < particle.lifetime_seconds);
    }

    fn spawn_hostile_projectile(
        &mut self,
        origin: Position,
        angle: f64,
        speed: f64,
        radius: f64,
        damage: f64,
        lifetime: f64,
    ) {
        self.spawn_hostile_projectile_with_kind(
            origin,
            angle,
            speed,
            radius,
            damage,
            lifetime,
            HostileProjectileKind::Standard,
        );
    }

    fn spawn_hostile_projectile_with_kind(
        &mut self,
        origin: Position,
        angle: f64,
        speed: f64,
        radius: f64,
        damage: f64,
        lifetime: f64,
        kind: HostileProjectileKind,
    ) {
        self.spawn_hostile_projectile_with_behavior(
            origin, angle, speed, radius, damage, lifetime, kind, None,
        );
    }

    fn spawn_hostile_projectile_with_behavior(
        &mut self,
        origin: Position,
        angle: f64,
        speed: f64,
        radius: f64,
        damage: f64,
        lifetime: f64,
        kind: HostileProjectileKind,
        boomerang_seconds: Option<f64>,
    ) {
        self.hostile_projectiles.push(HostileProjectile {
            kind,
            position: origin,
            velocity_x: angle.cos() * speed,
            velocity_y: angle.sin() * speed,
            damage,
            radius,
            remaining_seconds: lifetime,
            boomerang_remaining: boomerang_seconds,
            element: None,
        });
    }

    fn spawn_element_hostile_projectile(
        &mut self,
        origin: Position,
        angle: f64,
        speed: f64,
        radius: f64,
        damage: f64,
        lifetime: f64,
        element: BossElement,
    ) {
        self.hostile_projectiles.push(HostileProjectile {
            kind: HostileProjectileKind::ElementOrb,
            position: origin,
            velocity_x: angle.cos() * speed,
            velocity_y: angle.sin() * speed,
            damage,
            radius,
            remaining_seconds: lifetime,
            boomerang_remaining: None,
            element: Some(element),
        });
    }

    fn apply_boss_element(&mut self, element: BossElement) {
        match element {
            BossElement::Hellfire => {
                self.burn_remaining = 4.0;
            }
            BossElement::Frost => {
                self.slow_remaining = self.slow_remaining.max(3.0);
            }
            BossElement::Lightning => {
                if self.progression.stage < 90
                    && self.time_stop_remaining <= 0.0
                    && self.stun_effect_cooldown_remaining <= 0.0
                {
                    self.time_stop_remaining = 0.7;
                    self.stun_effect_cooldown_remaining = 4.0;
                }
            }
            BossElement::Poison => {
                self.vulnerability_remaining = self.vulnerability_remaining.max(4.0);
                self.combat.vulnerable = true;
            }
            BossElement::Shadow => {
                self.curse_remaining = self.curse_remaining.max(4.0);
            }
            BossElement::Holy => {
                self.skill_disabled_remaining = self.skill_disabled_remaining.max(2.5);
            }
            BossElement::Void => {
                self.combat.mana = (self.combat.mana - 25.0).max(0.0);
            }
            BossElement::Blood => {
                self.burn_remaining = 6.0;
            }
        }

        if self.element_text_cooldown_remaining <= 0.0 {
            self.element_text = Some(element);
            self.element_text_position = Position {
                x: self.position.x,
                y: self.position.y - 48.0,
            };
            self.element_text_remaining = 0.7;
            self.element_text_cooldown_remaining = 0.7;
        }
    }

    fn update_elemental_statuses(&mut self, dt: f64) -> bool {
        let was_burning = self.burn_remaining > 0.0;
        if !was_burning {
            return false;
        }

        self.burn_remaining = (self.burn_remaining - dt).max(0.0);
        self.burn_tick_remaining -= dt;
        if self.burn_tick_remaining > 0.0 {
            return false;
        }
        self.burn_tick_remaining = 0.5;
        self.burn_tick_flash_remaining = 0.32;

        let reduction = self.active_damage_reduction();
        let burn_damage = self.combat.max_hp * 0.012;
        let rolls = [self.next_random(), self.next_random(), self.next_random()];
        let result = hurt_player(
            &mut self.combat,
            burn_damage,
            0.0,
            reduction,
            rolls[0],
            rolls[1],
            rolls[2],
        );
        if matches!(
            result,
            DamageTaken::Survived { .. }
                | DamageTaken::Revived { .. }
                | DamageTaken::Defeated { .. }
        ) {
            self.damage_flash_remaining = 0.18;
        }
        matches!(result, DamageTaken::Defeated { .. })
    }

    fn update_hostile_projectiles(&mut self, dt: f64) -> bool {
        let pending = std::mem::take(&mut self.hostile_projectiles);
        let mut in_flight = Vec::with_capacity(pending.len());
        for mut projectile in pending {
            let start = projectile.position;
            let mut turning_point = None;
            if let Some(reverse_after) = projectile.boomerang_remaining {
                if dt >= reverse_after {
                    let forward_seconds = reverse_after.max(0.0);
                    projectile.position.x += projectile.velocity_x * forward_seconds;
                    projectile.position.y += projectile.velocity_y * forward_seconds;
                    turning_point = Some(projectile.position);
                    projectile.velocity_x = -projectile.velocity_x;
                    projectile.velocity_y = -projectile.velocity_y;
                    projectile.boomerang_remaining = None;
                    let reverse_seconds = dt - forward_seconds;
                    projectile.position.x += projectile.velocity_x * reverse_seconds;
                    projectile.position.y += projectile.velocity_y * reverse_seconds;
                } else {
                    projectile.position.x += projectile.velocity_x * dt;
                    projectile.position.y += projectile.velocity_y * dt;
                    projectile.boomerang_remaining = Some(reverse_after - dt);
                }
            } else {
                projectile.position.x += projectile.velocity_x * dt;
                projectile.position.y += projectile.velocity_y * dt;
            }
            projectile.remaining_seconds -= dt;
            let end = projectile.position;
            let hit_radius = projectile.radius + 18.0;
            let intersects = if let Some(turn) = turning_point {
                point_segment_distance_squared(self.position, start, turn)
                    <= hit_radius * hit_radius
                    || point_segment_distance_squared(self.position, turn, end)
                        <= hit_radius * hit_radius
            } else {
                point_segment_distance_squared(self.position, start, end) <= hit_radius * hit_radius
            };
            if intersects {
                let reduction = self.active_damage_reduction();
                let rolls = [self.next_random(), self.next_random(), self.next_random()];
                let result = hurt_player(
                    &mut self.combat,
                    projectile.damage,
                    0.0,
                    reduction,
                    rolls[0],
                    rolls[1],
                    rolls[2],
                );
                if matches!(
                    result,
                    DamageTaken::Survived { .. }
                        | DamageTaken::Revived { .. }
                        | DamageTaken::Defeated { .. }
                ) {
                    self.damage_flash_remaining = 0.18;
                }
                if !self.combat.invulnerable && !matches!(result, DamageTaken::Revived { .. }) {
                    if let Some(element) = projectile.element {
                        self.apply_boss_element(element);
                    }
                }
                if matches!(result, DamageTaken::Defeated { .. }) {
                    self.hostile_projectiles = in_flight;
                    return true;
                }
            } else if projectile.remaining_seconds > 0.0 {
                in_flight.push(projectile);
            }
        }
        self.hostile_projectiles = in_flight;
        false
    }

    fn update_boss_hazards(&mut self, dt: f64) -> bool {
        let pending = std::mem::take(&mut self.boss_hazards);
        let mut active = Vec::with_capacity(pending.len());
        for mut hazard in pending {
            hazard.elapsed_seconds += dt;
            if hazard.warning_seconds > 0.0 {
                hazard.warning_seconds = (hazard.warning_seconds - dt).max(0.0);
                if hazard.warning_seconds > 0.0 {
                    active.push(hazard);
                    continue;
                }
            }

            hazard.remaining_seconds -= dt;
            hazard.tick_seconds -= dt;

            // The source gravity pool drags the player inward continuously;
            // ordinary toxic pools are damaging zones only.
            if hazard.kind == BossHazardKind::GravityPool {
                let pull_x = hazard.position.x - self.position.x;
                let pull_y = hazard.position.y - self.position.y;
                let pull_distance = pull_x.hypot(pull_y);
                if pull_distance < hazard.radius * 1.6 && pull_distance > f64::EPSILON {
                    self.position.x = (self.position.x + pull_x / pull_distance * 105.0 * dt)
                        .clamp(40.0, (self.world.width - 40.0).max(40.0));
                    self.position.y = (self.position.y + pull_y / pull_distance * 105.0 * dt)
                        .clamp(40.0, (self.world.height - 40.0).max(40.0));
                }
            }

            let dx = self.position.x - hazard.position.x;
            let dy = self.position.y - hazard.position.y;
            let player_inside = match hazard.kind {
                BossHazardKind::BoltVertical { length } => {
                    dx.abs() <= hazard.radius + 18.0 && dy.abs() <= length * 0.5 + 18.0
                }
                BossHazardKind::Beam {
                    angle_radians,
                    angular_speed,
                } => {
                    let active_seconds =
                        (hazard.elapsed_seconds - hazard.warning_duration_seconds).max(0.0);
                    let angle = angle_radians + angular_speed * active_seconds;
                    let forward = dx * angle.cos() + dy * angle.sin();
                    let perpendicular = (dx * angle.sin() - dy * angle.cos()).abs();
                    forward > 0.0 && perpendicular < 10.0 + 18.0 * 0.6
                }
                BossHazardKind::Blast | BossHazardKind::GravityPool | BossHazardKind::ToxicPool => {
                    dx * dx + dy * dy <= (hazard.radius + 18.0).powi(2)
                }
            };
            let should_hit = match hazard.kind {
                BossHazardKind::Blast | BossHazardKind::BoltVertical { .. } => {
                    !hazard.has_hit_player && player_inside
                }
                BossHazardKind::Beam { .. }
                | BossHazardKind::GravityPool
                | BossHazardKind::ToxicPool => hazard.tick_seconds <= 0.0 && player_inside,
            };

            if should_hit {
                let reduction = self.active_damage_reduction();
                let rolls = [self.next_random(), self.next_random(), self.next_random()];
                let result = hurt_player(
                    &mut self.combat,
                    hazard.damage,
                    0.0,
                    reduction,
                    rolls[0],
                    rolls[1],
                    rolls[2],
                );
                match hazard.kind {
                    BossHazardKind::Blast | BossHazardKind::BoltVertical { .. } => {
                        hazard.has_hit_player = true
                    }
                    BossHazardKind::Beam { .. } => hazard.tick_seconds = 0.2,
                    BossHazardKind::GravityPool | BossHazardKind::ToxicPool => {
                        hazard.tick_seconds = 0.4
                    }
                }
                if matches!(
                    result,
                    DamageTaken::Survived { .. }
                        | DamageTaken::Revived { .. }
                        | DamageTaken::Defeated { .. }
                ) {
                    self.damage_flash_remaining = 0.18;
                }
                if matches!(result, DamageTaken::Defeated { .. }) {
                    self.boss_hazards = active;
                    return true;
                }
            } else if hazard.tick_seconds <= 0.0 {
                match hazard.kind {
                    BossHazardKind::Beam { .. } => hazard.tick_seconds = 0.2,
                    BossHazardKind::GravityPool | BossHazardKind::ToxicPool => {
                        hazard.tick_seconds = 0.4
                    }
                    BossHazardKind::Blast | BossHazardKind::BoltVertical { .. } => {}
                }
            }

            if hazard.remaining_seconds > 0.0 {
                active.push(hazard);
            }
        }
        self.boss_hazards = active;
        false
    }

    pub fn advance_from_market(&mut self) -> bool {
        if self.state != RunState::Market {
            return false;
        }
        let hp = self.combat.hp.round().clamp(0.0, u32::MAX as f64) as u32;
        let max_hp = self.combat.max_hp.round().clamp(1.0, u32::MAX as f64) as u32;
        let Some(advance) = self.progression.advance_from_market(hp, max_hp) else {
            self.state = RunState::Victory;
            return false;
        };

        self.character.max_hp += f64::from(advance.max_hp_increase);
        self.combat.max_hp += f64::from(advance.max_hp_increase);
        self.combat.hp = (self.combat.hp + f64::from(advance.direct_heal)).min(self.combat.max_hp);
        self.combat.hp = (self.combat.hp + self.combat.max_hp * 0.25).min(self.combat.max_hp);
        self.state = RunState::Active;
        self.stage_clear_delay = 0.0;
        self.spawn_wave();
        self.sync_character_resources();
        true
    }

    pub fn restart(&mut self, viewport: [f32; 2], seed: u64) {
        *self = Self::new(self.character.class, viewport, seed);
    }

    pub fn health_fraction(&self) -> f32 {
        if self.combat.max_hp <= 0.0 {
            0.0
        } else {
            (self.combat.hp / self.combat.max_hp).clamp(0.0, 1.0) as f32
        }
    }

    pub fn mana_fraction(&self) -> f32 {
        if self.combat.max_mana <= 0.0 {
            0.0
        } else {
            (self.combat.mana / self.combat.max_mana).clamp(0.0, 1.0) as f32
        }
    }

    fn spawn_wave(&mut self) {
        self.enemies.clear();
        self.projectiles.clear();
        self.hostile_projectiles.clear();
        self.boss_hazards.clear();
        self.spawn_index = 0;
        let boss = StageProgress::is_boss_stage(self.progression.stage);
        if boss {
            self.shared_time_stop_cooldown = 0.0;
        }
        let mut hp_cap_fraction: Option<f64> = None;
        let count = if boss {
            1
        } else {
            3 + ((self.progression.stage.saturating_sub(1) / 4).min(3) as usize)
        };

        for index in 0..count {
            let rolls = SpawnRolls {
                angle: self.next_random(),
                distance: self.next_random(),
                elite: self.next_random(),
                last_attack: self.next_random() * 1000.0,
            };
            let (enemy, effects) = spawn_enemy(
                self.progression.stage,
                boss,
                index,
                None,
                self.position,
                self.world,
                self.world,
                rolls,
            );
            if let Some(cap) = effects.player_hp_cap_fraction {
                hp_cap_fraction = Some(cap);
            }
            self.enemies.push(RuntimeEnemy::from_model(enemy));
            self.spawn_index += 1;
        }

        if let Some(cap) = hp_cap_fraction {
            self.combat.hp = self.combat.hp.min(self.combat.max_hp * cap.clamp(0.0, 1.0));
            self.sync_character_resources();
        }
    }

    fn collect_defeated_enemies(&mut self) {
        let mut rewards = Vec::new();
        for enemy in &self.enemies {
            if enemy.combat.dead || enemy.combat.hp <= 0.0 {
                rewards.push(KillReward::for_enemy(
                    self.progression.stage,
                    enemy.model.is_boss,
                    1.0,
                ));
            }
        }
        if rewards.is_empty() {
            return;
        }

        let xp_multiplier = if self.character.class == ClassId::Slime {
            0.5
        } else {
            1.0
        };
        for reward in rewards {
            self.coins = self.coins.saturating_add(reward.gold);
            self.gems = self.gems.saturating_add(u64::from(reward.gems));
            self.level.gain_xp(f64::from(reward.xp), xp_multiplier);
            self.kills = self.kills.saturating_add(1);
        }
        if self.character.class == ClassId::Slime && self.level.level >= 50 {
            self.slime_predator_active = false;
        }
        self.enemies
            .retain(|enemy| !enemy.combat.dead && enemy.combat.hp > 0.0);
        self.skill_cooldowns
            .resize(self.available_skills().len(), 0.0);
    }

    fn finish_stage(&mut self) {
        if StageProgress::is_market_stage(self.progression.stage, false) {
            self.state = RunState::Market;
            return;
        }
        if self.progression.stage >= MAX_STAGES {
            self.state = RunState::Victory;
            return;
        }

        self.progression.stage += 1;
        self.combat.hp = (self.combat.hp + self.combat.max_hp * 0.25).min(self.combat.max_hp);
        self.spawn_wave();
    }

    fn sync_character_resources(&mut self) {
        self.character.hp = self.combat.hp;
        self.character.mana = self.combat.mana;
    }

    fn next_random(&mut self) -> f64 {
        // xorshift64*: deterministic and dependency-free for repeatable runs.
        let mut value = self.rng_state;
        value ^= value >> 12;
        value ^= value << 25;
        value ^= value >> 27;
        self.rng_state = value;
        let sample = value.wrapping_mul(0x2545_F491_4F6C_DD1D);
        (sample >> 11) as f64 / ((1_u64 << 53) as f64)
    }
}

fn skill_effect(class: ClassId, slot: usize) -> SkillEffect {
    match (class, slot) {
        (ClassId::Warrior, 0) => area(132.0, 1.7, 0.0, 0.0),
        (ClassId::Warrior, 1) => damage_boost(1.8, 7.0),
        (ClassId::Warrior, 2) => fortify(0.65, 5.0, 1.25, 0.12),

        (ClassId::Archer, 0) => projectile_burst(10, 0.85, 760.0),
        (ClassId::Archer, 1) => area(190.0, 1.8, 0.0, 0.0),
        (ClassId::Archer, 2) => area(230.0, 3.0, 0.0, 0.0),

        (ClassId::Mage, 0) => area(160.0, 1.5, 1.8, 58.0),
        (ClassId::Mage, 1) => area(188.0, 1.15, 2.5, 0.0),
        (ClassId::Mage, 2) => SkillEffect::Restore {
            hp_fraction: 1.0,
            mana_fraction: 1.0,
        },

        (ClassId::Hero, 0) => area(140.0, 1.8, 0.0, 0.0),
        (ClassId::Hero, 1) => damage_boost(1.55, 8.0),
        (ClassId::Hero, 2) => fortify(0.7, 5.0, 1.5, 0.15),

        (ClassId::Summoner, 0) => projectile_burst(6, 0.75, 520.0),
        (ClassId::Summoner, 1) => area(180.0, 1.65, 0.65, 0.0),
        (ClassId::Summoner, 2) => damage_boost(1.7, 9.0),

        (ClassId::Goon, 0) => projectile_burst(12, 0.72, 820.0),
        (ClassId::Goon, 1) => damage_boost(1.65, 7.0),
        (ClassId::Goon, 2) => area(210.0, 3.4, 0.0, 0.0),

        (ClassId::Slime, 0) => damage_boost(1.35, 10.0),
        (ClassId::Slime, 1) => area(156.0, 2.25, 0.0, 0.0),
        (ClassId::Slime, 2) => area(0.0, 0.0, 0.0, 0.0),

        (ClassId::Hakaishin, 0) => SkillEffect::HakaiAura,
        (ClassId::Hakaishin, 1) => SkillEffect::HakaiOrbs,
        (ClassId::Hakaishin, 2) => SkillEffect::HakaiSeeds,

        (ClassId::God, 0) => projectile_burst(16, 1.8, 980.0),
        (ClassId::God, 1) => area(320.0, 7.0, 2.0, 120.0),
        (ClassId::God, 2) => fortify(0.75, 8.0, 3.0, 1.0),
        (ClassId::God, _) => area(360.0, 9.0, 2.5, 80.0),
        (_, _) => area(140.0, 1.5, 0.0, 0.0),
    }
}

fn area(radius: f64, multiplier: f64, disable_seconds: f64, pull_distance: f64) -> SkillEffect {
    SkillEffect::AreaDamage {
        radius,
        multiplier,
        disable_seconds,
        pull_distance,
    }
}

fn projectile_burst(count: usize, multiplier: f64, speed: f64) -> SkillEffect {
    SkillEffect::ProjectileBurst {
        count,
        multiplier,
        speed,
    }
}

fn damage_boost(multiplier: f64, duration: f64) -> SkillEffect {
    SkillEffect::DamageBoost {
        multiplier,
        duration,
    }
}

fn fortify(
    reduction: f64,
    duration: f64,
    invulnerable_seconds: f64,
    heal_fraction: f64,
) -> SkillEffect {
    SkillEffect::Fortify {
        reduction,
        duration,
        invulnerable_seconds,
        heal_fraction,
    }
}

fn point_segment_distance_squared(point: Position, start: Position, end: Position) -> f64 {
    let segment_x = end.x - start.x;
    let segment_y = end.y - start.y;
    let length_squared = segment_x * segment_x + segment_y * segment_y;
    let projection = if length_squared <= f64::EPSILON {
        0.0
    } else {
        (((point.x - start.x) * segment_x + (point.y - start.y) * segment_y) / length_squared)
            .clamp(0.0, 1.0)
    };
    let closest_x = start.x + projection * segment_x;
    let closest_y = start.y + projection * segment_y;
    let dx = point.x - closest_x;
    let dy = point.y - closest_y;
    dx * dx + dy * dy
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(class: ClassId) -> GameSession {
        GameSession::new(class, [960.0, 540.0], 12345)
    }

    #[test]
    fn hakaishin_tp_aura_blinks_and_uses_shared_combat_aura_rules_for_twenty_seconds() {
        let mut game = session(ClassId::Hakaishin);
        for (index, enemy) in game.enemies.iter_mut().enumerate() {
            enemy.model.position = Position {
                x: 760.0 + index as f64 * 20.0,
                y: 300.0 + index as f64 * 15.0,
            };
            enemy.model.speed = 0.0;
        }
        let before = game.position;
        assert_eq!(game.use_skill(0), SkillUseResult::Used);
        assert!(game.hakai_aura_active());
        assert!(game.combat.hakaishin_aura_active);
        assert_ne!(game.position, before);

        let hp_before = game.combat.hp;
        let dodge = hurt_player(&mut game.combat, 100.0, 0.0, 0.0, 0.49, 0.9, 0.9);
        assert_eq!(dodge, DamageTaken::Dodged);
        let reduced = hurt_player(&mut game.combat, 100.0, 0.0, 0.0, 0.51, 0.9, 0.9);
        assert!(
            matches!(reduced, DamageTaken::Survived { damage } if (damage - 10.0).abs() < 1e-9)
        );
        assert!((game.combat.hp - (hp_before - 10.0)).abs() < 1e-9);

        game.update(19.9, FrameInput::default());
        assert!(game.hakai_aura_active());
        game.update(0.2, FrameInput::default());
        assert!(!game.hakai_aura_active());
        assert!(!game.combat.hakaishin_aura_active);
    }

    #[test]
    fn hakaishin_orbs_consume_mana_rotate_and_disappear_on_contact() {
        let mut game = session(ClassId::Hakaishin);
        game.combat.mana = game.combat.max_mana;
        assert_eq!(game.use_skill(1), SkillUseResult::Used);
        assert_eq!(game.hakai_orbs().len(), 15);
        assert!(game.combat.mana.abs() < 1e-9);

        game.update(0.1, FrameInput::default());
        let old_position = game.hakai_orbs()[0].position;
        let target = &mut game.enemies[0];
        target.model.position = old_position;
        target.model.speed = 0.0;
        target.combat.hp = 1_000.0;
        target.combat.max_hp = 1_000.0;
        target.model.hp = 1_000;
        game.update(0.016, FrameInput::default());
        assert!(game.enemies.len() < 3 || game.kills > 0);
        assert!(game.hakai_orbs().len() < 15);
        assert_ne!(
            game.hakai_orbs().first().map(|orb| orb.position),
            Some(old_position)
        );
    }

    #[test]
    fn hakaishin_seed_pulses_fall_for_036_seconds_then_damage_all_live_enemies() {
        let mut game = session(ClassId::Hakaishin);
        for (index, enemy) in game.enemies.iter_mut().enumerate() {
            enemy.model.position = Position {
                x: 800.0 + index as f64 * 12.0,
                y: 380.0 + index as f64 * 8.0,
            };
            enemy.model.speed = 0.0;
            enemy.combat.hp = 10_000.0;
            enemy.combat.max_hp = 10_000.0;
            enemy.model.hp = 10_000;
        }
        assert_eq!(game.use_skill(2), SkillUseResult::Used);
        assert!((game.hakai_seed_remaining() - 20.0).abs() < 1e-9);
        game.update(0.016, FrameInput::default());
        let before = game.enemies[0].combat.hp;
        assert!(game.enemies[0].hakai_seed_fall_progress().is_some());
        game.update(0.2, FrameInput::default());
        assert!(game.enemies[0].combat.hp >= before);
        game.update(0.2, FrameInput::default());
        assert!(game.enemies[0].combat.hp < before);
        assert!(game.hakai_seed_remaining() > 19.0);
    }

    #[test]
    fn slime_passive_regenerates_ten_percent_hp_and_ignores_physical_contact() {
        let mut game = session(ClassId::Slime);
        game.combat.hp = 30.0;
        for enemy in &mut game.enemies {
            enemy.model.speed = 0.0;
            enemy.model.position = Position {
                x: game.position.x + 250.0,
                y: game.position.y + 160.0,
            };
        }
        let enemy = &mut game.enemies[0];
        enemy.model.position = Position {
            x: game.position.x + enemy.model.radius + 5.0,
            y: game.position.y,
        };
        enemy.attack_cooldown = 0.0;

        game.update(1.0, FrameInput::default());
        assert!((game.combat.hp - 38.0).abs() < 1e-9);
    }

    #[test]
    fn slime_predator_unlocks_at_level_ten_drains_mana_and_absorbs_one_enemy() {
        let mut game = session(ClassId::Slime);
        game.level = LevelProgress::new(10, 0.0);
        game.skill_cooldowns
            .resize(game.available_skills().len(), 0.0);
        game.combat.mana = game.combat.max_mana;

        for (index, enemy) in game.enemies.iter_mut().enumerate() {
            enemy.model.position = Position {
                x: game.position.x
                    + if index == 0 {
                        90.0
                    } else {
                        250.0 + index as f64 * 30.0
                    },
                y: game.position.y + 170.0,
            };
            enemy.model.speed = 0.0;
            enemy.combat.hp = 10_000.0;
            enemy.combat.max_hp = 10_000.0;
            enemy.model.hp = 10_000;
        }
        game.enemies[0].model.position.y = game.position.y;

        assert_eq!(game.available_skills()[1].name, "Kẻ Săn Mồi");
        assert_eq!(game.use_skill(1), SkillUseResult::Used);
        assert!(game.slime_predator_active());
        assert!((game.combat.mana - game.combat.max_mana * 0.70).abs() < 1e-9);
        game.update(0.6, FrameInput::default());
        assert_eq!(game.slime_absorbed_form_count(), 1);
        // Base regeneration is 6 Mana/s while Predator drains 4% max Mana/s.
        assert!((game.combat.mana - 84.72).abs() < 1e-6);

        let mana_before_disable = game.combat.mana;
        assert_eq!(game.use_skill(1), SkillUseResult::Used);
        assert!(!game.slime_predator_active());
        assert!((game.combat.mana - mana_before_disable).abs() < 1e-9);
    }

    #[test]
    fn slime_transformation_consumes_one_form_and_boosts_damage_for_ten_seconds() {
        let mut game = session(ClassId::Slime);
        game.level = LevelProgress::new(10, 0.0);
        game.skill_cooldowns
            .resize(game.available_skills().len(), 0.0);
        game.combat.mana = game.combat.max_mana;

        for (index, enemy) in game.enemies.iter_mut().enumerate() {
            enemy.model.position = Position {
                x: game.position.x
                    + match index {
                        0 => 90.0,
                        1 => 105.0,
                        _ => 260.0 + index as f64 * 30.0,
                    },
                y: game.position.y,
            };
            enemy.model.speed = 0.0;
            enemy.combat.hp = 10_000.0;
            enemy.combat.max_hp = 10_000.0;
            enemy.model.hp = 10_000;
        }
        game.enemies[0].model.name = "Hình Thái Thử Nghiệm";

        assert_eq!(game.use_skill(1), SkillUseResult::Used);
        game.update(0.1, FrameInput::default());
        game.update(0.5, FrameInput::default());
        assert_eq!(game.slime_absorbed_form_count(), 2);

        assert_eq!(game.use_skill(1), SkillUseResult::Used);
        assert!(!game.slime_predator_active());
        assert_eq!(game.available_skills().last().unwrap().name, "Hóa Hình");

        let base_damage = game.current_attack_damage();
        let transform_slot = game.available_skills().len() - 1;
        assert_eq!(game.use_skill(transform_slot), SkillUseResult::Used);
        assert_eq!(
            game.slime_active_form().map(|form| form.name),
            Some("Hình Thái Thử Nghiệm")
        );
        assert_eq!(game.slime_absorbed_form_count(), 1);
        assert!((game.current_attack_damage() - base_damage * 1.5).abs() < 1e-9);
        assert!((game.slime_form_remaining() - 10.0).abs() < 1e-9);
        assert!(!game
            .available_skills()
            .iter()
            .any(|skill| skill.name == "Hóa Hình"));

        game.update(9.9, FrameInput::default());
        assert!(game.slime_active_form().is_some());
        game.update(0.2, FrameInput::default());
        assert!(game.slime_active_form().is_none());
        assert_eq!(game.available_skills().last().unwrap().name, "Hóa Hình");
        assert_eq!(game.slime_absorbed_form_count(), 1);
        assert!((game.current_attack_damage() - base_damage).abs() < 1e-9);
    }

    #[test]
    fn slime_level_fifty_replaces_predator_with_beelzebuth_and_pulls_enemies() {
        let mut game = session(ClassId::Slime);
        game.level = LevelProgress::new(50, 0.0);
        game.skill_cooldowns
            .resize(game.available_skills().len(), 0.0);
        game.combat.mana = game.combat.max_mana;

        for (index, enemy) in game.enemies.iter_mut().enumerate() {
            enemy.model.position = Position {
                x: game.position.x + 180.0 + index as f64 * 50.0,
                y: game.position.y + 100.0,
            };
            enemy.model.speed = 0.0;
            enemy.combat.hp = 10_000.0;
            enemy.combat.max_hp = 10_000.0;
            enemy.model.hp = 10_000;
        }
        let before_x = game.enemies[0].model.position.x;
        assert_eq!(game.available_skills()[1].name, "Beelzebuth");
        assert_eq!(game.use_skill(1), SkillUseResult::Used);
        assert!(game.slime_beelzebuth_active());
        assert!(!game.slime_predator_active());

        game.update(0.1, FrameInput::default());
        assert!(game.enemies[0].model.position.x < before_x);
    }

    #[test]
    fn starting_session_uses_class_stats_and_spawns_a_wave() {
        let game = session(ClassId::Warrior);
        assert_eq!(game.character.class, ClassId::Warrior);
        assert_eq!(game.combat.max_hp, 150.0);
        assert_eq!(game.progression.stage, 1);
        assert_eq!(game.enemies.len(), 3);
        assert_eq!(game.state, RunState::Active);
    }

    #[test]
    fn new_player_starts_facing_down_like_the_legacy_game() {
        let game = session(ClassId::Archer);
        assert_eq!(game.facing, Position { x: 0.0, y: 1.0 });
    }

    #[test]
    fn player_facing_tracks_meaningful_movement_and_persists_while_idle() {
        let mut game = session(ClassId::Archer);
        game.update(0.1, FrameInput::new(false, [0.05, 0.0]));
        assert_eq!(game.facing, Position { x: 0.0, y: 1.0 });

        game.update(0.1, FrameInput::new(false, [-1.0, 0.0]));
        assert_eq!(game.facing, Position { x: -1.0, y: 0.0 });

        game.update(0.1, FrameInput::default());
        assert_eq!(game.facing, Position { x: -1.0, y: 0.0 });
    }

    #[test]
    fn player_damage_flash_matches_legacy_duration_and_expires() {
        let mut game = session(ClassId::Archer);
        let enemy = &mut game.enemies[0];
        enemy.model.position = Position {
            x: game.position.x + enemy.model.radius + 5.0,
            y: game.position.y,
        };
        enemy.attack_cooldown = 0.0;
        let hp_before = game.combat.hp;

        game.update(0.01, FrameInput::default());
        assert!(game.combat.hp < hp_before);
        assert!(game.damage_flash_active());

        game.update(0.19, FrameInput::default());
        assert!(!game.damage_flash_active());
    }

    #[test]
    fn movement_uses_character_speed_and_respects_world_bounds() {
        let mut game = session(ClassId::Archer);
        let initial_x = game.position.x;
        game.update(0.5, FrameInput::new(false, [1.0, 0.0]));
        assert!((game.position.x - initial_x - 85.0).abs() < 1e-6);

        game.update(20.0, FrameInput::new(false, [1.0, 1.0]));
        assert!(game.position.x <= game.world.width - 24.0);
        assert!(game.position.y <= game.world.height - 24.0);
    }

    #[test]
    fn automatic_attack_kills_enemy_and_grants_rewards_and_xp() {
        let mut game = session(ClassId::Warrior);
        let mut enemy = game.enemies.remove(0);
        enemy.model.position = Position {
            x: game.position.x + 30.0,
            y: game.position.y,
        };
        enemy.combat.hp = 1.0;
        enemy.combat.max_hp = 1.0;
        enemy.model.hp = 1;
        enemy.attack_cooldown = 100.0;
        game.enemies.clear();
        game.enemies.push(enemy);

        game.update(0.016, FrameInput::default());
        assert_eq!(game.kills, 1);
        assert!(game.coins >= 30);
        assert_eq!(game.gems, 1);
        assert_eq!(game.level.xp, 18.0);
        assert!(game.enemies.is_empty());
    }

    #[test]
    fn ranged_classes_launch_projectiles_that_damage_on_collision() {
        let mut game = session(ClassId::Archer);
        let mut enemy = game.enemies.remove(0);
        enemy.model.position = Position {
            x: game.position.x + 110.0,
            y: game.position.y,
        };
        enemy.attack_cooldown = 100.0;
        let starting_hp = enemy.combat.hp;
        game.enemies.clear();
        game.enemies.push(enemy);

        game.update(0.01, FrameInput::default());
        assert_eq!(game.projectiles.len(), 1);
        assert_eq!(game.enemies[0].combat.hp, starting_hp);

        game.update(0.25, FrameInput::default());
        assert!(game.projectiles.is_empty());
        assert!(game.enemies[0].combat.hp < starting_hp);
    }

    #[test]
    fn melee_classes_keep_instant_contact_attacks() {
        let mut game = session(ClassId::Warrior);
        let mut enemy = game.enemies.remove(0);
        enemy.model.position = Position {
            x: game.position.x + 30.0,
            y: game.position.y - 10.0,
        };
        enemy.combat.hp = 1000.0;
        enemy.combat.max_hp = 1000.0;
        enemy.model.hp = 1000;
        enemy.attack_cooldown = 100.0;
        game.enemies.clear();
        game.enemies.push(enemy);

        game.update(0.016, FrameInput::default());
        assert!(game.enemies[0].combat.hp < 1000.0);
        assert!(game.projectiles.is_empty());
        assert!(game.facing.x > 0.0 && game.facing.y < 0.0);
    }

    #[test]
    fn projectile_swept_collision_detects_a_fast_segment_crossing() {
        let point = Position { x: 50.0, y: 8.0 };
        let start = Position { x: 0.0, y: 0.0 };
        let end = Position { x: 100.0, y: 0.0 };
        assert!(point_segment_distance_squared(point, start, end) <= 64.0);
    }

    #[test]
    fn active_skill_checks_slot_mana_and_cooldown_before_casting() {
        let mut game = session(ClassId::Goon);
        let before = game.combat.mana;
        assert_eq!(game.use_skill(0), SkillUseResult::Used);
        assert_eq!(game.combat.mana, before - 20.0);
        assert!(game.skill_cooldown_remaining(0).unwrap() > 9.9);
        assert_eq!(game.use_skill(0), SkillUseResult::OnCooldown);

        game.skill_cooldowns[1] = 0.0;
        game.combat.mana = 5.0;
        assert_eq!(game.use_skill(1), SkillUseResult::InsufficientMana);
        assert_eq!(game.combat.mana, 5.0);
    }

    #[test]
    fn area_skill_hits_nearby_enemies_and_disables_non_boss_targets() {
        let mut game = session(ClassId::Mage);
        game.enemies.truncate(2);
        game.enemies[0].model.position = Position {
            x: game.position.x + 40.0,
            y: game.position.y,
        };
        game.enemies[1].model.position = Position {
            x: game.position.x + 520.0,
            y: game.position.y,
        };
        let near_hp = game.enemies[0].combat.hp;
        let far_hp = game.enemies[1].combat.hp;

        assert_eq!(game.use_skill(0), SkillUseResult::Used);
        assert!(game.enemies[0].combat.hp < near_hp);
        assert!(game.enemies[0].disabled_seconds > 0.0);
        assert_eq!(game.enemies[1].combat.hp, far_hp);
    }

    #[test]
    fn projectile_burst_creates_a_radial_pattern_and_expires_after_travel() {
        let mut game = session(ClassId::Archer);
        assert_eq!(game.use_skill(0), SkillUseResult::Used);
        assert_eq!(game.projectiles.len(), 10);
        let first = &game.projectiles[0];
        let opposite = &game.projectiles[5];
        assert!((first.velocity_x + opposite.velocity_x).abs() < 1e-6);
        assert!((first.velocity_y + opposite.velocity_y).abs() < 1e-6);
    }

    #[test]
    fn defensive_skill_provides_timed_invulnerability_then_expires() {
        let mut game = session(ClassId::Warrior);
        assert_eq!(game.use_skill(2), SkillUseResult::Used);
        assert!(game.combat.invulnerable);
        game.update(1.5, FrameInput::default());
        assert!(!game.combat.invulnerable);
    }

    #[test]
    fn locked_slime_ability_slots_are_not_exposed_before_level_ten() {
        let mut game = session(ClassId::Slime);
        assert_eq!(game.available_skills().len(), 1);
        assert_eq!(game.use_skill(1), SkillUseResult::InvalidSlot);
        assert_eq!(game.use_skill(2), SkillUseResult::InvalidSlot);
    }

    #[test]
    fn temporary_invulnerability_does_not_prevent_player_movement() {
        let mut game = session(ClassId::Warrior);
        let initial = game.position;
        assert_eq!(game.use_skill(2), SkillUseResult::Used);
        assert!(game.combat.invulnerable);
        game.update(0.1, FrameInput::new(false, [1.0, 0.0]));
        assert!(game.position.x > initial.x);
        assert!(game.combat.invulnerable);
    }

    #[test]
    fn boss_spawn_applies_hp_cap_and_initializes_its_skill_cadence() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 10;
        game.combat.hp = game.combat.max_hp;
        game.spawn_wave();
        assert_eq!(game.combat.hp, game.combat.max_hp * 0.5);
        assert_eq!(game.enemies.len(), 1);
        assert!(game.enemies[0].model.is_boss);
        assert_eq!(game.enemies[0].boss_skill_cooldown, 4.0);
        assert_eq!(game.enemies[0].model.teleport_timer, Some(15.0));
    }

    #[test]
    fn boss_cast_emits_a_fan_of_hostile_projectiles() {
        let mut game = session(ClassId::Archer);
        game.progression.stage = 10;
        game.spawn_wave();
        game.enemies[0].boss_skill_cooldown = 0.0;
        game.enemies[0].attack_cooldown = 100.0;
        game.enemies[0].ranged_attack_cooldown = 100.0;
        game.update(0.016, FrameInput::default());
        assert_eq!(game.hostile_projectiles.len(), 6);
    }

    #[test]
    fn tier_nine_boss_cast_spawns_three_hell_judgment_blast_warnings() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 90;
        game.spawn_wave();
        assert_eq!(game.enemies.len(), 1);
        assert_eq!(game.enemies[0].model.boss_tier, 9);

        game.cast_boss_skill(0);

        let blasts: Vec<_> = game
            .boss_hazards
            .iter()
            .filter(|hazard| hazard.kind == BossHazardKind::Blast)
            .collect();
        assert_eq!(blasts.len(), 3);
        assert_eq!(blasts[0].position.x, game.position.x);
        assert_eq!(blasts[0].position.y, game.position.y);
        for blast in blasts {
            assert_eq!(blast.radius, 52.0);
            assert_eq!(blast.warning_seconds, 1.1);
            assert_eq!(blast.warning_duration_seconds, 1.1);
            assert_eq!(blast.remaining_seconds, 0.25);
            assert!(blast.damage > 0.0);
            assert!(!blast.has_hit_player);
        }
    }

    #[test]
    fn tier_ten_boss_cast_spawns_vertical_lightning_lanes_and_hits_by_x_axis() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 100;
        game.spawn_wave();
        assert_eq!(game.enemies[0].model.boss_tier, 10);

        game.cast_boss_skill(0);

        let bolts: Vec<_> = game
            .boss_hazards
            .iter()
            .filter(|hazard| matches!(hazard.kind, BossHazardKind::BoltVertical { .. }))
            .collect();
        assert_eq!(bolts.len(), 3);
        assert_eq!(bolts[0].position.x, game.position.x);
        for bolt in &bolts {
            assert_eq!(bolt.radius, 22.0);
            assert_eq!(bolt.warning_seconds, 1.0);
            assert_eq!(bolt.warning_duration_seconds, 1.0);
            assert_eq!(bolt.remaining_seconds, 0.25);
            assert!(matches!(
                bolt.kind,
                BossHazardKind::BoltVertical { length } if (length - game.world.height).abs() < 1e-9
            ));
        }

        let hp_before = game.combat.hp;
        game.update_boss_hazards(1.0);
        assert!(game.combat.hp < hp_before);
        assert!(game.boss_hazards.is_empty());
    }

    #[test]
    fn tier_eleven_death_ring_spawns_nineteen_pink_orbs_with_a_three_slot_gap() {
        const RING_SLOTS: usize = 22;
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 110;
        game.spawn_wave();
        assert_eq!(game.enemies[0].model.boss_tier, 11);

        let boss_damage = game.enemies[0].model.damage as f64;
        let scale = super::super::boss::cast_rules(11).unwrap().damage_scale;
        game.cast_boss_skill(0);
        // Tier 6+ pulls the player toward the boss before bossCastNew runs.
        let player = game.position;

        let orbs: Vec<_> = game
            .hostile_projectiles
            .iter()
            .filter(|shot| shot.kind == HostileProjectileKind::VoidOrb)
            .collect();
        assert_eq!(orbs.len(), 19);

        let mut occupied = [false; RING_SLOTS];
        for orb in &orbs {
            let dx = orb.position.x - player.x;
            let dy = orb.position.y - player.y;
            let distance = dx.hypot(dy);
            assert!((distance - 170.0).abs() < 1e-8);
            let angle = dy.atan2(dx).rem_euclid(std::f64::consts::TAU);
            let slot =
                ((angle / std::f64::consts::TAU * RING_SLOTS as f64).round() as usize) % RING_SLOTS;
            occupied[slot] = true;

            let speed = orb.velocity_x.hypot(orb.velocity_y);
            assert!((speed - 85.0).abs() < 1e-8);
            let toward_player = orb.velocity_x * (player.x - orb.position.x)
                + orb.velocity_y * (player.y - orb.position.y);
            assert!(toward_player > 0.0);
            assert_eq!(orb.radius, 6.0);
            assert!((orb.damage - boss_damage * 0.7 * scale).abs() < 1e-8);
            assert!((orb.remaining_seconds - 3.3).abs() < 1e-8);
        }

        let missing = occupied.iter().filter(|occupied| !**occupied).count();
        assert_eq!(missing, 3);
        assert!((0..RING_SLOTS)
            .any(|start| (0..3).all(|offset| !occupied[(start + offset) % RING_SLOTS])));
    }

    #[test]
    fn tier_twelve_boss_cast_spawns_three_non_gravity_toxic_pools() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 120;
        game.spawn_wave();
        assert_eq!(game.enemies[0].model.boss_tier, 12);

        let boss_damage = game.enemies[0].model.damage as f64;
        let scale = super::super::boss::cast_rules(12).unwrap().damage_scale;
        game.cast_boss_skill(0);
        let player = game.position;

        let pools: Vec<_> = game
            .boss_hazards
            .iter()
            .filter(|hazard| hazard.kind == BossHazardKind::ToxicPool)
            .collect();
        assert_eq!(pools.len(), 3);
        for pool in pools {
            assert!((pool.position.x - player.x).abs() <= 110.0);
            assert!((pool.position.y - player.y).abs() <= 110.0);
            assert_eq!(pool.radius, 48.0);
            assert_eq!(pool.warning_seconds, 0.8);
            assert_eq!(pool.warning_duration_seconds, 0.8);
            assert_eq!(pool.remaining_seconds, 7.0);
            assert!((pool.damage - boss_damage * 0.35 * scale).abs() < 1e-8);
            assert_eq!(pool.tick_seconds, 0.0);
            assert!(!pool.has_hit_player);
        }
    }

    #[test]
    fn toxic_pool_damages_on_a_point_four_second_tick_without_pulling() {
        let mut game = session(ClassId::Warrior);
        game.enemies.clear();
        let position_before = game.position;
        game.boss_hazards.push(BossHazard {
            kind: BossHazardKind::ToxicPool,
            position: game.position,
            radius: 48.0,
            warning_seconds: 0.0,
            warning_duration_seconds: 0.8,
            elapsed_seconds: 0.8,
            remaining_seconds: 7.0,
            damage: 20.0,
            tick_seconds: 0.0,
            has_hit_player: false,
        });
        let hp_before = game.combat.hp;

        game.update_boss_hazards(0.01);
        let hp_after_first_tick = game.combat.hp;
        assert!(hp_after_first_tick < hp_before);
        assert_eq!(game.position, position_before);
        assert_eq!(game.boss_hazards.len(), 1);

        game.update_boss_hazards(0.20);
        assert_eq!(game.combat.hp, hp_after_first_tick);

        game.update_boss_hazards(0.21);
        assert!(game.combat.hp < hp_after_first_tick);
        assert_eq!(game.position, position_before);
    }

    #[test]
    fn tier_thirteen_boss_cast_creates_a_rotating_beam_from_the_boss() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 130;
        game.spawn_wave();
        assert_eq!(game.enemies[0].model.boss_tier, 13);

        let boss_damage = game.enemies[0].model.damage as f64;
        let scale = super::super::boss::cast_rules(13).unwrap().damage_scale;
        game.cast_boss_skill(0);

        let beams: Vec<_> = game
            .boss_hazards
            .iter()
            .filter(|hazard| matches!(hazard.kind, BossHazardKind::Beam { .. }))
            .collect();
        assert_eq!(beams.len(), 1);
        let beam = beams[0];
        let expected_aim =
            (game.position.y - beam.position.y).atan2(game.position.x - beam.position.x) - 0.85;
        assert!(matches!(
            beam.kind,
            BossHazardKind::Beam {
                angle_radians,
                angular_speed
            } if (angle_radians - expected_aim).abs() < 1e-8
                && (angular_speed - 0.7).abs() < 1e-8
        ));
        assert_eq!(beam.warning_seconds, 1.0);
        assert_eq!(beam.warning_duration_seconds, 1.0);
        assert_eq!(beam.remaining_seconds, 2.4);
        assert_eq!(beam.radius, 16.0 / 2.2);
        assert!((beam.damage - boss_damage * 0.6 * scale).abs() < 1e-8);
    }

    #[test]
    fn rotating_beam_hits_only_forward_and_repeats_damage_every_point_two_seconds() {
        let mut game = session(ClassId::Warrior);
        game.enemies.clear();
        game.boss_hazards.push(BossHazard {
            kind: BossHazardKind::Beam {
                angle_radians: 0.0,
                angular_speed: 0.7,
            },
            position: Position {
                x: game.position.x - 100.0,
                y: game.position.y,
            },
            radius: 16.0 / 2.2,
            warning_seconds: 0.0,
            warning_duration_seconds: 1.0,
            elapsed_seconds: 1.0,
            remaining_seconds: 2.4,
            damage: 20.0,
            tick_seconds: 0.0,
            has_hit_player: false,
        });
        let position_before = game.position;
        let hp_before = game.combat.hp;

        game.update_boss_hazards(0.01);
        let hp_after_first_tick = game.combat.hp;
        assert!(hp_after_first_tick < hp_before);
        assert_eq!(game.position, position_before);

        game.update_boss_hazards(0.10);
        assert_eq!(game.combat.hp, hp_after_first_tick);

        game.update_boss_hazards(0.11);
        assert!(game.combat.hp < hp_after_first_tick);
        assert_eq!(game.position, position_before);

        let mut behind = session(ClassId::Warrior);
        behind.enemies.clear();
        behind.boss_hazards.push(BossHazard {
            kind: BossHazardKind::Beam {
                angle_radians: 0.0,
                angular_speed: 0.7,
            },
            position: Position {
                x: behind.position.x + 100.0,
                y: behind.position.y,
            },
            radius: 16.0 / 2.2,
            warning_seconds: 0.0,
            warning_duration_seconds: 1.0,
            elapsed_seconds: 1.0,
            remaining_seconds: 2.4,
            damage: 20.0,
            tick_seconds: 0.0,
            has_hit_player: false,
        });
        let behind_hp = behind.combat.hp;
        behind.update_boss_hazards(0.01);
        assert_eq!(behind.combat.hp, behind_hp);
    }

    #[test]
    fn tier_fifteen_boss_cast_summons_two_regular_enemies() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 150;
        game.spawn_wave();
        assert_eq!(game.enemies.len(), 1);
        assert_eq!(game.enemies[0].model.boss_tier, 15);

        game.cast_boss_skill(0);

        let minions: Vec<_> = game
            .enemies
            .iter()
            .filter(|enemy| !enemy.model.is_boss && !enemy.combat.dead)
            .collect();
        assert_eq!(minions.len(), 2);
        for minion in minions {
            assert!(super::super::enemy::EnemyKind::NORMAL_ORDER.contains(&minion.model.kind));
            assert!(minion.model.hp > 0);
            assert!(minion.model.speed > 0.0);
        }
    }

    #[test]
    fn boss_legion_call_never_exceeds_six_living_regular_minions() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 150;
        game.spawn_wave();

        for index in 0..5 {
            let rolls = SpawnRolls {
                angle: 0.1 * index as f64,
                distance: 0.5,
                elite: 0.99,
                last_attack: 0.5,
            };
            let (model, _) = spawn_enemy(
                game.progression.stage,
                false,
                index,
                None,
                game.position,
                game.world,
                game.world,
                rolls,
            );
            game.enemies.push(RuntimeEnemy::from_model(model));
        }
        assert_eq!(
            game.enemies
                .iter()
                .filter(|enemy| !enemy.model.is_boss && !enemy.combat.dead)
                .count(),
            5
        );

        game.spawn_boss_minions(15);
        let alive_minions = game
            .enemies
            .iter()
            .filter(|enemy| !enemy.model.is_boss && !enemy.combat.dead)
            .count();
        assert_eq!(alive_minions, 6);
    }

    #[test]
    fn tier_nineteen_spiral_cast_emits_twenty_eight_hellfire_element_orbs() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 190;
        game.spawn_wave();
        assert_eq!(game.enemies[0].model.boss_tier, 19);

        let boss_damage = game.enemies[0].model.damage as f64;
        let scale = super::super::boss::cast_rules(19).unwrap().damage_scale;
        game.cast_boss_skill(0);
        // cast_boss_skill runs boss_blink before sampling its projectile origin.
        let boss_position = game.enemies[0].model.position;

        let spiral: Vec<_> = game
            .hostile_projectiles
            .iter()
            .filter(|shot| shot.kind == HostileProjectileKind::ElementOrb)
            .collect();
        assert_eq!(spiral.len(), 28);

        let initial_angle = spiral[0].velocity_y.atan2(spiral[0].velocity_x);
        for (index, shot) in spiral.iter().enumerate() {
            let speed = shot.velocity_x.hypot(shot.velocity_y);
            assert!((speed - (100.0 + index as f64 * 3.5)).abs() < 1e-8);
            assert!((shot.position.x - boss_position.x).abs() < 1e-8);
            assert!((shot.position.y - boss_position.y).abs() < 1e-8);
            let angle = shot.velocity_y.atan2(shot.velocity_x);
            let expected = index as f64 * 0.38;
            let offset = (angle - initial_angle - expected + std::f64::consts::PI)
                .rem_euclid(std::f64::consts::TAU)
                - std::f64::consts::PI;
            assert!(offset.abs() < 1e-8);
            assert_eq!(shot.radius, 5.0);
            assert!((shot.damage - boss_damage * 0.6 * scale).abs() < 1e-8);
            assert_eq!(shot.remaining_seconds, 4.0);
            assert_eq!(shot.element, Some(BossElement::Hellfire));
        }
    }

    #[test]
    fn tier_twenty_long_breath_emits_three_source_aimed_frost_fans() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 200;
        game.spawn_wave();
        assert_eq!(game.enemies[0].model.boss_tier, 20);

        let boss_damage = game.enemies[0].model.damage as f64;
        let scale = super::super::boss::cast_rules(20).unwrap().damage_scale;
        game.cast_boss_skill(0);
        let boss_position = game.enemies[0].model.position;
        let aim = (game.position.y - boss_position.y).atan2(game.position.x - boss_position.x);

        let fan: Vec<_> = game
            .hostile_projectiles
            .iter()
            .filter(|shot| shot.kind == HostileProjectileKind::ElementOrb)
            .collect();
        assert_eq!(fan.len(), 33);

        for (speed_group, speed) in [130.0, 170.0, 210.0].into_iter().enumerate() {
            for offset_index in -5..=5 {
                let index = speed_group * 11 + (offset_index + 5) as usize;
                let shot = fan[index];
                assert!((shot.velocity_x.hypot(shot.velocity_y) - speed).abs() < 1e-8);
                assert!((shot.position.x - boss_position.x).abs() < 1e-8);
                assert!((shot.position.y - boss_position.y).abs() < 1e-8);

                let angle = shot.velocity_y.atan2(shot.velocity_x);
                let offset = (angle - aim - offset_index as f64 * 0.065
                    + std::f64::consts::PI)
                    .rem_euclid(std::f64::consts::TAU)
                    - std::f64::consts::PI;
                assert!(offset.abs() < 1e-8);
                assert_eq!(shot.radius, 5.0);
                assert!((shot.damage - boss_damage * 0.65 * scale).abs() < 1e-8);
                assert_eq!(shot.remaining_seconds, 3.0);
                assert_eq!(shot.element, Some(BossElement::Frost));
            }
        }
    }

    #[test]
    fn frost_projectile_applies_three_second_slow_on_hit() {
        let mut game = session(ClassId::Warrior);
        game.enemies.clear();
        game.spawn_element_hostile_projectile(
            game.position,
            0.0,
            0.0,
            5.0,
            1.0,
            3.0,
            BossElement::Frost,
        );
        game.update_hostile_projectiles(0.016);
        assert_eq!(game.slow_remaining_seconds(), 3.0);
        assert_eq!(
            game.element_text_visual().map(|(_, element, _)| element),
            Some(BossElement::Frost)
        );
    }

    #[test]
    fn elemental_projectile_applies_burn_only_when_player_is_not_invulnerable() {
        let mut vulnerable = session(ClassId::Warrior);
        vulnerable.enemies.clear();
        vulnerable.spawn_element_hostile_projectile(
            vulnerable.position,
            0.0,
            0.0,
            5.0,
            1.0,
            4.0,
            BossElement::Hellfire,
        );
        let hp_before = vulnerable.combat.hp;
        vulnerable.update_hostile_projectiles(0.016);
        assert!(vulnerable.combat.hp < hp_before);
        assert_eq!(vulnerable.burn_remaining_seconds(), 4.0);
        assert_eq!(
            vulnerable
                .element_text_visual()
                .map(|(_, element, _)| element),
            Some(BossElement::Hellfire)
        );

        let mut protected = session(ClassId::Warrior);
        protected.enemies.clear();
        protected.combat.invulnerable = true;
        protected.spawn_element_hostile_projectile(
            protected.position,
            0.0,
            0.0,
            5.0,
            1.0,
            4.0,
            BossElement::Hellfire,
        );
        protected.update_hostile_projectiles(0.016);
        assert_eq!(protected.burn_remaining_seconds(), 0.0);
        assert!(protected.element_text_visual().is_none());
    }

    #[test]
    fn hellfire_burn_ticks_for_one_point_two_percent_max_hp_every_half_second() {
        let mut game = session(ClassId::Warrior);
        let max_hp = game.combat.max_hp;
        game.apply_boss_element(BossElement::Hellfire);

        let hp_before_first_tick = game.combat.hp;
        assert!(!game.update_elemental_statuses(0.016));
        assert!((hp_before_first_tick - game.combat.hp - max_hp * 0.012).abs() < 1e-8);
        assert!(game.burn_tick_visual().is_some());

        let hp_before_second_tick = game.combat.hp;
        assert!(!game.update_elemental_statuses(0.49));
        assert_eq!(game.combat.hp, hp_before_second_tick);
        assert!(!game.update_elemental_statuses(0.02));
        assert!((hp_before_second_tick - game.combat.hp - max_hp * 0.012).abs() < 1e-8);
    }

    #[test]
    fn burn_reapplication_preserves_the_existing_half_second_tick_phase() {
        let mut game = session(ClassId::Warrior);
        game.apply_boss_element(BossElement::Hellfire);
        assert!(!game.update_elemental_statuses(0.016));
        assert!(!game.update_elemental_statuses(0.20));
        let tick_remaining = game.burn_tick_remaining;
        assert!((tick_remaining - 0.3).abs() < 1e-8);

        game.apply_boss_element(BossElement::Blood);
        assert_eq!(game.burn_remaining_seconds(), 6.0);
        assert!((game.burn_tick_remaining - tick_remaining).abs() < 1e-8);

        let hp_before = game.combat.hp;
        assert!(!game.update_elemental_statuses(0.29));
        assert_eq!(game.combat.hp, hp_before);
        assert!(!game.update_elemental_statuses(0.02));
        assert!((hp_before - game.combat.hp - game.combat.max_hp * 0.012).abs() < 1e-8);
    }

    #[test]
    fn all_eight_boss_elements_apply_their_source_status_or_resource_effect() {
        let mut frost = session(ClassId::Warrior);
        frost.apply_boss_element(BossElement::Frost);
        assert_eq!(frost.slow_remaining_seconds(), 3.0);

        let mut lightning = session(ClassId::Warrior);
        lightning.apply_boss_element(BossElement::Lightning);
        assert_eq!(lightning.time_stop_remaining(), 0.7);
        assert_eq!(lightning.stun_effect_cooldown_remaining, 4.0);

        let mut poison = session(ClassId::Warrior);
        poison.apply_boss_element(BossElement::Poison);
        assert_eq!(poison.vulnerability_remaining_seconds(), 4.0);
        assert!(poison.combat.vulnerable);

        let mut shadow = session(ClassId::Warrior);
        shadow.apply_boss_element(BossElement::Shadow);
        assert_eq!(shadow.curse_remaining_seconds(), 4.0);

        let mut holy = session(ClassId::Warrior);
        holy.apply_boss_element(BossElement::Holy);
        assert_eq!(holy.skill_disabled_remaining, 2.5);

        let mut void = session(ClassId::Warrior);
        let mana_before = void.combat.mana;
        void.apply_boss_element(BossElement::Void);
        assert_eq!(void.combat.mana, (mana_before - 25.0).max(0.0));

        let mut blood = session(ClassId::Warrior);
        blood.apply_boss_element(BossElement::Blood);
        assert_eq!(blood.burn_remaining_seconds(), 6.0);
    }

    #[test]
    fn tier_seventeen_sword_wall_spawns_a_vertical_row_with_one_safe_gap() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 170;
        game.spawn_wave();
        assert_eq!(game.enemies[0].model.boss_tier, 17);

        let boss_damage = game.enemies[0].model.damage as f64;
        let scale = super::super::boss::cast_rules(17).unwrap().damage_scale;
        game.cast_boss_skill(0);

        let wall: Vec<_> = game
            .hostile_projectiles
            .iter()
            .filter(|shot| shot.kind == HostileProjectileKind::RedOrb)
            .collect();
        let slot_count = ((game.world.width - 16.0) / 26.0).ceil() as usize;
        let mut occupied = vec![false; slot_count];
        for shot in &wall {
            let index = ((shot.position.x - 16.0) / 26.0).round() as usize;
            assert!(index < occupied.len());
            occupied[index] = true;
            assert!((shot.position.x - (16.0 + index as f64 * 26.0)).abs() < 1e-8);
            assert_eq!(shot.position.y, 90.0);
            assert!(shot.velocity_x.abs() < 1e-8);
            assert!((shot.velocity_y - 150.0).abs() < 1e-8);
            assert_eq!(shot.radius, 7.0);
            assert!((shot.damage - boss_damage * 0.7 * scale).abs() < 1e-8);
            assert_eq!(shot.remaining_seconds, 5.0);
            assert_eq!(shot.boomerang_remaining, None);
        }

        let missing: Vec<_> = occupied
            .iter()
            .enumerate()
            .filter_map(|(index, present)| (!present).then_some(index))
            .collect();
        assert!((3..=4).contains(&missing.len()));
        assert_eq!(wall.len() + missing.len(), slot_count);
        assert!(missing.windows(2).all(|pair| pair[1] == pair[0] + 1));
    }

    #[test]
    fn tier_seventeen_wall_orbs_fall_down_at_source_speed() {
        let mut game = session(ClassId::Warrior);
        game.enemies.clear();
        game.spawn_hostile_projectile_with_kind(
            Position { x: 200.0, y: 90.0 },
            std::f64::consts::FRAC_PI_2,
            150.0,
            7.0,
            12.0,
            5.0,
            HostileProjectileKind::RedOrb,
        );

        game.update_hostile_projectiles(0.5);

        assert_eq!(game.hostile_projectiles.len(), 1);
        assert!((game.hostile_projectiles[0].position.y - 165.0).abs() < 1e-8);
        assert!(game.hostile_projectiles[0].velocity_x.abs() < 1e-8);
        assert!((game.hostile_projectiles[0].velocity_y - 150.0).abs() < 1e-8);
    }

    #[test]
    fn tier_sixteen_boss_cast_emits_five_source_aimed_boss_slashes() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 160;
        game.spawn_wave();
        assert_eq!(game.enemies[0].model.boss_tier, 16);

        let boss_damage = game.enemies[0].model.damage as f64;
        let scale = super::super::boss::cast_rules(16).unwrap().damage_scale;
        game.cast_boss_skill(0);

        let slashes: Vec<_> = game
            .hostile_projectiles
            .iter()
            .filter(|shot| shot.kind == HostileProjectileKind::BossSlash)
            .collect();
        assert_eq!(slashes.len(), 5);

        let origin = slashes[0].position;
        let aim = (game.position.y - origin.y).atan2(game.position.x - origin.x);
        let expected_offsets = [-0.56, -0.28, 0.0, 0.28, 0.56];
        for (slash, expected_offset) in slashes.iter().zip(expected_offsets) {
            assert_eq!(slash.position.x, origin.x);
            assert_eq!(slash.position.y, origin.y);
            let speed = slash.velocity_x.hypot(slash.velocity_y);
            assert!((speed - 210.0).abs() < 1e-8);
            let angle = slash.velocity_y.atan2(slash.velocity_x);
            let offset = (angle - aim + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
                - std::f64::consts::PI;
            assert!((offset - expected_offset).abs() < 1e-8);
            assert_eq!(slash.radius, 10.0);
            assert!((slash.damage - boss_damage * 0.9 * scale).abs() < 1e-8);
            assert!((slash.remaining_seconds - 3.8).abs() < 1e-8);
            assert_eq!(slash.boomerang_remaining, Some(1.9));
        }
    }

    #[test]
    fn boss_slash_reverses_velocity_after_one_point_nine_seconds() {
        let mut game = session(ClassId::Warrior);
        game.enemies.clear();
        game.spawn_hostile_projectile_with_behavior(
            Position { x: 60.0, y: 100.0 },
            0.0,
            20.0,
            10.0,
            12.0,
            3.8,
            HostileProjectileKind::BossSlash,
            Some(1.9),
        );
        assert!(game.hostile_projectiles[0].velocity_x > 0.0);

        game.update_hostile_projectiles(1.89);
        assert!(game.hostile_projectiles[0].velocity_x > 0.0);
        assert!(game.hostile_projectiles[0]
            .boomerang_remaining
            .is_some_and(|remaining| remaining > 0.0));

        game.update_hostile_projectiles(0.02);
        assert!(game.hostile_projectiles[0].velocity_x < 0.0);
        assert_eq!(game.hostile_projectiles[0].boomerang_remaining, None);
        assert!((game.hostile_projectiles[0].position.x - 97.8).abs() < 1e-8);
    }

    #[test]
    fn tier_fourteen_curse_sets_eight_second_statuses_and_emits_twenty_two_particles() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 140;
        game.spawn_wave();
        assert_eq!(game.enemies[0].model.boss_tier, 14);

        game.cast_boss_skill(0);

        assert_eq!(game.curse_remaining_seconds(), 8.0);
        assert_eq!(game.vulnerability_remaining_seconds(), 8.0);
        assert!(game.combat.vulnerable);
        assert_eq!(game.curse_particles().len(), 22);
        assert!(game.curse_text_visual().is_some());
        for particle in game.curse_particles() {
            assert!((0.22..=0.55).contains(&particle.lifetime_seconds));
            assert!((1.6..=4.0).contains(&particle.radius));
            assert!(particle.velocity_x.abs() <= 70.0);
            assert!(particle.velocity_y.abs() <= 70.0);
        }
    }

    #[test]
    fn tier_fourteen_curse_increases_incoming_damage_and_reduces_outgoing_damage() {
        let mut normal = session(ClassId::Warrior);
        let mut cursed = session(ClassId::Warrior);
        normal.progression.stage = 140;
        cursed.progression.stage = 140;
        normal.spawn_wave();
        cursed.spawn_wave();

        let normal_damage = normal.apply_enemy_damage(0, 100.0, 0.99).damage;
        cursed.cast_boss_skill(0);
        let cursed_damage = cursed.apply_enemy_damage(0, 100.0, 0.99).damage;
        assert!((cursed_damage - normal_damage * 0.8).abs() < 1e-8);

        let hp_before = cursed.combat.hp;
        let result = hurt_player(&mut cursed.combat, 40.0, 0.0, 0.0, 0.99, 0.99, 0.99);
        assert!(matches!(
            result,
            DamageTaken::Survived { damage } if (damage - 50.0).abs() < 1e-8
        ));
        assert!((hp_before - cursed.combat.hp - 50.0).abs() < 1e-8);
    }

    #[test]
    fn tier_fourteen_curse_visuals_and_statuses_expire_on_their_own_timers() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 140;
        game.spawn_wave();
        game.cast_boss_skill(0);

        game.update_curse_visuals(0.56);
        assert!(game.curse_particles().is_empty());
        assert!(game.curse_text_visual().is_some());
        game.update_curse_visuals(0.45);
        assert!(game.curse_text_visual().is_none());

        game.update_ability_timers(7.99);
        assert!(game.combat.vulnerable);
        assert!(game.curse_remaining_seconds() > 0.0);
        game.update_ability_timers(0.02);
        assert!(!game.combat.vulnerable);
        assert_eq!(game.curse_remaining_seconds(), 0.0);
        assert_eq!(game.vulnerability_remaining_seconds(), 0.0);
        assert!(game.curse_text_visual().is_none());
    }

    #[test]
    fn hell_judgment_blast_hits_once_when_its_warning_expires() {
        let mut game = session(ClassId::Warrior);
        game.boss_hazards.push(BossHazard {
            kind: BossHazardKind::Blast,
            position: game.position,
            radius: 52.0,
            warning_seconds: 1.1,
            warning_duration_seconds: 1.1,
            elapsed_seconds: 0.0,
            remaining_seconds: 0.25,
            damage: 40.0,
            tick_seconds: 0.0,
            has_hit_player: false,
        });
        let hp_before = game.combat.hp;

        game.update_boss_hazards(1.1);
        let hp_after_impact = game.combat.hp;
        assert!(hp_after_impact < hp_before);
        assert!(game.boss_hazards.is_empty());

        game.update_boss_hazards(0.5);
        assert_eq!(game.combat.hp, hp_after_impact);
    }

    #[test]
    fn boss_fires_a_separate_ranged_basic_attack_inside_its_attack_radius() {
        let mut game = session(ClassId::Archer);
        game.progression.stage = 10;
        game.spawn_wave();
        let boss = &mut game.enemies[0];
        boss.model.position = Position {
            x: game.position.x + 300.0,
            y: game.position.y,
        };
        boss.attack_cooldown = 100.0;
        boss.boss_skill_cooldown = 100.0;
        boss.ranged_attack_cooldown = 0.0;

        game.update(0.016, FrameInput::default());
        assert_eq!(game.hostile_projectiles.len(), 1);
        assert!(game.hostile_projectiles[0].velocity_x < 0.0);
        assert!(game.enemies[0].ranged_attack_cooldown > 0.0);
    }

    #[test]
    fn hostile_projectile_uses_swept_collision_and_can_defeat_player() {
        let mut game = session(ClassId::Warrior);
        game.enemies.clear();
        game.hostile_projectiles.push(HostileProjectile {
            kind: HostileProjectileKind::Standard,
            position: Position {
                x: game.position.x - 30.0,
                y: game.position.y,
            },
            velocity_x: 300.0,
            velocity_y: 0.0,
            damage: 1_000.0,
            radius: 8.0,
            remaining_seconds: 1.0,
            boomerang_remaining: None,
            element: None,
        });
        game.update(0.1, FrameInput::default());
        assert_eq!(game.state, RunState::Defeated);
        assert!(game.damage_flash_active());
    }

    #[test]
    fn boss_time_stop_suspends_movement_and_skill_disable_blocks_casting() {
        let mut game = session(ClassId::Warrior);
        game.time_stop_remaining = 1.0;
        let initial = game.position;
        game.update(0.1, FrameInput::new(false, [1.0, 0.0]));
        assert_eq!(game.position, initial);
        game.time_stop_remaining = 0.0;
        game.skill_disabled_remaining = 2.0;
        assert_eq!(game.use_skill(0), SkillUseResult::SkillLocked);
    }

    #[test]
    fn boss_teleport_blinks_toward_player_and_hazard_warns_before_damage() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 70;
        game.spawn_wave();
        game.enemies[0].model.position = Position {
            x: game.position.x - 340.0,
            y: game.position.y,
        };
        game.enemies[0].model.teleport_timer = Some(0.0);
        game.enemies[0].model.time_stop_timer = Some(100.0);
        game.enemies[0].model.black_hole_timer = Some(0.0);
        game.enemies[0].boss_skill_cooldown = 100.0;
        game.enemies[0].attack_cooldown = 100.0;
        game.enemies[0].ranged_attack_cooldown = 100.0;

        game.update(0.01, FrameInput::default());
        let boss = &game.enemies[0];
        let distance = ((boss.model.position.x - game.position.x).powi(2)
            + (boss.model.position.y - game.position.y).powi(2))
        .sqrt();
        assert!(distance <= 260.0);
        assert_eq!(boss.model.teleport_timer, Some(15.0));
        assert_eq!(game.boss_hazards.len(), 1);
        assert!(game.boss_hazards[0].warning_seconds > 0.0);
        let hp_before = game.combat.hp;

        game.update(0.85, FrameInput::default());
        assert!(game.combat.hp < hp_before);
    }

    #[test]
    fn stage_nine_transitions_to_market_then_market_advances_to_boss_stage() {
        let mut game = session(ClassId::Warrior);
        game.progression.stage = 9;
        game.finish_stage();
        assert_eq!(game.state, RunState::Market);
        assert!(game.advance_from_market());
        assert_eq!(game.progression.stage, 10);
        assert_eq!(game.enemies.len(), 1);
        assert!(game.enemies[0].model.is_boss);
        assert_eq!(game.state, RunState::Active);
    }

    #[test]
    fn boss_wave_is_single_boss_and_regular_stages_have_multiple_enemies() {
        let mut game = session(ClassId::Mage);
        game.progression.stage = 10;
        game.spawn_wave();
        assert_eq!(game.enemies.len(), 1);
        assert!(game.enemies[0].model.is_boss);

        game.progression.stage = 11;
        game.spawn_wave();
        assert!(game.enemies.len() >= 3);
        assert!(game.enemies.iter().all(|enemy| !enemy.model.is_boss));
    }

    #[test]
    fn defeated_or_market_sessions_do_not_continue_combat_ticks() {
        let mut game = session(ClassId::Warrior);
        let position = game.position;
        game.state = RunState::Market;
        game.update(1.0, FrameInput::new(false, [1.0, 0.0]));
        assert_eq!(game.position, position);
    }
}
