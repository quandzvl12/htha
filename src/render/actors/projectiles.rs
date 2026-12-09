//! Projectile artwork ported from the legacy drawShot() Canvas routine.

use crate::render::{
    canvas::Canvas2D,
    frame::{FrameBuilder, Rgba},
};

/// Visual families for hostile projectiles. Void-orbs keep the source glow and
/// white specular highlight instead of reusing the generic red hit marker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostileProjectileVisualKind {
    Standard,
    VoidOrb,
    BossSlash,
}

/// Draw a hostile projectile. Movement/collision is owned by the gameplay runtime.
pub fn draw_hostile_projectile(
    frame: &mut FrameBuilder,
    position: [f32; 2],
    radius: f32,
    kind: HostileProjectileVisualKind,
    color: Rgba,
    angle: f32,
) {
    if !position.iter().all(|value| value.is_finite())
        || !radius.is_finite()
        || radius <= 0.0
        || !angle.is_finite()
    {
        return;
    }

    match kind {
        HostileProjectileVisualKind::Standard => {
            frame.circle(position, radius, Rgba::rgb(235, 76, 102));
            frame.circle_outline(position, radius + 1.5, 1.0, Rgba::rgb(255, 190, 196));
        }
        HostileProjectileVisualKind::VoidOrb => {
            let mut canvas = Canvas2D::new(frame);
            canvas.save();
            canvas.fill_radial_gradient(
                position,
                radius * 2.6,
                Rgba::new(color.r, color.g, color.b, color.a * 0.40),
                Rgba::new(color.r, color.g, color.b, 0.0),
            );
            // Legacy drawShot(): filled orb with a 12px colored shadow/glow.
            canvas.fill_circle(position, radius, color);
            // The source highlight uses #fff8 and max(2, radius * 0.25).
            canvas.fill_circle(
                [position[0] - radius * 0.30, position[1] - radius * 0.30],
                (radius * 0.25).max(2.0),
                Rgba::new(1.0, 1.0, 1.0, 0.533),
            );
            canvas.restore();
        }
        HostileProjectileVisualKind::BossSlash => {
            let mut canvas = Canvas2D::new(frame);
            canvas.save();
            canvas.translate(position[0], position[1]);
            canvas.rotate(angle);
            // Source drawShot(): 27px slash stroke, 4px core and 10px glow.
            canvas.stroke_line(
                [-12.0, 0.0],
                [15.0, 0.0],
                8.0,
                Rgba::new(color.r, color.g, color.b, color.a * 0.24),
            );
            canvas.stroke_line([-12.0, 0.0], [15.0, 0.0], 4.0, color);
            canvas.restore();
        }
    }
}

/// Draw the original archer arrow: brown shaft, steel arrowhead and green fletching.
pub fn draw_arrow_projectile(frame: &mut FrameBuilder, position: [f32; 2], angle: f32, alpha: f32) {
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
    canvas.stroke_line([-15.0, 0.0], [10.0, 0.0], 2.0, Rgba::rgb(111, 73, 56));

    // Steel arrowhead.
    canvas.fill_polygon(
        &[[13.0, 0.0], [5.0, -5.0], [7.0, 0.0], [5.0, 5.0]],
        Rgba::rgb(170, 181, 190),
    );

    // Green rear fletching.
    canvas.fill_polygon(
        &[[-15.0, 0.0], [-22.0, -6.0], [-18.0, 0.0], [-22.0, 6.0]],
        Rgba::rgb(95, 174, 99),
    );
    canvas.restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::frame::DrawCommand;

    #[test]
    fn void_orb_uses_source_pink_glow_and_white_highlight() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_hostile_projectile(
            &mut frame,
            [100.0, 80.0],
            6.0,
            HostileProjectileVisualKind::VoidOrb,
            Rgba::rgb(255, 79, 216),
            0.0,
        );
        let commands = frame.finish().commands;
        assert!(commands
            .iter()
            .any(|command| matches!(command, DrawCommand::RadialGradient { .. })));
        assert!(
            commands
                .iter()
                .filter(|command| matches!(command, DrawCommand::Ellipse { .. }))
                .count()
                >= 2
        );
    }

    #[test]
    fn boss_slash_uses_directional_lavender_trail_geometry() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_hostile_projectile(
            &mut frame,
            [120.0, 80.0],
            10.0,
            HostileProjectileVisualKind::BossSlash,
            Rgba::rgb(199, 184, 255),
            0.6,
        );
        let commands = frame.finish().commands;
        assert_eq!(
            commands
                .iter()
                .filter(|command| matches!(command, DrawCommand::Line { .. }))
                .count(),
            2
        );
    }

    #[test]
    fn hostile_projectile_painter_rejects_invalid_geometry() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_hostile_projectile(
            &mut frame,
            [f32::NAN, 0.0],
            6.0,
            HostileProjectileVisualKind::VoidOrb,
            Rgba::rgb(255, 79, 216),
            0.0,
        );
        draw_hostile_projectile(
            &mut frame,
            [0.0, 0.0],
            f32::INFINITY,
            HostileProjectileVisualKind::Standard,
            Rgba::rgb(235, 76, 102),
            0.0,
        );
        assert!(frame.finish().commands.is_empty());
    }

    #[test]
    fn arrow_uses_original_wood_steel_and_green_fletching_geometry() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_arrow_projectile(&mut frame, [100.0, 80.0], 0.0, 1.0);
        let commands = frame.finish().commands;
        assert!(commands
            .iter()
            .any(|command| matches!(command, DrawCommand::Line { .. })));
        assert_eq!(
            commands
                .iter()
                .filter(|command| matches!(command, DrawCommand::Polygon { .. }))
                .count(),
            2
        );
        assert!(commands
            .iter()
            .any(|command| matches!(command, DrawCommand::RadialGradient { .. })));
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
