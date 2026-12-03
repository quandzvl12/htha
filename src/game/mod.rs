use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    MainMenu,
    Playing,
}

pub struct Game {
    screen: Screen,
    elapsed: f32,
    player_x: f32,
    player_y: f32,
}

impl Game {
    pub fn new() -> Self {
        Self {
            screen: Screen::MainMenu,
            elapsed: 0.0,
            player_x: screen_width() * 0.5,
            player_y: screen_height() * 0.72,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.elapsed += dt;

        if is_mouse_button_pressed(MouseButton::Left)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
        {
            self.screen = match self.screen {
                Screen::MainMenu => Screen::Playing,
                Screen::Playing => Screen::MainMenu,
            };
        }

        if self.screen == Screen::Playing {
            let speed = 260.0 * dt;
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
                self.player_x -= speed;
            }
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                self.player_x += speed;
            }
            if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
                self.player_y -= speed;
            }
            if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
                self.player_y += speed;
            }

            self.player_x = self.player_x.clamp(24.0, screen_width() - 24.0);
            self.player_y = self.player_y.clamp(100.0, screen_height() - 24.0);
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
                draw_circle(self.player_x, self.player_y, 20.0, GOLD);
                draw_circle_lines(self.player_x, self.player_y, 23.0, 3.0, WHITE);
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
