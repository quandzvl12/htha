/// Platform-neutral input snapshot consumed by the game simulation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameInput {
    /// A one-frame pointer/touch press event.
    pub pointer_pressed: bool,
    /// Normalized movement direction, clamped to a unit vector.
    pub movement: [f32; 2],
}

impl FrameInput {
    pub fn new(pointer_pressed: bool, mut movement: [f32; 2]) -> Self {
        let length_squared = movement[0] * movement[0] + movement[1] * movement[1];
        if length_squared > 1.0 {
            let inverse_length = length_squared.sqrt().recip();
            movement[0] *= inverse_length;
            movement[1] *= inverse_length;
        }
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
        assert_eq!(FrameInput::default(), FrameInput::new(false, [0.0, 0.0]));
    }

    #[test]
    fn diagonal_movement_is_normalized() {
        let input = FrameInput::new(false, [1.0, 1.0]);
        let length = (input.movement[0].powi(2) + input.movement[1].powi(2)).sqrt();
        assert!((length - 1.0).abs() < 1e-6);
    }

    #[test]
    fn short_movement_is_not_rescaled() {
        let input = FrameInput::new(false, [0.25, -0.5]);
        assert_eq!(input.movement, [0.25, -0.5]);
    }
}
