//! Permanent account achievements and claim validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Achievement {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub reward_gold: u64,
    pub target: u64,
    pub goal: AchievementGoal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AchievementGoal {
    TotalKills,
    MaximumStage,
    BossesKilled,
    TotalGold,
    MaximumEnhancement,
    PetVarieties,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AchievementStats {
    pub total_kills: u64,
    pub max_stage: u32,
    pub total_gold: u64,
    pub bosses_killed: u64,
    pub max_enhancement: u8,
    pub pet_varieties: u8,
}

impl Achievement {
    pub fn progress(self, stats: AchievementStats) -> u64 {
        match self.goal {
            AchievementGoal::TotalKills => stats.total_kills,
            AchievementGoal::MaximumStage => stats.max_stage as u64,
            AchievementGoal::BossesKilled => stats.bosses_killed,
            AchievementGoal::TotalGold => stats.total_gold,
            AchievementGoal::MaximumEnhancement => stats.max_enhancement as u64,
            AchievementGoal::PetVarieties => stats.pet_varieties as u64,
        }
    }

    pub fn is_complete(self, stats: AchievementStats) -> bool {
        self.progress(stats) >= self.target
    }
}

pub const ACHIEVEMENTS: [Achievement; 16] = [
    Achievement {
        id: "kill100",
        name: "Sát Thủ Tập Sự",
        description: "Giết 100 quái",
        reward_gold: 500,
        target: 100,
        goal: AchievementGoal::TotalKills,
    },
    Achievement {
        id: "kill1000",
        name: "Đồ Tể Chiến Trường",
        description: "Giết 1.000 quái",
        reward_gold: 3_000,
        target: 1_000,
        goal: AchievementGoal::TotalKills,
    },
    Achievement {
        id: "kill10000",
        name: "Thần Chết",
        description: "Giết 10.000 quái",
        reward_gold: 20_000,
        target: 10_000,
        goal: AchievementGoal::TotalKills,
    },
    Achievement {
        id: "stage10",
        name: "Khởi Hành",
        description: "Đạt ải 10",
        reward_gold: 300,
        target: 10,
        goal: AchievementGoal::MaximumStage,
    },
    Achievement {
        id: "stage100",
        name: "Lữ Khách Kiên Định",
        description: "Đạt ải 100",
        reward_gold: 5_000,
        target: 100,
        goal: AchievementGoal::MaximumStage,
    },
    Achievement {
        id: "stage500",
        name: "Huyền Thoại Sống",
        description: "Đạt ải 500",
        reward_gold: 30_000,
        target: 500,
        goal: AchievementGoal::MaximumStage,
    },
    Achievement {
        id: "stage1000",
        name: "Vượt Qua Giới Hạn",
        description: "Đạt ải 1000",
        reward_gold: 100_000,
        target: 1_000,
        goal: AchievementGoal::MaximumStage,
    },
    Achievement {
        id: "stage3000",
        name: "Chinh Phục 300 Dungeon",
        description: "Hoàn thành 300 dungeon (3.000 ải)",
        reward_gold: 300_000,
        target: 3_000,
        goal: AchievementGoal::MaximumStage,
    },
    Achievement {
        id: "boss5",
        name: "Sát Boss",
        description: "Hạ gục Boss Dinh Hanh 5 lần",
        reward_gold: 2_000,
        target: 5,
        goal: AchievementGoal::BossesKilled,
    },
    Achievement {
        id: "boss50",
        name: "Nỗi Kinh Hoàng Của Boss",
        description: "Hạ gục Boss Dinh Hanh 50 lần",
        reward_gold: 15_000,
        target: 50,
        goal: AchievementGoal::BossesKilled,
    },
    Achievement {
        id: "gold10k",
        name: "Trọc Phú",
        description: "Kiếm tổng cộng 10.000 vàng",
        reward_gold: 1_000,
        target: 10_000,
        goal: AchievementGoal::TotalGold,
    },
    Achievement {
        id: "gold100k",
        name: "Đại Gia",
        description: "Kiếm tổng cộng 100.000 vàng",
        reward_gold: 10_000,
        target: 100_000,
        goal: AchievementGoal::TotalGold,
    },
    Achievement {
        id: "enhance5",
        name: "Thợ Rèn Tập Sự",
        description: "Cường hóa 1 món đồ lên +5",
        reward_gold: 2_000,
        target: 5,
        goal: AchievementGoal::MaximumEnhancement,
    },
    Achievement {
        id: "enhance10",
        name: "Đại Sư Rèn Đúc",
        description: "Cường hóa 1 món đồ lên +10 (tối đa)",
        reward_gold: 12_000,
        target: 10,
        goal: AchievementGoal::MaximumEnhancement,
    },
    Achievement {
        id: "pet3",
        name: "Người Bạn Đồng Hành",
        description: "Sở hữu 3 loại thú cưng khác nhau",
        reward_gold: 4_000,
        target: 3,
        goal: AchievementGoal::PetVarieties,
    },
    Achievement {
        id: "pet5",
        name: "Vườn Thú Riêng",
        description: "Sở hữu đủ 5 loại thú cưng",
        reward_gold: 10_000,
        target: 5,
        goal: AchievementGoal::PetVarieties,
    },
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AchievementBook {
    pub claimed_ids: Vec<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimResult {
    Claimed { reward_gold: u64 },
    UnknownAchievement,
    AlreadyClaimed,
    NotComplete,
}

impl AchievementBook {
    pub fn claim(&mut self, id: &str, stats: AchievementStats, coins: &mut u64) -> ClaimResult {
        let Some(achievement) = ACHIEVEMENTS.iter().find(|achievement| achievement.id == id) else {
            return ClaimResult::UnknownAchievement;
        };
        if self.claimed_ids.contains(&achievement.id) {
            return ClaimResult::AlreadyClaimed;
        }
        if !achievement.is_complete(stats) {
            return ClaimResult::NotComplete;
        }
        self.claimed_ids.push(achievement.id);
        *coins = coins.saturating_add(achievement.reward_gold);
        ClaimResult::Claimed {
            reward_gold: achievement.reward_gold,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_achievement_catalog_has_fourteen_entries() {
        assert_eq!(ACHIEVEMENTS.len(), 16);
        assert_eq!(
            ACHIEVEMENTS
                .iter()
                .find(|a| a.id == "stage3000")
                .unwrap()
                .reward_gold,
            300_000
        );
        assert_eq!(
            ACHIEVEMENTS
                .iter()
                .find(|a| a.id == "enhance10")
                .unwrap()
                .target,
            10
        );
    }

    #[test]
    fn claim_requires_completion_and_can_only_be_claimed_once() {
        let mut book = AchievementBook::default();
        let mut coins = 10;
        let incomplete = AchievementStats {
            total_kills: 99,
            ..Default::default()
        };
        assert_eq!(
            book.claim("kill100", incomplete, &mut coins),
            ClaimResult::NotComplete
        );
        assert_eq!(coins, 10);

        let complete = AchievementStats {
            total_kills: 100,
            ..Default::default()
        };
        assert_eq!(
            book.claim("kill100", complete, &mut coins),
            ClaimResult::Claimed { reward_gold: 500 }
        );
        assert_eq!(coins, 510);
        assert_eq!(
            book.claim("kill100", complete, &mut coins),
            ClaimResult::AlreadyClaimed
        );
        assert_eq!(coins, 510);
    }

    #[test]
    fn unknown_achievement_does_not_change_currency() {
        let mut book = AchievementBook::default();
        let mut coins = 42;
        assert_eq!(
            book.claim(
                "not-a-real-achievement",
                AchievementStats::default(),
                &mut coins
            ),
            ClaimResult::UnknownAchievement
        );
        assert_eq!(coins, 42);
    }
}
