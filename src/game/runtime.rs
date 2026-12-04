//! Live single-player runtime that connects the existing domain rules.
//!
//! This is the first playable vertical slice: movement, enemy spawning and pursuit,
//! automatic attacks, incoming damage, rewards, XP and stage transitions. Boss
//! special casts, active abilities, drops as inventory items and market UI are
//! deliberately left for the next migration checkpoints.

use super::{
    character::{Character, ClassId},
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

#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeEnemy {
    pub model: Enemy,
    pub combat: EnemyCombatState,
    pub attack_cooldown: f64,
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
}

impl Projectile {
    pub fn remaining_seconds(&self) -> f64 {
        self.remaining_seconds.max(0.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameSession {
    pub character: Character,
    pub combat: PlayerCombatState,
    pub position: Position,
    pub progression: StageProgress,
    pub level: LevelProgress,
    pub coins: u64,
    pub gems: u64,
    pub kills: u64,
    pub enemies: Vec<RuntimeEnemy>,
    pub projectiles: Vec<Projectile>,
    pub state: RunState,
    world: WorldBounds,
    player_attack_cooldown: f64,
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
            progression: StageProgress::default(),
            level: LevelProgress::default(),
            coins: 0,
            gems: 0,
            kills: 0,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            state: RunState::Active,
            world,
            player_attack_cooldown: 0.0,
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

        self.position.x = (self.position.x
            + f64::from(input.movement[0]) * self.character.move_speed * dt)
            .clamp(24.0, (self.world.width - 24.0).max(24.0));
        self.position.y = (self.position.y
            + f64::from(input.movement[1]) * self.character.move_speed * dt)
            .clamp(
                90.0_f64.min(self.world.height - 24.0),
                (self.world.height - 24.0).max(24.0),
            );

        self.combat.mana =
            (self.combat.mana + self.character.mana_regen * dt).min(self.combat.max_mana);
        self.player_attack_cooldown = (self.player_attack_cooldown - dt).max(0.0);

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

            let dx = player_position.x - enemy.model.position.x;
            let dy = player_position.y - enemy.model.position.y;
            let distance = (dx * dx + dy * dy).sqrt();
            let contact_distance = enemy.model.radius + 20.0;

            if distance > contact_distance && distance > f64::EPSILON {
                let travel = (enemy.model.speed * dt).min(distance - contact_distance);
                enemy.model.position.x += dx / distance * travel;
                enemy.model.position.y += dy / distance * travel;
            } else {
                enemy.attack_cooldown -= dt;
                if enemy.attack_cooldown <= 0.0 {
                    let rolls = attack_rolls[index];
                    let incoming = enemy.model.damage as f64 * enemy.model.damage_out_multiplier;
                    let result = hurt_player(
                        &mut self.combat,
                        incoming,
                        0.0,
                        0.0,
                        rolls[0],
                        rolls[1],
                        rolls[2],
                    );
                    enemy.attack_cooldown = (enemy.model.attack_rate_ms / 1000.0).max(0.2);
                    defeated_player |= matches!(result, DamageTaken::Defeated { .. });
                }
            }
        }

        if defeated_player {
            self.state = RunState::Defeated;
            self.sync_character_resources();
            return;
        }

        if self.update_projectiles(dt) {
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
                    let result = self.apply_enemy_damage(target_index, self.character.damage, critical_roll);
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
                self.player_attack_cooldown = (self.character.attack_rate_ms / 1000.0).max(0.05);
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

    fn apply_enemy_damage(
        &mut self,
        target_index: usize,
        amount: f64,
        critical_roll: f64,
    ) -> super::combat::DamageResult {
        let result = {
            let enemy = &mut self.enemies[target_index];
            let result = damage_enemy(
                &mut self.combat,
                &mut enemy.combat,
                amount,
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
        matches!(
            hurt_player(
                &mut self.combat,
                damage,
                0.0,
                0.0,
                rolls[0],
                rolls[1],
                rolls[2],
            ),
            DamageTaken::Defeated { .. }
        )
    }

    fn launch_projectile(&mut self, target_index: usize, critical_roll: f64) {
        let target = &self.enemies[target_index].model.position;
        let dx = target.x - self.position.x;
        let dy = target.y - self.position.y;
        let distance = (dx * dx + dy * dy).sqrt();
        if distance <= f64::EPSILON {
            let result = self.apply_enemy_damage(
                target_index,
                self.character.damage,
                critical_roll,
            );
            if result.reflected_damage > 0.0 && self.apply_reflected_damage(result.reflected_damage) {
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
        let spawn_offset = 18.0;
        let lifetime = ((self.character.range + self.enemies[target_index].model.radius)
            / speed
            + 0.35)
            .clamp(0.3, 3.0);
        self.projectiles.push(Projectile {
            position: Position {
                x: self.position.x + direction_x * spawn_offset,
                y: self.position.y + direction_y * spawn_offset,
            },
            velocity_x: direction_x * speed,
            velocity_y: direction_y * speed,
            damage: self.character.damage,
            critical_roll,
            radius: 6.0,
            remaining_seconds: lifetime,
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
        self.spawn_index = 0;
        let boss = StageProgress::is_boss_stage(self.progression.stage);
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
            let (enemy, _) = spawn_enemy(
                self.progression.stage,
                boss,
                index,
                None,
                self.position,
                self.world,
                self.world,
                rolls,
            );
            self.enemies.push(RuntimeEnemy::from_model(enemy));
            self.spawn_index += 1;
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

        for reward in rewards {
            self.coins = self.coins.saturating_add(reward.gold);
            self.gems = self.gems.saturating_add(u64::from(reward.gems));
            self.level.gain_xp(f64::from(reward.xp), 1.0);
            self.kills = self.kills.saturating_add(1);
        }
        self.enemies
            .retain(|enemy| !enemy.combat.dead && enemy.combat.hp > 0.0);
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

fn point_segment_distance_squared(point: Position, start: Position, end: Position) -> f64 {
    let segment_x = end.x - start.x;
    let segment_y = end.y - start.y;
    let length_squared = segment_x * segment_x + segment_y * segment_y;
    let projection = if length_squared <= f64::EPSILON {
        0.0
    } else {
        (((point.x - start.x) * segment_x + (point.y - start.y) * segment_y)
            / length_squared)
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
    fn starting_session_uses_class_stats_and_spawns_a_wave() {
        let game = session(ClassId::Warrior);
        assert_eq!(game.character.class, ClassId::Warrior);
        assert_eq!(game.combat.max_hp, 150.0);
        assert_eq!(game.progression.stage, 1);
        assert_eq!(game.enemies.len(), 3);
        assert_eq!(game.state, RunState::Active);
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
            y: game.position.y,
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
    }

    #[test]
    fn projectile_swept_collision_detects_a_fast_segment_crossing() {
        let point = Position { x: 50.0, y: 8.0 };
        let start = Position { x: 0.0, y: 0.0 };
        let end = Position { x: 100.0, y: 0.0 };
        assert!(point_segment_distance_squared(point, start, end) <= 64.0);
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
