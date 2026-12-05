//! A small Canvas 2D compatibility layer for porting the original procedural art.
//!
//! The adapter keeps transforms and global alpha on the CPU, then emits ordinary
//! renderer-neutral frame commands. It deliberately does not emulate browser APIs,
//! shadows or compositing modes; glows are represented by explicit radial gradients.

use super::{
    frame::{FrameBuilder, Rgba, TextAlign},
    UvRect,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct CanvasState {
    // Affine matrix: [a c tx; b d ty]
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    tx: f32,
    ty: f32,
    alpha: f32,
}

impl Default for CanvasState {
    fn default() -> Self {
        Self {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
            alpha: 1.0,
        }
    }
}

impl CanvasState {
    fn point(self, point: [f32; 2]) -> [f32; 2] {
        [
            self.a * point[0] + self.c * point[1] + self.tx,
            self.b * point[0] + self.d * point[1] + self.ty,
        ]
    }

    fn scale_x(self) -> f32 {
        (self.a * self.a + self.b * self.b).sqrt()
    }

    fn scale_y(self) -> f32 {
        (self.c * self.c + self.d * self.d).sqrt()
    }

    fn mean_scale(self) -> f32 {
        (self.a * self.d - self.b * self.c).abs().sqrt()
    }

    fn rotation(self) -> f32 {
        self.b.atan2(self.a)
    }

    fn is_identity(self) -> bool {
        (self.a - 1.0).abs() < 1.0e-6
            && self.b.abs() < 1.0e-6
            && self.c.abs() < 1.0e-6
            && (self.d - 1.0).abs() < 1.0e-6
            && self.tx.abs() < 1.0e-6
            && self.ty.abs() < 1.0e-6
            && (self.alpha - 1.0).abs() < 1.0e-6
    }

    fn color(self, color: Rgba) -> Rgba {
        Rgba::new(
            color.r,
            color.g,
            color.b,
            (color.a * self.alpha).clamp(0.0, 1.0),
        )
    }
}

/// Procedural drawing facade that mirrors the transform/state operations used
/// by the legacy Canvas 2D renderer.
pub struct Canvas2D<'a> {
    frame: &'a mut FrameBuilder,
    state: CanvasState,
    stack: Vec<CanvasState>,
}

impl<'a> Canvas2D<'a> {
    pub fn new(frame: &'a mut FrameBuilder) -> Self {
        Self {
            frame,
            state: CanvasState::default(),
            stack: Vec::new(),
        }
    }

    pub fn save(&mut self) {
        self.stack.push(self.state);
    }

    /// Restore the previous drawing state. Returns false for an unmatched restore.
    pub fn restore(&mut self) -> bool {
        let Some(state) = self.stack.pop() else {
            return false;
        };
        self.state = state;
        true
    }

    pub fn translate(&mut self, x: f32, y: f32) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        self.state.tx += self.state.a * x + self.state.c * y;
        self.state.ty += self.state.b * x + self.state.d * y;
    }

    pub fn rotate(&mut self, radians: f32) {
        if !radians.is_finite() {
            return;
        }
        let (sin, cos) = radians.sin_cos();
        let state = &mut self.state;
        let a = state.a;
        let b = state.b;
        let c = state.c;
        let d = state.d;
        state.a = a * cos + c * sin;
        state.c = -a * sin + c * cos;
        state.b = b * cos + d * sin;
        state.d = -b * sin + d * cos;
    }

    pub fn scale(&mut self, x: f32, y: f32) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        self.state.a *= x;
        self.state.b *= x;
        self.state.c *= y;
        self.state.d *= y;
    }

    pub fn set_global_alpha(&mut self, alpha: f32) {
        if alpha.is_finite() {
            self.state.alpha = alpha.clamp(0.0, 1.0);
        }
    }

    pub fn multiply_global_alpha(&mut self, alpha: f32) {
        if alpha.is_finite() {
            self.state.alpha = (self.state.alpha * alpha).clamp(0.0, 1.0);
        }
    }

    pub fn fill_rect(&mut self, origin: [f32; 2], size: [f32; 2], color: Rgba) {
        if !origin
            .iter()
            .chain(size.iter())
            .all(|value| value.is_finite())
            || size[0] <= 0.0
            || size[1] <= 0.0
        {
            return;
        }

        let points = [
            origin,
            [origin[0] + size[0], origin[1]],
            [origin[0] + size[0], origin[1] + size[1]],
            [origin[0], origin[1] + size[1]],
        ]
        .map(|point| self.state.point(point));
        self.frame
            .polygon(points.to_vec(), Some(self.state.color(color)), None, 0.0);
    }

    pub fn fill_circle(&mut self, center: [f32; 2], radius: f32, color: Rgba) {
        if !radius.is_finite() || radius <= 0.0 {
            return;
        }
        self.fill_ellipse(center, [radius, radius], 0.0, color);
    }

    pub fn stroke_circle(&mut self, center: [f32; 2], radius: f32, thickness: f32, color: Rgba) {
        if !radius.is_finite() || radius <= 0.0 {
            return;
        }
        self.stroke_ellipse(center, [radius, radius], 0.0, thickness, color);
    }

    pub fn fill_ellipse(&mut self, center: [f32; 2], radii: [f32; 2], rotation: f32, color: Rgba) {
        if !center
            .iter()
            .chain(radii.iter())
            .all(|value| value.is_finite())
            || radii[0] <= 0.0
            || radii[1] <= 0.0
            || !rotation.is_finite()
        {
            return;
        }

        self.frame.ellipse(
            self.state.point(center),
            [
                radii[0] * self.state.scale_x(),
                radii[1] * self.state.scale_y(),
            ],
            self.state.rotation() + rotation,
            self.state.color(color),
        );
    }

    pub fn stroke_ellipse(
        &mut self,
        center: [f32; 2],
        radii: [f32; 2],
        rotation: f32,
        thickness: f32,
        color: Rgba,
    ) {
        if !center
            .iter()
            .chain(radii.iter())
            .all(|value| value.is_finite())
            || radii[0] <= 0.0
            || radii[1] <= 0.0
            || !rotation.is_finite()
            || !thickness.is_finite()
            || thickness <= 0.0
        {
            return;
        }

        self.frame.ellipse_outline(
            self.state.point(center),
            [
                radii[0] * self.state.scale_x(),
                radii[1] * self.state.scale_y(),
            ],
            self.state.rotation() + rotation,
            thickness * self.state.mean_scale(),
            self.state.color(color),
        );
    }

    pub fn stroke_line(&mut self, start: [f32; 2], end: [f32; 2], thickness: f32, color: Rgba) {
        if !start
            .iter()
            .chain(end.iter())
            .all(|value| value.is_finite())
            || !thickness.is_finite()
            || thickness <= 0.0
        {
            return;
        }
        self.frame.line(
            self.state.point(start),
            self.state.point(end),
            thickness * self.state.mean_scale(),
            self.state.color(color),
        );
    }

    pub fn stroke_polyline(&mut self, points: &[[f32; 2]], thickness: f32, color: Rgba) {
        if points.len() < 2 || !thickness.is_finite() || thickness <= 0.0 {
            return;
        }
        if !points
            .iter()
            .all(|point| point.iter().all(|value| value.is_finite()))
        {
            return;
        }
        let points = points
            .iter()
            .copied()
            .map(|point| self.state.point(point))
            .collect::<Vec<_>>();
        self.frame.polyline(
            points,
            thickness * self.state.mean_scale(),
            self.state.color(color),
        );
    }

    pub fn fill_polygon(&mut self, points: &[[f32; 2]], color: Rgba) {
        if points.len() < 3 || !points.iter().all(|point| finite_point(*point)) {
            return;
        }
        let transformed = points
            .iter()
            .copied()
            .map(|point| self.state.point(point))
            .collect::<Vec<_>>();
        self.frame
            .polygon(transformed, Some(self.state.color(color)), None, 0.0);
    }

    pub fn stroke_polygon(&mut self, points: &[[f32; 2]], thickness: f32, color: Rgba) {
        if points.len() < 3
            || !thickness.is_finite()
            || thickness <= 0.0
            || !points.iter().all(|point| finite_point(*point))
        {
            return;
        }
        let transformed = points
            .iter()
            .copied()
            .map(|point| self.state.point(point))
            .collect::<Vec<_>>();
        self.frame.polygon(
            transformed,
            None,
            Some(self.state.color(color)),
            thickness * self.state.mean_scale(),
        );
    }

    pub fn fill_radial_gradient(
        &mut self,
        center: [f32; 2],
        radius: f32,
        inner_color: Rgba,
        outer_color: Rgba,
    ) {
        if !finite_point(center) || !radius.is_finite() || radius <= 0.0 {
            return;
        }
        self.frame.radial_gradient(
            self.state.point(center),
            radius * self.state.mean_scale(),
            self.state.color(inner_color),
            self.state.color(outer_color),
        );
    }

    pub fn stroke_arc(
        &mut self,
        center: [f32; 2],
        radius: f32,
        start_angle: f32,
        end_angle: f32,
        thickness: f32,
        color: Rgba,
    ) {
        if !finite_point(center)
            || !radius.is_finite()
            || radius <= 0.0
            || !start_angle.is_finite()
            || !end_angle.is_finite()
            || !thickness.is_finite()
            || thickness <= 0.0
        {
            return;
        }
        let rotation = self.state.rotation();
        self.frame.arc(
            self.state.point(center),
            radius * self.state.mean_scale(),
            start_angle + rotation,
            end_angle + rotation,
            thickness * self.state.mean_scale(),
            self.state.color(color),
        );
    }

    pub fn fill_linear_gradient_rect(
        &mut self,
        origin: [f32; 2],
        size: [f32; 2],
        start: [f32; 2],
        end: [f32; 2],
        start_color: Rgba,
        end_color: Rgba,
    ) {
        if !origin
            .iter()
            .chain(size.iter())
            .all(|value| value.is_finite())
            || !finite_point(start)
            || !finite_point(end)
            || size[0] <= 0.0
            || size[1] <= 0.0
        {
            return;
        }
        let transformed_origin = self.state.point(origin);
        let transformed_end = self.state.point([origin[0] + size[0], origin[1] + size[1]]);
        let transformed_size = [
            transformed_end[0] - transformed_origin[0],
            transformed_end[1] - transformed_origin[1],
        ];
        self.frame.linear_gradient_rect(
            transformed_origin,
            [transformed_size[0].abs(), transformed_size[1].abs()],
            self.state.point(start),
            self.state.point(end),
            self.state.color(start_color),
            self.state.color(end_color),
        );
    }

    pub fn fill_text(
        &mut self,
        value: impl Into<String>,
        position: [f32; 2],
        font_size: f32,
        color: Rgba,
        alignment: TextAlign,
    ) {
        if !finite_point(position) || !font_size.is_finite() || font_size <= 0.0 {
            return;
        }
        self.frame.text(
            value,
            self.state.point(position),
            font_size * self.state.mean_scale(),
            self.state.color(color),
            alignment,
        );
    }

    pub fn draw_sprite(
        &mut self,
        texture_key: impl Into<String>,
        destination: [f32; 4],
        uv: UvRect,
        tint: Rgba,
    ) {
        if !destination.iter().all(|value| value.is_finite())
            || destination[2] <= 0.0
            || destination[3] <= 0.0
        {
            return;
        }
        let top_left = self.state.point([destination[0], destination[1]]);
        let bottom_right = self.state.point([
            destination[0] + destination[2],
            destination[1] + destination[3],
        ]);
        let left = top_left[0].min(bottom_right[0]);
        let top = top_left[1].min(bottom_right[1]);
        let width = (bottom_right[0] - top_left[0]).abs();
        let height = (bottom_right[1] - top_left[1]).abs();
        self.frame.sprite(
            texture_key,
            [left, top, width, height],
            uv,
            self.state.color(tint),
        );
    }

    pub fn unbalanced_save_count(&self) -> usize {
        self.stack.len()
    }
}

fn finite_point(point: [f32; 2]) -> bool {
    point.iter().all(|value| value.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::frame::DrawCommand;

    #[test]
    fn save_restore_scopes_transform_and_alpha_state() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        {
            let mut canvas = Canvas2D::new(&mut frame);
            canvas.save();
            canvas.translate(10.0, 20.0);
            canvas.scale(2.0, 2.0);
            canvas.rotate(std::f32::consts::FRAC_PI_2);
            canvas.set_global_alpha(0.25);
            canvas.fill_rect([0.0, 0.0], [10.0, 5.0], Rgba::new(1.0, 0.5, 0.2, 0.8));
            assert_eq!(canvas.unbalanced_save_count(), 1);
            assert!(canvas.restore());
            assert!(!canvas.restore());
            canvas.fill_rect([1.0, 2.0], [3.0, 4.0], Rgba::rgb(255, 255, 255));
            assert_eq!(canvas.unbalanced_save_count(), 0);
        }

        let commands = frame.finish().commands;
        assert_eq!(commands.len(), 2);
        assert!(matches!(commands[0], DrawCommand::Polygon { .. }));
        assert!(matches!(
            commands[1],
            DrawCommand::Polygon { ref points, fill: Some(color), .. }
                if points[0] == [1.0, 2.0] && color.a == 1.0
        ));
    }

    #[test]
    fn nested_transforms_compose_translation_rotation_and_scale() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        {
            let mut canvas = Canvas2D::new(&mut frame);
            canvas.translate(10.0, 20.0);
            canvas.save();
            canvas.translate(5.0, 0.0);
            canvas.rotate(std::f32::consts::FRAC_PI_2);
            canvas.fill_circle([2.0, 0.0], 3.0, Rgba::rgb(255, 255, 255));
            canvas.restore();
        }
        let commands = frame.finish().commands;
        assert!(matches!(
            commands[0],
            DrawCommand::Ellipse { center, radii, .. }
                if (center[0] - 15.0).abs() < 0.001
                    && (center[1] - 22.0).abs() < 0.001
                    && (radii[0] - 3.0).abs() < 0.001
        ));
    }

    #[test]
    fn global_alpha_multiplies_existing_color_alpha_and_clamps() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        {
            let mut canvas = Canvas2D::new(&mut frame);
            canvas.set_global_alpha(2.0);
            canvas.multiply_global_alpha(0.5);
            canvas.fill_circle([8.0, 8.0], 4.0, Rgba::new(1.0, 1.0, 1.0, 0.6));
        }
        assert!(matches!(
            frame.finish().commands[0],
            DrawCommand::Ellipse { color, .. } if (color.a - 0.3).abs() < 0.001
        ));
    }
}
