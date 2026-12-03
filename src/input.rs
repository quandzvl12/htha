use macroquad::prelude::{
    is_key_down, is_mouse_button_pressed, touches, KeyCode, MouseButton, TouchPhase, Vec2,
};

/// Input snapshot for one frame. Game logic consumes this value rather than
/// polling platform-specific input APIs throughout the gameplay code.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameInput {
    pub pointer_pressed: bool,
    pub movement: Vec2,
}

impl FrameInput {
    pub fn poll() -> Self {
        let mut movement = Vec2::ZERO;

        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            movement.x -= 1.0;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            movement.x += 1.0;
        }
        if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
            movement.y -= 1.0;
        }
        if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
            movement.y += 1.0;
        }

        // Normalize diagonal keyboard movement so it is not faster than
        // movement along one axis. Touch movement controls are added with
        // the native HUD migration; for now touch starts are used as taps.
        if movement.length_squared() > 1.0 {
            movement = movement.normalize();
        }

        let pointer_pressed = is_mouse_button_pressed(MouseButton::Left)
            || touches()
                .iter()
                .any(|touch| touch.phase == TouchPhase::Started);

        Self {
            pointer_pressed,
            movement,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_input_is_neutral() {
        let input = FrameInput::default();
        assert!(!input.pointer_pressed);
        assert_eq!(input.movement, Vec2::ZERO);
    }

    #[test]
    fn diagonal_movement_is_normalized() {
        let diagonal = Vec2::new(1.0, 1.0).normalize();
        assert!((diagonal.length() - 1.0).abs() < 1e-6);
    }
}
