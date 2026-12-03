//! Deterministic combat rules ported from calcDamage, damageEnemy, hurt and healFromDamage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CombatModifiers {
    pub crit_chance: f64,
    pub crit_damage_bonus: f64,
    pub boss_damage_bonus: f64,
    pub damage_taken_reduction: f64,
    pub dodge_chance: f64,
    pub mana_on_hit: f64,
    pub lifesteal: f64,
    pub revive_charges: u32,
    pub revive_hp_fraction: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerCombatState {
    pub hp: f64,
    pub max_hp: f64,
    pub mana: f64,
    pub max_mana: f64,
    pub equip_damage_reduction: f64,
    pub invulnerable: bool,
    pub vulnerable: bool,
    pub hakaishin_aura_active: bool,
    pub modifiers: CombatModifiers,
}

impl PlayerCombatState {
    pub fn new(hp: f64, mana: f64) -> Self {
        Self {
            hp,
            max_hp: hp,
            mana,
            max_mana: mana,
            equip_damage_reduction: 0.0,
            invulnerable: false,
            vulnerable: false,
            hakaishin_aura_active: false,
            modifiers: CombatModifiers::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EnemyCombatState {
    pub hp: f64,
    pub max_hp: f64,
    pub damage_taken_multiplier: f64,
    pub is_boss: bool,
    pub boss_tier: u8,
    pub invulnerable_hits: u32,
    pub ulti_resist: bool,
    pub reflect: bool,
    pub regen_used: bool,
    pub dead: bool,
}

impl EnemyCombatState {
    pub fn new(hp: f64) -> Self {
        Self {
            hp,
            max_hp: hp,
            damage_taken_multiplier: 1.0,
            is_boss: false,
            boss_tier: 0,
            invulnerable_hits: 0,
            ulti_resist: false,
            reflect: false,
            regen_used: false,
            dead: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DamageResult {
    pub damage: f64,
    pub critical: bool,
    pub healed_hp: f64,
    pub restored_mana: f64,
    pub reflected_damage: f64,
    pub killed: bool,
    pub blocked: bool,
}

/// Source rule: invalid/non-positive damage becomes zero; critical hits deal
/// amount * (2 + max(0, critD)); crit chance is clamped to [0, 1].
pub fn calculate_damage(
    amount: f64,
    crit_chance: f64,
    crit_damage_bonus: f64,
    critical_roll: f64,
) -> (f64, bool) {
    if !amount.is_finite() || amount <= 0.0 {
        return (0.0, false);
    }
    let chance = if crit_chance.is_finite() {
        crit_chance.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if chance > 0.0 && critical_roll < chance {
        (
            amount
                * (2.0
                    + if crit_damage_bonus.is_finite() {
                        crit_damage_bonus.max(0.0)
                    } else {
                        0.0
                    }),
            true,
        )
    } else {
        (amount, false)
    }
}

/// Applies healFromDamage semantics: mana-on-hit first, then lifesteal capped
/// by missing HP. Negative or non-finite damage cannot heal.
pub fn heal_from_damage(player: &mut PlayerCombatState, amount: f64) -> (f64, f64) {
    if !amount.is_finite() || amount <= 0.0 {
        return (0.0, 0.0);
    }

    let mana_before = player.mana;
    if player.modifiers.mana_on_hit > 0.0 && player.mana < player.max_mana {
        player.mana = (player.mana + player.modifiers.mana_on_hit).min(player.max_mana);
    }
    let restored_mana = player.mana - mana_before;

    let lifesteal = if player.modifiers.lifesteal.is_finite() {
        player.modifiers.lifesteal.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if lifesteal <= 0.0 || player.hp >= player.max_hp {
        return (0.0, restored_mana);
    }
    let healed = (amount * lifesteal).min(player.max_hp - player.hp).max(0.0);
    player.hp += healed;
    (healed, restored_mana)
}

/// Ports the non-visual portion of damageEnemy. Random critical selection is
/// supplied by the caller so tests and replay simulations are deterministic.
pub fn damage_enemy(
    player: &mut PlayerCombatState,
    enemy: &mut EnemyCombatState,
    amount: f64,
    critical_roll: f64,
    instant: bool,
    ulti_cast: bool,
) -> DamageResult {
    if enemy.dead {
        return DamageResult::blocked();
    }
    if ulti_cast && enemy.ulti_resist {
        return DamageResult::blocked();
    }
    if enemy.invulnerable_hits > 0 {
        enemy.invulnerable_hits -= 1;
        return DamageResult::blocked();
    }

    let (crit_amount, critical) = calculate_damage(
        amount,
        player.modifiers.crit_chance,
        player.modifiers.crit_damage_bonus,
        critical_roll,
    );
    // JavaScript uses (damageTakenMult || 1), so a zero multiplier falls back to 1.
    let taken_mult = if enemy.damage_taken_multiplier == 0.0 {
        1.0
    } else {
        enemy.damage_taken_multiplier
    };
    let boss_mult = if enemy.is_boss {
        1.0 + player.modifiers.boss_damage_bonus
    } else {
        1.0
    };
    let final_damage = (crit_amount * taken_mult * boss_mult).max(0.0);
    enemy.hp -= final_damage;
    let (healed_hp, restored_mana) = heal_from_damage(player, final_damage);

    let reflected_damage = if enemy.reflect && !instant {
        final_damage * 0.22
    } else {
        0.0
    };

    // Tier 2+ bosses regenerate 20% max HP once at or below half health.
    if enemy.boss_tier >= 2 && !enemy.regen_used && enemy.hp <= enemy.max_hp * 0.5 {
        enemy.hp += enemy.max_hp * 0.2;
        enemy.regen_used = true;
    }
    if (instant && !enemy.is_boss) || enemy.hp <= 0.0 {
        enemy.dead = true;
    }

    DamageResult {
        damage: final_damage,
        critical,
        healed_hp,
        restored_mana,
        reflected_damage,
        killed: enemy.dead,
        blocked: false,
    }
}

impl DamageResult {
    fn blocked() -> Self {
        Self {
            damage: 0.0,
            critical: false,
            healed_hp: 0.0,
            restored_mana: 0.0,
            reflected_damage: 0.0,
            killed: false,
            blocked: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DamageTaken {
    Ignored,
    Dodged,
    Survived { damage: f64 },
    Revived { damage: f64, hp_after: f64 },
    Defeated { damage: f64 },
}

/// Ports the defensive calculation in hurt(). Rolls are explicit and expected
/// to be in [0, 1), with each roll used for its corresponding dodge check.
pub fn hurt_player(
    player: &mut PlayerCombatState,
    incoming: f64,
    fx_dodge_chance: f64,
    fx_damage_reduction: f64,
    roll_hakai: f64,
    roll_fx_dodge: f64,
    roll_mod_dodge: f64,
) -> DamageTaken {
    if !incoming.is_finite() || incoming <= 0.0 {
        return DamageTaken::Ignored;
    }
    if player.invulnerable {
        return DamageTaken::Ignored;
    }

    let mut damage = incoming;
    if player.hakaishin_aura_active {
        if roll_hakai < 0.5 {
            return DamageTaken::Dodged;
        }
        damage *= 0.1;
    }
    if fx_dodge_chance > 0.0 && roll_fx_dodge < fx_dodge_chance {
        return DamageTaken::Dodged;
    }
    if fx_damage_reduction > 0.0 {
        damage *= 1.0 - fx_damage_reduction;
    }
    if player.modifiers.dodge_chance > 0.0 && roll_mod_dodge < player.modifiers.dodge_chance {
        return DamageTaken::Dodged;
    }

    if player.vulnerable {
        damage *= 1.25;
    }
    let total_reduction =
        (player.modifiers.damage_taken_reduction + player.equip_damage_reduction).min(0.75);
    damage *= 1.0 - total_reduction;
    player.hp -= damage;

    if player.hp <= 0.0 && player.modifiers.revive_charges > 0 {
        player.modifiers.revive_charges -= 1;
        let fraction = if player.modifiers.revive_hp_fraction == 0.0 {
            0.5
        } else {
            player.modifiers.revive_hp_fraction
        };
        player.hp = (player.max_hp * fraction).round().max(1.0);
        return DamageTaken::Revived {
            damage,
            hp_after: player.hp,
        };
    }
    if player.hp <= 0.0 {
        player.hp = 0.0;
        DamageTaken::Defeated { damage }
    } else {
        DamageTaken::Survived { damage }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical_damage_matches_legacy_multiplier() {
        let (damage, critical) = calculate_damage(100.0, 0.25, 0.5, 0.2);
        assert!(critical);
        assert_eq!(damage, 250.0);
        assert_eq!(calculate_damage(100.0, 0.0, 1.0, 0.0).0, 100.0);
    }

    #[test]
    fn invalid_damage_is_zero() {
        assert_eq!(calculate_damage(f64::NAN, 1.0, 1.0, 0.0), (0.0, false));
        assert_eq!(calculate_damage(-5.0, 1.0, 1.0, 0.0), (0.0, false));
    }

    #[test]
    fn boss_damage_crit_heal_and_once_only_regen_are_applied() {
        let mut player = PlayerCombatState::new(50.0, 0.0);
        player.hp = 10.0;
        player.modifiers.crit_chance = 0.5;
        player.modifiers.crit_damage_bonus = 0.0;
        player.modifiers.lifesteal = 0.25;
        player.modifiers.boss_damage_bonus = 0.5;
        let mut boss = EnemyCombatState::new(100.0);
        boss.is_boss = true;
        boss.boss_tier = 2;

        let result = damage_enemy(&mut player, &mut boss, 30.0, 0.0, false, false);
        assert_eq!(result.damage, 90.0);
        assert_eq!(result.healed_hp, 22.5);
        assert_eq!(boss.hp, 30.0);
        assert!(boss.regen_used);
        assert!(!boss.dead);
    }

    #[test]
    fn invulnerability_hits_block_and_consume_one_hit() {
        let mut player = PlayerCombatState::new(100.0, 50.0);
        let mut enemy = EnemyCombatState::new(10.0);
        enemy.invulnerable_hits = 1;
        let result = damage_enemy(&mut player, &mut enemy, 10.0, 1.0, false, false);
        assert!(result.blocked);
        assert_eq!(enemy.invulnerable_hits, 0);
        assert_eq!(enemy.hp, 10.0);
    }

    #[test]
    fn player_damage_reduction_and_revive_follow_legacy_rules() {
        let mut player = PlayerCombatState::new(20.0, 0.0);
        player.modifiers.damage_taken_reduction = 0.5;
        player.equip_damage_reduction = 0.4;
        player.modifiers.revive_charges = 1;
        let result = hurt_player(&mut player, 100.0, 0.0, 0.0, 0.9, 0.9, 0.9);
        assert_eq!(
            result,
            DamageTaken::Revived {
                damage: 25.0,
                hp_after: 10.0
            }
        );
        assert_eq!(player.modifiers.revive_charges, 0);
    }

    #[test]
    fn mana_on_hit_and_lifesteal_are_capped() {
        let mut player = PlayerCombatState::new(90.0, 95.0);
        player.max_hp = 100.0;
        player.max_mana = 100.0;
        player.modifiers.mana_on_hit = 10.0;
        player.modifiers.lifesteal = 0.5;
        let (healed, mana) = heal_from_damage(&mut player, 100.0);
        assert_eq!(healed, 10.0);
        assert_eq!(mana, 5.0);
        assert_eq!(player.hp, 100.0);
        assert_eq!(player.mana, 100.0);
    }
}
