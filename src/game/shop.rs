//! Native shop catalog and the purchase ordering used by the legacy shop.
use crate::items::inventory::{Inventory, Item};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShopSkill {
    pub key: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub tier: u8,
    pub price: u64,
    pub cooldown_seconds: u32,
}

pub const SHOP_SKILLS: [ShopSkill; 9] = [
    ShopSkill {
        key: "arrowBurst",
        name: "Loạt Tên Xuyên Phá",
        icon: "🏹",
        tier: 0,
        price: 700,
        cooldown_seconds: 6,
    },
    ShopSkill {
        key: "fireBolt",
        name: "Cầu Lửa Nhỏ",
        icon: "🔥",
        tier: 0,
        price: 550,
        cooldown_seconds: 5,
    },
    ShopSkill {
        key: "thornShield",
        name: "Lá Chắn Gai",
        icon: "🦔",
        tier: 0,
        price: 900,
        cooldown_seconds: 12,
    },
    ShopSkill {
        key: "iceStorm",
        name: "Bão Băng",
        icon: "❄️",
        tier: 1,
        price: 3_200,
        cooldown_seconds: 14,
    },
    ShopSkill {
        key: "chainLightning",
        name: "Tia Chớp Liên Hoàn",
        icon: "⚡",
        tier: 1,
        price: 3_600,
        cooldown_seconds: 13,
    },
    ShopSkill {
        key: "bigHeal",
        name: "Hồi Máu Lớn",
        icon: "💚",
        tier: 1,
        price: 2_800,
        cooldown_seconds: 20,
    },
    ShopSkill {
        key: "heavenDestroy",
        name: "Thiên Địa Huyền Diệt",
        icon: "🌟",
        tier: 2,
        price: 8_500,
        cooldown_seconds: 22,
    },
    ShopSkill {
        key: "nineDragons",
        name: "Cửu Long Giáng Thế",
        icon: "🐉",
        tier: 2,
        price: 9_000,
        cooldown_seconds: 24,
    },
    ShopSkill {
        key: "godBless",
        name: "Bất Tử Thần Thánh",
        icon: "✨",
        tier: 2,
        price: 7_800,
        cooldown_seconds: 26,
    },
];

pub fn shop_skill(key: &str) -> Option<&'static ShopSkill> {
    SHOP_SKILLS.iter().find(|skill| skill.key == key)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemPurchase {
    Purchased { slot: usize },
    InventoryFullCharged,
    NotEnoughGold,
}

/// Mirrors buyEquip/buyGem/buyPotion: validate gold, deduct the price, and
/// then attempt to add the item. In the legacy source the price is still
/// deducted and stock is refreshed even if the bag is full.
pub fn purchase_item(
    inventory: &mut Inventory,
    item: Item,
    price: u64,
    coins: &mut u64,
) -> ItemPurchase {
    if *coins < price {
        return ItemPurchase::NotEnoughGold;
    }
    *coins -= price;
    match inventory.add(item) {
        Ok(slot) => ItemPurchase::Purchased { slot },
        Err(_) => ItemPurchase::InventoryFullCharged,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillPurchase {
    Purchased { skill_index: usize },
    AlreadyOwned,
    UnknownSkill,
    NotEnoughGold,
}

/// Buys a one-time active shop skill. The caller connects the returned catalog
/// entry to the runtime ability dispatcher.
pub fn purchase_skill(key: &str, owned: &mut Vec<String>, coins: &mut u64) -> SkillPurchase {
    let Some(skill) = shop_skill(key) else {
        return SkillPurchase::UnknownSkill;
    };
    if owned.iter().any(|owned_key| owned_key == key) {
        return SkillPurchase::AlreadyOwned;
    }
    if *coins < skill.price {
        return SkillPurchase::NotEnoughGold;
    }
    *coins -= skill.price;
    owned.push(key.to_owned());
    let skill_index = SHOP_SKILLS
        .iter()
        .position(|entry| entry.key == key)
        .expect("looked up skill exists in catalog");
    SkillPurchase::Purchased { skill_index }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::inventory::{PotionKind, INVENTORY_CAPACITY};

    #[test]
    fn shop_skill_catalog_matches_all_nine_legacy_skills() {
        assert_eq!(SHOP_SKILLS.len(), 9);
        assert_eq!(shop_skill("arrowBurst").unwrap().price, 700);
        assert_eq!(shop_skill("nineDragons").unwrap().cooldown_seconds, 24);
        assert_eq!(shop_skill("godBless").unwrap().name, "Bất Tử Thần Thánh");
        assert!(shop_skill("not-a-skill").is_none());
    }

    #[test]
    fn item_purchase_charges_before_inventory_insert_like_legacy_shop() {
        let mut inventory = Inventory::default();
        for _ in 0..INVENTORY_CAPACITY {
            inventory.add(Item::Potion(PotionKind::Health)).unwrap();
        }
        let mut coins = 1_000;
        assert_eq!(
            purchase_item(
                &mut inventory,
                Item::Potion(PotionKind::Mana),
                350,
                &mut coins
            ),
            ItemPurchase::InventoryFullCharged
        );
        assert_eq!(coins, 650);
        assert!(inventory.is_full());
    }

    #[test]
    fn insufficient_gold_does_not_consume_item_slot_or_wallet() {
        let mut inventory = Inventory::default();
        let mut coins = 100;
        assert_eq!(
            purchase_item(
                &mut inventory,
                Item::Potion(PotionKind::Mana),
                350,
                &mut coins
            ),
            ItemPurchase::NotEnoughGold
        );
        assert!(inventory.is_empty());
        assert_eq!(coins, 100);
    }

    #[test]
    fn skill_purchase_is_one_time_and_deducts_the_exact_price() {
        let mut owned = Vec::new();
        let mut coins = 1_000;
        assert_eq!(
            purchase_skill("arrowBurst", &mut owned, &mut coins),
            SkillPurchase::Purchased { skill_index: 0 }
        );
        assert_eq!(coins, 300);
        assert_eq!(
            purchase_skill("arrowBurst", &mut owned, &mut coins),
            SkillPurchase::AlreadyOwned
        );
        assert_eq!(coins, 300);
    }
}
