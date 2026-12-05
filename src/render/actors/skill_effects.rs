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
    ArcherRing,
    ArcherRain,
    ArcherBurst,
    ArcherInvulnerability,
}

impl SkillVisualKind {
    pub const fn duration_seconds(self) -> f32 {
        match self {
            Self::WarriorHaste | Self::WarriorFortify => 0.65,
            Self::WarriorDomain => 10.0,
            Self::ArcherRing => 10.0,
            Self::ArcherRain => 15.0,
            Self::ArcherBurst => 0.8,
            Self::ArcherInvulnerability => 20.0,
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
        SkillVisualKind::WarriorHaste => {
            draw_warrior_particle_burst(&mut canvas, elapsed, fade, [1.0, 0.88, 0.42], 18)
        }
        SkillVisualKind::WarriorFortify => {
            draw_warrior_particle_burst(&mut canvas, elapsed, fade, [0.96, 0.62, 0.46], 18)
        }
        SkillVisualKind::WarriorDomain => draw_warrior_domain(&mut canvas, elapsed, fade),
        SkillVisualKind::ArcherRing => draw_archer_ring(&mut canvas, elapsed, fade),
        SkillVisualKind::ArcherRain => draw_archer_rain(&mut canvas, elapsed, fade),
        SkillVisualKind::ArcherBurst => draw_archer_burst(&mut canvas, elapsed, fade),
        SkillVisualKind::ArcherInvulnerability => {
            draw_archer_invulnerability(&mut canvas, elapsed, fade)
        }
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
        canvas.fill_circle([x, y], size, color(tint[0], tint[1], tint[2], alpha));
        canvas.stroke_line(
            [x, y],
            [x - angle.cos() * 5.0, y - angle.sin() * 5.0],
            1.2,
            color(1.0, 0.94, 0.74, alpha * 0.72),
        );
    }
}

fn draw_arrow(canvas: &mut Canvas2D<'_>, origin: [f32; 2], angle: f32, tint_hex: &str, scale: f32) {
    canvas.save();
    canvas.translate(origin[0], origin[1]);
    canvas.rotate(angle);
    let shaft = color_from_hex(tint_hex);
    canvas.stroke_line([0.0, 7.0 * scale], [0.0, -18.0 * scale], 2.0 * scale, shaft);
    canvas.fill_polygon(
        &[
            [0.0, -27.0 * scale],
            [-5.0 * scale, -15.0 * scale],
            [0.0, -18.0 * scale],
            [5.0 * scale, -15.0 * scale],
        ],
        color(0.78, 0.86, 0.72, 1.0),
    );
    canvas.fill_polygon(
        &[
            [-1.0 * scale, 3.0 * scale],
            [-6.0 * scale, 8.0 * scale],
            [-1.0 * scale, 6.0 * scale],
        ],
        color(0.56, 0.83, 0.42, 1.0),
    );
    canvas.fill_polygon(
        &[
            [1.0 * scale, 3.0 * scale],
            [6.0 * scale, 8.0 * scale],
            [1.0 * scale, 6.0 * scale],
        ],
        color(0.56, 0.83, 0.42, 1.0),
    );
    canvas.restore();
}

fn color_from_hex(hex: &str) -> Rgba {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() != 6 {
        return Rgba::rgb(184, 243, 131);
    }
    let channel = |index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap_or(184);
    Rgba::rgb(channel(0), channel(2), channel(4))
}

fn draw_archer_ring(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    // Legacy fxTick emits eight arrows per ring tick, each travelling outward.
    // Show three staggered volleys to convey the continuous 360-degree stream.
    let travel = (elapsed / 0.9).rem_euclid(1.0);
    for volley in 0..3 {
        let stagger = volley as f32 * 0.16;
        let distance = 22.0 + (travel + stagger).rem_euclid(1.0) * 145.0;
        let angle_offset = elapsed * 2.4 + volley as f32 * 0.37;
        for index in 0..8 {
            let angle = angle_offset + index as f32 * std::f32::consts::TAU / 8.0;
            let origin = [angle.cos() * distance, angle.sin() * distance];
            let alpha = fade * (0.78 - volley as f32 * 0.12);
            canvas.save();
            canvas.multiply_global_alpha(alpha);
            draw_arrow(
                canvas,
                origin,
                angle + std::f32::consts::FRAC_PI_2,
                "#b8f283",
                0.78,
            );
            canvas.restore();
        }
    }
    canvas.stroke_circle([0.0, 0.0], 18.0, 1.4, color(0.72, 1.0, 0.48, fade * 0.42));
}

fn draw_archer_rain(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    // fxTick creates one arrow above each living enemy every 0.3 seconds:
    // y = enemy.y - 230, vy = 900, lifetime = 0.3.
    let cycle = (elapsed / 0.3).rem_euclid(1.0);
    let y = -230.0 + cycle * 270.0;
    let wobble = (elapsed * 11.0).sin() * 3.0;
    canvas.save();
    canvas.multiply_global_alpha(fade);
    draw_arrow(
        canvas,
        [wobble, y],
        std::f32::consts::FRAC_PI_2,
        "#8dff6a",
        1.05,
    );
    canvas.stroke_line(
        [wobble, y - 34.0],
        [wobble, y - 56.0],
        1.4,
        color(0.56, 1.0, 0.42, fade * 0.55),
    );
    canvas.restore();
}

fn draw_archer_burst(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    // The legacy third skill adds a global meleeFx flash and 50 particles.
    let progress = (elapsed / 0.8).clamp(0.0, 1.0);
    let radius = 26.0 + progress * 250.0;
    let alpha = fade * (1.0 - progress) * 0.86;
    canvas.stroke_circle([0.0, 0.0], radius, 3.0, color(0.78, 1.0, 0.44, alpha));
    canvas.stroke_circle(
        [0.0, 0.0],
        radius * 0.74,
        1.5,
        color(0.92, 1.0, 0.72, alpha * 0.72),
    );
    for index in 0..24 {
        let angle = index as f32 * std::f32::consts::TAU / 24.0 + elapsed * 3.0;
        let inner = radius * 0.28;
        let outer = radius * (0.7 + 0.28 * ((index as f32 * 1.71).sin().abs()));
        canvas.stroke_line(
            [angle.cos() * inner, angle.sin() * inner],
            [angle.cos() * outer, angle.sin() * outer],
            1.5,
            color(0.68, 1.0, 0.42, alpha * 0.92),
        );
    }
    for index in 0..24 {
        let angle = index as f32 * 2.399_963_1;
        let distance = 18.0 + (index as f32 * 19.0).rem_euclid(120.0) + elapsed * 75.0;
        canvas.fill_circle(
            [angle.cos() * distance, angle.sin() * distance],
            2.0,
            color(0.82, 1.0, 0.54, alpha),
        );
    }
}

fn draw_archer_invulnerability(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * (elapsed * 6.0).sin();
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        54.0,
        color(0.84, 1.0, 0.48, fade * 0.10),
        color(0.72, 1.0, 0.35, 0.0),
    );
    canvas.stroke_circle(
        [0.0, 0.0],
        28.0 + pulse * 2.0,
        3.0,
        color(1.0, 0.886, 0.466, fade * 0.72),
    );
}

fn draw_warrior_domain(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    // This reproduces drawFx()'s FX.dom and FX.inv: the orange domain
    // occupies two-thirds of the original 2600×2600 map, with a small gold ring.
    let pulse = 0.16 + 0.06 * (elapsed * 6.0).sin();
    let domain_radius = (2600.0_f32 * 2600.0 * 2.0 / (3.0 * std::f32::consts::PI)).sqrt();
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
    canvas.stroke_circle([0.0, 0.0], 28.0, 3.0, color(1.0, 0.886, 0.466, 0.5 * fade));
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
                    DrawCommand::Ellipse { .. } | DrawCommand::EllipseOutline { .. }
                ))
                .count(),
            3
        );
    }

    #[test]
    fn archer_skills_use_arrow_ring_enemy_rain_and_global_burst_shapes() {
        let mut ring = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_skill_effect(&mut ring, [180.0, 320.0], SkillVisualKind::ArcherRing, 0.35);
        let ring_commands = ring.finish().commands;
        assert!(ring_commands.len() >= 24);
        assert!(ring_commands
            .iter()
            .any(|command| matches!(command, DrawCommand::Polygon { .. })));

        let mut rain = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_skill_effect(&mut rain, [140.0, 210.0], SkillVisualKind::ArcherRain, 0.5);
        let rain_commands = rain.finish().commands;
        assert!(rain_commands
            .iter()
            .any(|command| matches!(command, DrawCommand::Line { .. })));
        assert!(rain_commands
            .iter()
            .any(|command| matches!(command, DrawCommand::Polygon { .. })));

        let mut burst = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_skill_effect(
            &mut burst,
            [140.0, 210.0],
            SkillVisualKind::ArcherBurst,
            0.3,
        );
        assert!(burst.finish().commands.len() >= 40);
    }

    #[test]
    fn invalid_or_complete_visual_progress_is_safe() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        draw_skill_effect(
            &mut frame,
            [f32::NAN, 0.0],
            SkillVisualKind::WarriorHaste,
            0.5,
        );
        draw_skill_effect(
            &mut frame,
            [10.0, 10.0],
            SkillVisualKind::WarriorHaste,
            f32::NAN,
        );
        assert!(frame.finish().commands.is_empty());
    }
}
