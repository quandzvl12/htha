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

use macroquad::prelude::*;

use crate::input::FrameInput;

use self::state::Screen;

/// Temporary native smoke-test scene. Real HTAH gameplay is migrated in
/// later phases; this scene only verifies the app loop, drawing and input.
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

    pub fn draw(&self) {
        clear_background(Color::from_rgba(12, 17, 31, 255));

        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            76.0,
            Color::from_rgba(20, 30, 52, 255),
        );
        draw_text("HANH TRINH ANH HUNG", 28.0, 48.0, 30.0, GOLD);

        match self.screen {
            Screen::MainMenu => {
                let title = "HTAH ADVENTURE";
                let title_size = 52.0;
                let width = measure_text(title, None, title_size as u16, 1.0).width;
                draw_text(
                    title,
                    (screen_width() - width) * 0.5,
                    screen_height() * 0.42,
                    title_size,
                    WHITE,
                );
                draw_centered(
                    "Cham man hinh de bat dau",
                    screen_height() * 0.55,
                    24.0,
                    LIGHTGRAY,
                );
                draw_centered(
                    "Ban Rust native cho Android va iOS",
                    screen_height() * 0.62,
                    18.0,
                    GRAY,
                );
            }
            Screen::Playing => {
                draw_text("KHU VUC THU NGHIEM", 28.0, 116.0, 24.0, SKYBLUE);
                draw_text(
                    "Dieu khien: WASD / phim mui ten",
                    28.0,
                    148.0,
                    18.0,
                    LIGHTGRAY,
                );
                draw_circle(self.player_position.x, self.player_position.y, 20.0, GOLD);
                draw_circle_lines(
                    self.player_position.x,
                    self.player_position.y,
                    23.0,
                    3.0,
                    WHITE,
                );
                draw_text(
                    "Cham man hinh de quay lai",
                    28.0,
                    screen_height() - 24.0,
                    18.0,
                    GRAY,
                );
            }
        }
    }
}

fn draw_centered(text: &str, y: f32, size: f32, color: Color) {
    let width = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, (screen_width() - width) * 0.5, y, size, color);
}
