//! Source-derived Dinh Hanh boss skill catalog metadata.
//!
//! The legacy catalog is assembled in index.html around lines 2117-2236.
//! This module ports the unlock schedule and cast-selection limits independently
//! of rendering and effect execution. Individual effect bodies remain a separate
//! gameplay-parity task.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossSkillFamily {
    Early,
    ElementalMechanic,
    Special,
    ApexElemental,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossSkillDefinition {
    /// Dungeon boss tier at which this entry is appended to the legacy catalog.
    pub unlock_tier: u32,
    /// Plain skill name, or the mechanism name when `element` is present.
    pub name: &'static str,
    /// Present for the 19–100 elemental mechanism catalog and tier-101+ apex catalog.
    pub element: Option<&'static str>,
    pub family: BossSkillFamily,
}

impl BossSkillDefinition {
    pub fn display_name(self) -> String {
        match self.element {
            Some(element) => format!("{} · {}", self.name, element),
            None => self.name.to_owned(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BossCastRules {
    pub damage_scale: f64,
    pub max_concurrent_casts: usize,
    pub requested_casts: usize,
    pub unlocked_skill_count: usize,
    /// The legacy cast always includes the newest entry in source catalog order.
    pub mandatory_latest_skill: BossSkillDefinition,
}

pub const EARLY_SKILL_COUNT: usize = 9;
pub const ELEMENTAL_MECHANIC_TIER_COUNT: usize = 82;
pub const SPECIAL_SKILL_COUNT: usize = 22;
pub const APEX_MECHANIC_COUNT: usize = 22;
pub const ELEMENT_COUNT: usize = 8;
pub const APEX_SKILL_COUNT: usize = APEX_MECHANIC_COUNT * ELEMENT_COUNT;
pub const TOTAL_SKILL_COUNT: usize =
    EARLY_SKILL_COUNT + ELEMENTAL_MECHANIC_TIER_COUNT + SPECIAL_SKILL_COUNT + APEX_SKILL_COUNT;

const EARLY_SKILLS: [(u32, &str); EARLY_SKILL_COUNT] = [
    (9, "Phán Quyết Địa Ngục"),
    (10, "Thiên Lôi Phạt"),
    (11, "Vòng Vây Tử Thần"),
    (12, "Đầm Độc Vĩnh Cửu"),
    (13, "Tia Hủy Diệt Quét Ngang"),
    (14, "Lời Nguyền Suy Kiệt"),
    (15, "Gọi Hồn Quân Đoàn"),
    (16, "Lưỡi Hái Quay Vòng"),
    (17, "Tường Đao"),
];

/// The 8 elemental status effects in their original JavaScript array order.
pub const ELEMENTS: [&str; ELEMENT_COUNT] = [
    "Hỏa Ngục",
    "Băng Hà",
    "Lôi Điện",
    "Độc Dược",
    "Bóng Đêm",
    "Thánh Quang",
    "Hư Không",
    "Huyết Sắc",
];

/// The 11 mechanism names used by the tier 19–100 rotating catalog.
pub const MECHANICS: [&str; 11] = [
    "Xoắn Ốc",
    "Long Tức",
    "Cầu Truy Hồn",
    "Thiên Thạch",
    "Thập Tự Quang",
    "Hấp Lực",
    "Sóng Xung Kích",
    "Phân Thân",
    "Hấp Linh",
    "Chớp Đao",
    "Thiểm Kích",
];

/// The HTML comment says 20, but the actual BOSS_SPECIAL_2 array contains 22 entries.
const SPECIAL_SKILLS: [(u32, &str); SPECIAL_SKILL_COUNT] = [
    (20, "Đại Hồng Thủy"),
    (22, "Ngục Tối Ngàn Tia"),
    (25, "Bão Thần Sấm"),
    (28, "Địa Ngục Mở Cửa"),
    (30, "Chuỗi Tia Laze"),
    (33, "Độc Trùng Vũ Trụ"),
    (36, "Vòng Hủy Diệt Đôi"),
    (40, "Siêu Thiên Thạch"),
    (43, "Lưỡi Dao Xoay"),
    (46, "Sóng Địa Chấn"),
    (50, "Quyết Chiến Chi Địa"),
    (54, "Tứ Phương Đoạt Mệnh"),
    (58, "Thiên La Địa Võng"),
    (62, "Huyết Vũ Thiên Địa"),
    (66, "Xoáy Tử Thần"),
    (70, "Đại Tuyệt Tức"),
    (75, "Phán Quyết Toàn Ải"),
    (80, "Tận Thế Lai"),
    (85, "Thế Giới Kết Thúc"),
    (90, "Diệt Thế Toàn Năng"),
    (95, "Hư Vô Nuốt Chửng"),
    (100, "CHUNG CỤC VÔ ĐỊCH"),
];

/// The HTML comment says 20, but BOSS_APEX_MECH contains 22 mechanisms.
const APEX_MECHANICS: [&str; APEX_MECHANIC_COUNT] = [
    "Gương Ảnh Liên Hoàn",
    "Đoạn Giới Liên Trảm",
    "Trọng Lực Sụp Đổ",
    "Long Tức Ngũ Hành",
    "Xiềng Xích Linh Hồn",
    "Ấn Phong Kỹ Năng",
    "Địa Mạch Chấn Động",
    "Mưa Sao Xuyên Giới",
    "Huyết Nguyệt Cuồng Triều",
    "Vực Thẳm Xoáy Nghiền",
    "Vạn Kiếm Quy Tông",
    "Thiên Hà Thập Tự",
    "Săn Đuổi U Ảnh",
    "Lôi Võng Đa Tầng",
    "Thời Khắc Đứt Đoạn",
    "Triệu Hồi Quân Đoàn",
    "Vòng Xoáy Khe Sinh",
    "Ảnh Trảm Bật Nảy",
    "Ngục Ấn Tứ Phương",
    "Tâm Bão Nguyên Tố",
    "Sao Rơi Liên Hoàn",
    "Hải Triều Năng Lượng",
];

/// Returns the complete catalog in the same append order as the legacy BOSS_NEW
/// array. The tier-18 "Huyết Cuồng" entry is intentionally absent: it has no
/// cast function in JavaScript and only enables the independent enrage check.
pub fn skill_catalog() -> Vec<BossSkillDefinition> {
    let mut catalog = Vec::with_capacity(TOTAL_SKILL_COUNT);

    for (unlock_tier, name) in EARLY_SKILLS {
        catalog.push(BossSkillDefinition {
            unlock_tier,
            name,
            element: None,
            family: BossSkillFamily::Early,
        });
    }

    // Legacy: for T=19..=100, k=T-19, mechanic=k%11, element=(k/11)%8.
    for unlock_tier in 19..=100 {
        let offset = (unlock_tier - 19) as usize;
        catalog.push(BossSkillDefinition {
            unlock_tier,
            name: MECHANICS[offset % MECHANICS.len()],
            element: Some(ELEMENTS[(offset / MECHANICS.len()) % ELEMENTS.len()]),
            family: BossSkillFamily::ElementalMechanic,
        });
    }

    // BOSS_SPECIAL_2 is appended after the 19–100 mechanism entries.
    for (unlock_tier, name) in SPECIAL_SKILLS {
        catalog.push(BossSkillDefinition {
            unlock_tier,
            name,
            element: None,
            family: BossSkillFamily::Special,
        });
    }

    // Legacy unlock = 101 + floor(index * 199 / (176 - 1)).
    for (mechanic_index, name) in APEX_MECHANICS.iter().copied().enumerate() {
        for (element_index, element) in ELEMENTS.iter().copied().enumerate() {
            let index = mechanic_index * ELEMENTS.len() + element_index;
            let unlock_tier =
                101 + ((index * 199) / (APEX_SKILL_COUNT - 1)) as u32;
            catalog.push(BossSkillDefinition {
                unlock_tier,
                name,
                element: Some(element),
                family: BossSkillFamily::ApexElemental,
            });
        }
    }

    debug_assert_eq!(catalog.len(), TOTAL_SKILL_COUNT);
    catalog
}

/// Calculate the catalog/cast limits used by the legacy bossCastNew function.
/// Random selection of the remaining entries is deliberately left to the
/// runtime RNG; this helper exposes only deterministic source rules.
pub fn cast_rules(tier: u32) -> Option<BossCastRules> {
    if tier < 9 {
        return None;
    }

    let catalog = skill_catalog();
    let unlocked: Vec<_> = catalog
        .into_iter()
        .filter(|skill| skill.unlock_tier <= tier)
        .collect();
    let mandatory_latest_skill = *unlocked.last()?;
    let max_concurrent_casts = if tier >= 101 { 5 } else { 4 };
    let requested_casts = (1 + ((tier - 9) / 5) as usize).min(max_concurrent_casts);

    Some(BossCastRules {
        damage_scale: (1.0 + f64::from(tier - 9) * 0.03).min(6.0),
        max_concurrent_casts,
        requested_casts: requested_casts.min(unlocked.len()),
        unlocked_skill_count: unlocked.len(),
        mandatory_latest_skill,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_catalog_counts_match_executable_arrays_not_stale_comments() {
        let catalog = skill_catalog();
        assert_eq!(catalog.len(), 289);
        assert_eq!(
            catalog
                .iter()
                .filter(|skill| skill.family == BossSkillFamily::Early)
                .count(),
            9
        );
        assert_eq!(
            catalog
                .iter()
                .filter(|skill| skill.family == BossSkillFamily::ElementalMechanic)
                .count(),
            82
        );
        assert_eq!(
            catalog
                .iter()
                .filter(|skill| skill.family == BossSkillFamily::Special)
                .count(),
            22
        );
        assert_eq!(
            catalog
                .iter()
                .filter(|skill| skill.family == BossSkillFamily::ApexElemental)
                .count(),
            176
        );
    }

    #[test]
    fn tier_nineteen_to_one_hundred_rotates_mechanics_then_elements() {
        let catalog = skill_catalog();
        let tier_19 = catalog
            .iter()
            .find(|skill| skill.unlock_tier == 19)
            .unwrap();
        let tier_29 = catalog
            .iter()
            .find(|skill| {
                skill.unlock_tier == 29 && skill.family == BossSkillFamily::ElementalMechanic
            })
            .unwrap();
        let tier_30 = catalog
            .iter()
            .find(|skill| {
                skill.unlock_tier == 30 && skill.family == BossSkillFamily::ElementalMechanic
            })
            .unwrap();
        let tier_100 = catalog
            .iter()
            .find(|skill| {
                skill.unlock_tier == 100 && skill.family == BossSkillFamily::ElementalMechanic
            })
            .unwrap();

        assert_eq!(tier_19.name, "Xoắn Ốc");
        assert_eq!(tier_19.element, Some("Hỏa Ngục"));
        assert_eq!(tier_29.name, "Thiểm Kích");
        assert_eq!(tier_29.element, Some("Hỏa Ngục"));
        assert_eq!(tier_30.name, "Xoắn Ốc");
        assert_eq!(tier_30.element, Some("Băng Hà"));
        assert_eq!(tier_100.name, "Thập Tự Quang");
        assert_eq!(tier_100.element, Some("Huyết Sắc"));
    }

    #[test]
    fn special_catalog_contains_all_twenty_two_executable_entries() {
        let catalog = skill_catalog();
        let special: Vec<_> = catalog
            .iter()
            .filter(|skill| skill.family == BossSkillFamily::Special)
            .collect();

        assert_eq!(special.first().unwrap().unlock_tier, 20);
        assert_eq!(special.last().unwrap().unlock_tier, 100);
        assert_eq!(special.last().unwrap().name, "CHUNG CỤC VÔ ĐỊCH");
        assert!(special.iter().any(|skill| skill.name == "Thiên La Địa Võng"));
        assert!(special.iter().any(|skill| skill.name == "Hải Triều Năng Lượng"));
    }

    #[test]
    fn apex_catalog_has_twenty_two_mechanics_across_eight_elements() {
        let catalog = skill_catalog();
        let apex: Vec<_> = catalog
            .iter()
            .filter(|skill| skill.family == BossSkillFamily::ApexElemental)
            .collect();

        assert_eq!(apex.len(), 22 * 8);
        assert_eq!(
            apex.iter()
                .map(|skill| skill.name)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            22
        );
        assert_eq!(
            apex.iter()
                .map(|skill| skill.element)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            8
        );
        assert_eq!(
            apex.iter().map(|skill| skill.unlock_tier).min(),
            Some(101)
        );
        assert_eq!(
            apex.iter().map(|skill| skill.unlock_tier).max(),
            Some(300)
        );
    }

    #[test]
    fn cast_rules_match_legacy_scale_and_pick_caps() {
        assert_eq!(cast_rules(8), None);

        let tier_9 = cast_rules(9).unwrap();
        assert_eq!(tier_9.damage_scale, 1.0);
        assert_eq!(tier_9.requested_casts, 1);
        assert_eq!(tier_9.max_concurrent_casts, 4);

        let tier_100 = cast_rules(100).unwrap();
        assert_eq!(tier_100.damage_scale, 3.73);
        assert_eq!(tier_100.requested_casts, 4);
        assert_eq!(tier_100.max_concurrent_casts, 4);
        assert_eq!(tier_100.mandatory_latest_skill.name, "CHUNG CỤC VÔ ĐỊCH");

        let tier_101 = cast_rules(101).unwrap();
        assert_eq!(tier_101.requested_casts, 5);
        assert_eq!(tier_101.max_concurrent_casts, 5);
        assert_eq!(tier_101.mandatory_latest_skill.unlock_tier, 101);

        let tier_300 = cast_rules(300).unwrap();
        assert_eq!(tier_300.damage_scale, 6.0);
        assert_eq!(tier_300.mandatory_latest_skill.unlock_tier, 300);
    }
}
