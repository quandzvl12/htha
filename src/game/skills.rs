//! Skill catalog metadata and modifier application.
pub const BASE_SKILL_COUNT: usize = 400;
pub const EXTRA_SKILL_COUNT: usize = 51;
pub const TOTAL_SKILL_COUNT: usize = BASE_SKILL_COUNT + EXTRA_SKILL_COUNT;
pub const SKILL_SCALE: f64 = 0.6;

const PREFIXES: [&str; 20] = [
    "Mũi Tên",
    "Lưỡi Kiếm",
    "Quả Cầu",
    "Linh Hồn",
    "Khiên",
    "Bước Chân",
    "Tia Chớp",
    "Vòng Sáng",
    "Lửa Thiêng",
    "Băng Giá",
    "Độc Tố",
    "Sức Mạnh",
    "Tinh Nhãn",
    "Cuồng Nộ",
    "Phước Lành",
    "Sấm Sét",
    "Bóng Đêm",
    "Cánh Gió",
    "Hạt Sao",
    "Vương Miện",
];
const SUFFIXES: [&str; 20] = [
    "Bùng Nổ",
    "Bội Phần",
    "Liên Hoàn",
    "Xuyên Phá",
    "Hút Máu",
    "Tăng Tốc",
    "Nảy Nảy",
    "Chí Mạng",
    "Hộ Thể",
    "Vĩnh Cửu",
    "Thiêu Đốt",
    "Đóng Băng",
    "Lôi Kích",
    "Phản Đòn",
    "Thợ Săn",
    "Thiên Phạt",
    "Bất Khuất",
    "Tinh Anh",
    "Hoàng Kim",
    "Tối Thượng",
];
const ICONS: [&str; 20] = [
    "🏹", "⚔️", "🔮", "👻", "🛡️", "👟", "⚡", "🌟", "🔥", "❄️", "☠️", "💪", "👁️", "😤", "🍀", "🌩️",
    "🌑", "🌪️", "🌠", "👑",
];
const ROMAN: [&str; 3] = ["I", "II", "III"];
const TIER_LEVELS: [u32; 3] = [1, 12, 28];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtraSkillType {
    pub key: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub values: [f64; 3],
}

pub const EXTRA_TYPES: [ExtraSkillType; 17] = [
    ExtraSkillType {
        key: "cdr",
        icon: "⏳",
        name: "Giảm Hồi Chiêu",
        values: [5.0, 10.0, 15.0],
    },
    ExtraSkillType {
        key: "asp",
        icon: "🎯",
        name: "Tăng Tốc Bắn",
        values: [8.0, 14.0, 20.0],
    },
    ExtraSkillType {
        key: "mc",
        icon: "💧",
        name: "Tiết Kiệm Mana",
        values: [8.0, 15.0, 25.0],
    },
    ExtraSkillType {
        key: "mov",
        icon: "💨",
        name: "Bước Chạy Như Gió",
        values: [5.0, 10.0, 15.0],
    },
    ExtraSkillType {
        key: "reg",
        icon: "💚",
        name: "Hồi Phục Liên Tục",
        values: [0.5, 1.0, 1.5],
    },
    ExtraSkillType {
        key: "hp",
        icon: "❤️",
        name: "Thể Phách Cường Tráng",
        values: [8.0, 15.0, 25.0],
    },
    ExtraSkillType {
        key: "rng",
        icon: "🦅",
        name: "Mắt Đại Bàng",
        values: [8.0, 15.0, 25.0],
    },
    ExtraSkillType {
        key: "mh",
        icon: "🔷",
        name: "Hấp Thụ Mana",
        values: [0.3, 0.6, 1.0],
    },
    ExtraSkillType {
        key: "boss",
        icon: "🐉",
        name: "Sát Thủ Diệt Boss",
        values: [10.0, 20.0, 35.0],
    },
    ExtraSkillType {
        key: "cdm",
        icon: "💢",
        name: "Chí Mạng Tàn Khốc",
        values: [20.0, 40.0, 70.0],
    },
    ExtraSkillType {
        key: "kh",
        icon: "🍖",
        name: "Hồi Máu Khi Diệt Quái",
        values: [1.0, 2.0, 3.0],
    },
    ExtraSkillType {
        key: "dg",
        icon: "🌫️",
        name: "Né Tránh",
        values: [4.0, 8.0, 12.0],
    },
    ExtraSkillType {
        key: "bm",
        icon: "💣",
        name: "Nổ Khi Diệt Quái",
        values: [15.0, 30.0, 50.0],
    },
    ExtraSkillType {
        key: "rv",
        icon: "👼",
        name: "Hồi Sinh",
        values: [30.0, 50.0, 70.0],
    },
    ExtraSkillType {
        key: "mg",
        icon: "🧲",
        name: "Nam Châm Đa Năng",
        values: [80.0, 160.0, 300.0],
    },
    ExtraSkillType {
        key: "all",
        icon: "✨",
        name: "Cường Hóa Toàn Diện",
        values: [6.0, 12.0, 18.0],
    },
    ExtraSkillType {
        key: "mp",
        icon: "🔮",
        name: "Bể Mana Sâu",
        values: [15.0, 30.0, 50.0],
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SkillEffect {
    SkillDamage(f64),
    NormalDamage(f64),
    Pierce(u32),
    Lifesteal(f64),
    AttackSpeed(f64),
    PierceAndSkillDamage { pierce: u32, skill_damage: f64 },
    CriticalChance(f64),
    DamageReduction(f64),
    ManaRegeneration(f64),
    Freeze(f64),
    DamageAndCritical { damage: f64, critical: f64 },
    Thorns(f64),
    FlatHp(f64),
    Experience(f64),
    Gold { multiplier: f64, flat_bonus: u64 },
    DamageAndSkillDamage { damage: f64, skill_damage: f64 },
    Extra { kind: u8, value: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkillModifiers {
    pub damage: f64,
    pub skill_damage: f64,
    pub rate: f64,
    pub pierce: u32,
    pub crit: f64,
    pub dr: f64,
    pub mana_regen: f64,
    pub hp_bonus: f64,
    pub xp: f64,
    pub gold: f64,
    pub freeze: f64,
    pub thorns: f64,
    pub cdr: f64,
    pub mana_cost: f64,
    pub move_p: f64,
    pub regen_p: f64,
    pub hp_p: f64,
    pub range_p: f64,
    pub mana_hit: f64,
    pub boss_damage: f64,
    pub crit_damage: f64,
    pub kill_heal: f64,
    pub dodge: f64,
    pub boom: f64,
    pub revive: u32,
    pub revive_hp: f64,
    pub magnet: f64,
    pub mana_p: f64,
    pub lifesteal: f64,
    pub coins: u64,
}

impl Default for SkillModifiers {
    fn default() -> Self {
        Self {
            damage: 1.0,
            skill_damage: 1.0,
            rate: 1.0,
            pierce: 1,
            crit: 0.0,
            dr: 0.0,
            mana_regen: 0.0,
            hp_bonus: 0.0,
            xp: 1.0,
            gold: 1.0,
            freeze: 0.0,
            thorns: 0.0,
            cdr: 0.0,
            mana_cost: 0.0,
            move_p: 0.0,
            regen_p: 0.0,
            hp_p: 0.0,
            range_p: 0.0,
            mana_hit: 0.0,
            boss_damage: 0.0,
            crit_damage: 0.0,
            kill_heal: 0.0,
            dodge: 0.0,
            boom: 0.0,
            revive: 0,
            revive_hp: 0.0,
            magnet: 0.0,
            mana_p: 0.0,
            lifesteal: 0.0,
            coins: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SkillEntry {
    pub id: usize,
    pub name: String,
    pub icon: &'static str,
    pub unlock_level: u32,
    pub effect: SkillEffect,
}

fn scaled(base: f64, group: usize) -> f64 {
    (base * (1.0 + group as f64 * 0.05) * SKILL_SCALE)
        .round()
        .max(1.0)
}

fn extra_effect(kind: usize, value: f64) -> SkillEffect {
    SkillEffect::Extra {
        kind: kind as u8,
        value,
    }
}

pub fn skill_effect(id: usize) -> Option<SkillEffect> {
    if id < BASE_SKILL_COUNT {
        let group = id / 20;
        let slot = id % 20;
        let t = 1.0 + group as f64 * 0.05;
        let effect = match slot {
            0 => SkillEffect::SkillDamage(scaled(10.0, group)),
            1 => SkillEffect::NormalDamage(scaled(8.0, group)),
            2 => SkillEffect::Pierce(1),
            3 => SkillEffect::Pierce(2),
            4 => SkillEffect::Lifesteal(scaled(2.0, group)),
            5 => SkillEffect::AttackSpeed(scaled(6.0, group).min(30.0)),
            6 => SkillEffect::PierceAndSkillDamage {
                pierce: 1,
                skill_damage: scaled(5.0, group),
            },
            7 => SkillEffect::CriticalChance(scaled(5.0, group)),
            8 => SkillEffect::DamageReduction(scaled(3.0, group)),
            9 => SkillEffect::ManaRegeneration((1.5 * t).round()),
            10 => SkillEffect::SkillDamage(scaled(8.0, group)),
            11 => SkillEffect::Freeze(0.5),
            12 => SkillEffect::DamageAndCritical {
                damage: scaled(5.0, group),
                critical: scaled(2.0, group),
            },
            13 => SkillEffect::Thorns(scaled(40.0, group)),
            14 => SkillEffect::NormalDamage(scaled(8.0, group)),
            15 => SkillEffect::SkillDamage(scaled(14.0, group)),
            16 => SkillEffect::FlatHp(scaled(15.0, group)),
            17 => SkillEffect::Experience(scaled(10.0, group)),
            18 => SkillEffect::Gold {
                multiplier: scaled(10.0, group),
                flat_bonus: 30,
            },
            _ => SkillEffect::DamageAndSkillDamage {
                damage: scaled(8.0, group),
                skill_damage: scaled(10.0, group),
            },
        };
        return Some(effect);
    }

    let extra_index = id.checked_sub(BASE_SKILL_COUNT)?;
    if extra_index >= EXTRA_SKILL_COUNT {
        return None;
    }
    let kind = extra_index / 3;
    let tier = extra_index % 3;
    Some(extra_effect(kind, EXTRA_TYPES[kind].values[tier]))
}

fn multiply_percent(current: f64, percent: f64) -> f64 {
    current * (1.0 + percent / 100.0)
}

impl SkillModifiers {
    pub fn apply(&mut self, effect: SkillEffect) {
        match effect {
            SkillEffect::SkillDamage(value) => {
                self.skill_damage = multiply_percent(self.skill_damage, value)
            }
            SkillEffect::NormalDamage(value) => self.damage = multiply_percent(self.damage, value),
            SkillEffect::Pierce(value) => self.pierce = self.pierce.saturating_add(value),
            SkillEffect::Lifesteal(value) => self.lifesteal += value / 100.0,
            SkillEffect::AttackSpeed(value) => self.rate *= 1.0 - value / 100.0,
            SkillEffect::PierceAndSkillDamage {
                pierce,
                skill_damage,
            } => {
                self.pierce = self.pierce.saturating_add(pierce);
                self.skill_damage = multiply_percent(self.skill_damage, skill_damage);
            }
            SkillEffect::CriticalChance(value) => self.crit += value / 100.0,
            SkillEffect::DamageReduction(value) => self.dr += value / 100.0,
            SkillEffect::ManaRegeneration(value) => self.mana_regen += value,
            SkillEffect::Freeze(value) => self.freeze += value,
            SkillEffect::DamageAndCritical { damage, critical } => {
                self.damage = multiply_percent(self.damage, damage);
                self.crit += critical / 100.0;
            }
            SkillEffect::Thorns(value) => self.thorns += value / 100.0,
            SkillEffect::FlatHp(value) => self.hp_bonus += value,
            SkillEffect::Experience(value) => self.xp = multiply_percent(self.xp, value),
            SkillEffect::Gold {
                multiplier,
                flat_bonus,
            } => {
                self.gold = multiply_percent(self.gold, multiplier);
                self.coins = self.coins.saturating_add(flat_bonus);
            }
            SkillEffect::DamageAndSkillDamage {
                damage,
                skill_damage,
            } => {
                self.damage = multiply_percent(self.damage, damage);
                self.skill_damage = multiply_percent(self.skill_damage, skill_damage);
            }
            SkillEffect::Extra { kind, value } => self.apply_extra(kind as usize, value),
        }
    }

    fn apply_extra(&mut self, kind: usize, value: f64) {
        match kind {
            0 => self.cdr = (self.cdr + value / 100.0).min(0.6),
            1 => self.rate = (self.rate * (1.0 - value / 100.0)).max(0.3),
            2 => self.mana_cost = (self.mana_cost + value / 100.0).min(0.6),
            3 => self.move_p = (self.move_p + value / 100.0).min(0.6),
            4 => self.regen_p += value / 100.0,
            5 => self.hp_p = (1.0 + self.hp_p) * (1.0 + value / 100.0) - 1.0,
            6 => self.range_p = (self.range_p + value / 100.0).min(1.0),
            7 => self.mana_hit += value,
            8 => self.boss_damage = (1.0 + self.boss_damage) * (1.0 + value / 100.0) - 1.0,
            9 => self.crit_damage += value / 100.0,
            10 => self.kill_heal += value / 100.0,
            11 => self.dodge = (self.dodge + value / 100.0).min(0.4),
            12 => self.boom += value / 100.0,
            13 => {
                self.revive = self.revive.saturating_add(1);
                self.revive_hp = self.revive_hp.max(value / 100.0);
            }
            14 => self.magnet = (self.magnet + value / 100.0).min(5.0),
            15 => {
                self.damage = multiply_percent(self.damage, value);
                self.skill_damage = multiply_percent(self.skill_damage, value);
            }
            16 => self.mana_p = (1.0 + self.mana_p) * (1.0 + value / 100.0) - 1.0,
            _ => {}
        }
    }
}

pub fn skill_entry(id: usize) -> Option<SkillEntry> {
    let effect = skill_effect(id)?;
    if id < BASE_SKILL_COUNT {
        let group = id / 20;
        let slot = id % 20;
        Some(SkillEntry {
            id,
            name: format!("{} {}", PREFIXES[group], SUFFIXES[slot]),
            icon: ICONS[group],
            unlock_level: 1,
            effect,
        })
    } else {
        let extra = id - BASE_SKILL_COUNT;
        let kind = extra / 3;
        let tier = extra % 3;
        Some(SkillEntry {
            id,
            name: format!("{} {}", EXTRA_TYPES[kind].name, ROMAN[tier]),
            icon: EXTRA_TYPES[kind].icon,
            unlock_level: TIER_LEVELS[tier],
            effect,
        })
    }
}

pub fn skill_catalog() -> Vec<SkillEntry> {
    (0..TOTAL_SKILL_COUNT).filter_map(skill_entry).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_catalog_has_four_hundred_base_and_fifty_one_extra_skills() {
        let catalog = skill_catalog();
        assert_eq!(catalog.len(), 451);
        assert_eq!(catalog[0].name, "Mũi Tên Bùng Nổ");
        assert_eq!(catalog[399].name, "Vương Miện Tối Thượng");
        assert_eq!(catalog[400].name, "Giảm Hồi Chiêu I");
        assert_eq!(catalog[450].name, "Bể Mana Sâu III");
    }

    #[test]
    fn base_skill_scaling_uses_group_and_global_scale() {
        assert_eq!(skill_effect(0), Some(SkillEffect::SkillDamage(6.0)));
        assert_eq!(skill_effect(20), Some(SkillEffect::SkillDamage(6.0)));
        assert_eq!(skill_effect(380), Some(SkillEffect::SkillDamage(12.0)));
        assert!(skill_effect(451).is_none());
    }

    #[test]
    fn core_skill_effects_modify_the_same_multipliers_and_counters() {
        let mut modifiers = SkillModifiers::default();
        modifiers.apply(SkillEffect::SkillDamage(10.0));
        modifiers.apply(SkillEffect::Pierce(2));
        modifiers.apply(SkillEffect::Gold {
            multiplier: 10.0,
            flat_bonus: 30,
        });
        assert!((modifiers.skill_damage - 1.1).abs() < 1e-12);
        assert_eq!(modifiers.pierce, 3);
        assert!((modifiers.gold - 1.1).abs() < 1e-12);
        assert_eq!(modifiers.coins, 30);
    }

    #[test]
    fn extra_skills_apply_caps_and_special_unlock_levels() {
        let mut modifiers = SkillModifiers::default();
        modifiers.apply(skill_effect(400).unwrap());
        modifiers.apply(skill_effect(401).unwrap());
        modifiers.apply(skill_effect(402).unwrap());
        assert!((modifiers.cdr - 0.3).abs() < 1e-12);
        assert_eq!(skill_entry(401).unwrap().unlock_level, 12);
        assert_eq!(skill_entry(402).unwrap().unlock_level, 28);
        for id in [403, 406, 409] {
            modifiers.apply(skill_effect(id).unwrap());
        }
        assert!(modifiers.rate >= 0.3);
    }

    #[test]
    fn non_positive_catalog_ids_are_not_indexed_as_skills() {
        assert!(skill_entry(TOTAL_SKILL_COUNT).is_none());
    }
}
