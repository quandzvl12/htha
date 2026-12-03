use macroquad::prelude::Conf;

/// Logical reference size used by the first native UI layout pass.
pub const REFERENCE_WIDTH: f32 = 960.0;
pub const REFERENCE_HEIGHT: f32 = 540.0;

/// Avoid large simulation jumps after the app has been backgrounded.
pub const MAX_FRAME_DELTA_SECONDS: f32 = 0.05;

pub fn window_conf() -> Conf {
    Conf {
        window_title: "HTAH Adventure".to_owned(),
        window_width: REFERENCE_WIDTH as i32,
        window_height: REFERENCE_HEIGHT as i32,
        high_dpi: true,
        fullscreen: false,
        ..Default::default()
    }
}
