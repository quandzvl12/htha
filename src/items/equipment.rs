//! Equipment, rarity, set bonuses and gems from the legacy game's item tables.
pub const MAX_ENHANCE: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipmentKind {
    Weapon,
    Armor,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rarity {
    pub name: &'static str,
    pub multiplier: f64,
}

pub const RARITIES: [Rarity; 5] = [
    Rarity {
        name: "Thường",
        multiplier: 1.0,
    },
    Rarity {
        name: "Hiếm",
        multiplier: 2.4,
    },
    Rarity {
        name: "Sử Thi",
        multiplier: 5.0,
    },
    Rarity {
        name: "Huyền Thoại",
        multiplier: 10.0,
    },
    Rarity {
        name: "Thần Thoại",
        multiplier: 20.0,
    },
];

pub const WEAPON_NAMES: [&str; 10] = [
    "Kiếm",
    "Đại Đao",
    "Thương",
    "Rìu Chiến",
    "Cung Thần",
    "Trượng Phép",
    "Chủy Thủ",
    "Búa Sấm Sét",
    "Song Kiếm",
    "Giáo Thánh",
];
pub const ARMOR_NAMES: [&str; 8] = [
    "Giáp Da",
    "Giáp Sắt",
    "Giáp Thép",
    "Giáp Rồng",
    "Giáp Thiên Thần",
    "Giáp Bóng Tối",
    "Giáp Pha Lê",
    "Giáp Hắc Ám",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetDefinition {
    pub key: &'static str,
    pub name: &'static str,
    pub damage_bonus: f64,
    pub hp_bonus: f64,
    pub move_speed_bonus: f64,
}

pub const SET_DEFINITIONS: [SetDefinition; 5] = [
    SetDefinition {
        key: "hacLong",
        name: "Hắc Long",
        damage_bonus: 0.12,
        hp_bonus: 0.0,
        move_speed_bonus: 0.0,
    },
    SetDefinition {
        key: "thienThan",
        name: "Thiên Thần",
        damage_bonus: 0.0,
        hp_bonus: 0.15,
        move_speed_bonus: 0.0,
    },
    SetDefinition {
        key: "bongDem",
        name: "Bóng Đêm",
        damage_bonus: 0.0,
        hp_bonus: 0.0,
        move_speed_bonus: 0.12,
    },
    SetDefinition {
        key: "luaViem",
        name: "Lửa Viêm",
        damage_bonus: 0.08,
        hp_bonus: 0.0,
        move_speed_bonus: 0.06,
    },
    SetDefinition {
        key: "bangGia",
        name: "Băng Giá",
        damage_bonus: 0.06,
        hp_bonus: 0.08,
        move_speed_bonus: 0.0,
    },
];

pub fn set_definition(key: &str) -> Option<&'static SetDefinition> {
    SET_DEFINITIONS.iter().find(|set| set.key == key)
}

/// JavaScript generated sets for tier >= 2 when random() <= 0.3.
pub fn roll_set(tier: u8, set_roll: f64, set_index: usize) -> Option<&'static SetDefinition> {
    if tier < 2 || set_roll > 0.30 {
        None
    } else {
        SET_DEFINITIONS.get(set_index % SET_DEFINITIONS.len())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GemKind {
    Ruby,
    Sapphire,
    Topaz,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GemDefinition {
    pub kind: GemKind,
    pub key: &'static str,
    pub name: &'static str,
    pub stat: &'static str,
    pub base_bonus: f64,
}

pub const GEM_DEFINITIONS: [GemDefinition; 3] = [
    GemDefinition {
        kind: GemKind::Ruby,
        key: "ruby",
        name: "Hồng Ngọc",
        stat: "dmg",
        base_bonus: 5.0,
    },
    GemDefinition {
        kind: GemKind::Sapphire,
        key: "sapphire",
        name: "Lam Ngọc",
        stat: "hp",
        base_bonus: 22.0,
    },
    GemDefinition {
        kind: GemKind::Topaz,
        key: "topaz",
        name: "Hoàng Ngọc",
        stat: "speed",
        base_bonus: 7.0,
    },
];

#[derive(Clone, Debug, PartialEq)]
pub struct Gem {
    pub kind: GemKind,
    pub rarity: u8,
    pub value: u64,
    pub bonus_value: f64,
}

pub fn generate_gem(tier: u8, gem_index: usize) -> Gem {
    let tier = tier.min(4) as usize;
    let definition = GEM_DEFINITIONS[gem_index % GEM_DEFINITIONS.len()];
    Gem {
        kind: definition.kind,
        rarity: tier as u8,
        value: (18.0 * RARITIES[tier].multiplier).round() as u64,
        bonus_value: (definition.base_bonus * (1.0 + tier as f64 * 0.9)).round(),
    }
}

pub fn socket_count(tier: u8) -> u8 {
    tier.min(4)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Equipment {
    pub kind: EquipmentKind,
    pub name: String,
    pub rarity: u8,
    pub damage: f64,
    pub base_damage: f64,
    pub damage_percent: f64,
    pub base_damage_percent: f64,
    pub hp: f64,
    pub base_hp: f64,
    pub hp_percent: f64,
    pub base_hp_percent: f64,
    pub damage_reduction: f64,
    pub base_damage_reduction: f64,
    pub value: u64,
    pub base_value: u64,
    pub enhance: u8,
    pub set_key: Option<&'static str>,
    pub socket_capacity: u8,
    pub gems: Vec<Gem>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GenerationRolls {
    /// Independent random value for the +0% to +30% main-stat variation.
    pub stat_variation: f64,
    /// Independent random value used to decide whether a set is rolled.
    pub set_chance: f64,
    /// Independent random value used for armor's initial damage reduction.
    pub damage_reduction_variation: f64,
    /// Independent index into the set definition table.
    pub set_index: usize,
    /// Independent index into the weapon or armor name table.
    pub name_index: usize,
}

fn variation(roll: f64) -> f64 {
    if roll.is_finite() {
        roll.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn item_value(tier: u8, current_stage: u32) -> u64 {
    let multiplier = RARITIES[tier.min(4) as usize].multiplier;
    let value = 300.0 * (1.0 + current_stage as f64 * 0.02) * multiplier.powf(0.9);
    value.round().max(5.0) as u64
}

pub fn gear_damage_reference(class_damage: f64, modifier_damage: f64) -> f64 {
    let class_damage = if class_damage == 0.0 {
        1.0
    } else {
        class_damage
    };
    let modifier_damage = if modifier_damage == 0.0 {
        1.0
    } else {
        modifier_damage
    };
    (class_damage * modifier_damage).max(1.0)
}

pub fn gear_hp_reference(class_hp: f64, stage: u32, hp_bonus: f64, hp_percent: f64) -> f64 {
    let class_hp = if class_hp == 0.0 || class_hp.is_nan() {
        1.0
    } else {
        class_hp
    };
    let hp_percent = if hp_percent == 0.0 || hp_percent.is_nan() {
        0.0
    } else {
        hp_percent
    };
    (((class_hp + stage.saturating_sub(1) as f64 * 100.0 + hp_bonus) * (1.0 + hp_percent)).round())
        .max(1.0)
}

pub fn generate_weapon(
    tier: u8,
    item_stage: u32,
    current_stage: u32,
    damage_reference: f64,
    rolls: GenerationRolls,
) -> Equipment {
    let tier = tier.min(4);
    let rarity = RARITIES[tier as usize];
    let base = 8.0 + ((item_stage.max(1) as f64 * 0.6).floor());
    let damage = (base * rarity.multiplier * (1.0 + variation(rolls.stat_variation) * 0.3)).round();
    let set = roll_set(tier, rolls.set_chance, rolls.set_index);
    let name = format!(
        "{}{} {}",
        set.map(|s| format!("《{}》 ", s.name)).unwrap_or_default(),
        rarity.name,
        WEAPON_NAMES[rolls.name_index % WEAPON_NAMES.len()]
    );
    let damage_reference = damage_reference.max(1.0);
    let damage_percent = damage / damage_reference;
    let value = item_value(tier, current_stage);
    Equipment {
        kind: EquipmentKind::Weapon,
        name,
        rarity: tier,
        damage,
        base_damage: damage,
        damage_percent,
        base_damage_percent: damage_percent,
        hp: 0.0,
        base_hp: 0.0,
        hp_percent: 0.0,
        base_hp_percent: 0.0,
        damage_reduction: 0.0,
        base_damage_reduction: 0.0,
        value,
        base_value: value,
        enhance: 0,
        set_key: set.map(|s| s.key),
        socket_capacity: socket_count(tier),
        gems: Vec::new(),
    }
}

pub fn generate_armor(
    tier: u8,
    item_stage: u32,
    current_stage: u32,
    hp_reference: f64,
    rolls: GenerationRolls,
) -> Equipment {
    let tier = tier.min(4);
    let rarity = RARITIES[tier as usize];
    let base = 20.0 + (item_stage.max(1) as f64 * 2.2).floor();
    let hp = (base * rarity.multiplier * (1.0 + variation(rolls.stat_variation) * 0.3)).round();
    let damage_reduction =
        (0.02 * tier as f64 + variation(rolls.damage_reduction_variation) * 0.02).min(0.5);
    let set = roll_set(tier, rolls.set_chance, rolls.set_index);
    let name = format!(
        "{}{} {}",
        set.map(|s| format!("《{}》 ", s.name)).unwrap_or_default(),
        rarity.name,
        ARMOR_NAMES[rolls.name_index % ARMOR_NAMES.len()]
    );
    let hp_reference = hp_reference.max(1.0);
    let hp_percent = hp / hp_reference;
    let value = item_value(tier, current_stage);
    Equipment {
        kind: EquipmentKind::Armor,
        name,
        rarity: tier,
        damage: 0.0,
        base_damage: 0.0,
        damage_percent: 0.0,
        base_damage_percent: 0.0,
        hp,
        base_hp: hp,
        hp_percent,
        base_hp_percent: hp_percent,
        damage_reduction,
        base_damage_reduction: damage_reduction,
        value,
        base_value: value,
        enhance: 0,
        set_key: set.map(|s| s.key),
        socket_capacity: socket_count(tier),
        gems: Vec::new(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnhanceError {
    MaximumLevel,
    NotEnoughGold,
    NotEquipment,
}

pub fn enhance_cost(item: &Equipment) -> u64 {
    (item.base_value as f64 * (0.5 + item.enhance as f64 * 0.42)).round() as u64
}

/// Applies one enhancement and deducts coins only when the operation succeeds.
pub fn enhance(item: &mut Equipment, coins: &mut u64) -> Result<u8, EnhanceError> {
    if item.enhance >= MAX_ENHANCE {
        return Err(EnhanceError::MaximumLevel);
    }
    let cost = enhance_cost(item);
    if *coins < cost {
        return Err(EnhanceError::NotEnoughGold);
    }
    *coins -= cost;
    item.enhance += 1;
    let multiplier = 1.0 + 0.12 * item.enhance as f64;
    match item.kind {
        EquipmentKind::Weapon => {
            item.damage = (item.base_damage * multiplier).round();
            item.damage_percent = item.base_damage_percent * multiplier;
        }
        EquipmentKind::Armor => {
            item.hp = (item.base_hp * multiplier).round();
            item.hp_percent = item.base_hp_percent * multiplier;
            item.damage_reduction =
                (item.base_damage_reduction + 0.012 * item.enhance as f64).min(0.65);
        }
    }
    item.value = (item.base_value as f64 * (1.0 + 0.15 * item.enhance as f64)).round() as u64;
    Ok(item.enhance)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EquipmentLoadout {
    pub weapon: Option<Equipment>,
    pub armor: Option<Equipment>,
}

impl EquipmentLoadout {
    pub fn get(&self, kind: EquipmentKind) -> Option<&Equipment> {
        match kind {
            EquipmentKind::Weapon => self.weapon.as_ref(),
            EquipmentKind::Armor => self.armor.as_ref(),
        }
    }

    pub fn set(&mut self, kind: EquipmentKind, item: Option<Equipment>) -> Option<Equipment> {
        match kind {
            EquipmentKind::Weapon => std::mem::replace(&mut self.weapon, item),
            EquipmentKind::Armor => std::mem::replace(&mut self.armor, item),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GearScore {
    pub damage: f64,
    pub max_hp: f64,
    pub damage_reduction: f64,
}

impl GearScore {
    /// Same effective-power score as the legacy autoEquipBest comparator.
    pub fn total(self) -> f64 {
        self.damage * (self.max_hp / (1.0 - self.damage_reduction).max(0.2))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AutoEquipReport {
    pub changed: Vec<EquipmentKind>,
}

/// Performs the legacy three-pass auto-equip search. The evaluator receives
/// the complete simulated loadout, allowing the caller to include class stats,
/// socketed gems, pets, runes and matching set bonuses exactly as applyClass does.
pub fn auto_equip_best<F>(
    inventory: &mut crate::items::inventory::Inventory,
    equipped: &mut EquipmentLoadout,
    mut evaluate: F,
) -> AutoEquipReport
where
    F: FnMut(&EquipmentLoadout) -> GearScore,
{
    use crate::items::inventory::Item;

    let mut report = AutoEquipReport::default();
    for _ in 0..3 {
        let mut any_changed = false;
        for kind in [EquipmentKind::Weapon, EquipmentKind::Armor] {
            let mut best_score = evaluate(equipped).total();
            let mut best: Option<(usize, Equipment)> = None;
            let candidates: Vec<(usize, Equipment)> = inventory
                .iter()
                .filter_map(|(slot, item)| match item {
                    Item::Equipment(candidate) if candidate.kind == kind => {
                        Some((slot, candidate.clone()))
                    }
                    _ => None,
                })
                .collect();

            for (slot, candidate) in candidates {
                let mut simulated = equipped.clone();
                simulated.set(kind, Some(candidate.clone()));
                let candidate_score = evaluate(&simulated).total();
                if candidate_score > best_score * 1.0001 {
                    best_score = candidate_score;
                    best = Some((slot, candidate));
                }
            }

            if let Some((slot, candidate)) = best {
                let previous = equipped.set(kind, Some(candidate));
                inventory
                    .replace_slot(slot, previous.map(Item::Equipment))
                    .expect("candidate inventory slot remains valid");
                report.changed.push(kind);
                any_changed = true;
            }
        }
        if !any_changed {
            break;
        }
    }
    report
}

pub fn active_set_bonus<'a>(
    weapon: Option<&Equipment>,
    armor: Option<&Equipment>,
) -> Option<&'static SetDefinition> {
    let weapon_key = weapon?.set_key?;
    let armor_key = armor?.set_key?;
    if weapon_key == armor_key {
        set_definition(weapon_key)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rolls(
        stat_variation: f64,
        set_chance: f64,
        damage_reduction_variation: f64,
        set_index: usize,
        name_index: usize,
    ) -> GenerationRolls {
        GenerationRolls {
            stat_variation,
            set_chance,
            damage_reduction_variation,
            set_index,
            name_index,
        }
    }

    #[test]
    fn rarity_multipliers_and_socket_counts_match_source() {
        assert_eq!(RARITIES.map(|r| r.multiplier), [1.0, 2.4, 5.0, 10.0, 20.0]);
        assert_eq!(
            (0..=4).map(socket_count).collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 4]
        );
    }

    #[test]
    fn weapon_formula_uses_item_stage_for_damage_and_current_stage_for_value() {
        let weapon = generate_weapon(1, 100, 50, 20.0, rolls(0.0, 0.9, 0.0, 0, 0));
        assert_eq!(weapon.base_damage, 163.0);
        assert_eq!(weapon.value, item_value(1, 50));
        assert_eq!(weapon.damage_percent, 8.15);
        assert_eq!(weapon.socket_capacity, 1);
    }

    #[test]
    fn armor_formula_caps_initial_damage_reduction() {
        let armor = generate_armor(4, 100, 100, 500.0, rolls(1.0, 0.0, 1.0, 2, 2));
        assert_eq!(armor.hp, (240.0_f64 * 20.0 * 1.3).round());
        assert_eq!(armor.damage_reduction, 0.10);
        assert_eq!(armor.set_key, Some("bongDem"));
    }

    #[test]
    fn enhancement_matches_linear_stat_and_value_growth() {
        let mut weapon = generate_weapon(2, 10, 10, 20.0, rolls(0.0, 0.9, 0.0, 0, 0));
        let original_damage = weapon.damage;
        let original_value = weapon.value;
        let mut coins = 100_000;
        assert_eq!(enhance(&mut weapon, &mut coins), Ok(1));
        assert_eq!(weapon.damage, (original_damage * 1.12).round());
        assert_eq!(weapon.value, (original_value as f64 * 1.15).round() as u64);
    }

    #[test]
    fn failed_enhancement_does_not_change_item_or_currency() {
        let mut armor = generate_armor(0, 1, 1, 100.0, rolls(0.0, 0.9, 0.0, 0, 0));
        let before = armor.clone();
        let mut coins = 0;
        assert_eq!(
            enhance(&mut armor, &mut coins),
            Err(EnhanceError::NotEnoughGold)
        );
        assert_eq!(armor, before);
        assert_eq!(coins, 0);
    }

    #[test]
    fn set_bonus_requires_matching_weapon_and_armor() {
        let weapon = generate_weapon(3, 10, 10, 30.0, rolls(0.0, 0.1, 0.0, 0, 0));
        let armor_same = generate_armor(3, 10, 10, 200.0, rolls(0.0, 0.1, 0.0, 0, 0));
        let armor_other = generate_armor(3, 10, 10, 200.0, rolls(0.0, 0.1, 0.0, 1, 1));
        assert!(active_set_bonus(Some(&weapon), Some(&armor_same)).is_some());
        assert!(active_set_bonus(Some(&weapon), Some(&armor_other)).is_none());
    }

    #[test]
    fn auto_equip_uses_full_effective_power_score_and_swaps_previous_item_back() {
        use crate::items::inventory::{Inventory, Item};

        let weak_weapon = generate_weapon(0, 1, 1, 1.0, rolls(0.0, 0.9, 0.0, 0, 0));
        let strong_weapon = generate_weapon(3, 50, 50, 1.0, rolls(0.0, 0.9, 0.0, 0, 1));
        let mut inventory = Inventory::default();
        let weapon_slot = inventory
            .add(Item::Equipment(strong_weapon.clone()))
            .unwrap();
        let mut loadout = EquipmentLoadout {
            weapon: Some(weak_weapon.clone()),
            armor: None,
        };

        let report = auto_equip_best(&mut inventory, &mut loadout, |loadout| GearScore {
            damage: 10.0 + loadout.weapon.as_ref().map_or(0.0, |item| item.damage),
            max_hp: 100.0,
            damage_reduction: 0.0,
        });

        assert_eq!(report.changed, vec![EquipmentKind::Weapon]);
        assert_eq!(loadout.weapon, Some(strong_weapon));
        assert!(matches!(
            inventory.get(weapon_slot),
            Ok(Item::Equipment(item)) if item == &weak_weapon
        ));
    }

    #[test]
    fn auto_equip_evaluator_can_account_for_matching_set_synergy() {
        use crate::items::inventory::{Inventory, Item};

        let weapon = generate_weapon(2, 20, 20, 1.0, rolls(0.0, 0.1, 0.0, 0, 0));
        let mismatched_armor = generate_armor(1, 10, 10, 1.0, rolls(0.0, 0.1, 0.0, 1, 1));
        let matching_armor = generate_armor(2, 20, 20, 1.0, rolls(0.0, 0.1, 0.0, 0, 1));
        let mut inventory = Inventory::default();
        inventory
            .add(Item::Equipment(matching_armor.clone()))
            .unwrap();
        let mut loadout = EquipmentLoadout {
            weapon: Some(weapon.clone()),
            armor: Some(mismatched_armor),
        };

        let report = auto_equip_best(&mut inventory, &mut loadout, |loadout| {
            let set_multiplier =
                if active_set_bonus(loadout.weapon.as_ref(), loadout.armor.as_ref()).is_some() {
                    1.5
                } else {
                    1.0
                };
            GearScore {
                damage: (10.0 + loadout.weapon.as_ref().map_or(0.0, |item| item.damage))
                    * set_multiplier,
                max_hp: 100.0 + loadout.armor.as_ref().map_or(0.0, |item| item.hp),
                damage_reduction: loadout
                    .armor
                    .as_ref()
                    .map_or(0.0, |item| item.damage_reduction),
            }
        });

        assert_eq!(report.changed, vec![EquipmentKind::Armor]);
        assert_eq!(loadout.weapon, Some(weapon));
        assert_eq!(loadout.armor, Some(matching_armor));
    }
}
