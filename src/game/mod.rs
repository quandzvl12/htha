mod state;

pub mod achievements;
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
    render::{Frame, FrameBuilder, Rgba, TextAlign},
};

use self::{
    character::{definition, ClassId, CLASS_DEFINITIONS},
    runtime::{GameSession, RunState},
    state::Screen,
};

/// Native game controller. The renderer receives a graphics-API-independent
/// frame; gameplay and combat live in GameSession rather than the render loop.
pub struct Game {
    screen: Screen,
    session: Option<GameSession>,
}

impl Game {
    pub fn new(_viewport: [f32; 2]) -> Self {
        Self {
            screen: Screen::MainMenu,
            session: None,
        }
    }

    pub fn session(&self) -> Option<&GameSession> {
        self.session.as_ref()
    }

    pub fn is_playing(&self) -> bool {
        self.screen == Screen::Playing
    }

    pub fn update(&mut self, dt: f32, input: FrameInput, viewport: [f32; 2]) {
        match self.screen {
            Screen::MainMenu => {
                if input.pointer_pressed {
                    let class = input
                        .pointer_position
                        .and_then(|position| class_at_position(position, viewport))
                        .unwrap_or(ClassId::Warrior);
                    self.session = Some(GameSession::new(class, viewport, 0x4854_4148));
                    self.screen = Screen::Playing;
                }
            }
            Screen::Playing => {
                if input.pointer_pressed {
                    if let Some(session) = self.session.as_mut() {
                        match session.state {
                            RunState::Market => {
                                session.advance_from_market();
                            }
                            RunState::Defeated | RunState::Victory => {
                                session.restart(viewport, 0x4854_4148);
                            }
                            RunState::Active => {}
                        }
                    }
                }

                if let Some(session) = self.session.as_mut() {
                    session.update(dt, input);
                }
            }
        }
    }

    /// Build one native frame from the current class-select menu or live arena.
    pub fn build_frame(&self, viewport: [f32; 2]) -> Frame {
        let width = viewport[0].max(1.0);
        let height = viewport[1].max(1.0);
        let mut frame = FrameBuilder::new(Rgba::rgb(13, 20, 30));
        frame.rectangle([0.0, 0.0], [width, 72.0], Rgba::rgb(20, 31, 49));

        match self.screen {
            Screen::MainMenu => Self::draw_class_select(&mut frame, width, height),
            Screen::Playing => {
                if let Some(session) = self.session.as_ref() {
                    Self::draw_session(&mut frame, session, width, height);
                }
            }
        }

        frame.finish()
    }

    fn draw_class_select(frame: &mut FrameBuilder, width: f32, height: f32) {
        frame.text(
            "HTAH ADVENTURE",
            [width * 0.5, 58.0],
            30.0,
            Rgba::rgb(255, 215, 0),
            TextAlign::Center,
        );
        frame.text(
            "CHOOSE YOUR CLASS",
            [width * 0.5, 112.0],
            20.0,
            Rgba::rgb(225, 235, 245),
            TextAlign::Center,
        );

        for (index, class) in ClassId::ALL.into_iter().enumerate() {
            let (position, size) = class_card_bounds(index, width, height);
            let stats = definition(class);
            frame.rectangle(position, size, Rgba::rgb(28, 43, 62));
            frame.rectangle(
                [position[0], position[1]],
                [size[0], 3.0],
                Rgba::rgb(76, 145, 205),
            );
            frame.text(
                &class.key().to_ascii_uppercase(),
                [position[0] + size[0] * 0.5, position[1] + 36.0],
                17.0,
                Rgba::rgb(255, 220, 125),
                TextAlign::Center,
            );
            frame.text(
                &format!("HP {:.0}  DMG {:.0}", stats.base_hp, stats.damage),
                [position[0] + size[0] * 0.5, position[1] + 70.0],
                12.0,
                Rgba::rgb(205, 218, 230),
                TextAlign::Center,
            );
            frame.text(
                &format!("RANGE {:.0}", stats.range),
                [position[0] + size[0] * 0.5, position[1] + 91.0],
                11.0,
                Rgba::rgb(165, 185, 205),
                TextAlign::Center,
            );
        }

        frame.text(
            "TAP A CLASS TO START",
            [width * 0.5, height - 18.0],
            14.0,
            Rgba::rgb(180, 198, 212),
            TextAlign::Center,
        );
    }

    fn draw_session(frame: &mut FrameBuilder, session: &GameSession, width: f32, height: f32) {
        frame.text(
            &format!(
                "STAGE {}   LV {}   GOLD {}   GEMS {}",
                session.progression.stage, session.level.level, session.coins, session.gems
            ),
            [16.0, 26.0],
            16.0,
            Rgba::rgb(255, 226, 145),
            TextAlign::Left,
        );
        frame.text(
            &format!("KILLS {}", session.kills),
            [width - 112.0, 52.0],
            14.0,
            Rgba::rgb(205, 220, 235),
            TextAlign::Left,
        );

        let bar_width = (width * 0.28).clamp(100.0, 220.0);
        frame.rectangle([16.0, 44.0], [bar_width, 9.0], Rgba::rgb(65, 45, 49));
        frame.rectangle(
            [16.0, 44.0],
            [bar_width * session.health_fraction(), 9.0],
            Rgba::rgb(225, 65, 75),
        );
        frame.rectangle(
            [16.0 + bar_width + 12.0, 44.0],
            [bar_width * 0.65, 9.0],
            Rgba::rgb(42, 55, 78),
        );
        frame.rectangle(
            [16.0 + bar_width + 12.0, 44.0],
            [bar_width * 0.65 * session.mana_fraction(), 9.0],
            Rgba::rgb(65, 145, 235),
        );

        let mut x = 0.0;
        while x < width {
            frame.rectangle(
                [x, 76.0],
                [1.0, (height - 76.0).max(0.0)],
                Rgba::new(0.16, 0.22, 0.25, 0.22),
            );
            x += 64.0;
        }
        let mut y = 104.0;
        while y < height {
            frame.rectangle([0.0, y], [width, 1.0], Rgba::new(0.16, 0.22, 0.25, 0.22));
            y += 64.0;
        }

        for enemy in &session.enemies {
            let center = [enemy.model.position.x as f32, enemy.model.position.y as f32];
            let radius = enemy.model.radius as f32;
            let color = color_from_hex(enemy.model.color);
            frame.circle(center, radius, color);
            frame.circle_outline(center, radius + 2.0, 2.0, Rgba::rgb(235, 235, 235));

            let hp_width = (radius * 2.4).max(34.0);
            let hp_x = center[0] - hp_width * 0.5;
            let hp_y = center[1] - radius - 9.0;
            frame.rectangle([hp_x, hp_y], [hp_width, 4.0], Rgba::rgb(72, 35, 39));
            frame.rectangle(
                [hp_x, hp_y],
                [hp_width * enemy.health_fraction(), 4.0],
                Rgba::rgb(225, 65, 75),
            );
        }

        for projectile in &session.projectiles {
            frame.circle(
                [projectile.position.x as f32, projectile.position.y as f32],
                projectile.radius as f32,
                Rgba::rgb(110, 215, 255),
            );
            frame.circle_outline(
                [projectile.position.x as f32, projectile.position.y as f32],
                projectile.radius as f32 + 1.5,
                1.0,
                Rgba::rgb(225, 245, 255),
            );
        }

        let player = [session.position.x as f32, session.position.y as f32];
        frame.circle(player, 17.0, Rgba::rgb(255, 205, 70));
        frame.circle_outline(player, 20.0, 3.0, Rgba::rgb(255, 255, 255));

        frame.text(
            "MOVE: LEFT TOUCH / WASD - AUTO ATTACK",
            [16.0, height - 18.0],
            13.0,
            Rgba::rgb(180, 198, 212),
            TextAlign::Left,
        );

        match session.state {
            RunState::Active => {}
            RunState::Market => {
                frame.rectangle(
                    [width * 0.2, height * 0.38],
                    [width * 0.6, height * 0.22],
                    Rgba::new(0.02, 0.04, 0.07, 0.88),
                );
                frame.text(
                    "MARKET",
                    [width * 0.5, height * 0.45],
                    30.0,
                    Rgba::rgb(255, 215, 0),
                    TextAlign::Center,
                );
                frame.text(
                    "TAP TO CONTINUE TO THE BOSS",
                    [width * 0.5, height * 0.53],
                    16.0,
                    Rgba::rgb(255, 255, 255),
                    TextAlign::Center,
                );
            }
            RunState::Defeated => {
                frame.rectangle(
                    [width * 0.18, height * 0.38],
                    [width * 0.64, height * 0.2],
                    Rgba::new(0.08, 0.02, 0.03, 0.9),
                );
                frame.text(
                    "RUN OVER",
                    [width * 0.5, height * 0.46],
                    32.0,
                    Rgba::rgb(255, 90, 90),
                    TextAlign::Center,
                );
                frame.text(
                    "TAP TO RESTART",
                    [width * 0.5, height * 0.53],
                    16.0,
                    Rgba::rgb(255, 255, 255),
                    TextAlign::Center,
                );
            }
            RunState::Victory => {
                frame.rectangle(
                    [width * 0.18, height * 0.38],
                    [width * 0.64, height * 0.2],
                    Rgba::new(0.02, 0.08, 0.04, 0.9),
                );
                frame.text(
                    "ALL STAGES CLEARED",
                    [width * 0.5, height * 0.46],
                    24.0,
                    Rgba::rgb(255, 215, 0),
                    TextAlign::Center,
                );
                frame.text(
                    "TAP TO PLAY AGAIN",
                    [width * 0.5, height * 0.53],
                    16.0,
                    Rgba::rgb(255, 255, 255),
                    TextAlign::Center,
                );
            }
        }
    }
}

fn class_card_bounds(index: usize, width: f32, height: f32) -> ([f32; 2], [f32; 2]) {
    let margin = 16.0_f32.min(width * 0.05);
    let gap = 10.0_f32.min(width * 0.025);
    let card_width = ((width - margin * 2.0 - gap * 2.0) / 3.0).max(72.0);
    let card_height = ((height - 190.0 - gap * 2.0) / 3.0).clamp(68.0, 140.0);
    let grid_height = card_height * 3.0 + gap * 2.0;
    let start_y = ((height - grid_height) * 0.5 + 42.0).max(128.0);
    let column = index % 3;
    let row = index / 3;
    (
        [
            margin + column as f32 * (card_width + gap),
            start_y + row as f32 * (card_height + gap),
        ],
        [card_width, card_height],
    )
}

fn class_at_position(position: [f32; 2], viewport: [f32; 2]) -> Option<ClassId> {
    if !position.iter().all(|value| value.is_finite()) {
        return None;
    }
    ClassId::ALL
        .into_iter()
        .enumerate()
        .find_map(|(index, class)| {
            let (origin, size) = class_card_bounds(index, viewport[0], viewport[1]);
            let inside = position[0] >= origin[0]
                && position[1] >= origin[1]
                && position[0] < origin[0] + size[0]
                && position[1] < origin[1] + size[1];
            inside.then_some(class)
        })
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

    #[test]
    fn game_starts_at_menu_and_creates_live_session_on_primary_action() {
        let mut game = Game::new([800.0, 600.0]);
        assert!(game.session().is_none());

        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), [800.0, 600.0]);
        let session = game.session().unwrap();
        assert_eq!(session.character.class, ClassId::Warrior);
        assert_eq!(session.progression.stage, 1);
        assert!(!session.enemies.is_empty());
    }

    #[test]
    fn tapping_a_class_card_starts_the_selected_class() {
        let viewport = [960.0, 540.0];
        let (origin, size) = class_card_bounds(1, viewport[0], viewport[1]);
        let point = [origin[0] + size[0] * 0.5, origin[1] + size[1] * 0.5];
        let mut game = Game::new(viewport);
        let input = FrameInput::new(true, [0.0, 0.0]).with_pointer_position(Some(point));
        game.update(0.016, input, viewport);
        assert_eq!(game.session().unwrap().character.class, ClassId::Archer);
    }

    #[test]
    fn all_nine_class_cards_are_in_the_visible_menu_area() {
        let width = 360.0;
        let height = 800.0;
        for (index, class) in ClassId::ALL.into_iter().enumerate() {
            let (origin, size) = class_card_bounds(index, width, height);
            assert!(origin[0] >= 0.0);
            assert!(origin[1] >= 0.0);
            assert!(origin[0] + size[0] <= width + 1.0);
            assert!(origin[1] + size[1] <= height);
            assert_eq!(
                class_at_position(
                    [origin[0] + size[0] * 0.5, origin[1] + size[1] * 0.5],
                    [width, height]
                ),
                Some(class)
            );
        }
    }

    #[test]
    fn frame_contains_hud_and_live_arena_commands() {
        let mut game = Game::new([800.0, 600.0]);
        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), [800.0, 600.0]);
        let frame = game.build_frame([800.0, 600.0]);
        assert!(frame.commands.len() > 12);
    }

    #[test]
    fn malformed_enemy_color_uses_safe_neutral_fallback() {
        assert_eq!(color_from_hex("broken"), Rgba::rgb(150, 150, 150));
    }
}
