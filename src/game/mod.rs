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

use macroquad::prelude::{is_key_pressed, screen_height, screen_width, vec2, KeyCode, Vec2};

use crate::input::FrameInput;
use crate::render::{Frame, FrameBuilder, Rgba, TextAlign};

use self::state::Screen;

/// Temporary native smoke-test scene. Real HTAH gameplay is migrated in
/// later phases; this scene verifies state updates and renderer-neutral frames.
pub struct Game {
    screen: Screen,
    player_position: Vec2,
}

impl Game {
    pub fn new() -> Self {
        Self {
            screen: Screen::MainMenu,
            player_position: vec2(screen_width() * 0.5, screen_height() * 0.72),
        }
    }

    pub fn update(&mut self, dt: f32, input: FrameInput) {
        if input.pointer_pressed || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
        {
            self.screen = self.screen.after_primary_action();
        }

        if self.screen == Screen::Playing {
            self.player_position += input.movement * (260.0 * dt);

            let max_x = (screen_width() - 24.0).max(24.0);
            let max_y = (screen_height() - 24.0).max(24.0);
            self.player_position.x = self.player_position.x.clamp(24.0, max_x);
            self.player_position.y = self.player_position.y.clamp(100.0_f32.min(max_y), max_y);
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
                    [self.player_position.x, self.player_position.y],
                    20.0,
                    Rgba::rgb(255, 215, 0),
                );
                frame.circle_outline(
                    [self.player_position.x, self.player_position.y],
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
