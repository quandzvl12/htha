use macroquad::prelude::{next_frame, screen_height, screen_width};

mod config;
mod game;
mod input;
mod items;
mod platform;
mod render;

fn window_conf() -> macroquad::prelude::Conf {
    config::window_conf()
}

#[macroquad::main(window_conf)]
async fn main() {
    // The selected WGPU backend is Vulkan on Android and Metal on iOS.
    // GPU surface/device creation is the next renderer integration step.
    let _graphics_backend = render::backend::current();
    let _platform = platform::current();
    let mut game = game::Game::new();

    loop {
        let dt = macroquad::prelude::get_frame_time().min(config::MAX_FRAME_DELTA_SECONDS);
        let frame_input = input::FrameInput::poll();
        game.update(dt, frame_input);

        let frame = game.build_frame([screen_width(), screen_height()]);
        render::macroquad_compat::draw(&frame);
        next_frame().await;
    }
}
