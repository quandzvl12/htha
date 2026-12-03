//! Enemy base profiles and stage scaling transcribed from spawnEnemy.
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Duc,
    TayHung,
    DinhHanh,
    Quan,
    Duy,
    Tam,
    Nghia,
    Thanh,
}

impl EnemyKind {
    pub const NORMAL_ORDER: [Self; 7] = [
        Self::Duc,
        Self::TayHung,
        Self::Quan,
        Self::Duy,
        Self::Tam,
        Self::Nghia,
        Self::Thanh,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Duc => "duc",
            Self::TayHung => "tayhung",
            Self::DinhHanh => "dinhhanh",
            Self::Quan => "quan",
            Self::Duy => "duy",
            Self::Tam => "tam",
            Self::Nghia => "nghia",
            Self::Thanh => "thanh",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnemyProfile {
    pub kind: EnemyKind,
    pub name: &'static str,
    pub radius: f64,
    pub hp: f64,
    pub speed: f64,
    pub damage: f64,
    pub attack_rate_ms: f64,
    pub color: &'static str,
    pub is_profile_boss: bool,
}

pub const ENEMY_PROFILES: [EnemyProfile; 8] = [
    EnemyProfile {
        kind: EnemyKind::Duc,
        name: "Đức",
        radius: 15.0,
        hp: 38.0,
        speed: 48.0,
        damage: 7.0,
        attack_rate_ms: 1700.0,
        color: "#e9dfd2",
        is_profile_boss: false,
    },
    EnemyProfile {
        kind: EnemyKind::TayHung,
        name: "Tày Hùng",
        radius: 23.0,
        hp: 118.0,
        speed: 32.0,
        damage: 15.0,
        attack_rate_ms: 2100.0,
        color: "#d49d50",
        is_profile_boss: false,
    },
    EnemyProfile {
        kind: EnemyKind::DinhHanh,
        name: "Dinh Hanh",
        radius: 35.0,
        hp: 520.0,
        speed: 25.0,
        damage: 28.0,
        attack_rate_ms: 1250.0,
        color: "#66717d",
        is_profile_boss: true,
    },
    EnemyProfile {
        kind: EnemyKind::Quan,
        name: "Quân",
        radius: 17.0,
        hp: 68.0,
        speed: 58.0,
        damage: 10.0,
        attack_rate_ms: 1450.0,
        color: "#744b8d",
        is_profile_boss: false,
    },
    EnemyProfile {
        kind: EnemyKind::Duy,
        name: "Duy",
        radius: 21.0,
        hp: 104.0,
        speed: 40.0,
        damage: 13.0,
        attack_rate_ms: 1850.0,
        color: "#71a94e",
        is_profile_boss: false,
    },
    EnemyProfile {
        kind: EnemyKind::Tam,
        name: "Tâm",
        radius: 22.0,
        hp: 135.0,
        speed: 34.0,
        damage: 14.0,
        attack_rate_ms: 2100.0,
        color: "#4e82aa",
        is_profile_boss: false,
    },
    EnemyProfile {
        kind: EnemyKind::Nghia,
        name: "Nghĩa",
        radius: 20.0,
        hp: 108.0,
        speed: 39.0,
        damage: 12.0,
        attack_rate_ms: 1900.0,
        color: "#6d9e4c",
        is_profile_boss: false,
    },
    EnemyProfile {
        kind: EnemyKind::Thanh,
        name: "Thành",
        radius: 24.0,
        hp: 160.0,
        speed: 30.0,
        damage: 18.0,
        attack_rate_ms: 2200.0,
        color: "#8b9298",
        is_profile_boss: false,
    },
];

pub const ENEMY_HP_A: f64 = 0.1244;
pub const ENEMY_HP_B: f64 = 1.2144;
pub const ENEMY_DAMAGE_A: f64 = 0.2093;
pub const ENEMY_DAMAGE_B: f64 = 1.4806;
pub const BOSS_HP_A: f64 = 7.75;
pub const BOSS_HP_B: f64 = -0.811;
pub const BOSS_DAMAGE_A: f64 = 4.199;
pub const BOSS_DAMAGE_B: f64 = -0.364;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldBounds {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnRolls {
    pub angle: f64,
    pub distance: f64,
    pub elite: f64,
    pub last_attack: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub name: &'static str,
    pub position: Position,
    pub radius: f64,
    pub hp: u64,
    pub max_hp: u64,
    pub speed: f64,
    pub damage: u64,
    pub attack_rate_ms: f64,
    pub color: &'static str,
    pub is_boss: bool,
    pub hidden_boss: bool,
    pub boss_tier: u32,
    pub damage_taken_multiplier: f64,
    pub damage_out_multiplier: f64,
    pub elite: bool,
    pub freeze_resist: bool,
    pub bad_effect_resist: bool,
    pub reflect: bool,
    pub lifesteal: f64,
    pub teleport_timer: Option<f64>,
    pub time_stop_timer: Option<f64>,
    pub black_hole_timer: Option<f64>,
    pub last_attack: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnEffects {
    pub player_hp_cap_fraction: Option<f64>,
    pub darken_stage: bool,
    pub elite_appeared: bool,
}

fn profile(kind: EnemyKind) -> &'static EnemyProfile {
    ENEMY_PROFILES
        .iter()
        .find(|profile| profile.kind == kind)
        .expect("every enemy kind has a profile")
}

fn unit_roll(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 0.999_999_999)
    } else {
        0.0
    }
}

fn clamp(value: f64, minimum: f64, maximum: f64) -> f64 {
    value.max(minimum).min(maximum)
}

/// Ports the selection and scaling branch of spawnEnemy.
/// boss=true means the named Dinh Hanh boss; forced_hidden_kind is the
/// alternative hidden Tày Hùng/Thành boss path with distinct multipliers.
pub fn spawn_enemy(
    stage: u32,
    boss: bool,
    index: usize,
    forced_hidden_kind: Option<EnemyKind>,
    player: Position,
    screen: WorldBounds,
    world: WorldBounds,
    rolls: SpawnRolls,
) -> (Enemy, SpawnEffects) {
    let stage = stage.max(1);
    let hidden_boss = !boss && forced_hidden_kind.is_some();
    let kind = if boss {
        EnemyKind::DinhHanh
    } else if let Some(hidden_kind) = forced_hidden_kind {
        hidden_kind
    } else {
        EnemyKind::NORMAL_ORDER[(index + stage as usize - 1) % EnemyKind::NORMAL_ORDER.len()]
    };
    let base = profile(kind);
    let is_boss = boss || hidden_boss;
    let boss_tier = if is_boss { stage.div_ceil(10) } else { 0 };

    let difficulty = 1.0 + (stage as f64).powf(0.72);
    let hp_scale = (ENEMY_HP_A * (stage as f64).powf(ENEMY_HP_B)).max(1.0);
    let damage_scale = (ENEMY_DAMAGE_A * (stage as f64).powf(ENEMY_DAMAGE_B)).max(1.0);
    let boss_hp_scale = if boss {
        (BOSS_HP_A * (stage as f64).powf(BOSS_HP_B)).max(0.0001)
    } else {
        1.0
    };
    let boss_damage_scale = if boss {
        (BOSS_DAMAGE_A * (stage as f64).powf(BOSS_DAMAGE_B)).max(0.0001)
    } else {
        1.0
    };

    let hp_type_multiplier = if is_boss {
        if boss {
            1.0 + boss_tier as f64 * 0.28
        } else {
            2.4
        }
    } else {
        1.0
    };
    let damage_type_multiplier = if is_boss {
        if boss {
            1.0 + boss_tier as f64 * 0.06
        } else {
            1.2
        }
    } else {
        1.0
    };

    let mut hp = (base.hp * difficulty * hp_scale * boss_hp_scale * hp_type_multiplier)
        .floor()
        .max(1.0) as u64;
    let mut damage = (base.damage
        * damage_scale
        * boss_damage_scale
        * (0.8 + difficulty * 0.18)
        * damage_type_multiplier)
        .ceil()
        .max(1.0) as u64;
    let mut radius = base.radius;
    let elite_chance = (0.035 + stage as f64 * 0.0002).min(0.09);
    let elite = !is_boss && unit_roll(rolls.elite) < elite_chance;
    if elite {
        hp = (hp as f64 * 2.4).round() as u64;
        damage = (damage as f64 * 1.6).round() as u64;
        radius *= 1.18;
    }
    if hidden_boss {
        radius *= 1.35;
    }

    let angle = unit_roll(rolls.angle) * TAU;
    let distance =
        screen.width.max(screen.height) * (0.62 + unit_roll(rolls.distance) * (0.95 - 0.62));
    let position = Position {
        x: clamp(player.x + angle.cos() * distance, 60.0, world.width - 60.0),
        y: clamp(player.y + angle.sin() * distance, 70.0, world.height - 70.0),
    };
    let attack_rate_ms = if hidden_boss {
        (base.attack_rate_ms / 4.0).max(180.0)
    } else if is_boss {
        (base.attack_rate_ms / (1.0 + boss_tier as f64 * 0.08)).max(450.0)
    } else {
        base.attack_rate_ms
    };

    let enemy = Enemy {
        kind,
        name: base.name,
        position,
        radius,
        hp,
        max_hp: hp,
        speed: base.speed,
        damage,
        attack_rate_ms,
        color: base.color,
        is_boss,
        hidden_boss,
        boss_tier,
        damage_taken_multiplier: if boss {
            0.2
        } else if hidden_boss {
            0.7
        } else {
            1.0
        },
        damage_out_multiplier: if boss {
            1.0
        } else if hidden_boss {
            1.2
        } else {
            1.0
        },
        elite,
        freeze_resist: is_boss,
        bad_effect_resist: is_boss,
        reflect: boss && boss_tier >= 3,
        lifesteal: if boss && boss_tier >= 8 { 0.03 } else { 0.0 },
        teleport_timer: if boss { Some(15.0) } else { None },
        time_stop_timer: if boss && boss_tier >= 2 {
            Some(10.0)
        } else {
            None
        },
        black_hole_timer: if boss && boss_tier >= 7 {
            Some(20.0)
        } else {
            None
        },
        last_attack: unit_roll(rolls.last_attack) * 1000.0,
    };
    let effects = SpawnEffects {
        player_hp_cap_fraction: if boss {
            Some(0.5)
        } else if hidden_boss {
            Some(0.75)
        } else {
            None
        },
        darken_stage: is_boss,
        elite_appeared: elite,
    };
    (enemy, effects)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rolls(angle: f64, distance: f64, elite: f64) -> SpawnRolls {
        SpawnRolls {
            angle,
            distance,
            elite,
            last_attack: 0.5,
        }
    }
    fn player() -> Position {
        Position {
            x: 1300.0,
            y: 1300.0,
        }
    }
    fn screen() -> WorldBounds {
        WorldBounds {
            width: 360.0,
            height: 640.0,
        }
    }
    fn world() -> WorldBounds {
        WorldBounds {
            width: 2600.0,
            height: 2600.0,
        }
    }

    #[test]
    fn normal_enemy_order_rotates_by_stage_and_index() {
        let (first, _) = spawn_enemy(
            1,
            false,
            0,
            None,
            player(),
            screen(),
            world(),
            rolls(0.0, 0.0, 0.99),
        );
        let (next_stage, _) = spawn_enemy(
            2,
            false,
            0,
            None,
            player(),
            screen(),
            world(),
            rolls(0.0, 0.0, 0.99),
        );
        assert_eq!(first.kind, EnemyKind::Duc);
        assert_eq!(next_stage.kind, EnemyKind::TayHung);
    }

    #[test]
    fn boss_health_damage_and_stage_debuffs_are_source_scaled() {
        let (boss, effects) = spawn_enemy(
            20,
            true,
            0,
            None,
            player(),
            screen(),
            world(),
            rolls(0.0, 0.0, 0.99),
        );
        assert_eq!(boss.kind, EnemyKind::DinhHanh);
        assert!(boss.is_boss);
        assert_eq!(boss.boss_tier, 2);
        assert_eq!(boss.damage_taken_multiplier, 0.2);
        assert_eq!(effects.player_hp_cap_fraction, Some(0.5));
        assert_eq!(boss.time_stop_timer, Some(10.0));
        assert!(!boss.reflect);
    }

    #[test]
    fn hidden_boss_uses_its_distinct_scaling_and_hp_cap() {
        let (hidden, effects) = spawn_enemy(
            50,
            false,
            0,
            Some(EnemyKind::TayHung),
            player(),
            screen(),
            world(),
            rolls(0.0, 0.0, 0.99),
        );
        assert!(hidden.is_boss);
        assert!(hidden.hidden_boss);
        assert_eq!(hidden.kind, EnemyKind::TayHung);
        assert_eq!(hidden.damage_taken_multiplier, 0.7);
        assert_eq!(hidden.damage_out_multiplier, 1.2);
        assert_eq!(effects.player_hp_cap_fraction, Some(0.75));
        assert!(hidden.radius > profile(EnemyKind::TayHung).radius);
    }

    #[test]
    fn elite_multiplier_is_only_applied_to_regular_enemies() {
        let (elite, effects) = spawn_enemy(
            100,
            false,
            0,
            None,
            player(),
            screen(),
            world(),
            rolls(0.2, 0.2, 0.0),
        );
        assert!(elite.elite);
        assert!(effects.elite_appeared);
        let (boss, _) = spawn_enemy(
            100,
            true,
            0,
            None,
            player(),
            screen(),
            world(),
            rolls(0.2, 0.2, 0.0),
        );
        assert!(!boss.elite);
    }

    #[test]
    fn boss_high_tier_special_properties_follow_stage_tier() {
        let (boss, _) = spawn_enemy(
            80,
            true,
            0,
            None,
            player(),
            screen(),
            world(),
            rolls(0.0, 0.0, 0.99),
        );
        assert!(boss.reflect);
        assert_eq!(boss.lifesteal, 0.03);
        assert_eq!(boss.black_hole_timer, Some(20.0));
    }

    #[test]
    fn spawn_positions_are_clamped_inside_world_bounds() {
        let (enemy, _) = spawn_enemy(
            1,
            false,
            0,
            None,
            player(),
            screen(),
            world(),
            rolls(0.0, 0.0, 0.99),
        );
        assert!((60.0..=2540.0).contains(&enemy.position.x));
        assert!((70.0..=2530.0).contains(&enemy.position.y));
    }
}
