//! Economy and drop rules ported from killEnemy, rollLoot and buyPet.
use crate::items::inventory::{Inventory, Item};
pub const GOLD_PER_KILL: f64 = 30.0;
pub const GOLD_STAGE_FACTOR: f64 = 0.005;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KillReward {
    pub gold: u64,
    pub gems: u32,
    pub xp: u32,
    pub ground_drop_value: u32,
}

impl KillReward {
    /// Legacy killEnemy formula. A zero gold modifier falls back to 1 because
    /// the JavaScript source uses (player.mods.gold || 1).
    pub fn for_enemy(stage: u32, is_boss: bool, gold_modifier: f64) -> Self {
        let modifier = if !gold_modifier.is_finite() || gold_modifier == 0.0 {
            1.0
        } else {
            gold_modifier
        };
        let raw_gold = GOLD_PER_KILL * (1.0 + stage as f64 * GOLD_STAGE_FACTOR) * modifier;
        Self {
            gold: raw_gold.round().max(0.0) as u64,
            gems: if is_boss { 10 } else { 1 },
            xp: if is_boss { 120 } else { 18 },
            ground_drop_value: if is_boss { 35 } else { 6 },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LootKind {
    None,
    Normal,
    Elite,
    Boss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootRoll {
    pub kind: LootKind,
    pub minimum_rarity: u8,
}

/// Explicit random sample in [0, 1) keeps tests and combat simulations deterministic.
pub fn roll_loot(stage: u32, is_boss: bool, is_elite: bool, roll: f64) -> LootRoll {
    if is_boss {
        return LootRoll {
            kind: LootKind::Boss,
            minimum_rarity: (stage / 200).min(4) as u8,
        };
    }
    if is_elite {
        return LootRoll {
            kind: LootKind::Elite,
            minimum_rarity: (1 + stage / 250).min(3) as u8,
        };
    }

    let chance = 0.07 + (stage as f64 * 0.0003).min(0.14);
    if roll < chance {
        LootRoll {
            kind: LootKind::Normal,
            minimum_rarity: (stage / 250).min(3) as u8,
        }
    } else {
        LootRoll {
            kind: LootKind::None,
            minimum_rarity: 0,
        }
    }
}

/// Source rollRarity: 50% same tier, 28% +1, 16% +2, 6% +3; cap at tier 4.
pub fn roll_rarity(minimum_tier: u8, roll: f64) -> u8 {
    let minimum = minimum_tier.min(4);
    let step = if roll < 0.50 {
        0
    } else if roll < 0.78 {
        1
    } else if roll < 0.94 {
        2
    } else {
        3
    };
    (minimum + step).min(4)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PetDefinition {
    pub key: &'static str,
    pub name: &'static str,
    pub price: u64,
    pub damage_bonus: f64,
    pub hp_bonus: f64,
    pub move_speed_bonus: f64,
}

pub const PET_DEFINITIONS: [PetDefinition; 5] = [
    PetDefinition {
        key: "spark",
        name: "Linh Hồn Tinh Tú",
        price: 6_000,
        damage_bonus: 0.06,
        hp_bonus: 0.0,
        move_speed_bonus: 0.0,
    },
    PetDefinition {
        key: "fox",
        name: "Hồ Ly Tinh",
        price: 9_000,
        damage_bonus: 0.0,
        hp_bonus: 0.0,
        move_speed_bonus: 0.10,
    },
    PetDefinition {
        key: "dragon",
        name: "Rồng Con",
        price: 16_000,
        damage_bonus: 0.10,
        hp_bonus: 0.05,
        move_speed_bonus: 0.0,
    },
    PetDefinition {
        key: "phoenix",
        name: "Phượng Hoàng Lửa",
        price: 24_000,
        damage_bonus: 0.0,
        hp_bonus: 0.15,
        move_speed_bonus: 0.0,
    },
    PetDefinition {
        key: "wisp",
        name: "Hồn Ma Cổ Đại",
        price: 40_000,
        damage_bonus: 0.08,
        hp_bonus: 0.0,
        move_speed_bonus: 0.05,
    },
];

pub fn pet_definition(key: &str) -> Option<&'static PetDefinition> {
    PET_DEFINITIONS.iter().find(|pet| pet.key == key)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PetPurchase {
    Purchased,
    SelectedOwned,
    UnknownPet,
    NotEnoughGold,
    BagFull,
}

/// Pet ownership is persistent; selecting a pet that is already owned is free.
pub fn purchase_or_select_pet(
    key: &str,
    inventory: &mut Inventory,
    owned: &mut Vec<String>,
    selected: &mut Option<String>,
    coins: &mut u64,
) -> PetPurchase {
    let Some(pet) = pet_definition(key) else {
        return PetPurchase::UnknownPet;
    };
    if inventory.contains_pet(key) {
        *selected = Some(key.to_owned());
        return PetPurchase::SelectedOwned;
    }
    if *coins < pet.price {
        return PetPurchase::NotEnoughGold;
    }
    if inventory
        .add(Item::Pet {
            key: key.to_owned(),
        })
        .is_err()
    {
        return PetPurchase::BagFull;
    }
    *coins -= pet.price;
    if !owned.iter().any(|owned_key| owned_key == key) {
        owned.push(key.to_owned());
    }
    *selected = Some(key.to_owned());
    PetPurchase::Purchased
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kill_rewards_match_normal_and_boss_source_values() {
        let normal = KillReward::for_enemy(1, false, 1.0);
        assert_eq!(
            normal,
            KillReward {
                gold: 30,
                gems: 1,
                xp: 18,
                ground_drop_value: 6
            }
        );
        let boss = KillReward::for_enemy(200, true, 1.0);
        assert_eq!(boss.gold, 60);
        assert_eq!(boss.gems, 10);
        assert_eq!(boss.xp, 120);
        assert_eq!(boss.ground_drop_value, 35);
    }

    #[test]
    fn loot_guarantees_boss_and_elite_drops() {
        assert_eq!(roll_loot(400, true, false, 0.99).kind, LootKind::Boss);
        assert_eq!(roll_loot(500, false, true, 0.99).kind, LootKind::Elite);
        assert_eq!(roll_loot(1, false, false, 0.99).kind, LootKind::None);
        assert_eq!(roll_loot(1, false, false, 0.01).kind, LootKind::Normal);
    }

    #[test]
    fn rarity_distribution_thresholds_and_cap_are_exact() {
        assert_eq!(roll_rarity(1, 0.49), 1);
        assert_eq!(roll_rarity(1, 0.50), 2);
        assert_eq!(roll_rarity(1, 0.78), 3);
        assert_eq!(roll_rarity(1, 0.94), 4);
        assert_eq!(roll_rarity(3, 0.99), 4);
    }

    #[test]
    fn owned_pet_can_be_selected_without_spending_gold() {
        let mut inventory = Inventory::default();
        inventory
            .add(Item::Pet {
                key: "fox".to_owned(),
            })
            .unwrap();
        let mut owned = vec!["fox".to_owned()];
        let mut selected = None;
        let mut coins = 1;
        assert_eq!(
            purchase_or_select_pet("fox", &mut inventory, &mut owned, &mut selected, &mut coins),
            PetPurchase::SelectedOwned
        );
        assert_eq!(coins, 1);
        assert_eq!(selected.as_deref(), Some("fox"));
    }

    #[test]
    fn new_pet_purchase_checks_gold_and_bag_capacity() {
        let mut inventory = Inventory::default();
        let mut owned = Vec::new();
        let mut selected = None;
        let mut coins = 10_000;
        for _ in 0..crate::items::inventory::INVENTORY_CAPACITY {
            inventory
                .add(Item::Pet {
                    key: "occupied".to_owned(),
                })
                .unwrap();
        }
        assert_eq!(
            purchase_or_select_pet(
                "spark",
                &mut inventory,
                &mut owned,
                &mut selected,
                &mut coins
            ),
            PetPurchase::BagFull
        );
        assert_eq!(coins, 10_000);
        inventory.remove(0).unwrap();
        assert_eq!(
            purchase_or_select_pet(
                "spark",
                &mut inventory,
                &mut owned,
                &mut selected,
                &mut coins
            ),
            PetPurchase::Purchased
        );
        assert_eq!(coins, 4_000);
        assert!(inventory.contains_pet("spark"));
        assert!(owned.contains(&"spark".to_owned()));
    }
}
