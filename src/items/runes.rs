//! Rune definitions, generated levels and stacking equipped effects.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RuneColor {
    Red,
    Blue,
    Gold,
}

impl RuneColor {
    pub const ALL: [Self; 3] = [Self::Red, Self::Blue, Self::Gold];
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuneDefinition {
    pub color: RuneColor,
    pub id: &'static str,
    pub name: &'static str,
    pub effects: [f64; 3],
}

pub const RUNE_DEFINITIONS: [RuneDefinition; 15] = [
    RuneDefinition {
        color: RuneColor::Red,
        id: "lifesteal",
        name: "Hút Máu",
        effects: [1.9, 2.6, 3.5],
    },
    RuneDefinition {
        color: RuneColor::Red,
        id: "sword",
        name: "Kiếm",
        effects: [0.15, 0.19, 0.90],
    },
    RuneDefinition {
        color: RuneColor::Red,
        id: "bow",
        name: "Cung Tên",
        effects: [0.15, 0.19, 0.50],
    },
    RuneDefinition {
        color: RuneColor::Red,
        id: "crit",
        name: "Chí Mạng",
        effects: [2.2, 2.8, 3.5],
    },
    RuneDefinition {
        color: RuneColor::Red,
        id: "knockback",
        name: "Đẩy Lùi",
        effects: [0.08, 0.12, 0.30],
    },
    RuneDefinition {
        color: RuneColor::Red,
        id: "firesword",
        name: "Kiếm Lửa",
        effects: [2.5, 3.1, 4.2],
    },
    RuneDefinition {
        color: RuneColor::Blue,
        id: "protect",
        name: "Bảo Vệ",
        effects: [1.5, 2.5, 3.5],
    },
    RuneDefinition {
        color: RuneColor::Blue,
        id: "heal",
        name: "Hồi Máu",
        effects: [0.15, 0.2, 0.25],
    },
    RuneDefinition {
        color: RuneColor::Blue,
        id: "strong",
        name: "Mạnh Mẽ",
        effects: [0.3, 0.5, 0.7],
    },
    RuneDefinition {
        color: RuneColor::Blue,
        id: "grow",
        name: "Tăng Trưởng",
        effects: [0.06, 0.1, 0.14],
    },
    RuneDefinition {
        color: RuneColor::Blue,
        id: "develop",
        name: "Phát Triển",
        effects: [0.48, 0.8, 2.12],
    },
    RuneDefinition {
        color: RuneColor::Gold,
        id: "shura",
        name: "Shura",
        effects: [4.0, 5.5, 7.0],
    },
    RuneDefinition {
        color: RuneColor::Gold,
        id: "blessing",
        name: "Blessing",
        effects: [4.0, 5.5, 7.0],
    },
    RuneDefinition {
        color: RuneColor::Gold,
        id: "reborn",
        name: "Reborn",
        effects: [2.5, 3.5, 4.5],
    },
    RuneDefinition {
        color: RuneColor::Gold,
        id: "lucky",
        name: "Lucky",
        effects: [4.0, 5.5, 7.0],
    },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rune {
    pub color: RuneColor,
    /// 0, 1, 2 correspond to the game's displayed levels 1, 2, 3.
    pub level: u8,
    pub definition_id: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuneData {
    pub keys: u64,
    pub bag: Vec<Rune>,
    pub equipped_red: Vec<Option<Rune>>,
    pub equipped_blue: Vec<Option<Rune>>,
    pub equipped_gold: Vec<Option<Rune>>,
}

impl Default for RuneData {
    fn default() -> Self {
        Self {
            keys: 0,
            bag: Vec::new(),
            equipped_red: Vec::new(),
            equipped_blue: Vec::new(),
            equipped_gold: Vec::new(),
        }
    }
}

impl RuneData {
    pub fn equipped(&self, color: RuneColor) -> &[Option<Rune>] {
        match color {
            RuneColor::Red => &self.equipped_red,
            RuneColor::Blue => &self.equipped_blue,
            RuneColor::Gold => &self.equipped_gold,
        }
    }

    pub fn equipped_mut(&mut self, color: RuneColor) -> &mut Vec<Option<Rune>> {
        match color {
            RuneColor::Red => &mut self.equipped_red,
            RuneColor::Blue => &mut self.equipped_blue,
            RuneColor::Gold => &mut self.equipped_gold,
        }
    }

    pub fn normalized(mut self) -> Self {
        // The source normalizer keeps only valid rune colors and level ranges.
        self.bag.retain(|rune| rune.level <= 2);
        for color in RuneColor::ALL {
            self.equipped_mut(color).retain(|rune| {
                rune.as_ref()
                    .is_none_or(|entry| entry.color == color && entry.level <= 2)
            });
        }
        self
    }
}

pub fn rune_level_from_roll(roll: f64) -> u8 {
    if roll < 0.85 {
        0
    } else if roll < 0.95 {
        1
    } else {
        2
    }
}

pub fn rune_color_from_index(index: usize) -> RuneColor {
    RuneColor::ALL[index % RuneColor::ALL.len()]
}

pub fn rune_definition(color: RuneColor, index: usize) -> &'static RuneDefinition {
    let entries: Vec<&RuneDefinition> = RUNE_DEFINITIONS
        .iter()
        .filter(|entry| entry.color == color)
        .collect();
    entries[index % entries.len()]
}

pub fn generate_rune(color_index: usize, level_roll: f64, definition_index: usize) -> Rune {
    let color = rune_color_from_index(color_index);
    let definition = rune_definition(color, definition_index);
    Rune {
        color,
        level: rune_level_from_roll(level_roll),
        definition_id: definition.id,
    }
}

/// Sum rune effects by definition ID, matching the legacy equipped-rune traversal.
pub fn rune_bonuses(data: &RuneData) -> BTreeMap<&'static str, f64> {
    let mut bonuses = BTreeMap::new();
    for color in RuneColor::ALL {
        for rune in data.equipped(color).iter().flatten() {
            if rune.color != color || rune.level > 2 {
                continue;
            }
            if let Some(definition) = RUNE_DEFINITIONS
                .iter()
                .find(|entry| entry.color == color && entry.id == rune.definition_id)
            {
                *bonuses.entry(definition.id).or_insert(0.0) +=
                    definition.effects[rune.level as usize];
            }
        }
    }
    bonuses
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuneRoll {
    pub color_index: usize,
    pub level_roll: f64,
    pub definition_index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuneChestError {
    NotEnoughKeys,
    InvalidRollCount,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuneSale {
    pub sold: usize,
    pub keys_gained: u64,
}

/// Opens count rune chests at 15 keys each. The caller supplies deterministic
/// random rolls; keys are only spent after the roll list has been validated.
pub fn open_rune_chests(
    data: &mut RuneData,
    count: usize,
    rolls: &[RuneRoll],
) -> Result<Vec<Rune>, RuneChestError> {
    if rolls.len() != count {
        return Err(RuneChestError::InvalidRollCount);
    }
    let cost = u64::try_from(count)
        .ok()
        .and_then(|count| count.checked_mul(15))
        .ok_or(RuneChestError::NotEnoughKeys)?;
    if data.keys < cost {
        return Err(RuneChestError::NotEnoughKeys);
    }
    let generated: Vec<Rune> = rolls
        .iter()
        .map(|roll| generate_rune(roll.color_index, roll.level_roll, roll.definition_index))
        .collect();
    data.keys -= cost;
    data.bag.extend(generated.iter().cloned());
    Ok(generated)
}

fn rune_score(rune: &Rune) -> f64 {
    let effect = RUNE_DEFINITIONS
        .iter()
        .find(|definition| definition.color == rune.color && definition.id == rune.definition_id)
        .map(|definition| definition.effects[rune.level.min(2) as usize])
        .unwrap_or(0.0);
    f64::from(rune.level) * 1000.0 + effect
}

/// Keeps the ten highest-score runes for each color in equipped slots and
/// moves all remaining runes back to the bag.
pub fn auto_equip_best_runes(data: &mut RuneData) -> usize {
    let original_bag = std::mem::take(&mut data.bag);
    let mut returned_to_bag = Vec::new();
    let mut changed = 0;

    for color in RuneColor::ALL {
        let old_equipped: Vec<Rune> = data.equipped_mut(color).drain(..).flatten().collect();
        let mut candidates: Vec<(Rune, bool)> = old_equipped
            .into_iter()
            .map(|rune| (rune, true))
            .collect();
        candidates.extend(
            original_bag
                .iter()
                .filter(|rune| rune.color == color)
                .cloned()
                .map(|rune| (rune, false)),
        );
        candidates.sort_by(|(a, _), (b, _)| rune_score(b).total_cmp(&rune_score(a)));

        changed += candidates
            .iter()
            .take(10)
            .filter(|(_, was_equipped)| !was_equipped)
            .count();

        let mut candidates = candidates.into_iter();
        let newly_equipped: Vec<Option<Rune>> = candidates
            .by_ref()
            .take(10)
            .map(|(rune, _)| Some(rune))
            .collect();
        returned_to_bag.extend(candidates.map(|(rune, _)| rune));
        *data.equipped_mut(color) = newly_equipped;
    }
    data.bag = returned_to_bag;
    changed
}

/// Sells bag runes beyond ten per color, retaining the ten highest-level
/// runes in that color. Each excess rune returns five keys.
pub fn sell_excess_runes(data: &mut RuneData) -> RuneSale {
    let mut keep = vec![false; data.bag.len()];
    for color in RuneColor::ALL {
        let mut indexes: Vec<usize> = data
            .bag
            .iter()
            .enumerate()
            .filter_map(|(index, rune)| (rune.color == color).then_some(index))
            .collect();
        indexes.sort_by_key(|index| std::cmp::Reverse(data.bag[*index].level));
        for index in indexes.into_iter().take(10) {
            keep[index] = true;
        }
    }
    let mut index = 0;
    data.bag.retain(|_| {
        let should_keep = keep[index];
        index += 1;
        should_keep
    });
    let sold = keep.iter().filter(|keep| !**keep).count();
    let keys_gained = (sold as u64).saturating_mul(5);
    data.keys = data.keys.saturating_add(keys_gained);
    RuneSale { sold, keys_gained }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rune_level_drop_rates_follow_the_85_10_5_distribution() {
        assert_eq!(rune_level_from_roll(0.84), 0);
        assert_eq!(rune_level_from_roll(0.85), 1);
        assert_eq!(rune_level_from_roll(0.95), 2);
    }

    #[test]
    fn generated_rune_uses_the_requested_color_and_definition() {
        let rune = generate_rune(0, 0.96, 3);
        assert_eq!(rune.color, RuneColor::Red);
        assert_eq!(rune.level, 2);
        assert_eq!(rune.definition_id, "crit");
    }

    #[test]
    fn equipped_effects_stack_by_definition_id() {
        let mut data = RuneData::default();
        data.equipped_red = vec![
            Some(Rune {
                color: RuneColor::Red,
                level: 0,
                definition_id: "crit",
            }),
            Some(Rune {
                color: RuneColor::Red,
                level: 2,
                definition_id: "crit",
            }),
        ];
        data.equipped_blue = vec![Some(Rune {
            color: RuneColor::Blue,
            level: 1,
            definition_id: "protect",
        })];
        let bonuses = rune_bonuses(&data);
        assert_eq!(bonuses["crit"], 5.7);
        assert_eq!(bonuses["protect"], 2.5);
    }

    #[test]
    fn wrong_color_or_invalid_level_does_not_grant_a_bonus() {
        let mut data = RuneData::default();
        data.equipped_red = vec![
            Some(Rune {
                color: RuneColor::Blue,
                level: 1,
                definition_id: "protect",
            }),
            Some(Rune {
                color: RuneColor::Red,
                level: 9,
                definition_id: "crit",
            }),
        ];
        assert!(rune_bonuses(&data).is_empty());
    }

    #[test]
    fn rune_chests_cost_fifteen_keys_and_append_generated_runes() {
        let mut data = RuneData {
            keys: 35,
            ..Default::default()
        };
        let rolls = [
            RuneRoll {
                color_index: 0,
                level_roll: 0.1,
                definition_index: 0,
            },
            RuneRoll {
                color_index: 2,
                level_roll: 0.97,
                definition_index: 3,
            },
        ];
        let generated = open_rune_chests(&mut data, 2, &rolls).unwrap();
        assert_eq!(generated.len(), 2);
        assert_eq!(data.keys, 5);
        assert_eq!(data.bag.len(), 2);
        assert_eq!(generated[1].color, RuneColor::Gold);
        assert_eq!(generated[1].level, 2);
    }

    #[test]
    fn rune_chest_validation_never_spends_keys_on_failure() {
        let mut data = RuneData {
            keys: 14,
            ..Default::default()
        };
        let roll = RuneRoll {
            color_index: 0,
            level_roll: 0.2,
            definition_index: 0,
        };
        assert_eq!(
            open_rune_chests(&mut data, 1, &[roll]),
            Err(RuneChestError::NotEnoughKeys)
        );
        assert_eq!(
            open_rune_chests(&mut data, 2, &[roll]),
            Err(RuneChestError::InvalidRollCount)
        );
        assert_eq!(data.keys, 14);
        assert!(data.bag.is_empty());
    }

    #[test]
    fn excess_runes_keep_top_ten_per_color_and_return_five_keys_each() {
        let mut data = RuneData {
            keys: 2,
            ..Default::default()
        };
        for level in [0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 2, 0] {
            data.bag.push(Rune {
                color: RuneColor::Red,
                level,
                definition_id: "crit",
            });
        }
        for level in 0..12 {
            data.bag.push(Rune {
                color: RuneColor::Blue,
                level: (level % 3) as u8,
                definition_id: "protect",
            });
        }
        let sale = sell_excess_runes(&mut data);
        assert_eq!(sale.sold, 4);
        assert_eq!(sale.keys_gained, 20);
        assert_eq!(data.keys, 22);
        assert_eq!(
            data.bag
                .iter()
                .filter(|r| r.color == RuneColor::Red)
                .count(),
            10
        );
        assert_eq!(
            data.bag
                .iter()
                .filter(|r| r.color == RuneColor::Blue)
                .count(),
            10
        );
    }

    #[test]
    fn automatic_rune_equipping_caps_each_color_at_ten() {
        let mut data = RuneData::default();
        for level in [0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 2, 0] {
            data.bag.push(Rune {
                color: RuneColor::Red,
                level,
                definition_id: "crit",
            });
        }
        data.bag.push(Rune {
            color: RuneColor::Blue,
            level: 2,
            definition_id: "protect",
        });
        let changed = auto_equip_best_runes(&mut data);
        assert_eq!(changed, 11);
        assert_eq!(data.equipped_red.len(), 10);
        assert_eq!(data.equipped_red[0].as_ref().unwrap().level, 2);
        assert_eq!(data.equipped_blue.len(), 1);
        assert_eq!(data.bag.len(), 2);
    }

    #[test]
    fn auto_equip_counts_bag_runes_even_when_their_values_match_equipped_runes() {
        let same = Rune {
            color: RuneColor::Red,
            level: 2,
            definition_id: "crit",
        };
        let mut data = RuneData::default();
        data.equipped_red = vec![Some(same.clone())];
        data.bag = vec![same];
        assert_eq!(auto_equip_best_runes(&mut data), 1);
        assert_eq!(data.equipped_red.len(), 2);
        assert!(data.bag.is_empty());
    }

}
