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
}
