use macroquad::prelude::*;

mod config;
mod game;
mod input;
mod items;
mod platform;

fn window_conf() -> Conf {
    config::window_conf()
}

#[macroquad::main(window_conf)]
async fn main() {
    // Keep the platform identity available to future native service adapters.
    let _platform = platform::current();
    let mut game = game::Game::new();

    loop {
        let dt = get_frame_time().min(config::MAX_FRAME_DELTA_SECONDS);
        let frame_input = input::FrameInput::poll();
        game.update(dt, frame_input);
        game.draw();
        next_frame().await;
    }
}
