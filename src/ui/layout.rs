//! Small, renderer-independent UI geometry and safe-area calculations.

/// A UI rectangle in logical game coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl UiRect {
    pub const fn new(origin: [f32; 2], size: [f32; 2]) -> Self {
        Self {
            x: origin[0],
            y: origin[1],
            width: size[0],
            height: size[1],
        }
    }

    pub fn origin(self) -> [f32; 2] {
        [self.x, self.y]
    }

    pub fn size(self) -> [f32; 2] {
        [self.width, self.height]
    }

    pub fn center(self) -> [f32; 2] {
        [self.x + self.width * 0.5, self.y + self.height * 0.5]
    }

    pub fn is_valid(self) -> bool {
        [self.x, self.y, self.width, self.height]
            .iter()
            .all(|value| value.is_finite())
            && self.width >= 0.0
            && self.height >= 0.0
    }

    /// Left/top inclusive, right/bottom exclusive; matches pointer hit testing.
    pub fn contains(self, point: [f32; 2]) -> bool {
        self.is_valid()
            && self.width > 0.0
            && self.height > 0.0
            && point.iter().all(|value| value.is_finite())
            && point[0] >= self.x
            && point[1] >= self.y
            && point[0] < self.x + self.width
            && point[1] < self.y + self.height
    }

    pub fn inset(self, insets: UiInsets) -> Self {
        let insets = insets.sanitized();
        let left = insets.left.min(self.width.max(0.0));
        let right = insets.right.min((self.width - left).max(0.0));
        let top = insets.top.min(self.height.max(0.0));
        let bottom = insets.bottom.min((self.height - top).max(0.0));
        Self::new(
            [self.x + left, self.y + top],
            [
                (self.width - left - right).max(0.0),
                (self.height - top - bottom).max(0.0),
            ],
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl UiInsets {
    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    fn sanitized(self) -> Self {
        let safe = |value: f32| {
            if value.is_finite() {
                value.max(0.0)
            } else {
                0.0
            }
        };
        Self {
            top: safe(self.top),
            right: safe(self.right),
            bottom: safe(self.bottom),
            left: safe(self.left),
        }
    }
}

/// Logical viewport plus the rectangle in which interactive UI is safe to place.
/// Platform-specific safe-area values can be passed here once supplied by the host.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiLayout {
    viewport: [f32; 2],
    safe_bounds: UiRect,
}

impl UiLayout {
    pub fn new(viewport: [f32; 2], insets: UiInsets) -> Self {
        let valid = viewport
            .iter()
            .all(|value| value.is_finite() && *value > 0.0);
        let viewport = if valid { viewport } else { [0.0, 0.0] };
        let bounds = UiRect::new([0.0, 0.0], viewport);
        Self {
            viewport,
            safe_bounds: bounds.inset(insets),
        }
    }

    pub fn viewport(self) -> [f32; 2] {
        self.viewport
    }

    pub fn safe_bounds(self) -> UiRect {
        self.safe_bounds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangle_hit_testing_uses_inclusive_start_and_exclusive_end() {
        let rect = UiRect::new([10.0, 20.0], [100.0, 50.0]);
        assert!(rect.contains([10.0, 20.0]));
        assert!(rect.contains([109.9, 69.9]));
        assert!(!rect.contains([110.0, 70.0]));
        assert!(!rect.contains([9.9, 20.0]));
        assert!(!rect.contains([f32::NAN, 20.0]));
    }

    #[test]
    fn rectangle_insets_produce_an_inner_safe_rectangle() {
        let rect = UiRect::new([0.0, 0.0], [360.0, 800.0]);
        let safe = rect.inset(UiInsets::new(24.0, 12.0, 32.0, 12.0));
        assert_eq!(safe, UiRect::new([12.0, 24.0], [336.0, 744.0]));
    }

    #[test]
    fn safe_area_insets_are_clamped_to_viewport() {
        let layout = UiLayout::new([360.0, 640.0], UiInsets::new(900.0, 20.0, 900.0, 500.0));
        assert_eq!(layout.viewport(), [360.0, 640.0]);
        assert_eq!(
            layout.safe_bounds(),
            UiRect::new([360.0, 640.0], [0.0, 0.0])
        );
    }

    #[test]
    fn invalid_viewports_collapse_to_an_empty_safe_area() {
        let layout = UiLayout::new([f32::NAN, 640.0], UiInsets::default());
        assert_eq!(layout.viewport(), [0.0, 0.0]);
        assert_eq!(layout.safe_bounds(), UiRect::default());
    }
}
