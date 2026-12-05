//! Projectile artwork ported from the legacy drawShot() Canvas routine.

use crate::render::{canvas::Canvas2D, frame::{FrameBuilder, Rgba}};

/// Draw the original archer arrow: brown shaft, steel arrowhead and green fletching.
pub fn draw_arrow_projectile(
    frame: &mut FrameBuilder,
    position: [f32; 2],
    angle: f32,
    alpha: f32,
) {
    if !position.iter().all(|value| value.is_finite()) || !angle.is_finite() || !alpha.is_finite() {
        return;
    }

    let alpha = alpha.clamp(0.0, 1.0);
    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    canvas.translate(position[0], position[1]);
    canvas.rotate(angle);
    canvas.multiply_global_alpha(alpha);

    // drawShot(kind === "arrow"): subtle pale glow behind the shaft.
    canvas.fill_radial_gradient(
        [-3.0, 0.0],
        13.0,
        Rgba::new(1.0, 1.0, 1.0, 0.12),
        Rgba::new(1.0, 1.0, 1.0, 0.0),
    );

    // Wooden shaft.
    canvas.stroke_line(
        [-15.0, 0.0],
        [10.0, 0.0],
        2.0,
        Rgba::rgb(111, 73, 56),
    );

    // Steel arrowhead.
    canvas.fill_polygon(
        &[
            [13.0, 0.0],
            [5.0, -5.0],
            [7.0, 0.0],
            [5.0, 5.0],
        ],
        Rgba::rgb(170, 181, 190),
    );

    // Green rear fletching.
    canvas.fill_polygon(
        &[
            [-15.0, 0.0],
            [-22.0, -6.0],
            [-18.0, 0.0],
            [-22.0, 6.0],
        ],
        Rgba::rgb(95, 174, 99),
    );
    canvas.restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::frame::DrawCommand;

    #[test]
    fn arrow_uses_original_wood_steel_and_green_fletching_geometry() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_arrow_projectile(&mut frame, [100.0, 80.0], 0.0, 1.0);
        let commands = frame.finish().commands;
        assert!(commands.iter().any(|command| matches!(command, DrawCommand::Line { .. })));
        assert_eq!(
            commands
                .iter()
                .filter(|command| matches!(command, DrawCommand::Polygon { .. }))
                .count(),
            2
        );
        assert!(commands.iter().any(|command| matches!(
            command,
            DrawCommand::RadialGradient { .. }
        )));
    }

    #[test]
    fn arrow_rejects_non_finite_coordinates_and_alpha() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_arrow_projectile(&mut frame, [f32::NAN, 0.0], 0.0, 1.0);
        draw_arrow_projectile(&mut frame, [0.0, 0.0], f32::INFINITY, 1.0);
        draw_arrow_projectile(&mut frame, [0.0, 0.0], 0.0, f32::NAN);
        assert!(frame.finish().commands.is_empty());
    }
}
