//! Experience, profile progression and dungeon-floor progression.
pub const MAX_DUNGEONS: u32 = 300;
pub const STAGES_PER_DUNGEON: u32 = 10;
pub const MAX_STAGES: u32 = MAX_DUNGEONS * STAGES_PER_DUNGEON;
pub const MAX_PLAYER_LEVEL: u32 = 800;
pub const MAX_PROFILE_LEVEL: u32 = 100;

const DUNGEON_REGIONS: [&str; 20] = [
    "Rừng Cấm",
    "Hầm Mộ",
    "Hang Băng",
    "Tháp Lửa",
    "Vực Sâu",
    "Pháo Đài",
    "Sa Mạc Đỏ",
    "Đầm Lầy",
    "Cổng Hư Không",
    "Điện Thờ",
    "Mê Cung",
    "Thành Phố Đổ Nát",
    "Núi Tàn Tích",
    "Đảo Sương",
    "Biển Đen",
    "Thung Lũng",
    "Rạn Pha Lê",
    "Hoang Mạc",
    "Linh Sơn",
    "Chiến Trường",
];
const DUNGEON_ASPECTS: [&str; 16] = [
    "Huyết Nguyệt",
    "Bóng Tối",
    "Tro Tàn",
    "Lôi Đình",
    "Sương Giá",
    "Hỏa Diệm",
    "Hư Vô",
    "Phong Ấn",
    "Thần Thú",
    "Linh Hồn",
    "Cổ Long",
    "Ma Vương",
    "Vạn Kiếp",
    "Hắc Nhật",
    "Tinh Vân",
    "Vĩnh Hằng",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelUpResult {
    pub gained_levels: u32,
    pub new_level: u32,
    pub current_xp: f64,
    pub xp_required: u64,
    pub profile_xp_awarded: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LevelProgress {
    pub level: u32,
    pub xp: f64,
    pub xp_required: u64,
}

impl Default for LevelProgress {
    fn default() -> Self {
        Self {
            level: 1,
            xp: 0.0,
            xp_required: 80,
        }
    }
}

impl LevelProgress {
    pub fn new(level: u32, xp: f64) -> Self {
        let level = level.clamp(1, MAX_PLAYER_LEVEL);
        let xp_required = if level <= 1 {
            80_u64
        } else {
            80_u64 + u64::from(level) * 24
        };
        let xp = if xp.is_finite() {
            xp.max(0.0).min((xp_required - 1) as f64)
        } else {
            0.0
        };
        Self {
            level,
            xp,
            xp_required,
        }
    }

    /// The game starts at 80 XP. After leveling up to L, the next
    /// threshold is floor(80 + L * 24); level 800 is the cap.
    pub fn gain_xp(&mut self, base_xp: f64, xp_multiplier: f64) -> LevelUpResult {
        // The source uses (player.mods.xp || 1), so zero and NaN both default to 1.
        let multiplier = if xp_multiplier == 0.0 || !xp_multiplier.is_finite() {
            1.0
        } else {
            xp_multiplier
        };
        let raw_gain = base_xp * multiplier;
        let gained = if raw_gain.is_finite() { raw_gain } else { 0.0 };
        let profile_xp_awarded = gained.max(0.0).floor() as u64;
        self.xp += gained;

        let old_level = self.level;
        while self.xp >= self.xp_required as f64 && self.level < MAX_PLAYER_LEVEL {
            self.xp -= self.xp_required as f64;
            self.level += 1;
            self.xp_required = 80_u64 + u64::from(self.level) * 24;
        }
        if self.level >= MAX_PLAYER_LEVEL {
            self.xp = (self.xp_required - 1) as f64;
        }

        LevelUpResult {
            gained_levels: self.level - old_level,
            new_level: self.level,
            current_xp: self.xp,
            xp_required: self.xp_required,
            profile_xp_awarded,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProfileGain {
    pub gained_levels: u32,
    pub level: u32,
    pub progress: u64,
    pub next_level_xp: u64,
}

/// Account profile XP is separate from in-run character XP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileProgress {
    pub level: u32,
    pub total_xp: u64,
    pub level_xp: u64,
}

impl Default for ProfileProgress {
    fn default() -> Self {
        Self {
            level: 1,
            total_xp: 0,
            level_xp: 0,
        }
    }
}

impl ProfileProgress {
    pub fn next_level_xp(level: u32) -> u64 {
        (120 + level * 30) as u64
    }

    pub fn add_xp(&mut self, amount: u64) -> ProfileGain {
        let old_level = self.level;
        self.total_xp = self.total_xp.saturating_add(amount);
        self.level_xp = self.level_xp.saturating_add(amount);
        while self.level < MAX_PROFILE_LEVEL && self.level_xp >= Self::next_level_xp(self.level) {
            self.level_xp -= Self::next_level_xp(self.level);
            self.level += 1;
        }
        if self.level >= MAX_PROFILE_LEVEL {
            self.level_xp = 0;
        }
        ProfileGain {
            gained_levels: self.level - old_level,
            level: self.level,
            progress: self.level_xp,
            next_level_xp: if self.level >= MAX_PROFILE_LEVEL {
                0
            } else {
                Self::next_level_xp(self.level)
            },
        }
    }

    pub fn from_total_xp(total_xp: u64) -> Self {
        let mut progress = Self::default();
        progress.add_xp(total_xp);
        progress
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StageAdvance {
    pub previous_stage: u32,
    pub stage: u32,
    pub max_hp_increase: u32,
    /// Direct heal applied by advanceFromMarket before startStage's 25% heal.
    pub direct_heal: u32,
    /// jumpStages explicitly fills HP after starting the new stage.
    pub heal_to_full: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageProgress {
    pub stage: u32,
    pub max_hp_bonus: u32,
}

impl Default for StageProgress {
    fn default() -> Self {
        Self {
            stage: 1,
            max_hp_bonus: 0,
        }
    }
}

impl StageProgress {
    pub fn is_market_stage(stage: u32, challenge_mode: bool) -> bool {
        !challenge_mode
            && stage % STAGES_PER_DUNGEON == STAGES_PER_DUNGEON - 1
            && stage < MAX_STAGES
    }

    pub fn is_boss_stage(stage: u32) -> bool {
        stage % STAGES_PER_DUNGEON == 0
    }

    pub fn advance_from_market(&mut self, current_hp: u32, max_hp: u32) -> Option<StageAdvance> {
        if self.stage >= MAX_STAGES {
            return None;
        }
        let previous_stage = self.stage;
        self.stage += 1;
        self.max_hp_bonus = self.max_hp_bonus.saturating_add(100);
        let direct_heal = current_hp
            .saturating_add(100)
            .min(max_hp.saturating_add(100))
            .saturating_sub(current_hp);
        Some(StageAdvance {
            previous_stage,
            stage: self.stage,
            max_hp_increase: 100,
            direct_heal,
            heal_to_full: false,
        })
    }

    /// Mirrors jumpStages(n): stage is capped at 3,000, max HP gets +100
    /// for the requested n, and current HP is fully restored.
    pub fn jump_stages(&mut self, count: u32) -> StageAdvance {
        let previous_stage = self.stage;
        self.stage = self.stage.saturating_add(count).min(MAX_STAGES);
        self.max_hp_bonus = self
            .max_hp_bonus
            .saturating_add(100_u32.saturating_mul(count));
        StageAdvance {
            previous_stage,
            stage: self.stage,
            max_hp_increase: 100_u32.saturating_mul(count),
            direct_heal: 0,
            heal_to_full: true,
        }
    }
}

pub fn dungeon_number(stage: u32) -> u32 {
    stage.max(1).div_ceil(STAGES_PER_DUNGEON).min(MAX_DUNGEONS)
}

pub fn floor_number(stage: u32) -> u32 {
    (stage.max(1) - 1) % STAGES_PER_DUNGEON + 1
}

pub fn dungeon_name(number: u32) -> String {
    if number == 1 {
        return "Dungeon Tân Thủ".to_owned();
    }
    let index = number.saturating_sub(2) as usize;
    let region = DUNGEON_REGIONS[(index / DUNGEON_ASPECTS.len()) % DUNGEON_REGIONS.len()];
    let aspect = DUNGEON_ASPECTS[index % DUNGEON_ASPECTS.len()];
    format!("Dungeon {region} {aspect}")
}

pub fn dungeon_rank(number: u32) -> &'static str {
    match number {
        0..=1 => "Tân Thủ",
        2..=20 => "Đồng",
        21..=60 => "Bạc",
        61..=120 => "Vàng",
        121..=180 => "Kim Cương",
        181..=240 => "Huyền Thoại",
        241..=280 => "Thần Thoại",
        _ => "Huỷ Diệt",
    }
}

pub fn current_stage_name(stage: u32) -> String {
    let dungeon = dungeon_number(stage);
    format!(
        "{} • Ải {}/{} • Bậc {}",
        dungeon_name(dungeon),
        floor_number(stage),
        STAGES_PER_DUNGEON,
        dungeon_rank(dungeon)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_xp_starts_at_80_and_uses_level_scaled_thresholds() {
        let mut progress = LevelProgress::default();
        let first = progress.gain_xp(80.0, 1.0);
        assert_eq!(first.gained_levels, 1);
        assert_eq!(progress.level, 2);
        assert_eq!(progress.xp_required, 128);
        let second = progress.gain_xp(128.0, 1.0);
        assert_eq!(second.gained_levels, 1);
        assert_eq!(progress.level, 3);
        assert_eq!(progress.xp_required, 152);
    }

    #[test]
    fn fractional_run_xp_is_preserved_but_profile_xp_is_floored() {
        let mut progress = LevelProgress::default();
        let result = progress.gain_xp(2.5, 1.0);
        assert_eq!(result.current_xp, 2.5);
        assert_eq!(result.profile_xp_awarded, 2);
    }

    #[test]
    fn level_cap_prevents_overflow_and_keeps_one_xp_below_threshold() {
        let mut progress = LevelProgress::new(799, 0.0);
        progress.gain_xp(1_000_000.0, 1.0);
        assert_eq!(progress.level, MAX_PLAYER_LEVEL);
        assert_eq!(progress.xp, (progress.xp_required - 1) as f64);
    }

    #[test]
    fn profile_progress_uses_its_separate_threshold_formula() {
        let mut profile = ProfileProgress::default();
        let gain = profile.add_xp(150);
        assert_eq!(gain.level, 2);
        assert_eq!(gain.progress, 0);
        assert_eq!(gain.next_level_xp, 180);
    }

    #[test]
    fn market_and_boss_floors_match_legacy_stage_numbers() {
        assert!(StageProgress::is_market_stage(9, false));
        assert!(!StageProgress::is_market_stage(9, true));
        assert!(StageProgress::is_boss_stage(10));
        assert!(!StageProgress::is_boss_stage(9));
        assert!(!StageProgress::is_market_stage(3000, false));
    }

    #[test]
    fn stage_jumps_are_capped_but_hp_bonus_uses_requested_count() {
        let mut stages = StageProgress {
            stage: 2998,
            max_hp_bonus: 0,
        };
        let jump = stages.jump_stages(20);
        assert_eq!(jump.stage, 3000);
        assert_eq!(jump.max_hp_increase, 2000);
        assert_eq!(stages.max_hp_bonus, 2000);
        assert!(jump.heal_to_full);
        assert_eq!(jump.direct_heal, 0);
    }

    #[test]
    fn market_advance_applies_a_direct_one_hundred_hp_heal() {
        let mut stages = StageProgress {
            stage: 9,
            max_hp_bonus: 0,
        };
        let advance = stages.advance_from_market(50, 100).unwrap();
        assert_eq!(advance.stage, 10);
        assert_eq!(advance.direct_heal, 100);
        assert!(!advance.heal_to_full);
    }

    #[test]
    fn dungeon_labels_follow_source_rank_boundaries() {
        assert_eq!(dungeon_rank(20), "Đồng");
        assert_eq!(dungeon_rank(21), "Bạc");
        assert_eq!(floor_number(10), 10);
        assert_eq!(dungeon_number(11), 2);
    }
}
