mod state;

pub mod achievements;
pub mod boss;
pub mod character;
pub mod class_skills;
pub mod combat;
pub mod economy;
pub mod enemy;
pub mod progression;
pub mod runtime;
pub mod shop;
pub mod skills;

use crate::{
    input::FrameInput,
    render::{
        actors::{
            boss_hazards::{draw_boss_hazard_visual, BossHazardVisual, BossHazardVisualKind},
            enemies::draw_enemy_art,
            player::{draw_player_art, draw_player_art_with_slime_mode},
            projectiles::{
                draw_arrow_projectile, draw_hostile_projectile, HostileProjectileVisualKind,
            },
            skill_effects::{
                draw_hakai_aura_status, draw_hakai_seed_fall, draw_skill_effect,
                draw_slime_mode_status, SkillVisualKind,
            },
        },
        Frame, FrameBuilder, Rgba, TextAlign, ViewportLayout,
    },
    ui::{
        layout::UiRect,
        widgets::{UiButtonState, UiPainter},
    },
};

use self::{
    character::{definition, ClassId},
    progression::{current_stage_name, dungeon_number, MAX_DUNGEONS, MAX_PLAYER_LEVEL},
    runtime::{BossElement, BossHazardKind, GameSession, HostileProjectileKind, RunState},
    state::Screen,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct ActiveSkillVisual {
    kind: SkillVisualKind,
    elapsed: f32,
}

impl ActiveSkillVisual {
    fn new(kind: SkillVisualKind) -> Self {
        Self { kind, elapsed: 0.0 }
    }

    fn duration(self) -> f32 {
        self.kind.duration_seconds()
    }
}

fn skill_visuals_for(class: ClassId, slot: usize) -> [Option<SkillVisualKind>; 2] {
    match class {
        ClassId::Warrior => [
            match slot {
                0 => Some(SkillVisualKind::WarriorHaste),
                1 => Some(SkillVisualKind::WarriorFortify),
                2 => Some(SkillVisualKind::WarriorDomain),
                _ => None,
            },
            None,
        ],
        ClassId::Archer => match slot {
            0 => [Some(SkillVisualKind::ArcherRing), None],
            1 => [Some(SkillVisualKind::ArcherRain), None],
            2 => [
                Some(SkillVisualKind::ArcherBurst),
                Some(SkillVisualKind::ArcherInvulnerability),
            ],
            _ => [None, None],
        },
        ClassId::Mage => match slot {
            0 => [Some(SkillVisualKind::MageBlackHole), None],
            1 => [Some(SkillVisualKind::MageSilence), None],
            2 => [Some(SkillVisualKind::MageRestore), None],
            _ => [None, None],
        },
        ClassId::Hero => match slot {
            0 => [Some(SkillVisualKind::HeroSlash), None],
            1 => [Some(SkillVisualKind::HeroDomain), None],
            2 => [Some(SkillVisualKind::HeroFortify), None],
            _ => [None, None],
        },
        ClassId::Summoner => match slot {
            0 => [Some(SkillVisualKind::SummonerPact), None],
            1 => [Some(SkillVisualKind::SummonerRevive), None],
            2 => [Some(SkillVisualKind::SummonerServants), None],
            _ => [None, None],
        },
        ClassId::Goon => match slot {
            0 => [Some(SkillVisualKind::GoonStarVolley), None],
            1 => [Some(SkillVisualKind::GoonGoldenAura), None],
            2 => [Some(SkillVisualKind::GoonPlatinumBurst), None],
            _ => [None, None],
        },
        ClassId::Slime => match slot {
            0 => [Some(SkillVisualKind::SlimePureAura), None],
            1 => [Some(SkillVisualKind::SlimePredatorPulse), None],
            _ => [None, None],
        },
        ClassId::Hakaishin => match slot {
            0 => [Some(SkillVisualKind::HakaiAura), None],
            1 => [Some(SkillVisualKind::HakaiOrb), None],
            2 => [Some(SkillVisualKind::HakaiSeedPulse), None],
            _ => [None, None],
        },
        ClassId::God => {
            if slot < 15 {
                [Some(SkillVisualKind::GodSkill(slot as u8)), None]
            } else {
                [None, None]
            }
        }
    }
}

/// Native game controller. The renderer receives a graphics-API-independent
/// frame; gameplay and combat live in GameSession rather than the render loop.
pub struct Game {
    screen: Screen,
    session: Option<GameSession>,
    skill_visuals: Vec<ActiveSkillVisual>,
    skill_scroll_offset: usize,
    skill_scroll_accumulator: f32,
    skill_cast_remaining: Vec<f32>,
    class_scroll_offset: f32,
}

impl Game {
    pub fn new(_viewport: [f32; 2]) -> Self {
        Self {
            screen: Screen::MainMenu,
            session: None,
            skill_visuals: Vec::new(),
            skill_scroll_offset: 0,
            skill_scroll_accumulator: 0.0,
            skill_cast_remaining: Vec::new(),
            class_scroll_offset: 0.0,
        }
    }

    pub fn session(&self) -> Option<&GameSession> {
        self.session.as_ref()
    }

    pub fn is_playing(&self) -> bool {
        self.screen == Screen::Playing
    }

    /// True when the selected class uses the original horizontally-scrollable skill strip.
    pub fn has_scrollable_skill_bar(&self) -> bool {
        self.session.as_ref().is_some_and(|session| {
            session.state == RunState::Active && session.available_skills().len() > 3
        })
    }

    pub fn update(&mut self, dt: f32, input: FrameInput, viewport: [f32; 2]) {
        let visual_dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        for visual in &mut self.skill_visuals {
            visual.elapsed += visual_dt;
        }
        self.skill_visuals
            .retain(|visual| visual.elapsed < visual.duration());
        if let Some(session) = self.session.as_ref() {
            self.skill_cast_remaining
                .resize(session.available_skills().len(), 0.0);
        }
        for remaining in &mut self.skill_cast_remaining {
            *remaining = (*remaining - visual_dt).max(0.0);
        }

        if self.screen == Screen::MainMenu {
            self.class_scroll_offset = (self.class_scroll_offset + input.menu_scroll_delta)
                .clamp(0.0, class_scroll_max(viewport[1]));
        } else {
            self.class_scroll_offset = 0.0;
        }

        if let Some(session) = self.session.as_ref() {
            let skill_count = session.available_skills().len();
            if skill_count > 3 && session.state == RunState::Active {
                let max_offset = skill_count.saturating_sub(3);
                self.skill_scroll_accumulator += input.skill_scroll_delta;
                while self.skill_scroll_accumulator >= 61.0 && self.skill_scroll_offset < max_offset
                {
                    self.skill_scroll_offset += 1;
                    self.skill_scroll_accumulator -= 61.0;
                }
                while self.skill_scroll_accumulator <= -61.0 && self.skill_scroll_offset > 0 {
                    self.skill_scroll_offset -= 1;
                    self.skill_scroll_accumulator += 61.0;
                }
                self.skill_scroll_offset = self.skill_scroll_offset.min(max_offset);
                if self.skill_scroll_offset == 0 && self.skill_scroll_accumulator < 0.0 {
                    self.skill_scroll_accumulator = 0.0;
                }
                if self.skill_scroll_offset == max_offset && self.skill_scroll_accumulator > 0.0 {
                    self.skill_scroll_accumulator = 0.0;
                }
            } else {
                self.skill_scroll_offset = 0;
                self.skill_scroll_accumulator = 0.0;
            }
        } else {
            self.skill_scroll_offset = 0;
            self.skill_scroll_accumulator = 0.0;
        }

        match self.screen {
            Screen::MainMenu => {
                if input.pointer_pressed {
                    let selected = match input.pointer_position {
                        Some(position) => {
                            class_at_position_scrolled(position, viewport, self.class_scroll_offset)
                        }
                        None => Some(ClassId::Warrior),
                    };
                    if let Some(class) = selected {
                        let session = GameSession::new(class, viewport, 0x4854_4148);
                        self.skill_cast_remaining = vec![0.0; session.available_skills().len()];
                        self.session = Some(session);
                        self.skill_scroll_offset = 0;
                        self.skill_scroll_accumulator = 0.0;
                        self.class_scroll_offset = 0.0;
                        self.screen = Screen::Playing;
                    }
                }
            }
            Screen::Playing => {
                if let Some(session) = self.session.as_mut() {
                    match session.state {
                        RunState::Market if overlay_action_pressed(&input, viewport) => {
                            session.advance_from_market();
                        }
                        RunState::Defeated | RunState::Victory
                            if overlay_action_pressed(&input, viewport) =>
                        {
                            session.restart(viewport, 0x4854_4148);
                            self.skill_visuals.clear();
                            self.skill_cast_remaining.fill(0.0);
                            self.skill_scroll_offset = 0;
                            self.skill_scroll_accumulator = 0.0;
                        }
                        RunState::Active => {
                            let skills = session.available_skills();
                            let god_mode = session.character.class == ClassId::God;
                            let first_slot = if skills.len() > 3 {
                                self.skill_scroll_offset.min(skills.len().saturating_sub(3))
                            } else {
                                0
                            };
                            let visible_skill_count = (skills.len() - first_slot).min(3);
                            for visible_index in 0..visible_skill_count {
                                let slot = first_slot + visible_index;
                                let pointer_hit = input.pointer_pressed
                                    && input.pointer_position.is_some_and(|position| {
                                        skill_at_position(
                                            position,
                                            visible_index,
                                            viewport,
                                            visible_skill_count,
                                            god_mode,
                                        )
                                        .is_some()
                                    });
                                if input.skill_pressed[slot] || pointer_hit {
                                    if session.use_skill(slot)
                                        == crate::game::runtime::SkillUseResult::Used
                                    {
                                        if let Some(remaining) =
                                            self.skill_cast_remaining.get_mut(slot)
                                        {
                                            *remaining = 0.45;
                                        }
                                        for kind in skill_visuals_for(session.character.class, slot)
                                            .into_iter()
                                            .flatten()
                                        {
                                            self.skill_visuals.push(ActiveSkillVisual::new(kind));
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                    session.update(dt, input);
                }
            }
        }
    }

    /// Build one native frame in portrait logical units, mapped to the physical surface.
    pub fn build_frame(&self, physical_viewport: [f32; 2]) -> Frame {
        let layout = ViewportLayout::new(physical_viewport);
        let logical_viewport = layout.logical_size();
        let width = logical_viewport[0].max(1.0);
        let height = logical_viewport[1].max(1.0);
        let mut frame = FrameBuilder::new(Rgba::rgb(13, 20, 30));
        frame.set_camera(layout.camera());

        match self.screen {
            Screen::MainMenu => frame.linear_gradient_rect(
                [0.0, 0.0],
                [width, height],
                [0.0, 0.0],
                [0.0, height],
                Rgba::new(0.18, 0.15, 0.29, 0.87),
                Rgba::new(0.06, 0.08, 0.15, 0.93),
            ),
            Screen::Playing => {
                frame.rectangle([0.0, 0.0], [width, 72.0], Rgba::rgb(20, 31, 49));
            }
        }

        match self.screen {
            Screen::MainMenu => {
                Self::draw_class_select(&mut frame, width, height, self.class_scroll_offset)
            }
            Screen::Playing => {
                if let Some(session) = self.session.as_ref() {
                    Self::draw_session(
                        &mut frame,
                        session,
                        width,
                        height,
                        &self.skill_visuals,
                        self.skill_scroll_offset,
                        &self.skill_cast_remaining,
                    );
                }
            }
        }

        frame.finish()
    }

    fn draw_class_select(frame: &mut FrameBuilder, width: f32, height: f32, scroll_offset: f32) {
        let ui = UiPainter::default();
        frame.text(
            "HÀNH TRÌNH",
            [width * 0.5, 34.0 - scroll_offset],
            29.0,
            Rgba::rgb(255, 241, 178),
            TextAlign::Center,
        );
        frame.text(
            "ANH HÙNG",
            [width * 0.5, 62.0 - scroll_offset],
            29.0,
            Rgba::rgb(255, 241, 178),
            TextAlign::Center,
        );
        frame.text(
            "Né đòn • Tự bắn • Chọn kỹ năng • Vượt ải",
            [width * 0.5, 88.0 - scroll_offset],
            10.5,
            Rgba::rgb(200, 200, 230),
            TextAlign::Center,
        );

        for (index, class) in ClassId::ALL.into_iter().enumerate() {
            let (position, size) = class_card_bounds_scrolled(index, width, height, scroll_offset);
            let stats = definition(class);
            let (description, stat_a, value_a, stat_b, value_b, accent) = class_card_details(class);
            let bounds = UiRect::new(position, size);
            ui.panel(frame, bounds, true);
            match class {
                ClassId::Slime => frame.radial_gradient(
                    [position[0] + size[0] * 0.5, position[1] + size[1] * 0.5],
                    size[0] * 0.72,
                    Rgba::new(0.12, 0.48, 0.20, 0.28),
                    Rgba::new(0.04, 0.12, 0.07, 0.0),
                ),
                ClassId::Hakaishin | ClassId::God => frame.radial_gradient(
                    [position[0] + size[0] * 0.5, position[1] + size[1] * 0.42],
                    size[0] * 0.76,
                    Rgba::new(0.42, 0.15, 0.60, 0.30),
                    Rgba::new(0.10, 0.03, 0.18, 0.0),
                ),
                _ => {}
            }
            if class == ClassId::God {
                frame.text(
                    "🔒",
                    [position[0] + size[0] - 14.0, position[1] + 16.0],
                    12.0,
                    Rgba::new(1.0, 0.84, 0.36, 0.86),
                    TextAlign::Center,
                );
            }
            frame.rounded_rectangle(
                [position[0] + 5.0, position[1] + 8.0],
                [4.0, (size[1] - 16.0).max(1.0)],
                2.0,
                accent,
            );

            let avatar_center = [position[0] + size[0] * 0.5, position[1] + 32.0];
            if class == ClassId::Hakaishin {
                let _ = draw_player_art(
                    frame,
                    class,
                    avatar_center,
                    [0.0, 1.0],
                    0.0,
                    false,
                    false,
                    false,
                );
            } else {
                frame.text(
                    stats.emoji,
                    avatar_center,
                    34.0,
                    Rgba::rgb(255, 255, 255),
                    TextAlign::Center,
                );
            }
            let display_name = if class == ClassId::Hakaishin {
                "Thần Huỷ Diệt (Hakaishin)"
            } else {
                stats.name
            };
            frame.text(
                display_name,
                [position[0] + size[0] * 0.5, position[1] + 68.0],
                if class == ClassId::Hakaishin {
                    11.0
                } else {
                    13.0
                },
                accent,
                TextAlign::Center,
            );
            let wrapped_description = wrap_class_description(description, 25);
            frame.text(
                &wrapped_description,
                [position[0] + size[0] * 0.5, position[1] + 92.0],
                8.0,
                Rgba::rgb(207, 205, 228),
                TextAlign::Center,
            );
            frame.text(
                stat_a,
                [position[0] + 12.0, position[1] + 126.0],
                8.7,
                Rgba::rgb(255, 240, 183),
                TextAlign::Left,
            );
            frame.text(
                value_a,
                [position[0] + size[0] - 12.0, position[1] + 126.0],
                8.7,
                accent,
                TextAlign::Right,
            );
            frame.text(
                stat_b,
                [position[0] + 12.0, position[1] + 142.0],
                8.7,
                Rgba::rgb(255, 240, 183),
                TextAlign::Left,
            );
            frame.text(
                value_b,
                [position[0] + size[0] - 12.0, position[1] + 142.0],
                8.7,
                accent,
                TextAlign::Right,
            );
        }

        frame.text(
            "Chạm chọn nghề để bắt đầu • dữ liệu tự lưu trên thiết bị",
            [width * 0.5, class_content_height() - 14.0 - scroll_offset],
            8.2,
            Rgba::rgb(170, 168, 193),
            TextAlign::Center,
        );
    }

    fn draw_session(
        frame: &mut FrameBuilder,
        session: &GameSession,
        width: f32,
        height: f32,
        skill_visuals: &[ActiveSkillVisual],
        skill_scroll_offset: usize,
        skill_cast_remaining: &[f32],
    ) {
        let ui = UiPainter::default();

        // DUC now uses the source-derived Vịt Quỷ painter. Other kinds stay
        // visibly marked as migration fallbacks until their own Canvas routines land.
        let animation_time = session.game_time_seconds();
        for enemy in &session.enemies {
            let center = [enemy.model.position.x as f32, enemy.model.position.y as f32];
            let radius = enemy.model.radius as f32;
            if !draw_enemy_art(frame, &enemy.model, session.position, animation_time) {
                let color = color_from_hex(enemy.model.color);
                frame.circle(center, radius, color);
                frame.circle_outline(center, radius + 2.0, 2.0, Rgba::rgb(235, 235, 235));
            }
            for visual in skill_visuals
                .iter()
                .filter(|visual| visual.kind == SkillVisualKind::ArcherRain)
            {
                let progress = (visual.elapsed / visual.duration()).clamp(0.0, 1.0);
                draw_skill_effect(frame, center, visual.kind, progress);
            }
            if let Some(progress) = enemy.hakai_seed_fall_progress() {
                draw_hakai_seed_fall(
                    frame,
                    [center[0], center[1] - 260.0],
                    center,
                    progress,
                    animation_time,
                );
            }

            let hp_width = if enemy.model.is_boss {
                86.0
            } else {
                (radius * 2.5).max(34.0)
            };
            let hp_x = center[0] - hp_width * 0.5;
            let hp_y = center[1] - radius - 15.0;
            frame.rectangle([hp_x, hp_y], [hp_width, 5.0], Rgba::rgb(34, 24, 43));
            frame.rectangle(
                [hp_x, hp_y],
                [hp_width * enemy.health_fraction(), 5.0],
                if enemy.model.is_boss {
                    Rgba::rgb(255, 202, 93)
                } else if enemy.model.elite {
                    Rgba::rgb(255, 212, 92)
                } else {
                    Rgba::rgb(255, 102, 112)
                },
            );
        }

        for hazard in &session.boss_hazards {
            let (kind, color) = match hazard.kind {
                BossHazardKind::Blast => (BossHazardVisualKind::Blast, Rgba::rgb(255, 106, 42)),
                BossHazardKind::BoltVertical { length } => (
                    BossHazardVisualKind::BoltVertical {
                        length: length as f32,
                    },
                    Rgba::rgb(255, 242, 122),
                ),
                BossHazardKind::GravityPool => (
                    BossHazardVisualKind::Pool { gravity: true },
                    Rgba::rgb(164, 117, 208),
                ),
                BossHazardKind::ToxicPool => (
                    BossHazardVisualKind::Pool { gravity: false },
                    Rgba::rgb(125, 255, 74),
                ),
                BossHazardKind::Beam {
                    angle_radians,
                    angular_speed,
                } => (
                    BossHazardVisualKind::Beam {
                        angle_radians: angle_radians as f32,
                        angular_speed: angular_speed as f32,
                    },
                    Rgba::rgb(255, 59, 107),
                ),
            };
            draw_boss_hazard_visual(
                frame,
                BossHazardVisual {
                    kind,
                    center: [hazard.position.x as f32, hazard.position.y as f32],
                    radius: hazard.radius as f32,
                    warning_remaining: hazard.warning_seconds as f32,
                    warning_duration: hazard.warning_duration_seconds as f32,
                    elapsed_seconds: hazard.elapsed_seconds as f32,
                    remaining_seconds: hazard.remaining_seconds as f32,
                    color,
                },
            );
        }

        for projectile in &session.hostile_projectiles {
            let (visual_kind, color) = match projectile.kind {
                HostileProjectileKind::Standard => (
                    HostileProjectileVisualKind::Standard,
                    Rgba::rgb(235, 76, 102),
                ),
                HostileProjectileKind::VoidOrb => (
                    HostileProjectileVisualKind::VoidOrb,
                    Rgba::rgb(255, 79, 216),
                ),
                HostileProjectileKind::BossSlash => (
                    HostileProjectileVisualKind::BossSlash,
                    Rgba::rgb(199, 184, 255),
                ),
                HostileProjectileKind::RedOrb => {
                    (HostileProjectileVisualKind::VoidOrb, Rgba::rgb(255, 90, 90))
                }
                HostileProjectileKind::ElementOrb => {
                    let rgb = projectile.element.unwrap_or(BossElement::Hellfire).color();
                    (
                        HostileProjectileVisualKind::VoidOrb,
                        Rgba::rgb(rgb[0], rgb[1], rgb[2]),
                    )
                }
            };
            draw_hostile_projectile(
                frame,
                [projectile.position.x as f32, projectile.position.y as f32],
                projectile.radius as f32,
                visual_kind,
                color,
                projectile.velocity_y.atan2(projectile.velocity_x) as f32,
            );
        }

        if let Some((position, element, remaining)) = session.element_text_visual() {
            let rgb = element.color();
            let alpha = (remaining / 0.7).clamp(0.0, 1.0);
            let rise = (0.7 - remaining) * 22.0;
            frame.text(
                element.name(),
                [position.x as f32, position.y as f32 - rise],
                11.0,
                Rgba::new(
                    rgb[0] as f32 / 255.0,
                    rgb[1] as f32 / 255.0,
                    rgb[2] as f32 / 255.0,
                    alpha,
                ),
                TextAlign::Center,
            );
        }
        if let Some((position, alpha)) = session.burn_tick_visual() {
            frame.text(
                "🔥",
                [position.x as f32, position.y as f32 - 30.0],
                13.0,
                Rgba::new(
                    1.0,
                    138.0 / 255.0,
                    58.0 / 255.0,
                    (alpha / 0.32).clamp(0.0, 1.0),
                ),
                TextAlign::Center,
            );
        }

        for projectile in &session.projectiles {
            let position = [projectile.position.x as f32, projectile.position.y as f32];
            if session.character.class == ClassId::Archer {
                draw_arrow_projectile(frame, position, projectile.direction_angle(), 1.0);
            } else {
                frame.circle(position, projectile.radius as f32, Rgba::rgb(110, 215, 255));
                frame.circle_outline(
                    position,
                    projectile.radius as f32 + 1.5,
                    1.0,
                    Rgba::rgb(225, 245, 255),
                );
            }
        }

        let player = [session.position.x as f32, session.position.y as f32];
        let facing = [session.facing.x as f32, session.facing.y as f32];
        if session.hakai_aura_active() {
            draw_hakai_aura_status(frame, player, animation_time);
        }
        for orb in session.hakai_orbs() {
            draw_skill_effect(
                frame,
                [orb.position.x as f32, orb.position.y as f32],
                SkillVisualKind::HakaiOrb,
                0.0,
            );
        }
        if !draw_player_art_with_slime_mode(
            frame,
            session.character.class,
            player,
            facing,
            session.game_time_seconds(),
            session.combat.invulnerable,
            session.damage_flash_active(),
            session.buff_visual_active(),
            session.slime_mode(),
        ) {
            // Classes without an audited painter keep the explicitly marked migration fallback.
            frame.circle(player, 17.0, Rgba::rgb(255, 205, 70));
            frame.circle_outline(player, 20.0, 3.0, Rgba::rgb(255, 255, 255));
        }
        for particle in session.curse_particles() {
            let fade =
                (1.0 - particle.age_seconds / particle.lifetime_seconds).clamp(0.0, 1.0) as f32;
            frame.circle(
                [particle.position.x as f32, particle.position.y as f32],
                particle.radius as f32,
                Rgba::new(194.0 / 255.0, 123.0 / 255.0, 1.0, fade),
            );
        }
        if let Some((position, remaining)) = session.curse_text_visual() {
            let elapsed = 1.0 - remaining;
            frame.text(
                "NGUYỀN: nhận +25% sát thương, gây -20%",
                [position.x as f32, position.y as f32 - elapsed * 24.0],
                12.0,
                Rgba::new(194.0 / 255.0, 123.0 / 255.0, 1.0, remaining),
                TextAlign::Center,
            );
        }

        draw_slime_mode_status(frame, player, animation_time, session.slime_mode());
        for visual in skill_visuals {
            if visual.kind == SkillVisualKind::ArcherRain {
                continue;
            }
            let progress = (visual.elapsed / visual.duration()).clamp(0.0, 1.0);
            draw_skill_effect(frame, player, visual.kind, progress);
        }

        // HTML HUD is outside the legacy canvas, so paint it after all world actors.
        draw_legacy_hud(frame, session, width);

        frame.text(
            "MOVE: LEFT TOUCH / WASD - AUTO ATTACK",
            [16.0, height - 18.0],
            13.0,
            Rgba::rgb(180, 198, 212),
            TextAlign::Left,
        );

        if session.time_stop_remaining() > 0.0 {
            frame.text(
                &format!("TIME STOP {:.1}s", session.time_stop_remaining()),
                [width * 0.5, 150.0],
                12.0,
                Rgba::rgb(150, 215, 255),
                TextAlign::Center,
            );
        } else if session.skills_locked() {
            frame.text(
                "SKILLS DISABLED",
                [width * 0.5, 150.0],
                12.0,
                Rgba::rgb(255, 150, 150),
                TextAlign::Center,
            );
        }

        if session.state == RunState::Active {
            let skills = session.available_skills();
            let god_mode = session.character.class == ClassId::God;
            let first_slot = if skills.len() > 3 {
                skill_scroll_offset.min(skills.len().saturating_sub(3))
            } else {
                0
            };
            let visible_skill_count = (skills.len() - first_slot).min(3);
            for visible_index in 0..visible_skill_count {
                let slot = first_slot + visible_index;
                let skill = &skills[slot];
                let bounds = skill_button_bounds(
                    visible_index,
                    width,
                    height,
                    visible_skill_count,
                    god_mode,
                );
                let cooldown = session.skill_cooldown_remaining(slot).unwrap_or(0.0);
                let unavailable = skill.name == "---";
                let locked = session.skills_locked();
                draw_skill_button(
                    frame,
                    bounds,
                    skill,
                    cooldown,
                    skill_cast_remaining.get(slot).copied().unwrap_or(0.0),
                    unavailable,
                    locked,
                    god_mode,
                );
            }
        }

        match session.state {
            RunState::Active => {}
            RunState::Market => draw_state_overlay(
                frame,
                &ui,
                width,
                height,
                "MARKET",
                "Prepare for the next boss",
                "CONTINUE",
                Rgba::rgb(255, 215, 0),
                UiButtonState::Ready,
            ),
            RunState::Defeated => draw_state_overlay(
                frame,
                &ui,
                width,
                height,
                "RUN OVER",
                "Your run has ended",
                "RETRY",
                Rgba::rgb(255, 105, 115),
                UiButtonState::Danger,
            ),
            RunState::Victory => draw_state_overlay(
                frame,
                &ui,
                width,
                height,
                "ALL STAGES CLEARED",
                "You cleared the run",
                "PLAY AGAIN",
                Rgba::rgb(255, 215, 0),
                UiButtonState::Selected,
            ),
        }
    }
}

fn draw_legacy_hud(frame: &mut FrameBuilder, session: &GameSession, width: f32) {
    let margin = 10.0_f32.min(width * 0.04);
    let gap = 6.0_f32.min(width * 0.02);
    let inner_width = (width - margin * 2.0).max(1.0);
    let dungeon_width = inner_width * 0.36;
    let level_width = inner_width * 0.19;
    let gem_width = inner_width * 0.19;
    let coin_width = (inner_width - dungeon_width - level_width - gem_width - gap * 3.0).max(36.0);
    let row_y = 8.0;
    let row_height = 24.0;
    let dungeon = dungeon_number(session.progression.stage);

    draw_hud_pill(
        frame,
        [margin, row_y],
        [dungeon_width, row_height],
        "DUNGEON",
        &format!("{dungeon}/{MAX_DUNGEONS}"),
    );
    let x_level = margin + dungeon_width + gap;
    draw_hud_pill(
        frame,
        [x_level, row_y],
        [level_width, row_height],
        "CẤP",
        &session.level.level.to_string(),
    );
    let x_gems = x_level + level_width + gap;
    draw_hud_pill(
        frame,
        [x_gems, row_y],
        [gem_width, row_height],
        "✦",
        &session.gems.to_string(),
    );
    let x_coins = x_gems + gem_width + gap;
    draw_hud_pill(
        frame,
        [x_coins, row_y],
        [coin_width, row_height],
        "●",
        &session.coins.to_string(),
    );

    frame.text(
        &current_stage_name(session.progression.stage),
        [width * 0.5, 43.0],
        10.0,
        Rgba::rgb(255, 240, 183),
        TextAlign::Center,
    );

    let bar_x = margin;
    let bar_width = inner_width;
    let mut bar_y = 53.0;
    draw_hud_bar(
        frame,
        [bar_x, bar_y],
        [bar_width, 13.0],
        "HP",
        &format!("{:.0}/{:.0}", session.combat.hp, session.combat.max_hp),
        session.health_fraction(),
        Rgba::rgb(228, 79, 101),
        Rgba::rgb(255, 154, 98),
    );
    bar_y += 17.0;
    draw_hud_bar(
        frame,
        [bar_x, bar_y],
        [bar_width, 13.0],
        "MANA",
        &format!("{:.0}/{:.0}", session.combat.mana, session.combat.max_mana),
        session.mana_fraction(),
        Rgba::rgb(77, 168, 232),
        Rgba::rgb(162, 140, 255),
    );
    bar_y += 17.0;
    let xp_fraction = if session.level.level >= MAX_PLAYER_LEVEL {
        1.0
    } else if session.level.xp_required > 0 {
        (session.level.xp / session.level.xp_required as f64).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let xp_text = if session.level.level >= MAX_PLAYER_LEVEL {
        "MAX".to_owned()
    } else {
        format!("{:.0} / {}", session.level.xp, session.level.xp_required)
    };
    draw_hud_bar(
        frame,
        [bar_x, bar_y],
        [bar_width, 11.0],
        &format!("EXP • CẤP {}", session.level.level),
        &xp_text,
        xp_fraction,
        Rgba::rgb(63, 207, 122),
        Rgba::rgb(232, 255, 106),
    );

    if let Some(boss) = session.enemies.iter().find(|enemy| enemy.model.is_boss) {
        let panel_y = 106.0;
        frame.rounded_rectangle(
            [margin, panel_y],
            [inner_width, 34.0],
            10.0,
            Rgba::new(0.20, 0.10, 0.17, 0.86),
        );
        frame.rounded_rectangle(
            [margin + 1.0, panel_y + 1.0],
            [inner_width - 2.0, 32.0],
            9.0,
            Rgba::new(0.10, 0.055, 0.09, 0.88),
        );
        frame.text(
            &format!("☠ BOSS {}", boss.model.name.to_uppercase()),
            [margin + 8.0, panel_y + 12.0],
            10.0,
            Rgba::rgb(255, 215, 160),
            TextAlign::Left,
        );
        frame.text(
            &format!("{:.0} / {:.0}", boss.combat.hp, boss.combat.max_hp),
            [width - margin - 8.0, panel_y + 12.0],
            9.0,
            Rgba::rgb(255, 125, 130),
            TextAlign::Left,
        );
        draw_hud_bar(
            frame,
            [margin + 7.0, panel_y + 18.0],
            [inner_width - 14.0, 10.0],
            "",
            "",
            boss.health_fraction(),
            Rgba::rgb(199, 45, 77),
            Rgba::rgb(255, 176, 77),
        );
    }
}

fn draw_hud_pill(
    frame: &mut FrameBuilder,
    origin: [f32; 2],
    size: [f32; 2],
    label: &str,
    value: &str,
) {
    frame.rounded_rectangle(origin, size, 7.0, Rgba::new(0.13, 0.105, 0.21, 0.88));
    frame.rounded_rectangle(
        [origin[0] + 1.0, origin[1] + 1.0],
        [size[0] - 2.0, size[1] - 2.0],
        6.0,
        Rgba::new(0.13, 0.105, 0.21, 0.84),
    );
    frame.text(
        label,
        [origin[0] + 6.0, origin[1] + 9.0],
        7.0,
        Rgba::rgb(194, 190, 216),
        TextAlign::Left,
    );
    frame.text(
        value,
        [origin[0] + 6.0, origin[1] + 20.0],
        10.0,
        Rgba::rgb(255, 212, 92),
        TextAlign::Left,
    );
}

fn draw_hud_bar(
    frame: &mut FrameBuilder,
    origin: [f32; 2],
    size: [f32; 2],
    label: &str,
    value: &str,
    fraction: f32,
    start_color: Rgba,
    end_color: Rgba,
) {
    let fraction = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let radius = size[1] * 0.5;
    frame.rounded_rectangle(origin, size, radius, Rgba::new(0.14, 0.14, 0.20, 0.96));
    let inner_origin = [origin[0] + 2.0, origin[1] + 2.0];
    let inner_size = [(size[0] - 4.0).max(0.0), (size[1] - 4.0).max(0.0)];
    let inner_radius = (inner_size[1] * 0.5).max(0.0);
    if inner_size[0] <= 0.0 || inner_size[1] <= 0.0 {
        return;
    }
    frame.rounded_rectangle(
        inner_origin,
        inner_size,
        inner_radius,
        Rgba::rgb(23, 23, 42),
    );
    let fill_width = inner_size[0] * fraction;
    if fill_width > 0.0 {
        frame.rounded_rectangle(
            inner_origin,
            [fill_width, inner_size[1]],
            inner_radius.min(fill_width * 0.5),
            start_color,
        );
        if fill_width > 2.0 {
            frame.linear_gradient_rect(
                inner_origin,
                [fill_width, inner_size[1]],
                inner_origin,
                [inner_origin[0] + fill_width, inner_origin[1]],
                start_color,
                end_color,
            );
        }
    }
    if !label.is_empty() {
        frame.text(
            label,
            [origin[0] + 7.0, origin[1] + size[1] * 0.73],
            if size[1] <= 11.0 { 7.0 } else { 8.0 },
            Rgba::rgb(255, 255, 255),
            TextAlign::Left,
        );
    }
    if !value.is_empty() {
        frame.text(
            value,
            [origin[0] + size[0] - 7.0, origin[1] + size[1] * 0.73],
            if size[1] <= 11.0 { 7.0 } else { 8.0 },
            Rgba::rgb(255, 255, 255),
            TextAlign::Left,
        );
    }
}

fn compact_class_value(value: f64) -> String {
    let absolute = value.abs();
    if absolute >= 1_000_000.0 {
        let compact = (value / 1_000_000.0 * 100.0).floor() / 100.0;
        format!("{compact:.2}M")
    } else if absolute >= 1_000.0 {
        let compact = (value / 1_000.0 * 10.0).floor() / 10.0;
        format!("{compact:.1}K")
    } else {
        format!("{value:.0}")
    }
}

fn wrap_class_description(description: &str, max_chars: usize) -> String {
    let max_chars = max_chars.max(1);
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in description.split_whitespace() {
        let extra = if current.is_empty() { 0 } else { 1 };
        if !current.is_empty() && current.chars().count() + extra + word.chars().count() > max_chars
        {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines.join("\n")
}

fn class_card_details(
    class: ClassId,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Rgba,
) {
    match class {
        ClassId::Warrior => (
            "Chém thần tốc, cường hoá, hoá bất tử thiêu rụi.",
            "HP",
            "★★★★★",
            "Sát thương",
            "★★★☆☆",
            Rgba::rgb(242, 155, 98),
        ),
        ClassId::Archer => (
            "Bắn 360°, mưa tên, phát nổ bất tử.",
            "HP",
            "★★★☆☆",
            "Tốc độ",
            "★★★★★",
            Rgba::rgb(117, 216, 130),
        ),
        ClassId::Mage => (
            "Hố đen, câm lặng, tái tạo vạn vật.",
            "HP",
            "★★☆☆☆",
            "Phép thuật",
            "★★★★★",
            Rgba::rgb(168, 135, 237),
        ),
        ClassId::Hero => (
            "Chém liên hoàn, địa trận đột tử, bất tử thiêu đốt.",
            "HP",
            "★★★★☆",
            "Sát thương",
            "★★★★☆",
            Rgba::rgb(255, 212, 92),
        ),
        ClassId::Summoner => (
            "Khế ước quái, hồi sinh quân đoàn, triệu Anh Linh.",
            "HP",
            "★★★☆☆",
            "Triệu hồi",
            "★★★★★",
            Rgba::rgb(138, 214, 255),
        ),
        ClassId::Goon => (
            "Tia dài, cường hóa bản thân cực mạnh.",
            "HP",
            "★★★☆☆",
            "Cường hóa",
            "★★★★★",
            Rgba::rgb(218, 226, 245),
        ),
        ClassId::Slime => (
            "Miễn nhiễm vật lý, hấp thụ, nuốt chửng vũ trụ. Khó nhất.",
            "Độ khó",
            "★★★★★",
            "XP nhận",
            "-50%",
            Rgba::rgb(109, 255, 138),
        ),
        ClassId::Hakaishin => (
            "Cận chiến • TP-Aura • cầu Hakai • hạt giống huỷ diệt.",
            "HP",
            "★★★★★",
            "Hệ chiến đấu",
            "CẬN CHIẾN",
            Rgba::rgb(227, 176, 255),
        ),
        ClassId::God => (
            "Toàn năng vũ trụ. Hồi chiêu 0. 15 kỹ năng tuyệt diệt.",
            "Model",
            "✦ Chúa",
            "Quyền truy cập",
            "👑 Admin",
            Rgba::rgb(208, 128, 255),
        ),
    }
}

fn class_content_height() -> f32 {
    130.0 + 5.0 * 154.0 + 4.0 * 8.0 + 54.0
}

fn class_scroll_max(viewport_height: f32) -> f32 {
    (class_content_height() - viewport_height.max(0.0)).max(0.0)
}

fn class_card_bounds(index: usize, width: f32, height: f32) -> ([f32; 2], [f32; 2]) {
    class_card_bounds_scrolled(index, width, height, 0.0)
}

fn class_card_bounds_scrolled(
    index: usize,
    width: f32,
    _height: f32,
    scroll_offset: f32,
) -> ([f32; 2], [f32; 2]) {
    // Legacy mobile override: two columns, 154 px minimum card height, 8 px row gap.
    let content_width = (width - 28.0).min(500.0).max(0.0);
    let margin = (width - content_width) * 0.5;
    let gap_x = 8.0;
    let card_width = ((content_width - gap_x) * 0.5).max(0.0);
    let card_height = 154.0;
    let gap_y = 8.0;
    let start_y = 130.0;
    let row = index / 2;
    let column = index % 2;
    let width = if index == 8 {
        content_width
    } else {
        card_width
    };
    let x = if index == 8 {
        margin
    } else {
        margin + column as f32 * (card_width + gap_x)
    };
    (
        [
            x,
            start_y + row as f32 * (card_height + gap_y) - scroll_offset,
        ],
        [width, card_height],
    )
}

fn class_at_position(position: [f32; 2], viewport: [f32; 2]) -> Option<ClassId> {
    class_at_position_scrolled(position, viewport, 0.0)
}

fn class_at_position_scrolled(
    position: [f32; 2],
    viewport: [f32; 2],
    scroll_offset: f32,
) -> Option<ClassId> {
    if !position.iter().all(|value| value.is_finite()) {
        return None;
    }
    ClassId::ALL
        .into_iter()
        .enumerate()
        .find_map(|(index, class)| {
            let (origin, size) =
                class_card_bounds_scrolled(index, viewport[0], viewport[1], scroll_offset);
            UiRect::new(origin, size)
                .contains(position)
                .then_some(class)
        })
}

fn overlay_panel_bounds(width: f32, height: f32) -> UiRect {
    let panel_width = (width * 0.72).min(320.0);
    let panel_height = 172.0_f32.min(height * 0.36);
    UiRect::new(
        [(width - panel_width) * 0.5, (height - panel_height) * 0.5],
        [panel_width, panel_height],
    )
}

fn overlay_action_bounds(width: f32, height: f32) -> UiRect {
    let panel = overlay_panel_bounds(width, height);
    let button_width = (panel.width * 0.62).min(220.0);
    UiRect::new(
        [
            panel.x + (panel.width - button_width) * 0.5,
            panel.y + panel.height - 54.0,
        ],
        [button_width, 44.0_f32.min(panel.height - 12.0)],
    )
}

fn overlay_action_pressed(input: &FrameInput, viewport: [f32; 2]) -> bool {
    input.pointer_pressed
        && input.pointer_position.map_or(true, |position| {
            overlay_action_bounds(viewport[0], viewport[1]).contains(position)
        })
}

fn draw_state_overlay(
    frame: &mut FrameBuilder,
    ui: &UiPainter,
    width: f32,
    height: f32,
    title: &str,
    subtitle: &str,
    action: &str,
    title_color: Rgba,
    button_state: UiButtonState,
) {
    let panel = overlay_panel_bounds(width, height);
    ui.panel(frame, panel, true);
    frame.text(
        title,
        [panel.x + panel.width * 0.5, panel.y + 54.0],
        25.0,
        title_color,
        TextAlign::Center,
    );
    frame.text(
        subtitle,
        [panel.x + panel.width * 0.5, panel.y + 84.0],
        13.0,
        Rgba::rgb(190, 205, 220),
        TextAlign::Center,
    );
    ui.button(
        frame,
        overlay_action_bounds(width, height),
        action,
        13.0,
        button_state,
    );
}

fn skill_button_bounds(
    index: usize,
    width: f32,
    height: f32,
    visible_count: usize,
    god_mode: bool,
) -> UiRect {
    let count = visible_count.clamp(1, 3);
    if god_mode {
        let button_width = 52.0;
        let button_height = 68.0;
        let gap = 9.0;
        let margin = 12.0;
        let total_width = button_width * count as f32 + gap * (count - 1) as f32;
        let x = width - margin - total_width + index as f32 * (button_width + gap);
        let y = (height - button_height - 14.0).max(60.0);
        return UiRect::new([x, y], [button_width, button_height]);
    }

    // Match the source @media(max-width:360px) override exactly.
    let compact = width <= 360.0;
    let button_width = if compact { 58.0 } else { 70.0 };
    let button_height = if compact { 70.0 } else { 82.0 };
    let gap = 9.0;
    let margin = 12.0_f32.min(width * 0.04);
    let total_width = button_width * count as f32 + gap * (count - 1) as f32;
    let x = width - margin - total_width + index as f32 * (button_width + gap);
    let y = (height - button_height - 8.0).max(78.0);
    UiRect::new([x, y], [button_width, button_height])
}
fn skill_at_position(
    position: [f32; 2],
    index: usize,
    viewport: [f32; 2],
    visible_count: usize,
    god_mode: bool,
) -> Option<usize> {
    if index >= visible_count.min(3) || !position.iter().all(|value| value.is_finite()) {
        return None;
    }
    skill_button_bounds(index, viewport[0], viewport[1], visible_count, god_mode)
        .contains(position)
        .then_some(index)
}

fn compact_skill_name(name: &str, max_chars: usize) -> String {
    let mut chars = name.chars();
    let kept: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{kept}…")
    } else {
        kept
    }
}

fn draw_skill_button(
    frame: &mut FrameBuilder,
    bounds: UiRect,
    skill: &crate::game::class_skills::StartingSkill,
    cooldown: f64,
    cast_remaining: f32,
    unavailable: bool,
    locked: bool,
    god_mode: bool,
) {
    let (x, y, width, height) = if cast_remaining > 0.0 && cast_remaining.is_finite() {
        let progress = ((0.45 - cast_remaining) / 0.45).clamp(0.0, 1.0);
        let scale = if progress < 0.35 {
            1.0 + 0.22 * (progress / 0.35)
        } else if progress < 0.70 {
            1.22 - 0.30 * ((progress - 0.35) / 0.35)
        } else {
            0.92 + 0.08 * ((progress - 0.70) / 0.30)
        };
        let size = [bounds.width * scale, bounds.height * scale];
        let origin = [
            bounds.x + (bounds.width - size[0]) * 0.5,
            bounds.y + (bounds.height - size[1]) * 0.5,
        ];
        let glow = (progress * std::f32::consts::PI).sin().clamp(0.0, 1.0);
        if glow > 0.0 {
            frame.rounded_rectangle(
                [origin[0] - 4.0, origin[1] - 4.0],
                [size[0] + 8.0, size[1] + 8.0],
                if god_mode { 12.0 } else { 23.0 },
                Rgba::new(1.0, 0.82, 0.36, 0.58 * glow),
            );
        }
        (origin[0], origin[1], size[0], size[1])
    } else {
        (bounds.x, bounds.y, bounds.width, bounds.height)
    };
    let center_x = x + width * 0.5;

    if god_mode {
        frame.rounded_rectangle(
            bounds.origin(),
            bounds.size(),
            8.0,
            Rgba::new(0.24, 0.12, 0.42, 0.88),
        );
        frame.rounded_rectangle(
            [x + 1.0, y + 1.0],
            [width - 2.0, height - 2.0],
            7.0,
            Rgba::new(0.04, 0.01, 0.12, 0.92),
        );
        frame.text(
            skill.icon,
            [center_x, y + 27.0],
            19.0,
            Rgba::rgb(255, 255, 255),
            TextAlign::Center,
        );
        frame.text(
            &compact_skill_name(skill.name, 8),
            [center_x, y + 46.0],
            6.5,
            Rgba::rgb(233, 220, 255),
            TextAlign::Center,
        );
    } else {
        let compact = bounds.width <= 60.0;
        let icon_size = if compact { 23.0 } else { 28.0 };
        let icon_y = if compact { y + 29.0 } else { y + 34.0 };
        let label_y = if compact { y + 46.0 } else { y + 53.0 };
        let label_size = if compact { 8.0 } else { 9.0 };

        // Original dark-violet surface, light border and 4px bottom shadow.
        frame.rounded_rectangle(
            [bounds.x, bounds.y + 4.0],
            bounds.size(),
            19.0,
            Rgba::new(0.07, 0.06, 0.13, 0.92),
        );
        frame.rounded_rectangle(
            bounds.origin(),
            bounds.size(),
            19.0,
            Rgba::new(0.85, 0.82, 1.0, 0.20),
        );
        frame.rounded_rectangle(
            [x + 1.0, y + 1.0],
            [width - 2.0, height - 2.0],
            18.0,
            Rgba::new(0.145, 0.125, 0.22, 0.95),
        );
        frame.text(
            skill.icon,
            [center_x, icon_y],
            icon_size,
            Rgba::rgb(255, 255, 255),
            TextAlign::Center,
        );
        frame.text(
            &compact_skill_name(skill.name, 12),
            [center_x, label_y],
            label_size,
            Rgba::rgb(233, 229, 255),
            TextAlign::Center,
        );
    }

    if unavailable || locked || cooldown > 0.0 {
        frame.rounded_rectangle(
            [x + 3.0, y + 3.0],
            [width - 6.0, height - 6.0],
            15.0,
            Rgba::new(0.035, 0.045, 0.10, 0.72),
        );
        let status = if unavailable || locked {
            "LOCK"
        } else {
            // Match the legacy cooldown overlay's centered countdown.
            return draw_cooldown_label(frame, center_x, y + height * 0.58, cooldown);
        };
        frame.text(
            status,
            [center_x, y + height * 0.60],
            13.0,
            Rgba::rgb(245, 242, 255),
            TextAlign::Center,
        );
    } else if skill.mana_cost > 0.0 {
        frame.text(
            &format!("MP {:.0}", skill.mana_cost),
            [center_x, y + height - 7.0],
            8.0,
            Rgba::rgb(180, 205, 240),
            TextAlign::Center,
        );
    }
}

fn draw_cooldown_label(frame: &mut FrameBuilder, center_x: f32, baseline: f32, cooldown: f64) {
    frame.text(
        &format!("{:.0}s", cooldown.ceil()),
        [center_x, baseline],
        15.0,
        Rgba::rgb(245, 242, 255),
        TextAlign::Center,
    );
}

fn color_from_hex(value: &str) -> Rgba {
    let hex = value.strip_prefix('#').unwrap_or(value);
    if hex.len() != 6 {
        return Rgba::rgb(150, 150, 150);
    }
    let channel = |start| u8::from_str_radix(&hex[start..start + 2], 16).unwrap_or(150);
    Rgba::rgb(channel(0), channel(2), channel(4))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start_test_class(game: &mut Game, index: usize, viewport: [f32; 2]) {
        let scroll = if index >= 8 { 300.0 } else { 0.0 };
        game.update(
            0.016,
            FrameInput::default().with_menu_scroll_delta(scroll),
            viewport,
        );
        let (origin, size) = class_card_bounds_scrolled(index, viewport[0], viewport[1], scroll);
        let point = [origin[0] + size[0] * 0.5, origin[1] + size[1] * 0.5];
        game.update(
            0.016,
            FrameInput::new(true, [0.0, 0.0]).with_pointer_position(Some(point)),
            viewport,
        );
    }

    #[test]
    fn game_starts_at_menu_and_creates_live_session_on_primary_action() {
        let mut game = Game::new([360.0, 640.0]);
        assert!(game.session().is_none());

        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), [360.0, 640.0]);
        let session = game.session().unwrap();
        assert_eq!(session.character.class, ClassId::Warrior);
        assert_eq!(session.progression.stage, 1);
        assert!(!session.enemies.is_empty());
    }

    #[test]
    fn tapping_a_class_card_starts_the_selected_class() {
        let viewport = [360.0, 640.0];
        let (origin, size) = class_card_bounds(1, viewport[0], viewport[1]);
        let point = [origin[0] + size[0] * 0.5, origin[1] + size[1] * 0.5];
        let mut game = Game::new(viewport);
        let input = FrameInput::new(true, [0.0, 0.0]).with_pointer_position(Some(point));
        game.update(0.016, input, viewport);
        assert_eq!(game.session().unwrap().character.class, ClassId::Archer);
    }

    #[test]
    fn all_nine_class_cards_are_reachable_by_vertical_scrolling() {
        let width = 360.0;
        let height = 800.0;
        for (index, class) in ClassId::ALL.into_iter().enumerate() {
            let base = class_card_bounds(index, width, height);
            assert!(base.0[0] >= 0.0);
            assert!(base.0[0] + base.1[0] <= width + 1.0);
            assert_eq!(base.1[1], 154.0);

            let scroll =
                (base.0[1] + base.1[1] * 0.5 - height * 0.5).clamp(0.0, class_scroll_max(height));
            let (origin, size) = class_card_bounds_scrolled(index, width, height, scroll);
            let center = [origin[0] + size[0] * 0.5, origin[1] + size[1] * 0.5];
            assert!(center[1] >= 0.0 && center[1] <= height);
            assert_eq!(
                class_at_position_scrolled(center, [width, height], scroll),
                Some(class)
            );
        }
    }

    #[test]
    fn overlay_action_bounds_are_shared_by_layout_and_hit_testing() {
        let viewport = [360.0, 640.0];
        let panel = overlay_panel_bounds(viewport[0], viewport[1]);
        let button = overlay_action_bounds(viewport[0], viewport[1]);

        assert!(panel.contains(button.center()));
        assert!(button.contains(button.center()));
        assert!(!button.contains([button.x - 1.0, button.center()[1]]));

        let input = FrameInput::new(true, [0.0, 0.0]).with_pointer_position(Some(button.center()));
        assert!(overlay_action_pressed(&input, viewport));

        let outside = FrameInput::new(true, [0.0, 0.0]).with_pointer_position(Some([8.0, 8.0]));
        assert!(!overlay_action_pressed(&outside, viewport));
    }

    #[test]
    fn tapping_a_skill_button_activates_its_matching_slot() {
        let viewport = [360.0, 640.0];
        let mut game = Game::new(viewport);
        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), viewport);
        let session = game.session.as_mut().unwrap();
        session.position = crate::game::enemy::Position { x: 500.0, y: 250.0 };
        session.enemies.clear();
        let bounds = skill_button_bounds(0, viewport[0], viewport[1], 3, false);
        let point = bounds.center();
        let before = session.skill_cooldown_remaining(0).unwrap();
        game.update(
            0.016,
            FrameInput::new(true, [0.0, 0.0]).with_pointer_position(Some(point)),
            viewport,
        );
        assert!(game.session().unwrap().skill_cooldown_remaining(0).unwrap() > before);
    }

    #[test]
    fn skill_buttons_render_real_class_icons_and_names() {
        let mut game = Game::new([360.0, 640.0]);
        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), [360.0, 640.0]);
        let frame = game.build_frame([360.0, 640.0]);
        let labels: Vec<&str> = frame
            .commands
            .iter()
            .filter_map(|command| match command {
                crate::render::frame::DrawCommand::Text { value, .. } => Some(value.as_str()),
                _ => None,
            })
            .collect();

        for expected in [
            "⚔️",
            "🛡️",
            "🔥",
            "Chém Liên Ho…",
            "Cường Hoá Cơ…",
            "Hoá Bất Tử",
        ] {
            assert!(
                labels.contains(&expected),
                "missing original skill label: {expected}"
            );
        }
        assert!(!labels.iter().any(|label| label.starts_with("SKILL ")));
    }

    #[test]
    fn regular_skill_buttons_match_legacy_mobile_and_wide_breakpoints() {
        let mobile = [360.0, 640.0];
        let mobile_bounds: Vec<UiRect> = (0..3)
            .map(|index| skill_button_bounds(index, mobile[0], mobile[1], 3, false))
            .collect();
        for button in &mobile_bounds {
            assert_eq!(button.width, 58.0);
            assert_eq!(button.height, 70.0);
            assert!(button.x >= 0.0 && button.x + button.width <= mobile[0]);
            assert!(button.y + button.height <= mobile[1] - 8.0);
        }
        assert!((mobile_bounds[1].x - mobile_bounds[0].x - 67.0).abs() < 0.001);
        assert!((mobile_bounds[2].x - mobile_bounds[1].x - 67.0).abs() < 0.001);

        let wide = [412.0, 915.0];
        let wide_bounds: Vec<UiRect> = (0..3)
            .map(|index| skill_button_bounds(index, wide[0], wide[1], 3, false))
            .collect();
        for button in &wide_bounds {
            assert_eq!(button.width, 70.0);
            assert_eq!(button.height, 82.0);
            assert!(button.x + button.width <= wide[0]);
            assert!(button.y + button.height <= wide[1] - 8.0);
        }
    }

    #[test]
    fn god_skill_strip_bounds_match_legacy_fifty_two_by_sixty_eight_layout() {
        let viewport = [360.0, 640.0];
        let bounds: Vec<UiRect> = (0..3)
            .map(|index| skill_button_bounds(index, viewport[0], viewport[1], 3, true))
            .collect();
        for button in &bounds {
            assert_eq!(button.width, 52.0);
            assert_eq!(button.height, 68.0);
            assert!(button.x >= viewport[0] * 0.42);
            assert!(button.x + button.width <= viewport[0] - 12.0);
        }
        assert!((bounds[1].x - bounds[0].x - 61.0).abs() < 0.001);
        assert!((bounds[2].x - bounds[1].x - 61.0).abs() < 0.001);
    }

    #[test]
    fn class_card_descriptions_wrap_without_losing_words_or_overlong_lines() {
        let descriptions = [
            "Chém thần tốc, cường hoá, bất tử.",
            "Khế ước, hồi sinh quân đoàn, Anh Linh.",
            "Toàn năng vũ trụ • Hồi chiêu 0 • 15 kỹ năng.",
        ];
        for description in descriptions {
            let wrapped = wrap_class_description(description, 22);
            assert_eq!(
                wrapped
                    .replace('\n', " ")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
                description
            );
            assert!(wrapped.lines().all(|line| line.chars().count() <= 22));
            assert!(wrapped.lines().count() <= 3);
        }
    }

    #[test]
    fn portrait_class_cards_use_two_columns_and_legacy_card_height() {
        let viewport = [360.0, 640.0];
        let cards: Vec<UiRect> = (0..ClassId::ALL.len())
            .map(|index| {
                let (origin, size) = class_card_bounds(index, viewport[0], viewport[1]);
                UiRect::new(origin, size)
            })
            .collect();

        assert_eq!(cards.len(), 9);
        for card in &cards {
            assert!(card.x >= 0.0 && card.y >= 0.0);
            assert!(card.x + card.width <= viewport[0]);
            assert_eq!(card.height, 154.0);
        }
        assert!(cards[0].x < cards[1].x);
        assert_eq!(cards[8].width, viewport[0] - 28.0);
        for row in 0..4 {
            let left = cards[row * 2];
            let right = cards[row * 2 + 1];
            assert!(left.x + left.width < right.x);
        }
        assert!(cards[0].y < cards[2].y);
        assert!(class_scroll_max(viewport[1]) > 0.0);
    }

    #[test]
    fn god_skill_scroll_advances_by_one_slot_and_clamps_to_last_page() {
        let viewport = [360.0, 640.0];
        let mut game = Game::new(viewport);
        start_test_class(&mut game, 8, viewport);
        assert_eq!(game.session().unwrap().character.class, ClassId::God);

        game.update(
            0.016,
            FrameInput::default().with_skill_scroll_delta(61.0),
            viewport,
        );
        assert_eq!(game.skill_scroll_offset, 1);

        game.update(
            0.016,
            FrameInput::default().with_skill_scroll_delta(10_000.0),
            viewport,
        );
        assert_eq!(game.skill_scroll_offset, 12);

        game.update(
            0.016,
            FrameInput::default().with_skill_scroll_delta(-10_000.0),
            viewport,
        );
        assert_eq!(game.skill_scroll_offset, 0);
    }

    #[test]
    fn god_scroll_page_pointer_hit_targets_visible_slot_not_absolute_first_slot() {
        let viewport = [360.0, 640.0];
        let mut game = Game::new(viewport);
        start_test_class(&mut game, 8, viewport);
        game.update(
            0.016,
            FrameInput::default().with_skill_scroll_delta(61.0 * 12.0),
            viewport,
        );
        let last_visible = skill_button_bounds(2, viewport[0], viewport[1], 3, true).center();
        game.update(
            0.016,
            FrameInput::new(true, [0.0, 0.0]).with_pointer_position(Some(last_visible)),
            viewport,
        );
        assert!(game
            .skill_visuals
            .iter()
            .any(|visual| visual.kind == SkillVisualKind::GodSkill(14)));
    }

    #[test]
    fn god_skill_bar_renders_last_three_of_fifteen_after_scrolling() {
        let viewport = [360.0, 640.0];
        let mut game = Game::new(viewport);
        start_test_class(&mut game, 8, viewport);
        game.update(
            0.016,
            FrameInput::default().with_skill_scroll_delta(61.0 * 12.0),
            viewport,
        );

        let frame = game.build_frame(viewport);
        let labels: Vec<&str> = frame
            .commands
            .iter()
            .filter_map(|command| match command {
                crate::render::frame::DrawCommand::Text { value, .. } => Some(value.as_str()),
                _ => None,
            })
            .collect();
        assert!(labels.contains(&"Diệt Thế…"));
        assert!(labels.contains(&"Huyết Vũ…"));
        assert!(labels.contains(&"CHUNG CỤ…"));
        assert!(!labels.contains(&"Hư Vô Xuyên Thủng"));
    }

    #[test]
    fn non_god_skill_bars_do_not_scroll() {
        let viewport = [360.0, 640.0];
        let mut game = Game::new(viewport);
        let warrior_card = class_card_bounds(0, viewport[0], viewport[1]);
        game.update(
            0.016,
            FrameInput::new(true, [0.0, 0.0])
                .with_pointer_position(Some(UiRect::new(warrior_card.0, warrior_card.1).center())),
            viewport,
        );
        game.update(
            0.016,
            FrameInput::default().with_skill_scroll_delta(610.0),
            viewport,
        );
        assert_eq!(game.skill_scroll_offset, 0);
        assert!(!game.has_scrollable_skill_bar());
    }

    #[test]
    fn warrior_skill_activation_adds_visual_and_visual_expires() {
        let viewport = [360.0, 640.0];
        let mut game = Game::new(viewport);
        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), viewport);
        game.update(
            0.016,
            FrameInput::default().with_skill_pressed([true, false, false]),
            viewport,
        );

        assert_eq!(game.skill_visuals.len(), 1);
        assert_eq!(game.skill_visuals[0].kind, SkillVisualKind::WarriorHaste);
        assert!((game.skill_cast_remaining[0] - 0.45).abs() < 0.001);
        game.update(0.10, FrameInput::default(), viewport);
        assert!((game.skill_cast_remaining[0] - 0.35).abs() < 0.001);
        let frame = game.build_frame(viewport);
        assert!(frame.commands.iter().any(|command| matches!(
            command,
            crate::render::frame::DrawCommand::Ellipse { .. }
                | crate::render::frame::DrawCommand::Line { .. }
        )));

        game.update(1.0, FrameInput::default(), viewport);
        assert!(game.skill_visuals.is_empty());
        assert_eq!(game.skill_cast_remaining[0], 0.0);
    }

    #[test]
    fn warrior_and_archer_skill_slots_map_to_legacy_visual_sets() {
        assert_eq!(
            skill_visuals_for(ClassId::Warrior, 0),
            [Some(SkillVisualKind::WarriorHaste), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Warrior, 1),
            [Some(SkillVisualKind::WarriorFortify), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Warrior, 2),
            [Some(SkillVisualKind::WarriorDomain), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Archer, 0),
            [Some(SkillVisualKind::ArcherRing), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Archer, 1),
            [Some(SkillVisualKind::ArcherRain), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Archer, 2),
            [
                Some(SkillVisualKind::ArcherBurst),
                Some(SkillVisualKind::ArcherInvulnerability)
            ]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Mage, 0),
            [Some(SkillVisualKind::MageBlackHole), None]
        );
    }

    #[test]
    fn mage_and_hero_skill_slots_map_to_distinct_visuals() {
        assert_eq!(
            skill_visuals_for(ClassId::Mage, 0),
            [Some(SkillVisualKind::MageBlackHole), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Mage, 1),
            [Some(SkillVisualKind::MageSilence), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Mage, 2),
            [Some(SkillVisualKind::MageRestore), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Hero, 0),
            [Some(SkillVisualKind::HeroSlash), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Hero, 1),
            [Some(SkillVisualKind::HeroDomain), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Hero, 2),
            [Some(SkillVisualKind::HeroFortify), None]
        );
    }

    #[test]
    fn summoner_and_goon_skill_slots_map_to_their_visuals() {
        assert_eq!(
            skill_visuals_for(ClassId::Summoner, 0),
            [Some(SkillVisualKind::SummonerPact), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Summoner, 1),
            [Some(SkillVisualKind::SummonerRevive), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Summoner, 2),
            [Some(SkillVisualKind::SummonerServants), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Goon, 0),
            [Some(SkillVisualKind::GoonStarVolley), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Goon, 1),
            [Some(SkillVisualKind::GoonGoldenAura), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Goon, 2),
            [Some(SkillVisualKind::GoonPlatinumBurst), None]
        );
    }

    #[test]
    fn god_skill_slots_map_all_fifteen_visual_effects() {
        for slot in 0..15 {
            assert_eq!(
                skill_visuals_for(ClassId::God, slot),
                [Some(SkillVisualKind::GodSkill(slot as u8)), None]
            );
        }
        assert_eq!(skill_visuals_for(ClassId::God, 15), [None, None]);
    }

    #[test]
    fn slime_and_hakaishin_skill_slots_map_to_native_visuals() {
        assert_eq!(
            skill_visuals_for(ClassId::Slime, 0),
            [Some(SkillVisualKind::SlimePureAura), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Slime, 1),
            [Some(SkillVisualKind::SlimePredatorPulse), None]
        );
        assert_eq!(skill_visuals_for(ClassId::Slime, 2), [None, None]);
        assert_eq!(
            skill_visuals_for(ClassId::Hakaishin, 0),
            [Some(SkillVisualKind::HakaiAura), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Hakaishin, 1),
            [Some(SkillVisualKind::HakaiOrb), None]
        );
        assert_eq!(
            skill_visuals_for(ClassId::Hakaishin, 2),
            [Some(SkillVisualKind::HakaiSeedPulse), None]
        );
    }

    #[test]
    fn keyboard_skill_input_reaches_the_runtime() {
        let viewport = [360.0, 640.0];
        let mut game = Game::new(viewport);
        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), viewport);
        game.update(
            0.016,
            FrameInput::default().with_skill_pressed([false, true, false]),
            viewport,
        );
        assert!(game.session().unwrap().skill_cooldown_remaining(1).unwrap() > 0.0);
    }

    #[test]
    fn boss_hazards_and_hostile_projectiles_are_included_in_the_native_frame() {
        let viewport = [360.0, 640.0];
        let mut game = Game::new(viewport);
        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), viewport);
        let session = game.session.as_mut().unwrap();
        session.boss_hazards.push(crate::game::runtime::BossHazard {
            kind: BossHazardKind::GravityPool,
            position: crate::game::enemy::Position { x: 240.0, y: 280.0 },
            radius: 150.0,
            warning_seconds: 0.8,
            warning_duration_seconds: 0.8,
            elapsed_seconds: 0.0,
            remaining_seconds: 3.0,
            damage: 25.0,
            tick_seconds: 0.0,
            has_hit_player: false,
        });
        session
            .hostile_projectiles
            .push(crate::game::runtime::HostileProjectile {
                kind: HostileProjectileKind::Standard,
                position: crate::game::enemy::Position { x: 280.0, y: 280.0 },
                velocity_x: 120.0,
                velocity_y: 0.0,
                damage: 20.0,
                radius: 7.0,
                remaining_seconds: 2.0,
                boomerang_remaining: None,
                element: None,
            });
        let frame = game.build_frame(viewport);
        assert!(frame.commands.len() > 30);
        assert!(frame
            .commands
            .iter()
            .any(|command| matches!(command, crate::render::frame::DrawCommand::Arc { .. })));
    }

    #[test]
    fn frame_contains_hud_and_live_arena_commands() {
        let mut game = Game::new([360.0, 640.0]);
        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), [360.0, 640.0]);
        let frame = game.build_frame([360.0, 640.0]);
        assert!(frame.commands.len() > 12);
    }

    #[test]
    fn warrior_and_archer_battle_frames_use_class_art_not_yellow_marker() {
        for class in [ClassId::Warrior, ClassId::Archer] {
            let viewport = [360.0, 640.0];
            let mut game = Game::new(viewport);
            game.update(0.016, FrameInput::new(true, [0.0, 0.0]), viewport);
            game.session.as_mut().unwrap().character.class = class;
            let frame = game.build_frame(viewport);
            assert!(frame.commands.iter().any(|command| matches!(
                command,
                crate::render::frame::DrawCommand::Polygon { .. }
            )));
            assert!(frame.commands.iter().any(|command| matches!(
                command,
                crate::render::frame::DrawCommand::Ellipse { .. }
            )));
        }
    }

    #[test]
    fn battle_hud_contains_legacy_dungeon_resource_xp_and_boss_fields() {
        let viewport = [360.0, 640.0];
        let mut game = Game::new(viewport);
        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), viewport);
        let session = game.session.as_mut().unwrap();
        session.level.level = 3;
        session.level.xp = 36.0;
        session.level.xp_required = 152;
        session.coins = 1234;
        session.gems = 56;
        let frame = game.build_frame(viewport);
        let labels: Vec<&str> = frame
            .commands
            .iter()
            .filter_map(|command| match command {
                crate::render::frame::DrawCommand::Text { value, .. } => Some(value.as_str()),
                _ => None,
            })
            .collect();
        assert!(labels.iter().any(|label| label.starts_with("DUNGEON")));
        assert!(labels.contains(&"HP"));
        assert!(labels.contains(&"MANA"));
        assert!(labels.contains(&"EXP • CẤP 3"));
        assert!(labels.contains(&"1234"));
        assert!(labels.contains(&"56"));
    }

    #[test]
    fn god_class_select_card_contains_legacy_copy_and_admin_access_label() {
        let viewport = [360.0, 640.0];
        let game = Game::new(viewport);
        let frame = game.build_frame(viewport);
        let labels: Vec<&str> = frame
            .commands
            .iter()
            .filter_map(|command| match command {
                crate::render::frame::DrawCommand::Text { value, .. } => Some(value.as_str()),
                _ => None,
            })
            .collect();

        let expected_god_description =
            wrap_class_description("Toàn năng vũ trụ. Hồi chiêu 0. 15 kỹ năng tuyệt diệt.", 25);
        for expected in [
            "🌌",
            expected_god_description.as_str(),
            "Model",
            "✦ Chúa",
            "Quyền truy cập",
            "👑 Admin",
        ] {
            assert!(
                labels.contains(&expected),
                "missing God class-card detail: {expected}"
            );
        }
        assert!(!labels.iter().any(|label| label.contains("9999999")));
    }

    #[test]
    fn class_select_uses_legacy_gradient_and_god_lock_marker() {
        let game = Game::new([360.0, 640.0]);
        let frame = game.build_frame([360.0, 640.0]);
        assert!(frame.commands.iter().any(|command| matches!(
            command,
            crate::render::frame::DrawCommand::LinearGradientRect { .. }
        )));
        assert!(frame.commands.iter().any(|command| matches!(
            command,
            crate::render::frame::DrawCommand::Text { value, .. } if value == "🔒"
        )));
    }

    #[test]
    fn class_select_frame_contains_vietnamese_class_labels_and_prompt() {
        let game = Game::new([360.0, 640.0]);
        let frame = game.build_frame([360.0, 640.0]);
        let labels: Vec<&str> = frame
            .commands
            .iter()
            .filter_map(|command| match command {
                crate::render::frame::DrawCommand::Text { value, .. } => Some(value.as_str()),
                _ => None,
            })
            .collect();
        for expected in [
            "Chiến Binh",
            "Cung Thủ",
            "Pháp Sư",
            "Anh Hùng",
            "Triệu Hồi Sư",
            "Tâm Goon",
            "Slime",
            "Thần Huỷ Diệt (Hakaishin)",
            "Đấng Tối Cao",
            "Chạm chọn nghề để bắt đầu • dữ liệu tự lưu trên thiết bị",
        ] {
            assert!(
                labels.contains(&expected),
                "missing visible label: {expected}"
            );
        }
    }

    #[test]
    fn frame_uses_the_portrait_layout_camera_on_tall_surfaces() {
        let physical = [412.0, 915.0];
        let layout = ViewportLayout::new(physical);
        let game = Game::new(layout.logical_size());
        let frame = game.build_frame(physical);
        assert_eq!(frame.camera, layout.camera());
        let physical_bottom = frame
            .camera
            .world_to_screen([360.0, layout.logical_size()[1]]);
        assert!((physical_bottom[0] - physical[0]).abs() < 0.01);
        assert!((physical_bottom[1] - physical[1]).abs() < 0.01);
    }

    #[test]
    fn malformed_enemy_color_uses_safe_neutral_fallback() {
        assert_eq!(color_from_hex("broken"), Rgba::rgb(150, 150, 150));
    }
}
