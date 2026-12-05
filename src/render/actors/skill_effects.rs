//! Procedural active-skill visuals migrated from the original Canvas effects.

use crate::render::{
    canvas::Canvas2D,
    frame::{FrameBuilder, Rgba},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillVisualKind {
    WarriorHaste,
    WarriorFortify,
    WarriorDomain,
}

impl SkillVisualKind {
    pub const fn duration_seconds(self) -> f32 {
        match self {
            Self::WarriorHaste | Self::WarriorFortify => 0.65,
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
    let elapsed = progress * kind.duration_seconds();

    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    canvas.translate(center[0], center[1]);
    match kind {
        SkillVisualKind::WarriorHaste => draw_warrior_particle_burst(
            &mut canvas,
            elapsed,
            fade,
            [1.0, 0.88, 0.42],
            18,
        ),
        SkillVisualKind::WarriorFortify => draw_warrior_particle_burst(
            &mut canvas,
            elapsed,
            fade,
            [0.96, 0.62, 0.46],
            18,
        ),
        SkillVisualKind::WarriorDomain => draw_warrior_domain(&mut canvas, elapsed, fade),
    }
    canvas.restore();
}

fn color(r: f32, g: f32, b: f32, a: f32) -> Rgba {
    Rgba::new(r, g, b, a.clamp(0.0, 1.0))
}

fn draw_warrior_particle_burst(
    canvas: &mut Canvas2D<'_>,
    elapsed: f32,
    fade: f32,
    tint: [f32; 3],
    count: usize,
) {
    // Legacy useSkill emits a one-shot particle burst before the Warrior buff starts.
    // Deterministic radial samples keep the native effect stable in replays/tests.
    for index in 0..count {
        let seed = index as f32;
        let angle = seed * 2.399_963_1 + 0.37;
        let distance = 8.0 + (seed * 17.17).rem_euclid(23.0);
        let speed = 18.0 + (seed * 9.31).rem_euclid(42.0);
        let travel = elapsed * speed;
        let x = angle.cos() * (distance + travel);
        let y = angle.sin() * (distance + travel);
        let size = (2.6 - elapsed * 1.8).max(0.6);
        let alpha = fade * (0.95 - seed.rem_euclid(4.0) * 0.08).clamp(0.0, 1.0);
        canvas.fill_circle(
            [x, y],
            size,
            color(tint[0], tint[1], tint[2], alpha),
        );
        canvas.stroke_line(
            [x, y],
            [x - angle.cos() * 5.0, y - angle.sin() * 5.0],
            1.2,
            color(1.0, 0.94, 0.74, alpha * 0.72),
        );
    }
}

fn draw_warrior_domain(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    // This reproduces drawFx()'s FX.dom and FX.inv: the orange domain
    // occupies two-thirds of the original 2600×2600 map, with a small gold ring.
    let pulse = 0.16 + 0.06 * (elapsed * 6.0).sin();
    let domain_radius =
        (2600.0_f32 * 2600.0 * 2.0 / (3.0 * std::f32::consts::PI)).sqrt();
    canvas.fill_circle(
        [0.0, 0.0],
        domain_radius,
        color(1.0, 0.416, 0.165, pulse * fade),
    );
    canvas.stroke_circle(
        [0.0, 0.0],
        domain_radius,
        4.0,
        color(1.0, 0.72, 0.30, 0.6 * fade),
    );
    canvas.stroke_circle(
        [0.0, 0.0],
        28.0,
        3.0,
        color(1.0, 0.886, 0.466, 0.5 * fade),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::frame::DrawCommand;

    #[test]
    fn warrior_haste_and_fortify_emit_particles_and_domain_matches_draw_fx() {
        let mut haste_frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_skill_effect(
            &mut haste_frame,
            [180.0, 320.0],
            SkillVisualKind::WarriorHaste,
            0.2,
        );
        let haste_commands = haste_frame.finish().commands;
        assert!(haste_commands
            .iter()
            .any(|command| matches!(command, DrawCommand::Ellipse { .. })));
        assert!(haste_commands
            .iter()
            .any(|command| matches!(command, DrawCommand::Line { .. })));

        let mut fortify_frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_skill_effect(
            &mut fortify_frame,
            [180.0, 320.0],
            SkillVisualKind::WarriorFortify,
            0.2,
        );
        let fortify_commands = fortify_frame.finish().commands;
        assert_ne!(haste_commands, fortify_commands);

        let mut domain_frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_skill_effect(
            &mut domain_frame,
            [180.0, 320.0],
            SkillVisualKind::WarriorDomain,
            0.2,
        );
        let domain_commands = domain_frame.finish().commands;
        assert_eq!(
            domain_commands
                .iter()
                .filter(|command| matches!(
                    command,
                    DrawCommand::Circle { .. } | DrawCommand::CircleOutline { .. }
                ))
                .count(),
            3
        );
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
