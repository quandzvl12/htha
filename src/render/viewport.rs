//! Portrait-first logical viewport mapping shared by game layout and native input.

use super::camera::Camera2D;

pub const LOGICAL_WIDTH: f32 = 360.0;
pub const LOGICAL_HEIGHT: f32 = 640.0;
const LOGICAL_ASPECT: f32 = LOGICAL_WIDTH / LOGICAL_HEIGHT;

/// Maps the game's 360×640 portrait coordinate space to the current surface.
///
/// Narrow/tall portrait screens keep the full logical width and expose more
/// vertical world space. Wider, shorter, square, and landscape surfaces contain
/// the reference portrait view and center it instead of stretching the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportLayout {
    physical_size: [f32; 2],
    logical_size: [f32; 2],
    scale: f32,
    offset: [f32; 2],
    valid: bool,
}

impl ViewportLayout {
    pub fn new(physical_size: [f32; 2]) -> Self {
        let [width, height] = physical_size;
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Self {
                physical_size,
                logical_size: [LOGICAL_WIDTH, LOGICAL_HEIGHT],
                scale: 1.0,
                offset: [0.0, 0.0],
                valid: false,
            };
        }

        let aspect = width / height;
        if aspect <= LOGICAL_ASPECT {
            let scale = width / LOGICAL_WIDTH;
            Self {
                physical_size,
                logical_size: [LOGICAL_WIDTH, height / scale],
                scale,
                offset: [0.0, 0.0],
                valid: true,
            }
        } else {
            let scale = (width / LOGICAL_WIDTH).min(height / LOGICAL_HEIGHT);
            let content_width = LOGICAL_WIDTH * scale;
            let content_height = LOGICAL_HEIGHT * scale;
            Self {
                physical_size,
                logical_size: [LOGICAL_WIDTH, LOGICAL_HEIGHT],
                scale,
                offset: [
                    (width - content_width) * 0.5,
                    (height - content_height) * 0.5,
                ],
                valid: true,
            }
        }
    }

    pub fn is_valid(self) -> bool {
        self.valid
    }

    pub fn physical_size(self) -> [f32; 2] {
        self.physical_size
    }

    pub fn logical_size(self) -> [f32; 2] {
        self.logical_size
    }

    pub fn scale(self) -> f32 {
        self.scale
    }

    pub fn physical_offset(self) -> [f32; 2] {
        self.offset
    }

    pub fn camera(self) -> Camera2D {
        Camera2D::new([0.0, 0.0], [self.scale, self.scale], self.offset)
    }

    /// Convert a physical pointer location to logical game coordinates.
    /// Returns None for invalid coordinates or touches in letterbox bars.
    pub fn physical_to_logical(self, point: [f32; 2]) -> Option<[f32; 2]> {
        if !self.valid || !point.iter().all(|value| value.is_finite()) {
            return None;
        }

        let local = [
            (point[0] - self.offset[0]) / self.scale,
            (point[1] - self.offset[1]) / self.scale,
        ];
        if local[0] < 0.0
            || local[1] < 0.0
            || local[0] > self.logical_size[0]
            || local[1] > self.logical_size[1]
        {
            return None;
        }
        Some(local)
    }

    /// Convert a logical game point to physical surface pixels.
    pub fn logical_to_physical(self, point: [f32; 2]) -> Option<[f32; 2]> {
        if !self.valid || !point.iter().all(|value| value.is_finite()) {
            return None;
        }
        if point[0] < 0.0
            || point[1] < 0.0
            || point[0] > self.logical_size[0]
            || point[1] > self.logical_size[1]
        {
            return None;
        }
        Some([
            point[0] * self.scale + self.offset[0],
            point[1] * self.scale + self.offset[1],
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.01,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn reference_portrait_uses_one_to_one_logical_coordinates() {
        let layout = ViewportLayout::new([360.0, 640.0]);
        assert!(layout.is_valid());
        assert_eq!(layout.logical_size(), [360.0, 640.0]);
        assert_eq!(layout.scale(), 1.0);
        assert_eq!(layout.physical_offset(), [0.0, 0.0]);
    }

    #[test]
    fn tall_phone_preserves_width_and_exposes_more_vertical_space() {
        let layout = ViewportLayout::new([412.0, 915.0]);
        close(layout.scale(), 412.0 / 360.0);
        close(layout.logical_size()[0], 360.0);
        close(layout.logical_size()[1], 915.0 * 360.0 / 412.0);
        assert_eq!(layout.physical_offset(), [0.0, 0.0]);
    }

    #[test]
    fn wider_portrait_contains_reference_view_without_vertical_clipping() {
        let layout = ViewportLayout::new([720.0, 960.0]);
        close(layout.scale(), 1.5);
        assert_eq!(layout.logical_size(), [360.0, 640.0]);
        close(layout.physical_offset()[0], 90.0);
        close(layout.physical_offset()[1], 0.0);
    }

    #[test]
    fn landscape_contains_portrait_view_and_rejects_letterbox_touches() {
        let layout = ViewportLayout::new([915.0, 412.0]);
        close(layout.scale(), 412.0 / 640.0);
        close(
            layout.physical_offset()[0],
            (915.0 - 360.0 * layout.scale()) * 0.5,
        );
        close(layout.physical_offset()[1], 0.0);
        assert!(layout.physical_to_logical([10.0, 200.0]).is_none());
        assert!(layout
            .physical_to_logical([layout.physical_offset()[0] + 1.0, 200.0])
            .is_some());
    }

    #[test]
    fn logical_and_physical_coordinates_round_trip() {
        let layout = ViewportLayout::new([412.0, 915.0]);
        let logical = [172.0, 735.0];
        let physical = layout.logical_to_physical(logical).unwrap();
        let round_trip = layout.physical_to_logical(physical).unwrap();
        close(round_trip[0], logical[0]);
        close(round_trip[1], logical[1]);
        assert_eq!(layout.camera().world_to_screen(logical), physical);
    }

    #[test]
    fn invalid_sizes_and_non_finite_points_are_rejected() {
        for size in [[0.0, 640.0], [360.0, 0.0], [f32::NAN, 640.0]] {
            let layout = ViewportLayout::new(size);
            assert!(!layout.is_valid());
            assert!(layout.physical_to_logical([10.0, 10.0]).is_none());
        }
        let layout = ViewportLayout::new([360.0, 640.0]);
        assert!(layout.physical_to_logical([f32::INFINITY, 10.0]).is_none());
        assert!(layout.logical_to_physical([10.0, f32::NAN]).is_none());
    }
}
