//! Renderer-independent 2D camera transform.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera2D {
    /// World-space point placed at the camera offset.
    pub position: [f32; 2],
    /// Independent horizontal and vertical zoom.
    pub zoom: [f32; 2],
    /// Screen-space location of the camera position.
    pub offset: [f32; 2],
}

impl Default for Camera2D {
    fn default() -> Self {
        Self {
            position: [0.0, 0.0],
            zoom: [1.0, 1.0],
            offset: [0.0, 0.0],
        }
    }
}

impl Camera2D {
    pub const fn new(position: [f32; 2], zoom: [f32; 2], offset: [f32; 2]) -> Self {
        Self {
            position,
            zoom,
            offset,
        }
    }

    /// Convert a world-space position into screen-space pixels.
    pub fn world_to_screen(self, world: [f32; 2]) -> [f32; 2] {
        [
            (world[0] - self.position[0]) * self.zoom[0] + self.offset[0],
            (world[1] - self.position[1]) * self.zoom[1] + self.offset[1],
        ]
    }

    pub fn is_valid(self) -> bool {
        self.position.iter().all(|value| value.is_finite())
            && self.offset.iter().all(|value| value.is_finite())
            && self
                .zoom
                .iter()
                .all(|value| value.is_finite() && *value > 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_camera_keeps_existing_screen_coordinates() {
        let camera = Camera2D::default();
        assert_eq!(camera.world_to_screen([128.0, 64.0]), [128.0, 64.0]);
    }

    #[test]
    fn camera_applies_position_zoom_and_screen_offset() {
        let camera = Camera2D::new([100.0, 50.0], [2.0, 0.5], [400.0, 300.0]);
        assert_eq!(camera.world_to_screen([120.0, 90.0]), [440.0, 320.0]);
    }

    #[test]
    fn invalid_zoom_is_rejected_by_validation() {
        let camera = Camera2D::new([0.0, 0.0], [1.0, 0.0], [0.0, 0.0]);
        assert!(!camera.is_valid());
    }
}
