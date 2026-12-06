//! Reusable, renderer-independent native UI widgets.
//!
//! Widgets draw through the same frame command stream as the game. The
//! returned UiRect is also the authoritative touch target, so drawing and
//! hit-testing can share one logical rectangle.

use crate::render::{FrameBuilder, Rgba, TextAlign};

use super::layout::UiRect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiButtonState {
    Normal,
    Ready,
    Selected,
    Disabled,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTheme {
    pub panel_edge: Rgba,
    pub panel_fill: Rgba,
    pub panel_accent: Rgba,
    pub button_fill: Rgba,
    pub button_ready: Rgba,
    pub button_selected: Rgba,
    pub button_disabled: Rgba,
    pub button_danger: Rgba,
    pub button_accent: Rgba,
    pub text_primary: Rgba,
    pub text_muted: Rgba,
    pub progress_track: Rgba,
}

impl Default for UiTheme {
    fn default() -> Self {
        Self {
            panel_edge: Rgba::rgb(47, 69, 94),
            panel_fill: Rgba::rgb(28, 43, 62),
            panel_accent: Rgba::rgb(76, 145, 205),
            button_fill: Rgba::rgb(38, 54, 74),
            button_ready: Rgba::rgb(35, 67, 91),
            button_selected: Rgba::rgb(39, 83, 112),
            button_disabled: Rgba::rgb(43, 48, 60),
            button_danger: Rgba::rgb(91, 43, 52),
            button_accent: Rgba::rgb(82, 190, 235),
            text_primary: Rgba::rgb(235, 242, 249),
            text_muted: Rgba::rgb(180, 198, 212),
            progress_track: Rgba::rgb(48, 58, 73),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct UiPainter {
    theme: UiTheme,
}

impl UiPainter {
    pub const fn new(theme: UiTheme) -> Self {
        Self { theme }
    }

    pub const fn theme(self) -> UiTheme {
        self.theme
    }

    /// Draw a bordered panel. The optional accent is a narrow top strip.
    pub fn panel(
        &self,
        frame: &mut FrameBuilder,
        bounds: UiRect,
        show_accent: bool,
    ) -> Option<UiRect> {
        if !valid_rect(bounds) {
            return None;
        }

        frame.rectangle(bounds.origin(), bounds.size(), self.theme.panel_edge);
        let inner = bounds.inset(crate::ui::layout::UiInsets::new(1.0, 1.0, 1.0, 1.0));
        if inner.width > 0.0 && inner.height > 0.0 {
            frame.rectangle(inner.origin(), inner.size(), self.theme.panel_fill);
        }
        if show_accent && bounds.width > 2.0 && bounds.height > 2.0 {
            frame.rectangle(
                [bounds.x + 1.0, bounds.y + 1.0],
                [bounds.width - 2.0, 3.0_f32.min(bounds.height - 2.0)],
                self.theme.panel_accent,
            );
        }
        Some(bounds)
    }

    /// Draw a button and return its exact touch target.
    pub fn button(
        &self,
        frame: &mut FrameBuilder,
        bounds: UiRect,
        label: &str,
        font_size: f32,
        state: UiButtonState,
    ) -> Option<UiRect> {
        if !valid_rect(bounds) || !font_size.is_finite() || font_size <= 0.0 {
            return None;
        }

        let (fill, accent, text) = match state {
            UiButtonState::Normal => (
                self.theme.button_fill,
                self.theme.panel_accent,
                self.theme.text_primary,
            ),
            UiButtonState::Ready => (
                self.theme.button_ready,
                self.theme.button_accent,
                self.theme.text_primary,
            ),
            UiButtonState::Selected => (
                self.theme.button_selected,
                self.theme.button_accent,
                self.theme.text_primary,
            ),
            UiButtonState::Disabled => (
                self.theme.button_disabled,
                self.theme.panel_edge,
                self.theme.text_muted,
            ),
            UiButtonState::Danger => (
                self.theme.button_danger,
                Rgba::rgb(225, 90, 105),
                self.theme.text_primary,
            ),
        };

        frame.rectangle(bounds.origin(), bounds.size(), self.theme.panel_edge);
        let inner = bounds.inset(crate::ui::layout::UiInsets::new(1.0, 1.0, 1.0, 1.0));
        if inner.width > 0.0 && inner.height > 0.0 {
            frame.rectangle(inner.origin(), inner.size(), fill);
        }
        if inner.width > 0.0 && inner.height > 0.0 {
            frame.rectangle(
                [inner.x, inner.y],
                [inner.width, 2.0_f32.min(inner.height)],
                accent,
            );
        }

        if !label.is_empty() {
            frame.text(
                label,
                [
                    bounds.x + bounds.width * 0.5,
                    bounds.y + bounds.height * 0.44 + font_size * 0.3,
                ],
                font_size,
                text,
                TextAlign::Center,
            );
        }
        Some(bounds)
    }

    /// Draw a clamped progress bar. Non-finite progress is treated as empty.
    pub fn progress_bar(
        &self,
        frame: &mut FrameBuilder,
        bounds: UiRect,
        fraction: f32,
        fill: Rgba,
    ) -> Option<UiRect> {
        if !valid_rect(bounds) {
            return None;
        }

        frame.rectangle(bounds.origin(), bounds.size(), self.theme.panel_edge);
        let inner = bounds.inset(crate::ui::layout::UiInsets::new(1.0, 1.0, 1.0, 1.0));
        if inner.width <= 0.0 || inner.height <= 0.0 {
            return Some(bounds);
        }

        frame.rectangle(inner.origin(), inner.size(), self.theme.progress_track);
        let fraction = if fraction.is_finite() {
            fraction.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let fill_width = inner.width * fraction;
        if fill_width > 0.0 {
            frame.rectangle(inner.origin(), [fill_width, inner.height], fill);
        }
        Some(bounds)
    }

    /// Place a label inside a logical rectangle using left, center, or right alignment.
    pub fn label(
        &self,
        frame: &mut FrameBuilder,
        bounds: UiRect,
        value: &str,
        font_size: f32,
        color: Rgba,
        alignment: TextAlign,
    ) -> bool {
        if !valid_rect(bounds) || !font_size.is_finite() || font_size <= 0.0 {
            return false;
        }
        let x = match alignment {
            TextAlign::Left => bounds.x,
            TextAlign::Center => bounds.x + bounds.width * 0.5,
            TextAlign::Right => bounds.x + bounds.width,
        };
        let y = bounds.y + bounds.height * 0.5 + font_size * 0.35;
        frame.text(value, [x, y], font_size, color, alignment);
        true
    }
}

fn valid_rect(bounds: UiRect) -> bool {
    bounds.is_valid() && bounds.width > 0.0 && bounds.height > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::frame::{DrawCommand, Rgba};

    fn new_frame() -> FrameBuilder {
        FrameBuilder::new(Rgba::rgb(0, 0, 0))
    }

    #[test]
    fn panel_uses_logical_bounds_and_skips_invalid_rectangles() {
        let painter = UiPainter::default();
        let mut frame = new_frame();
        let bounds = UiRect::new([12.0, 18.0], [120.0, 64.0]);

        assert_eq!(painter.panel(&mut frame, bounds, true), Some(bounds));
        assert_eq!(frame.finish().commands.len(), 3);

        let mut frame = new_frame();
        assert!(painter
            .panel(&mut frame, UiRect::new([0.0, 0.0], [0.0, 10.0]), true)
            .is_none());
        assert!(frame.finish().commands.is_empty());
    }

    #[test]
    fn button_returns_the_same_rectangle_used_as_its_touch_target() {
        let painter = UiPainter::default();
        let mut frame = new_frame();
        let bounds = UiRect::new([20.0, 30.0], [88.0, 52.0]);

        assert_eq!(
            painter.button(&mut frame, bounds, "TAP", 14.0, UiButtonState::Ready),
            Some(bounds)
        );
        let commands = frame.finish().commands;
        assert_eq!(commands.len(), 4);
        assert!(matches!(commands.last(), Some(DrawCommand::Text { value, .. }) if value == "TAP"));
        assert!(bounds.contains([20.0, 30.0]));
        assert!(!bounds.contains([108.0, 82.0]));
    }

    #[test]
    fn progress_bar_clamps_values_and_never_draws_negative_fill() {
        let painter = UiPainter::default();
        let bounds = UiRect::new([10.0, 20.0], [102.0, 10.0]);
        let mut frame = new_frame();

        assert_eq!(
            painter.progress_bar(&mut frame, bounds, 1.5, Rgba::rgb(0, 255, 0)),
            Some(bounds)
        );
        let commands = frame.finish().commands;
        assert_eq!(commands.len(), 3);
        assert!(matches!(
            commands[2],
            DrawCommand::Rectangle { size, .. } if (size[0] - 100.0).abs() < 0.001 && size[1] == 8.0
        ));

        let mut frame = new_frame();
        painter.progress_bar(&mut frame, bounds, f32::NAN, Rgba::rgb(0, 255, 0));
        assert_eq!(frame.finish().commands.len(), 2);
    }

    #[test]
    fn label_rejects_invalid_geometry_and_font_size() {
        let painter = UiPainter::default();
        let mut frame = new_frame();
        assert!(!painter.label(
            &mut frame,
            UiRect::new([0.0, 0.0], [0.0, 12.0]),
            "invalid",
            12.0,
            Rgba::rgb(255, 255, 255),
            TextAlign::Center
        ));
        assert!(frame.finish().commands.is_empty());
    }
}
