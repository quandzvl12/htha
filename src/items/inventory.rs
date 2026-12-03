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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryError {
    Full,
    InvalidSlot,
    EmptySlot,
    NotGem,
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
}
