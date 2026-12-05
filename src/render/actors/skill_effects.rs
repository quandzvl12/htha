//! Procedural active-skill visuals migrated from the original Canvas effects.

use crate::render::{
    canvas::Canvas2D,
    frame::{FrameBuilder, Rgba},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillVisualKind {
    WarriorSlash,
    WarriorGuard,
    WarriorDomain,
}

impl SkillVisualKind {
    pub const fn duration_seconds(self) -> f32 {
        match self {
            Self::WarriorSlash => 0.9,
            Self::WarriorGuard => 8.0,
            Self::WarriorDomain => 10.0,
        }
    }
}

/// Draw an effect at the player's current world position.
/// Progress is normalized to 0..1 and controls fade/animation only.
pub fn draw_skill_effect(
    frame: &mut FrameBuilder,
    center: [f32; 2],
    kind: SkillVisualKind,
    progress: f32,
) {
    if !center.iter().all(|value| value.is_finite()) || !progress.is_finite() {
        return;
    }
    let progress = progress.clamp(0.0, 1.0);
    let fade = (1.0 - progress).clamp(0.0, 1.0);
    let phase = progress * std::f32::consts::TAU;

    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    canvas.translate(center[0], center[1]);
    match kind {
        SkillVisualKind::WarriorSlash => draw_warrior_slash(&mut canvas, phase, fade),
        SkillVisualKind::WarriorGuard => draw_warrior_guard(&mut canvas, phase, fade),
        SkillVisualKind::WarriorDomain => draw_warrior_domain(&mut canvas, phase, fade),
    }
    canvas.restore();
}

fn color(r: f32, g: f32, b: f32, a: f32) -> Rgba {
    Rgba::new(r, g, b, a.clamp(0.0, 1.0))
}

fn draw_warrior_slash(canvas: &mut Canvas2D<'_>, phase: f32, fade: f32) {
    // Six successive blade arcs make the source's rapid multi-hit slashes visible.
    for index in 0..6 {
        let index = index as f32;
        let angle = phase * 1.4 + index * std::f32::consts::TAU / 6.0;
        let radius = 29.0 + (index % 2.0) * 8.0;
        let sweep = 0.72 + 0.12 * (phase + index).sin();
        let alpha = fade * (0.8 - index * 0.075);
        canvas.stroke_arc(
            [0.0, 0.0],
            radius,
            angle,
            angle + sweep,
            3.5 - index * 0.22,
            color(1.0, 0.84, 0.42, alpha),
        );
        let start = [angle.cos() * (radius - 5.0), angle.sin() * (radius - 5.0)];
        let end = [
            (angle + sweep).cos() * (radius + 8.0),
            (angle + sweep).sin() * (radius + 8.0),
        ];
        canvas.stroke_line(start, end, 1.2, color(1.0, 0.98, 0.82, alpha * 0.9));
    }
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        48.0,
        color(1.0, 0.72, 0.24, fade * 0.2),
        color(1.0, 0.48, 0.1, 0.0),
    );
}

fn draw_warrior_guard(canvas: &mut Canvas2D<'_>, phase: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * phase.sin();
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        52.0 + pulse * 8.0,
        color(1.0, 0.78, 0.22, fade * 0.22),
        color(1.0, 0.52, 0.12, 0.0),
    );
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [35.0 + pulse * 2.0, 31.0 + pulse * 2.0],
        0.0,
        3.0,
        color(1.0, 0.82, 0.34, fade * 0.92),
    );
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [42.0, 38.0],
        0.0,
        1.3,
        color(1.0, 0.95, 0.62, fade * 0.65),
    );
    canvas.fill_polygon(
        &[
            [0.0, -25.0],
            [17.0, -18.0],
            [14.0, 5.0],
            [0.0, 22.0],
            [-14.0, 5.0],
            [-17.0, -18.0],
        ],
        color(0.98, 0.72, 0.2, fade * 0.24),
    );
    canvas.stroke_polygon(
        &[
            [0.0, -25.0],
            [17.0, -18.0],
            [14.0, 5.0],
            [0.0, 22.0],
            [-14.0, 5.0],
            [-17.0, -18.0],
        ],
        2.0,
        color(1.0, 0.9, 0.48, fade * 0.92),
    );
    for index in 0..8 {
        let angle = phase * 0.18 + index as f32 * std::f32::consts::TAU / 8.0;
        canvas.fill_circle(
            [angle.cos() * 43.0, angle.sin() * 39.0],
            2.0 + pulse,
            color(1.0, 0.95, 0.68, fade * 0.9),
        );
    }
}

fn draw_warrior_domain(canvas: &mut Canvas2D<'_>, phase: f32, fade: f32) {
    let radius = 118.0 + phase.sin() * 7.0;
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        radius,
        color(1.0, 0.32, 0.08, fade * 0.16),
        color(0.72, 0.08, 0.02, 0.0),
    );
    canvas.fill_ellipse(
        [0.0, 0.0],
        [radius, radius * 0.72],
        0.0,
        color(0.95, 0.18, 0.035, fade * 0.12),
    );
    for ring in 0..3 {
        let ring_radius = radius * (0.72 + ring as f32 * 0.14);
        canvas.stroke_ellipse(
            [0.0, 0.0],
            [ring_radius, ring_radius * 0.72],
            0.0,
            if ring == 0 { 3.0 } else { 1.5 },
            color(
                1.0,
                0.48 + ring as f32 * 0.12,
                0.12,
                fade * (0.86 - ring as f32 * 0.17),
            ),
        );
    }
    for index in 0..16 {
        let angle = phase * 0.12 + index as f32 * std::f32::consts::TAU / 16.0;
        let inner = radius * 0.78;
        let outer = radius * (0.9 + 0.06 * (phase + index as f32).sin().abs());
        canvas.stroke_line(
            [angle.cos() * inner, angle.sin() * inner * 0.72],
            [angle.cos() * outer, angle.sin() * outer * 0.72],
            1.6,
            color(1.0, 0.66, 0.18, fade * 0.85),
        );
    }
    for index in 0..8 {
        let angle = phase * 0.25 + index as f32 * std::f32::consts::TAU / 8.0;
        let x = angle.cos() * radius * 0.58;
        let y = angle.sin() * radius * 0.42;
        canvas.fill_circle(
            [x, y],
            3.0 + 1.2 * (phase + index as f32).sin().abs(),
            color(1.0, 0.8, 0.32, fade * 0.85),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::frame::DrawCommand;

    #[test]
    fn warrior_skills_emit_distinct_effect_geometry() {
        let cases = [
            (SkillVisualKind::WarriorSlash, 1, 0.2),
            (SkillVisualKind::WarriorGuard, 1, 0.2),
            (SkillVisualKind::WarriorDomain, 1, 0.2),
        ];
        let mut command_counts = Vec::new();
        for (kind, expected_min, progress) in cases {
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            draw_skill_effect(&mut frame, [180.0, 320.0], kind, progress);
            let commands = frame.finish().commands;
            assert!(commands.len() >= expected_min);
            assert!(commands.iter().any(|command| matches!(
                command,
                DrawCommand::Arc { .. }
                    | DrawCommand::Ellipse { .. }
                    | DrawCommand::RadialGradient { .. }
            )));
            command_counts.push(commands.len());
        }
        assert_ne!(command_counts[0], command_counts[1]);
        assert_ne!(command_counts[1], command_counts[2]);
    }

    #[test]
    fn invalid_or_complete_visual_progress_is_safe() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_skill_effect(
            &mut frame,
            [f32::NAN, 0.0],
            SkillVisualKind::WarriorSlash,
            0.5,
        );
        draw_skill_effect(
            &mut frame,
            [10.0, 10.0],
            SkillVisualKind::WarriorSlash,
            f32::NAN,
        );
        assert!(frame.finish().commands.is_empty());
    }
}
