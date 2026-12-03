//! Character definitions and base attributes transcribed from the legacy game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClassId {
    Warrior,
    Archer,
    Mage,
    Hero,
    Summoner,
    Goon,
    Slime,
    Hakaishin,
    God,
}

impl ClassId {
    pub const ALL: [Self; 9] = [
        Self::Warrior,
        Self::Archer,
        Self::Mage,
        Self::Hero,
        Self::Summoner,
        Self::Goon,
        Self::Slime,
        Self::Hakaishin,
        Self::God,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Warrior => "warrior",
            Self::Archer => "archer",
            Self::Mage => "mage",
            Self::Hero => "hero",
            Self::Summoner => "summoner",
            Self::Goon => "goon",
            Self::Slime => "slime",
            Self::Hakaishin => "hakaishin",
            Self::God => "god",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|class| class.key() == key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassDefinition {
    pub id: ClassId,
    pub name: &'static str,
    pub emoji: &'static str,
    pub base_hp: f64,
    pub base_mana: f64,
    pub mana_regen: f64,
    pub move_speed: f64,
    pub damage: f64,
    pub range: f64,
    pub attack_rate_ms: f64,
    pub melee: bool,
    pub god_class: bool,
}

pub const CLASS_DEFINITIONS: [ClassDefinition; 9] = [
    ClassDefinition {
        id: ClassId::Warrior,
        name: "Chiến Binh",
        emoji: "🛡️",
        base_hp: 150.0,
        base_mana: 80.0,
        mana_regen: 3.2,
        move_speed: 145.0,
        damage: 58.0,
        range: 88.0,
        attack_rate_ms: 520.0,
        melee: false,
        god_class: false,
    },
    ClassDefinition {
        id: ClassId::Archer,
        name: "Cung Thủ",
        emoji: "🏹",
        base_hp: 105.0,
        base_mana: 100.0,
        mana_regen: 4.6,
        move_speed: 170.0,
        damage: 17.0,
        range: 285.0,
        attack_rate_ms: 470.0,
        melee: false,
        god_class: false,
    },
    ClassDefinition {
        id: ClassId::Mage,
        name: "Pháp Sư",
        emoji: "🪄",
        base_hp: 85.0,
        base_mana: 150.0,
        mana_regen: 7.2,
        move_speed: 130.0,
        damage: 23.0,
        range: 265.0,
        attack_rate_ms: 720.0,
        melee: false,
        god_class: false,
    },
    ClassDefinition {
        id: ClassId::Hero,
        name: "Anh Hùng",
        emoji: "⚔️",
        base_hp: 170.0,
        base_mana: 90.0,
        mana_regen: 3.6,
        move_speed: 150.0,
        damage: 40.0,
        range: 88.0,
        attack_rate_ms: 560.0,
        melee: true,
        god_class: false,
    },
    ClassDefinition {
        id: ClassId::Summoner,
        name: "Triệu Hồi Sư",
        emoji: "🐺",
        base_hp: 95.0,
        base_mana: 130.0,
        mana_regen: 5.4,
        move_speed: 135.0,
        damage: 14.0,
        range: 260.0,
        attack_rate_ms: 680.0,
        melee: false,
        god_class: false,
    },
    ClassDefinition {
        id: ClassId::Goon,
        name: "Tâm Goon",
        emoji: "💫",
        base_hp: 110.0,
        base_mana: 120.0,
        mana_regen: 5.0,
        move_speed: 140.0,
        damage: 20.0,
        range: 300.0,
        attack_rate_ms: 420.0,
        melee: false,
        god_class: false,
    },
    ClassDefinition {
        id: ClassId::Slime,
        name: "Slime",
        emoji: "🟢",
        base_hp: 80.0,
        base_mana: 120.0,
        mana_regen: 6.0,
        move_speed: 130.0,
        damage: 12.0,
        range: 70.0,
        attack_rate_ms: 800.0,
        melee: true,
        god_class: false,
    },
    ClassDefinition {
        id: ClassId::Hakaishin,
        name: "Thần Huỷ Diệt (Hakaishin)",
        emoji: "🟣",
        base_hp: 170.0,
        base_mana: 150.0,
        mana_regen: 7.0,
        move_speed: 145.0,
        damage: 46.0,
        range: 88.0,
        attack_rate_ms: 520.0,
        melee: true,
        god_class: false,
    },
    ClassDefinition {
        id: ClassId::God,
        name: "Đấng Tối Cao",
        emoji: "🌌",
        base_hp: 9_999_999.0,
        base_mana: 99_999.0,
        mana_regen: 99_999.0,
        move_speed: 180.0,
        damage: 9_999_999.0,
        range: 9_999.0,
        attack_rate_ms: 120.0,
        melee: false,
        god_class: true,
    },
];

pub fn definition(id: ClassId) -> &'static ClassDefinition {
    CLASS_DEFINITIONS
        .iter()
        .find(|entry| entry.id == id)
        .expect("every ClassId has a definition")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Character {
    pub class: ClassId,
    pub hp: f64,
    pub max_hp: f64,
    pub mana: f64,
    pub max_mana: f64,
    pub mana_regen: f64,
    pub move_speed: f64,
    pub damage: f64,
    pub range: f64,
    pub attack_rate_ms: f64,
}

impl Character {
    pub fn new(class: ClassId) -> Self {
        let base = definition(class);
        Self {
            class,
            hp: base.base_hp,
            max_hp: base.base_hp,
            mana: base.base_mana,
            max_mana: base.base_mana,
            mana_regen: base.mana_regen,
            move_speed: base.move_speed,
            damage: base.damage,
            range: base.range,
            attack_rate_ms: base.attack_rate_ms,
        }
    }

    pub fn uses_melee_auto_attack(&self) -> bool {
        self.class == ClassId::Warrior || definition(self.class).melee
    }

    pub fn heal_to_full(&mut self) {
        self.hp = self.max_hp;
        self.mana = self.max_mana;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_legacy_classes_have_stable_keys_and_definitions() {
        assert_eq!(ClassId::ALL.len(), 9);
        for class in ClassId::ALL {
            assert_eq!(ClassId::from_key(class.key()), Some(class));
            assert_eq!(definition(class).id, class);
        }
    }

    #[test]
    fn class_base_stats_match_source_values() {
        let warrior = Character::new(ClassId::Warrior);
        assert_eq!(warrior.max_hp, 150.0);
        assert_eq!(warrior.damage, 58.0);
        assert_eq!(warrior.attack_rate_ms, 520.0);

        let archer = Character::new(ClassId::Archer);
        assert_eq!(archer.move_speed, 170.0);
        assert_eq!(archer.range, 285.0);
    }

    #[test]
    fn god_class_is_marked_separately() {
        assert!(definition(ClassId::God).god_class);
    }

    #[test]
    fn warrior_and_declared_melee_classes_use_melee_auto_attack() {
        assert!(Character::new(ClassId::Warrior).uses_melee_auto_attack());
        assert!(Character::new(ClassId::Hero).uses_melee_auto_attack());
        assert!(Character::new(ClassId::Slime).uses_melee_auto_attack());
        assert!(!Character::new(ClassId::Archer).uses_melee_auto_attack());
    }
}
