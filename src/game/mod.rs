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
    character::ClassId,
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

    pub fn update(&mut self, dt: f32, input: FrameInput, viewport: [f32; 2]) {
        match self.screen {
            Screen::MainMenu => {
                if input.pointer_pressed {
                    self.session = Some(GameSession::new(ClassId::Warrior, viewport, 0x4854_4148));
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

    /// Build one native frame from the current menu or live combat session.
    pub fn build_frame(&self, viewport: [f32; 2]) -> Frame {
        let width = viewport[0].max(1.0);
        let height = viewport[1].max(1.0);
        let mut frame = FrameBuilder::new(Rgba::rgb(13, 20, 30));
        frame.rectangle([0.0, 0.0], [width, 72.0], Rgba::rgb(20, 31, 49));

        match self.screen {
            Screen::MainMenu => {
                frame.text(
                    "HTAH ADVENTURE",
                    [width * 0.5, height * 0.40],
                    48.0,
                    Rgba::rgb(255, 215, 0),
                    TextAlign::Center,
                );
                frame.text(
                    "NATIVE RUST - ANDROID VULKAN - IOS METAL",
                    [width * 0.5, height * 0.49],
                    16.0,
                    Rgba::rgb(185, 202, 218),
                    TextAlign::Center,
                );
                frame.text(
                    "TAP TO START",
                    [width * 0.5, height * 0.62],
                    24.0,
                    Rgba::rgb(255, 255, 255),
                    TextAlign::Center,
                );
            }
            Screen::Playing => {
                if let Some(session) = self.session.as_ref() {
                    Self::draw_session(&mut frame, session, width, height);
                }
            }
        }

        frame.finish()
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

        // A simple native arena floor; original procedural world art is a later phase.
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
            frame.rectangle(
                [0.0, y],
                [width, 1.0],
                Rgba::new(0.16, 0.22, 0.25, 0.22),
            );
            y += 64.0;
        }

        for enemy in &session.enemies {
            let center = [
                enemy.model.position.x as f32,
                enemy.model.position.y as f32,
            ];
            let radius = enemy.model.radius as f32;
            let color = color_from_hex(enemy.model.color);
            frame.circle(center, radius, color);
            frame.circle_outline(
                center,
                radius + 2.0,
                2.0,
                Rgba::rgb(235, 235, 235),
            );

            let hp_width = (radius * 2.4).max(34.0);
            let hp_x = center[0] - hp_width * 0.5;
            let hp_y = center[1] - radius - 9.0;
            frame.rectangle(
                [hp_x, hp_y],
                [hp_width, 4.0],
                Rgba::rgb(72, 35, 39),
            );
            frame.rectangle(
                [hp_x, hp_y],
                [hp_width * enemy.health_fraction(), 4.0],
                Rgba::rgb(225, 65, 75),
            );
        }

        let player = [session.position.x as f32, session.position.y as f32];
        frame.circle(player, 17.0, Rgba::rgb(255, 205, 70));
        frame.circle_outline(player, 20.0, 3.0, Rgba::rgb(255, 255, 255));

        frame.text(
            "MOVE: WASD / ARROWS - AUTO ATTACK",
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
    fn market_tap_advances_to_boss_stage() {
        let mut game = Game::new([800.0, 600.0]);
        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), [800.0, 600.0]);
        let session = game.session.as_mut().unwrap();
        session.progression.stage = 9;
        session.state = RunState::Market;

        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), [800.0, 600.0]);
        let session = game.session().unwrap();
        assert_eq!(session.progression.stage, 10);
        assert_eq!(session.state, RunState::Active);
        assert!(session.enemies[0].model.is_boss);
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
