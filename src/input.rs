/// Platform-neutral input snapshot consumed by the game simulation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameInput {
    /// A one-frame primary pointer/touch action.
    pub pointer_pressed: bool,
    /// Pointer location in logical game coordinates after viewport conversion, if known.
    pub pointer_position: Option<[f32; 2]>,
    /// Normalized movement direction, clamped to a unit vector.
    pub movement: [f32; 2],
    /// One-frame activation requests for up to 15 native skill slots.
    pub skill_pressed: [bool; 15],
    /// Horizontal drag distance in logical units; positive scrolls toward later skill slots.
    pub skill_scroll_delta: f32,
    /// Vertical drag/wheel distance in logical units; positive scrolls the class menu down.
    pub menu_scroll_delta: f32,
}

impl FrameInput {
    pub fn new(pointer_pressed: bool, mut movement: [f32; 2]) -> Self {
        let length_squared = movement[0] * movement[0] + movement[1] * movement[1];
        if length_squared.is_finite() && length_squared > 1.0 {
            let inverse_length = length_squared.sqrt().recip();
            movement[0] *= inverse_length;
            movement[1] *= inverse_length;
        } else if !length_squared.is_finite() {
            movement = [0.0, 0.0];
        }
        Self {
            pointer_pressed,
            pointer_position: None,
            movement,
            skill_pressed: [false; 15],
            skill_scroll_delta: 0.0,
            menu_scroll_delta: 0.0,
        }
    }

    pub fn with_pointer_position(mut self, position: Option<[f32; 2]>) -> Self {
        self.pointer_position =
            position.filter(|point| point.iter().all(|value| value.is_finite()));
        self
    }

    pub fn with_skill_pressed<const N: usize>(mut self, skill_pressed: [bool; N]) -> Self {
        self.skill_pressed = [false; 15];
        for (slot, pressed) in skill_pressed.into_iter().enumerate().take(15) {
            self.skill_pressed[slot] = pressed;
        }
        self
    }

    pub fn with_skill_scroll_delta(mut self, delta: f32) -> Self {
        self.skill_scroll_delta = if delta.is_finite() { delta } else { 0.0 };
        self
    }

    pub fn with_menu_scroll_delta(mut self, delta: f32) -> Self {
        self.menu_scroll_delta = if delta.is_finite() { delta } else { 0.0 };
        self
    }
}

/// A single-finger virtual joystick. It is deliberately independent of Winit so
/// movement can be unit-tested and reused by native Android/iOS input adapters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchStick {
    finger_id: Option<u64>,
    origin: [f32; 2],
    current: [f32; 2],
    radius: f32,
}

impl Default for TouchStick {
    fn default() -> Self {
        Self::new(76.0)
    }
}

impl TouchStick {
    pub fn new(radius: f32) -> Self {
        Self {
            finger_id: None,
            origin: [0.0, 0.0],
            current: [0.0, 0.0],
            radius: if radius.is_finite() {
                radius.max(1.0)
            } else {
                76.0
            },
        }
    }

    /// Set the joystick travel radius in the same physical units as touch events.
    pub fn set_radius(&mut self, radius: f32) {
        if radius.is_finite() && radius > 0.0 {
            self.radius = radius.max(1.0);
        }
    }

    pub fn begin(&mut self, finger_id: u64, position: [f32; 2]) -> bool {
        if self.finger_id.is_some() || !Self::valid_position(position) {
            return false;
        }
        self.finger_id = Some(finger_id);
        self.origin = position;
        self.current = position;
        true
    }

    pub fn update(&mut self, finger_id: u64, position: [f32; 2]) -> bool {
        if self.finger_id != Some(finger_id) || !Self::valid_position(position) {
            return false;
        }
        self.current = position;
        true
    }

    pub fn end(&mut self, finger_id: u64) -> bool {
        if self.finger_id != Some(finger_id) {
            return false;
        }
        self.finger_id = None;
        self.origin = [0.0, 0.0];
        self.current = [0.0, 0.0];
        true
    }

    pub fn is_active(&self) -> bool {
        self.finger_id.is_some()
    }

    /// Returns an analog vector with a small dead zone and a circular cap.
    pub fn movement(&self) -> [f32; 2] {
        if !self.is_active() {
            return [0.0, 0.0];
        }
        let delta = [
            self.current[0] - self.origin[0],
            self.current[1] - self.origin[1],
        ];
        let distance = (delta[0] * delta[0] + delta[1] * delta[1]).sqrt();
        const DEAD_ZONE: f32 = 0.12;
        let raw_strength = (distance / self.radius).clamp(0.0, 1.0);
        if raw_strength <= DEAD_ZONE || distance <= f32::EPSILON {
            return [0.0, 0.0];
        }
        let strength = (raw_strength - DEAD_ZONE) / (1.0 - DEAD_ZONE);
        [
            delta[0] / distance * strength,
            delta[1] / distance * strength,
        ]
    }

    fn valid_position(position: [f32; 2]) -> bool {
        position.iter().all(|value| value.is_finite())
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

    #[test]
    fn skill_buttons_are_neutral_by_default_and_can_be_triggered_once() {
        let input = FrameInput::default().with_skill_pressed([true, false, true]);
        assert_eq!(&input.skill_pressed[..3], &[true, false, true]);
    }

    #[test]
    fn skill_input_supports_all_fifteen_slots_and_scroll_delta() {
        let pressed = [
            false, false, false, false, false, false, false, false, false, true, false, false,
            false, false, true,
        ];
        let input = FrameInput::default()
            .with_skill_pressed(pressed)
            .with_skill_scroll_delta(-62.0);
        assert!(input.skill_pressed[9]);
        assert!(input.skill_pressed[14]);
        assert!(!input.skill_pressed[8]);
        assert_eq!(input.skill_scroll_delta, -62.0);
        let menu_input = FrameInput::default().with_menu_scroll_delta(125.0);
        assert_eq!(menu_input.menu_scroll_delta, 125.0);
        assert_eq!(
            FrameInput::default()
                .with_menu_scroll_delta(f32::NAN)
                .menu_scroll_delta,
            0.0
        );
        assert_eq!(
            FrameInput::default()
                .with_skill_scroll_delta(f32::NAN)
                .skill_scroll_delta,
            0.0
        );
    }

    #[test]
    fn invalid_movement_and_pointer_coordinates_are_rejected() {
        assert_eq!(FrameInput::new(false, [f32::NAN, 1.0]).movement, [0.0, 0.0]);
        let input =
            FrameInput::new(true, [0.0, 0.0]).with_pointer_position(Some([f32::INFINITY, 10.0]));
        assert_eq!(input.pointer_position, None);
    }

    #[test]
    fn touch_stick_tracks_only_its_own_finger_and_has_a_dead_zone() {
        let mut stick = TouchStick::default();
        assert!(stick.begin(7, [40.0, 80.0]));
        assert!(!stick.begin(8, [10.0, 10.0]));
        assert!(!stick.update(8, [80.0, 80.0]));
        assert!(stick.update(7, [44.0, 80.0]));
        assert_eq!(stick.movement(), [0.0, 0.0]);
        assert!(stick.update(7, [116.0, 80.0]));
        let movement = stick.movement();
        assert!(movement[0] > 0.99);
        assert!(movement[1].abs() < 1e-6);
        assert!(stick.end(7));
        assert_eq!(stick.movement(), [0.0, 0.0]);
    }

    #[test]
    fn touch_stick_clamps_diagonal_input_to_a_unit_circle() {
        let mut stick = TouchStick::new(50.0);
        assert!(stick.begin(1, [0.0, 0.0]));
        assert!(stick.update(1, [50.0, 50.0]));
        let movement = stick.movement();
        let length = (movement[0].powi(2) + movement[1].powi(2)).sqrt();
        assert!((length - 1.0).abs() < 1e-6);
    }
}
