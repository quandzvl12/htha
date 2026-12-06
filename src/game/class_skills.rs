//! Class-specific active ability slots and cooldown metadata.
use super::character::ClassId;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartingSkill {
    pub icon: &'static str,
    pub name: &'static str,
    pub mana_cost: f64,
    pub cooldown_seconds: f64,
}

const WARRIOR: [StartingSkill; 3] = [
    StartingSkill {
        icon: "⚔️",
        name: "Chém Liên Hoàn",
        mana_cost: 0.0,
        cooldown_seconds: 15.0,
    },
    StartingSkill {
        icon: "🛡️",
        name: "Cường Hoá Cơ Thể",
        mana_cost: 0.0,
        cooldown_seconds: 15.0,
    },
    StartingSkill {
        icon: "🔥",
        name: "Hoá Bất Tử",
        mana_cost: 0.0,
        cooldown_seconds: 20.0,
    },
];
const ARCHER: [StartingSkill; 3] = [
    StartingSkill {
        icon: "🏹",
        name: "Bắn Tốc 360°",
        mana_cost: 0.0,
        cooldown_seconds: 15.0,
    },
    StartingSkill {
        icon: "🌧️",
        name: "Mưa Tên",
        mana_cost: 0.0,
        cooldown_seconds: 20.0,
    },
    StartingSkill {
        icon: "💥",
        name: "Phát Nổ Bất Tử",
        mana_cost: 0.0,
        cooldown_seconds: 30.0,
    },
];
const MAGE: [StartingSkill; 3] = [
    StartingSkill {
        icon: "⚫",
        name: "Hố Đen",
        mana_cost: 0.0,
        cooldown_seconds: 0.5,
    },
    StartingSkill {
        icon: "🔇",
        name: "Câm Lặng Diện Rộng",
        mana_cost: 20.0,
        cooldown_seconds: 30.0,
    },
    StartingSkill {
        icon: "🏔️",
        name: "Tái Tạo Vạn Vật",
        mana_cost: 0.0,
        cooldown_seconds: 1000.0,
    },
];
const HERO: [StartingSkill; 3] = [
    StartingSkill {
        icon: "⚔️",
        name: "Chém Liên Hoàn",
        mana_cost: 0.0,
        cooldown_seconds: 20.0,
    },
    StartingSkill {
        icon: "🌀",
        name: "Địa Trận Cường Hoá",
        mana_cost: 0.0,
        cooldown_seconds: 15.0,
    },
    StartingSkill {
        icon: "👑",
        name: "Hoá Bất Tử",
        mana_cost: 0.0,
        cooldown_seconds: 30.0,
    },
];
const SUMMONER: [StartingSkill; 3] = [
    StartingSkill {
        icon: "📜",
        name: "Khế Ước",
        mana_cost: 0.0,
        cooldown_seconds: 20.0,
    },
    StartingSkill {
        icon: "💀",
        name: "Hồi Sinh Quân Đoàn",
        mana_cost: 0.0,
        cooldown_seconds: 25.0,
    },
    StartingSkill {
        icon: "👑",
        name: "Anh Linh Ngai Anh Hùng",
        mana_cost: 0.0,
        cooldown_seconds: 180.0,
    },
];
const GOON: [StartingSkill; 3] = [
    StartingSkill {
        icon: "🌟",
        name: "Tia Toàn Hướng",
        mana_cost: 20.0,
        cooldown_seconds: 10.0,
    },
    StartingSkill {
        icon: "✨",
        name: "Tinh Trùng Vàng",
        mana_cost: 25.0,
        cooldown_seconds: 20.0,
    },
    StartingSkill {
        icon: "👑",
        name: "Tinh Trùng Bạch Kim",
        mana_cost: 40.0,
        cooldown_seconds: 40.0,
    },
];
const SLIME: [StartingSkill; 3] = [
    StartingSkill {
        icon: "🟢",
        name: "Thuần Chủng",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "🍖",
        name: "Kẻ Săn Mồi",
        mana_cost: 0.0,
        cooldown_seconds: 30.0,
    },
    StartingSkill {
        icon: "💤",
        name: "---",
        mana_cost: 0.0,
        cooldown_seconds: 9999.0,
    },
];
const HAKAISHIN: [StartingSkill; 3] = [
    StartingSkill {
        icon: "🌀",
        name: "TP-Aura",
        mana_cost: 0.0,
        cooldown_seconds: 22.0,
    },
    StartingSkill {
        icon: "🟣",
        name: "Quả Cầu Hakai",
        mana_cost: 0.0,
        cooldown_seconds: 10.0,
    },
    StartingSkill {
        icon: "☄️",
        name: "Hạt Giống Huỷ Diệt",
        mana_cost: 0.0,
        cooldown_seconds: 30.0,
    },
];
const GOD: [StartingSkill; 15] = [
    StartingSkill {
        icon: "🌌",
        name: "Hư Vô Xuyên Thủng",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "⚫",
        name: "Hố Đen Hút Vũ Trụ",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "🌀",
        name: "Xoáy Tử Thần Tối Thượng",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "💫",
        name: "Tứ Phương Tuyệt Diệt",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "☄️",
        name: "Siêu Thiên Thạch Tối Thượng",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "⚡",
        name: "Sóng Địa Chấn Thần Thánh",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "🌠",
        name: "Phán Quyết Toàn Ải",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "💀",
        name: "Đại Tuyệt Tức Thần Thánh",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "🌑",
        name: "Hắc Ám Đông Lạnh",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "🔮",
        name: "Thiên La Địa Võng Tối Thượng",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "☠️",
        name: "Độc Trùng Vũ Trụ Tối Thượng",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "🌊",
        name: "Vòng Hủy Diệt Tam Trùng",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "👁️",
        name: "Diệt Thế Toàn Năng Tối Thượng",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "🩸",
        name: "Huyết Vũ Thiên Địa Tối Thượng",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
    StartingSkill {
        icon: "⭐",
        name: "CHUNG CỤC VÔ ĐỊCH",
        mana_cost: 0.0,
        cooldown_seconds: 0.0,
    },
];

pub fn starting_skills(class: ClassId) -> &'static [StartingSkill] {
    match class {
        ClassId::Warrior => &WARRIOR,
        ClassId::Archer => &ARCHER,
        ClassId::Mage => &MAGE,
        ClassId::Hero => &HERO,
        ClassId::Summoner => &SUMMONER,
        ClassId::Goon => &GOON,
        ClassId::Slime => &SLIME,
        ClassId::Hakaishin => &HAKAISHIN,
        ClassId::God => &GOD,
    }
}

/// Returns the starting abilities currently unlocked by the run level.
/// Most classes have a fixed list; Slime is the level-gated exception.
pub fn skills_for_level(class: ClassId, level: u32) -> Vec<StartingSkill> {
    if class != ClassId::Slime {
        return starting_skills(class).to_vec();
    }

    let mut skills = vec![SLIME[0]];
    if level >= 50 {
        skills.push(StartingSkill {
            icon: "👑",
            name: "Beelzebuth",
            mana_cost: 0.0,
            cooldown_seconds: 0.0,
        });
    } else if level >= 10 {
        skills.push(StartingSkill {
            icon: "🍖",
            name: "Kẻ Săn Mồi",
            mana_cost: 0.0,
            cooldown_seconds: 0.0,
        });
    }
    if level >= 100 {
        skills.push(StartingSkill {
            icon: "⚡",
            name: "Uriel",
            mana_cost: 0.0,
            cooldown_seconds: 50.0,
        });
    }
    if level >= 300 {
        skills.push(StartingSkill {
            icon: "🐉",
            name: "Shub-Niggurath",
            mana_cost: 0.0,
            cooldown_seconds: 500.0,
        });
    }
    skills
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_classes_have_three_starting_ability_slots() {
        for class in [
            ClassId::Warrior,
            ClassId::Archer,
            ClassId::Mage,
            ClassId::Hero,
            ClassId::Summoner,
            ClassId::Goon,
            ClassId::Slime,
            ClassId::Hakaishin,
        ] {
            assert_eq!(starting_skills(class).len(), 3);
        }
    }

    #[test]
    fn god_class_has_all_fifteen_named_ability_slots() {
        let skills = starting_skills(ClassId::God);
        assert_eq!(skills.len(), 15);
        assert_eq!(skills[14].name, "CHUNG CỤC VÔ ĐỊCH");
    }

    #[test]
    fn slime_ability_buttons_unlock_at_source_level_thresholds() {
        assert_eq!(skills_for_level(ClassId::Slime, 9).len(), 1);
        assert_eq!(skills_for_level(ClassId::Slime, 10)[1].name, "Kẻ Săn Mồi");
        assert_eq!(skills_for_level(ClassId::Slime, 49)[1].name, "Kẻ Săn Mồi");
        assert_eq!(skills_for_level(ClassId::Slime, 50)[1].name, "Beelzebuth");
        assert_eq!(skills_for_level(ClassId::Slime, 100)[2].name, "Uriel");
        assert_eq!(
            skills_for_level(ClassId::Slime, 300)[3].name,
            "Shub-Niggurath"
        );
        assert_eq!(skills_for_level(ClassId::Warrior, 300).len(), 3);
    }

    #[test]
    fn initial_skill_mana_and_cooldown_values_match_source() {
        assert_eq!(starting_skills(ClassId::Mage)[1].mana_cost, 20.0);
        assert_eq!(starting_skills(ClassId::Mage)[2].cooldown_seconds, 1000.0);
        assert_eq!(starting_skills(ClassId::Warrior)[0].cooldown_seconds, 15.0);
    }
}
