//! Fixed 10-page x 20-slot inventory, item wrappers and gem socket operations.
use super::equipment::{Equipment, Gem};

pub const INVENTORY_PAGES: usize = 10;
pub const SLOTS_PER_PAGE: usize = 20;
pub const INVENTORY_CAPACITY: usize = INVENTORY_PAGES * SLOTS_PER_PAGE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PotionKind {
    Health,
    Mana,
    Revive,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PotionDefinition {
    pub kind: PotionKind,
    pub name: &'static str,
    pub value: u32,
    pub heal_fraction: f64,
    pub mana_fraction: f64,
    pub revive_charges: u32,
    pub price: u64,
}

pub const POTION_DEFINITIONS: [PotionDefinition; 3] = [
    PotionDefinition {
        kind: PotionKind::Health,
        name: "Bình Máu Lớn",
        value: 150,
        heal_fraction: 0.5,
        mana_fraction: 0.0,
        revive_charges: 0,
        price: 400,
    },
    PotionDefinition {
        kind: PotionKind::Mana,
        name: "Bình Mana Lớn",
        value: 120,
        heal_fraction: 0.0,
        mana_fraction: 1.0,
        revive_charges: 0,
        price: 350,
    },
    PotionDefinition {
        kind: PotionKind::Revive,
        name: "Đá Hồi Sinh",
        value: 2500,
        heal_fraction: 0.0,
        mana_fraction: 0.0,
        revive_charges: 1,
        price: 4500,
    },
];

pub fn potion_definition(kind: PotionKind) -> &'static PotionDefinition {
    POTION_DEFINITIONS
        .iter()
        .find(|definition| definition.kind == kind)
        .expect("every potion kind has a definition")
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Equipment(Equipment),
    Gem(Gem),
    Potion(PotionKind),
    Pet { key: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryError {
    Full,
    InvalidSlot,
    EmptySlot,
    NotGem,
    NotPotion,
    NotSellable,
    NoSocketCapacity,
    NoEmptySlotForGem,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Inventory {
    slots: Vec<Option<Item>>,
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            slots: (0..INVENTORY_CAPACITY).map(|_| None).collect(),
        }
    }
}

impl Inventory {
    pub fn len(&self) -> usize {
        self.slots.iter().filter(|slot| slot.is_some()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_full(&self) -> bool {
        self.find_empty().is_none()
    }

    pub fn contains_pet(&self, key: &str) -> bool {
        self.slots
            .iter()
            .flatten()
            .any(|item| matches!(item, Item::Pet { key: owned_key } if owned_key == key))
    }

    /// Returns a flattened slot index. Page and slot are index / 20 and index % 20.
    pub fn find_empty(&self) -> Option<usize> {
        self.slots.iter().position(Option::is_none)
    }

    pub fn add(&mut self, item: Item) -> Result<usize, InventoryError> {
        let index = self.find_empty().ok_or(InventoryError::Full)?;
        self.slots[index] = Some(item);
        Ok(index)
    }

    pub fn get(&self, index: usize) -> Result<&Item, InventoryError> {
        self.slots
            .get(index)
            .ok_or(InventoryError::InvalidSlot)?
            .as_ref()
            .ok_or(InventoryError::EmptySlot)
    }

    pub fn get_mut(&mut self, index: usize) -> Result<&mut Item, InventoryError> {
        self.slots
            .get_mut(index)
            .ok_or(InventoryError::InvalidSlot)?
            .as_mut()
            .ok_or(InventoryError::EmptySlot)
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, &Item)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(index, item)| item.as_ref().map(|item| (index, item)))
    }

    pub fn replace_slot(
        &mut self,
        index: usize,
        item: Option<Item>,
    ) -> Result<Option<Item>, InventoryError> {
        let slot = self
            .slots
            .get_mut(index)
            .ok_or(InventoryError::InvalidSlot)?;
        Ok(std::mem::replace(slot, item))
    }

    pub fn remove(&mut self, index: usize) -> Result<Item, InventoryError> {
        self.slots
            .get_mut(index)
            .ok_or(InventoryError::InvalidSlot)?
            .take()
            .ok_or(InventoryError::EmptySlot)
    }

    /// Split flat index into legacy page and slot coordinates.
    pub fn page_slot(index: usize) -> Option<(usize, usize)> {
        if index >= INVENTORY_CAPACITY {
            None
        } else {
            Some((index / SLOTS_PER_PAGE, index % SLOTS_PER_PAGE))
        }
    }
}

/// Moves a gem from the bag into a piece of equipment. The gem is only removed
/// after all validation succeeds, so a failed operation cannot lose the item.
pub fn socket_gem(
    inventory: &mut Inventory,
    gem_slot: usize,
    equipment: &mut Equipment,
) -> Result<(), InventoryError> {
    if equipment.socket_capacity == 0 || equipment.gems.len() >= equipment.socket_capacity as usize
    {
        return Err(InventoryError::NoSocketCapacity);
    }
    let gem = match inventory.get(gem_slot)? {
        Item::Gem(gem) => gem.clone(),
        _ => return Err(InventoryError::NotGem),
    };
    inventory.remove(gem_slot)?;
    equipment.gems.push(gem);
    Ok(())
}

/// Removes one socketed gem only when a bag slot is available.
pub fn unsocket_gem(
    inventory: &mut Inventory,
    equipment: &mut Equipment,
    gem_index: usize,
) -> Result<usize, InventoryError> {
    if gem_index >= equipment.gems.len() {
        return Err(InventoryError::InvalidSlot);
    }
    let slot = inventory
        .find_empty()
        .ok_or(InventoryError::NoEmptySlotForGem)?;
    let gem = equipment.gems.remove(gem_index);
    inventory.add(Item::Gem(gem))?;
    Ok(slot)
}

#[derive(Clone, Debug, PartialEq)]
pub struct PotionUseState {
    pub hp: f64,
    pub max_hp: f64,
    pub mana: f64,
    pub max_mana: f64,
    pub revive_charges: u32,
    pub revive_hp_fraction: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PotionUseResult {
    pub hp_restored: f64,
    pub mana_restored: f64,
    pub revive_charge_added: bool,
}

/// Uses and consumes one potion from the selected inventory slot. Health and
/// mana potions restore capped values; a revive stone adds one future revive.
pub fn use_potion(
    inventory: &mut Inventory,
    slot: usize,
    state: &mut PotionUseState,
) -> Result<PotionUseResult, InventoryError> {
    let kind = match inventory.get(slot)? {
        Item::Potion(kind) => *kind,
        _ => return Err(InventoryError::NotPotion),
    };
    let mut result = PotionUseResult {
        hp_restored: 0.0,
        mana_restored: 0.0,
        revive_charge_added: false,
    };
    match kind {
        PotionKind::Health => {
            let before = state.hp;
            state.hp =
                (state.hp + state.max_hp * potion_definition(kind).heal_fraction).min(state.max_hp);
            result.hp_restored = state.hp - before;
        }
        PotionKind::Mana => {
            let before = state.mana;
            state.mana = (state.mana + state.max_mana * potion_definition(kind).mana_fraction)
                .min(state.max_mana);
            result.mana_restored = state.mana - before;
        }
        PotionKind::Revive => {
            let definition = potion_definition(kind);
            state.revive_charges = state
                .revive_charges
                .saturating_add(definition.revive_charges);
            state.revive_hp_fraction = state.revive_hp_fraction.max(0.5);
            result.revive_charge_added = definition.revive_charges > 0;
        }
    }
    inventory.remove(slot)?;
    Ok(result)
}

/// Mirrors sellValue(): equipment sale value is recalculated from rarity,
/// stage and enhancement, and socketed gem value is added. Pets are not sellable.
pub fn sell_value(item: &Item, stage: u32) -> Option<u64> {
    match item {
        Item::Pet { .. } => None,
        Item::Equipment(equipment) => {
            let rarity = super::equipment::RARITIES
                .get(equipment.rarity.min(4) as usize)
                .expect("rarity is clamped to 0..=4");
            let base_value = if equipment.base_value == 0 {
                equipment.value
            } else {
                equipment.base_value
            };
            let stage_factor = 1.0 + stage.max(1) as f64 * 0.02;
            let enhance_factor = 1.0 + equipment.enhance as f64 * 0.25;
            let recalculated = (300.0 * stage_factor * rarity.multiplier.powf(0.9) * enhance_factor)
                .round() as u64;
            let base = base_value.max(recalculated);
            let gem_value = equipment.gems.iter().map(|gem| gem.value).sum::<u64>();
            Some(base.saturating_add(gem_value))
        }
        Item::Gem(gem) => Some(gem.value),
        Item::Potion(kind) => Some(u64::from(potion_definition(*kind).value)),
    }
}

/// Removes the item only after confirming it is sellable, then credits the
/// wallet. A pet never leaves the bag through the sale path.
pub fn sell_from_slot(
    inventory: &mut Inventory,
    slot: usize,
    stage: u32,
    coins: &mut u64,
) -> Result<u64, InventoryError> {
    let value = sell_value(inventory.get(slot)?, stage).ok_or(InventoryError::NotSellable)?;
    inventory.remove(slot)?;
    *coins = coins.saturating_add(value);
    Ok(value)
}

pub fn gem_bonus_sum(equipment: &[Option<&Equipment>; 2], stat: &str) -> f64 {
    equipment
        .iter()
        .filter_map(|item| *item)
        .flat_map(|item| item.gems.iter())
        .filter(|gem| {
            super::equipment::GEM_DEFINITIONS
                .iter()
                .find(|definition| definition.kind == gem.kind)
                .is_some_and(|definition| definition.stat == stat)
        })
        .map(|gem| gem.bonus_value)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::equipment::{generate_gem, generate_weapon, GenerationRolls};

    fn sample_weapon() -> Equipment {
        generate_weapon(
            2,
            10,
            10,
            20.0,
            GenerationRolls {
                stat_variation: 0.0,
                set_chance: 0.9,
                damage_reduction_variation: 0.0,
                set_index: 0,
                name_index: 0,
            },
        )
    }

    #[test]
    fn inventory_has_the_original_two_hundred_slots() {
        let inventory = Inventory::default();
        assert_eq!(INVENTORY_CAPACITY, 200);
        assert!(inventory.is_empty());
        assert!(!inventory.is_full());
        assert_eq!(Inventory::page_slot(0), Some((0, 0)));
        assert_eq!(Inventory::page_slot(199), Some((9, 19)));
        assert_eq!(Inventory::page_slot(200), None);
    }

    #[test]
    fn add_uses_first_empty_slot_and_remove_clears_it() {
        let mut inventory = Inventory::default();
        assert_eq!(inventory.add(Item::Gem(generate_gem(0, 0))), Ok(0));
        assert_eq!(inventory.len(), 1);
        assert!(matches!(inventory.remove(0), Ok(Item::Gem(_))));
        assert!(inventory.is_empty());
    }

    #[test]
    fn socket_and_unsocket_move_gems_without_duplication() {
        let mut inventory = Inventory::default();
        inventory.add(Item::Gem(generate_gem(1, 0))).unwrap();
        let mut weapon = sample_weapon();
        socket_gem(&mut inventory, 0, &mut weapon).unwrap();
        assert_eq!(inventory.len(), 0);
        assert_eq!(weapon.gems.len(), 1);

        assert_eq!(unsocket_gem(&mut inventory, &mut weapon, 0), Ok(0));
        assert_eq!(inventory.len(), 1);
        assert!(weapon.gems.is_empty());
    }

    #[test]
    fn failed_socket_leaves_bag_and_equipment_unchanged() {
        let mut inventory = Inventory::default();
        inventory.add(Item::Potion(PotionKind::Health)).unwrap();
        let mut weapon = sample_weapon();
        let before = weapon.clone();
        assert_eq!(
            socket_gem(&mut inventory, 0, &mut weapon),
            Err(InventoryError::NotGem)
        );
        assert_eq!(weapon, before);
        assert_eq!(inventory.len(), 1);
    }

    #[test]
    fn socketed_gem_bonuses_sum_across_both_equipment_slots() {
        let mut weapon = sample_weapon();
        let mut armor = weapon.clone();
        weapon.gems.push(generate_gem(0, 0));
        armor.gems.push(generate_gem(0, 0));
        assert_eq!(gem_bonus_sum(&[Some(&weapon), Some(&armor)], "dmg"), 10.0);
    }

    #[test]
    fn potions_apply_their_effect_and_are_consumed() {
        let mut inventory = Inventory::default();
        inventory.add(Item::Potion(PotionKind::Health)).unwrap();
        let mut state = PotionUseState {
            hp: 40.0,
            max_hp: 100.0,
            mana: 20.0,
            max_mana: 100.0,
            revive_charges: 0,
            revive_hp_fraction: 0.0,
        };
        let result = use_potion(&mut inventory, 0, &mut state).unwrap();
        assert_eq!(result.hp_restored, 50.0);
        assert_eq!(state.hp, 90.0);
        assert!(inventory.is_empty());

        inventory.add(Item::Potion(PotionKind::Mana)).unwrap();
        let result = use_potion(&mut inventory, 0, &mut state).unwrap();
        assert_eq!(result.mana_restored, 80.0);
        assert_eq!(state.mana, 100.0);
        assert!(inventory.is_empty());
    }

    #[test]
    fn revive_stone_adds_one_charge_and_sets_half_hp_revival() {
        let mut inventory = Inventory::default();
        inventory.add(Item::Potion(PotionKind::Revive)).unwrap();
        let mut state = PotionUseState {
            hp: 0.0,
            max_hp: 500.0,
            mana: 0.0,
            max_mana: 100.0,
            revive_charges: 2,
            revive_hp_fraction: 0.25,
        };
        let result = use_potion(&mut inventory, 0, &mut state).unwrap();
        assert!(result.revive_charge_added);
        assert_eq!(state.revive_charges, 3);
        assert_eq!(state.revive_hp_fraction, 0.5);
    }

    #[test]
    fn wrong_item_cannot_be_consumed_as_a_potion() {
        let mut inventory = Inventory::default();
        inventory.add(Item::Gem(generate_gem(0, 0))).unwrap();
        let mut state = PotionUseState {
            hp: 50.0,
            max_hp: 100.0,
            mana: 25.0,
            max_mana: 100.0,
            revive_charges: 0,
            revive_hp_fraction: 0.0,
        };
        assert_eq!(
            use_potion(&mut inventory, 0, &mut state),
            Err(InventoryError::NotPotion)
        );
        assert_eq!(inventory.len(), 1);
    }

    #[test]
    fn pet_cannot_be_sold_and_equipment_sale_includes_socketed_gems() {
        let pet = Item::Pet {
            key: "fox".to_owned(),
        };
        assert_eq!(sell_value(&pet, 10), None);

        let mut weapon = sample_weapon();
        let gem = generate_gem(1, 0);
        let gem_value = gem.value;
        weapon.gems.push(gem);
        let sale = sell_value(&Item::Equipment(weapon.clone()), 10).unwrap();
        assert_eq!(sale, weapon.base_value + gem_value);
    }

    #[test]
    fn selling_removes_item_and_credits_wallet_once() {
        let mut inventory = Inventory::default();
        inventory.add(Item::Potion(PotionKind::Health)).unwrap();
        let mut coins = 100;
        assert_eq!(sell_from_slot(&mut inventory, 0, 1, &mut coins), Ok(150));
        assert_eq!(coins, 250);
        assert!(inventory.is_empty());
        assert_eq!(
            sell_from_slot(&mut inventory, 0, 1, &mut coins),
            Err(InventoryError::EmptySlot)
        );
        assert_eq!(coins, 250);
    }
}
