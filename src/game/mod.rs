mod state;

pub mod achievements;
pub mod character;
pub mod class_skills;
pub mod combat;
pub mod economy;
pub mod enemy;
pub mod progression;
pub mod shop;
pub mod skills;

use crate::input::FrameInput;
use crate::render::{Frame, FrameBuilder, Rgba, TextAlign};

use self::state::Screen;

/// Temporary native smoke-test scene. The game simulation is independent of
/// the mobile graphics API and emits renderer-neutral frame commands.
pub struct Game {
    screen: Screen,
    player_position: [f32; 2],
}

impl Game {
    pub fn new(viewport: [f32; 2]) -> Self {
        Self {
            screen: Screen::MainMenu,
            player_position: [viewport[0] * 0.5, viewport[1] * 0.72],
        }
    }

    pub fn update(&mut self, dt: f32, input: FrameInput, viewport: [f32; 2]) {
        if input.pointer_pressed {
            self.screen = self.screen.after_primary_action();
        }

        if self.screen == Screen::Playing {
            self.player_position[0] += input.movement[0] * (260.0 * dt);
            self.player_position[1] += input.movement[1] * (260.0 * dt);

            let max_x = (viewport[0] - 24.0).max(24.0);
            let max_y = (viewport[1] - 24.0).max(24.0);
            self.player_position[0] = self.player_position[0].clamp(24.0, max_x);
            self.player_position[1] = self.player_position[1].clamp(100.0_f32.min(max_y), max_y);
        }
    }

    /// Build a graphics-API-independent frame for the selected renderer.
    pub fn build_frame(&self, viewport: [f32; 2]) -> Frame {
        let width = viewport[0].max(1.0);
        let height = viewport[1].max(1.0);
        let mut frame = FrameBuilder::new(Rgba::rgb(12, 17, 31));

        frame.rectangle([0.0, 0.0], [width, 76.0], Rgba::rgb(20, 30, 52));
        frame.text(
            "HANH TRINH ANH HUNG",
            [28.0, 48.0],
            30.0,
            Rgba::rgb(255, 215, 0),
            TextAlign::Left,
        );

        match self.screen {
            Screen::MainMenu => {
                frame.text(
                    "HTAH ADVENTURE",
                    [width * 0.5, height * 0.42],
                    52.0,
                    Rgba::rgb(255, 255, 255),
                    TextAlign::Center,
                );
                frame.text(
                    "Cham man hinh de bat dau",
                    [width * 0.5, height * 0.55],
                    24.0,
                    Rgba::rgb(211, 211, 211),
                    TextAlign::Center,
                );
                frame.text(
                    "Ban Rust native cho Android va iOS",
                    [width * 0.5, height * 0.62],
                    18.0,
                    Rgba::rgb(128, 128, 128),
                    TextAlign::Center,
                );
            }
            Screen::Playing => {
                frame.text(
                    "KHU VUC THU NGHIEM",
                    [28.0, 116.0],
                    24.0,
                    Rgba::rgb(135, 206, 235),
                    TextAlign::Left,
                );
                frame.text(
                    "Dieu khien: WASD / phim mui ten",
                    [28.0, 148.0],
                    18.0,
                    Rgba::rgb(211, 211, 211),
                    TextAlign::Left,
                );
                frame.circle(
                    self.player_position,
                    20.0,
                    Rgba::rgb(255, 215, 0),
                );
                frame.circle_outline(
                    self.player_position,
                    23.0,
                    3.0,
                    Rgba::rgb(255, 255, 255),
                );
                frame.text(
                    "Cham man hinh de quay lai",
                    [28.0, height - 24.0],
                    18.0,
                    Rgba::rgb(128, 128, 128),
                    TextAlign::Left,
                );
            }
        }

        frame.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_starts_on_main_menu_with_centered_player_position() {
        let game = Game::new([800.0, 600.0]);
        assert_eq!(game.screen, Screen::MainMenu);
        assert_eq!(game.player_position, [400.0, 432.0]);
    }

    #[test]
    fn pointer_press_switches_screen() {
        let mut game = Game::new([800.0, 600.0]);
        game.update(0.016, FrameInput::new(true, [0.0, 0.0]), [800.0, 600.0]);
        assert_eq!(game.screen, Screen::Playing);
    }

    #[test]
    fn movement_is_clamped_to_viewport() {
        let mut game = Game::new([320.0, 240.0]);
        game.screen = Screen::Playing;
        game.update(1.0, FrameInput::new(false, [1.0, 1.0]), [320.0, 240.0]);
        assert_eq!(game.player_position[0], 296.0);
        assert_eq!(game.player_position[1], 216.0);
    }

    #[test]
    fn frame_contains_smoke_scene_commands() {
        let game = Game::new([800.0, 600.0]);
        let frame = game.build_frame([800.0, 600.0]);
        assert!(frame.commands.len() >= 4);
    }
}
