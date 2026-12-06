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
    MageBlackHole,
    MageSilence,
    MageRestore,
    HeroSlash,
    HeroDomain,
    HeroFortify,
    SummonerPact,
    SummonerRevive,
    SummonerServants,
    GoonStarVolley,
    GoonGoldenAura,
    GoonPlatinumBurst,
    SlimePureAura,
    SlimePredatorPulse,
    HakaiAura,
    HakaiOrb,
    HakaiSeedPulse,
    GodSkill(u8),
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
            Self::MageBlackHole => 1.8,
            Self::MageSilence => 2.5,
            Self::MageRestore => 0.9,
            Self::HeroSlash => 0.8,
            Self::HeroDomain => 8.0,
            Self::HeroFortify => 5.0,
            Self::SummonerPact => 0.75,
            Self::SummonerRevive => 0.7,
            Self::SummonerServants => 9.0,
            Self::GoonStarVolley => 0.7,
            Self::GoonGoldenAura => 7.0,
            Self::GoonPlatinumBurst => 0.85,
            Self::SlimePureAura => 10.0,
            Self::SlimePredatorPulse => 0.8,
            Self::HakaiAura => 8.0,
            Self::HakaiOrb => 0.8,
            Self::HakaiSeedPulse => 0.85,
            Self::GodSkill(0) => 0.9,
            Self::GodSkill(1) => 6.0,
            Self::GodSkill(2) => 5.0,
            Self::GodSkill(3) => 0.8,
            Self::GodSkill(4) => 1.8,
            Self::GodSkill(5) => 1.2,
            Self::GodSkill(6) => 2.0,
            Self::GodSkill(7) => 3.0,
            Self::GodSkill(8) => 5.5,
            Self::GodSkill(9) => 2.0,
            Self::GodSkill(10) => 6.0,
            Self::GodSkill(11) => 6.0,
            Self::GodSkill(12) => 5.0,
            Self::GodSkill(13) => 4.0,
            Self::GodSkill(_) => 6.0,
        }
    }
}

/// Draw an effect at the player's current world position.
/// Progress is normalized to 0..1 and controls fade/animation only.
/// Draws the persistent TP-Aura ring while its runtime timer is active.
/// Draws the live Slime sustain radius (120 for Predator, 200 for Beelzebuth).
pub fn draw_slime_mode_status(frame: &mut FrameBuilder, center: [f32; 2], elapsed: f32, mode: u8) {
    if mode == 0 || !center.iter().all(|value| value.is_finite()) || !elapsed.is_finite() {
        return;
    }
    let (radius, tint) = if mode == 2 {
        (200.0, Rgba::new(1.0, 0.30, 0.62, 0.78))
    } else {
        (120.0, Rgba::new(0.36, 0.82, 1.0, 0.78))
    };
    let pulse = 0.5 + (elapsed * 5.0).sin().abs() * 0.5;
    frame.circle(
        center,
        radius,
        Rgba::new(tint.r, tint.g, tint.b, 0.035 + pulse * 0.025),
    );
    frame.circle_outline(
        center,
        radius,
        2.0,
        Rgba::new(tint.r, tint.g, tint.b, 0.5 + pulse * 0.28),
    );
    for index in 0..8 {
        let angle = elapsed * 0.8 + index as f32 * std::f32::consts::TAU / 8.0;
        frame.circle(
            [
                center[0] + angle.cos() * radius,
                center[1] + angle.sin() * radius,
            ],
            2.4,
            Rgba::new(tint.r, tint.g, tint.b, 0.48 + pulse * 0.42),
        );
    }
}

pub fn draw_hakai_aura_status(frame: &mut FrameBuilder, center: [f32; 2], elapsed: f32) {
    if !center.iter().all(|value| value.is_finite()) || !elapsed.is_finite() {
        return;
    }
    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    canvas.translate(center[0], center[1]);
    draw_hakai_aura(&mut canvas, elapsed.max(0.0), 0.86);
    canvas.restore();
}

/// Draws a Hakai Seed streak falling from a point 260 world units above its target.
pub fn draw_hakai_seed_fall(
    frame: &mut FrameBuilder,
    start: [f32; 2],
    target: [f32; 2],
    progress: f32,
    elapsed: f32,
) {
    if !start
        .iter()
        .chain(target.iter())
        .all(|value| value.is_finite())
        || !progress.is_finite()
        || !elapsed.is_finite()
    {
        return;
    }
    let progress = progress.clamp(0.0, 1.0);
    let dx = target[0] - start[0];
    let dy = target[1] - start[1];
    let current = [start[0] + dx * progress, start[1] + dy * progress];
    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    canvas.stroke_line(
        start,
        current,
        2.8,
        color(0.67, 0.25, 1.0, 0.20 + progress * 0.55),
    );
    canvas.fill_radial_gradient(
        current,
        12.0,
        color(0.85, 0.48, 1.0, 0.88),
        color(0.40, 0.08, 0.72, 0.0),
    );
    canvas.fill_circle(
        current,
        3.0 + (elapsed.max(0.0) * 12.0).sin().abs(),
        color(0.96, 0.82, 1.0, 0.95),
    );
    canvas.stroke_line(
        [current[0] - 4.0, current[1] - 9.0],
        [current[0] + 4.0, current[1] - 17.0],
        1.4,
        color(0.89, 0.60, 1.0, 0.72),
    );
    canvas.restore();
}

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
        SkillVisualKind::MageBlackHole => draw_mage_black_hole(&mut canvas, elapsed, fade),
        SkillVisualKind::MageSilence => draw_mage_silence(&mut canvas, elapsed, fade),
        SkillVisualKind::MageRestore => draw_mage_restore(&mut canvas, elapsed, fade),
        SkillVisualKind::HeroSlash => draw_hero_slash(&mut canvas, elapsed, fade),
        SkillVisualKind::HeroDomain => draw_hero_domain(&mut canvas, elapsed, fade),
        SkillVisualKind::HeroFortify => draw_hero_fortify(&mut canvas, elapsed, fade),
        SkillVisualKind::SummonerPact => draw_summoner_pact(&mut canvas, elapsed, fade),
        SkillVisualKind::SummonerRevive => draw_summoner_revive(&mut canvas, elapsed, fade),
        SkillVisualKind::SummonerServants => draw_summoner_servants(&mut canvas, elapsed, fade),
        SkillVisualKind::GoonStarVolley => draw_goon_star_volley(&mut canvas, elapsed, fade),
        SkillVisualKind::GoonGoldenAura => draw_goon_golden_aura(&mut canvas, elapsed, fade),
        SkillVisualKind::GoonPlatinumBurst => draw_goon_platinum_burst(&mut canvas, elapsed, fade),
        SkillVisualKind::SlimePureAura => draw_slime_pure_aura(&mut canvas, elapsed, fade),
        SkillVisualKind::SlimePredatorPulse => {
            draw_slime_predator_pulse(&mut canvas, elapsed, fade)
        }
        SkillVisualKind::HakaiAura => draw_hakai_aura(&mut canvas, elapsed, fade),
        SkillVisualKind::HakaiOrb => draw_hakai_orb(&mut canvas, elapsed, fade),
        SkillVisualKind::HakaiSeedPulse => draw_hakai_seed_pulse(&mut canvas, elapsed, fade),
        SkillVisualKind::GodSkill(slot) => draw_god_skill(&mut canvas, elapsed, fade, slot),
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

fn draw_mage_black_hole(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * (elapsed * 7.0).sin();
    let radius = 46.0 + pulse * 5.0;
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        78.0,
        color(0.43, 0.18, 0.78, fade * 0.24),
        color(0.24, 0.07, 0.48, 0.0),
    );
    canvas.fill_circle([0.0, 0.0], radius, color(0.025, 0.012, 0.06, fade * 0.94));
    canvas.stroke_circle(
        [0.0, 0.0],
        radius + 4.0,
        2.5,
        color(0.70, 0.38, 1.0, fade * 0.88),
    );
    for index in 0..8 {
        let angle = elapsed * 2.3 + index as f32 * std::f32::consts::TAU / 8.0;
        let inner = radius * 0.82;
        let outer = radius + 20.0 + (index as f32 * 2.3).sin() * 7.0;
        canvas.stroke_line(
            [angle.cos() * outer, angle.sin() * outer],
            [angle.cos() * inner, angle.sin() * inner],
            1.6,
            color(0.78, 0.54, 1.0, fade * 0.82),
        );
    }
    for ring in 0..3 {
        let r = radius * (0.35 + ring as f32 * 0.18);
        canvas.stroke_arc(
            [0.0, 0.0],
            r,
            elapsed * (1.5 + ring as f32 * 0.3),
            elapsed * (1.5 + ring as f32 * 0.3) + 1.4,
            1.2,
            color(0.48, 0.22, 0.82, fade * 0.7),
        );
    }
}

fn draw_mage_silence(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * (elapsed * 5.0).sin();
    let radius = 64.0 + pulse * 8.0;
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        radius + 18.0,
        color(0.62, 0.42, 0.90, fade * 0.18),
        color(0.32, 0.15, 0.62, 0.0),
    );
    for ring in 0..3 {
        let r = radius - ring as f32 * 13.0;
        canvas.stroke_circle(
            [0.0, 0.0],
            r,
            if ring == 0 { 2.4 } else { 1.2 },
            color(0.76, 0.62, 1.0, fade * (0.88 - ring as f32 * 0.18)),
        );
    }
    for index in 0..12 {
        let angle = index as f32 * std::f32::consts::TAU / 12.0 - elapsed * 0.35;
        let inner = radius - 20.0;
        let outer = radius + 6.0;
        canvas.stroke_line(
            [angle.cos() * inner, angle.sin() * inner],
            [angle.cos() * outer, angle.sin() * outer],
            1.5,
            color(0.84, 0.74, 1.0, fade * 0.84),
        );
        let rune = [angle.cos() * (radius - 31.0), angle.sin() * (radius - 31.0)];
        canvas.fill_circle(rune, 2.0, color(0.92, 0.82, 1.0, fade * 0.9));
    }
}

fn draw_mage_restore(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * (elapsed * 8.0).sin();
    let radius = 25.0 + elapsed * 58.0;
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        72.0,
        color(0.38, 1.0, 0.78, fade * 0.24),
        color(0.18, 0.62, 0.92, 0.0),
    );
    canvas.stroke_circle([0.0, 0.0], radius, 2.2, color(0.60, 1.0, 0.86, fade * 0.82));
    canvas.stroke_circle(
        [0.0, 0.0],
        27.0 + pulse * 3.0,
        1.6,
        color(0.88, 1.0, 0.94, fade * 0.84),
    );
    // A luminous plus sign identifies the full-resource restoration cast.
    canvas.fill_rect(
        [-3.0, -17.0],
        [6.0, 34.0],
        color(0.82, 1.0, 0.92, fade * 0.92),
    );
    canvas.fill_rect(
        [-17.0, -3.0],
        [34.0, 6.0],
        color(0.82, 1.0, 0.92, fade * 0.92),
    );
    for index in 0..8 {
        let angle = index as f32 * std::f32::consts::TAU / 8.0 + elapsed * 1.3;
        canvas.fill_circle(
            [angle.cos() * radius, angle.sin() * radius],
            2.0 + pulse,
            color(0.90, 1.0, 0.94, fade * 0.88),
        );
    }
}

fn draw_hero_slash(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let phase = elapsed * 5.0;
    for index in 0..3 {
        let angle = phase + index as f32 * 0.62 - 1.1;
        let radius = 34.0 + index as f32 * 11.0;
        canvas.stroke_arc(
            [0.0, 0.0],
            radius,
            angle,
            angle + 1.0,
            3.0 - index as f32 * 0.5,
            color(1.0, 0.80, 0.28, fade * (0.9 - index as f32 * 0.16)),
        );
    }
    canvas.stroke_line(
        [-30.0, 24.0],
        [34.0, -35.0],
        2.2,
        color(0.82, 0.94, 1.0, fade * 0.92),
    );
    canvas.stroke_line(
        [-23.0, -30.0],
        [30.0, 27.0],
        1.5,
        color(1.0, 0.90, 0.54, fade * 0.78),
    );
}

fn draw_hero_domain(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * (elapsed * 3.2).sin();
    let radius = 88.0 + pulse * 5.0;
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        radius,
        color(0.96, 0.74, 0.22, fade * 0.12),
        color(0.22, 0.48, 1.0, 0.0),
    );
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [radius, radius * 0.82],
        0.0,
        2.5,
        color(1.0, 0.84, 0.34, fade * 0.9),
    );
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [radius - 12.0, (radius - 12.0) * 0.82],
        0.0,
        1.1,
        color(0.45, 0.77, 1.0, fade * 0.72),
    );
    for index in 0..12 {
        let angle = index as f32 * std::f32::consts::TAU / 12.0 + elapsed * 0.28;
        canvas.stroke_line(
            [
                angle.cos() * (radius - 7.0),
                angle.sin() * (radius - 7.0) * 0.82,
            ],
            [
                angle.cos() * (radius + 5.0),
                angle.sin() * (radius + 5.0) * 0.82,
            ],
            1.5,
            color(1.0, 0.91, 0.55, fade * 0.88),
        );
    }
}

fn draw_hero_fortify(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * (elapsed * 6.0).sin();
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        58.0,
        color(1.0, 0.82, 0.30, fade * 0.18),
        color(0.20, 0.46, 0.95, 0.0),
    );
    let shield = [
        [0.0, -37.0],
        [27.0, -25.0],
        [23.0, 12.0],
        [0.0, 34.0],
        [-23.0, 12.0],
        [-27.0, -25.0],
    ];
    canvas.fill_polygon(&shield, color(0.16, 0.34, 0.72, fade * 0.26));
    canvas.stroke_polygon(
        &shield,
        2.8,
        color(1.0, 0.84, 0.38, fade * (0.78 + pulse * 0.18)),
    );
    canvas.stroke_line([0.0, -23.0], [0.0, 22.0], 2.0, color(1.0, 0.94, 0.66, fade));
    canvas.stroke_line(
        [-14.0, -3.0],
        [14.0, -3.0],
        2.0,
        color(1.0, 0.94, 0.66, fade),
    );
    canvas.stroke_circle(
        [0.0, 0.0],
        47.0 + pulse * 2.0,
        1.6,
        color(0.52, 0.80, 1.0, fade * 0.76),
    );
}

fn draw_summoner_pact(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * (elapsed * 8.0).sin();
    canvas.stroke_circle(
        [0.0, 0.0],
        18.0 + pulse * 4.0,
        2.0,
        color(0.35, 0.96, 0.84, fade * 0.88),
    );
    canvas.stroke_circle([0.0, 0.0], 36.0, 1.2, color(0.25, 0.72, 0.68, fade * 0.64));
    for index in 0..6 {
        let angle = elapsed * 1.8 + index as f32 * std::f32::consts::TAU / 6.0;
        let start = [angle.cos() * 14.0, angle.sin() * 14.0];
        let end = [angle.cos() * 58.0, angle.sin() * 58.0];
        canvas.stroke_line(start, end, 1.8, color(0.54, 1.0, 0.86, fade * 0.82));
        canvas.fill_circle(end, 3.0, color(0.72, 1.0, 0.91, fade * 0.9));
    }
}

fn draw_summoner_revive(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 1.0 - (elapsed / 0.7).clamp(0.0, 1.0);
    let radius = 24.0 + elapsed * 92.0;
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        92.0,
        color(0.37, 0.92, 0.71, fade * 0.18),
        color(0.16, 0.58, 0.50, 0.0),
    );
    canvas.stroke_circle(
        [0.0, 0.0],
        radius,
        2.6,
        color(0.56, 1.0, 0.83, fade * pulse),
    );
    canvas.stroke_circle(
        [0.0, 0.0],
        radius * 0.72,
        1.3,
        color(0.35, 0.80, 0.72, fade * pulse * 0.8),
    );
    for index in 0..8 {
        let angle = index as f32 * std::f32::consts::TAU / 8.0 - elapsed;
        let x = angle.cos() * radius * 0.72;
        let y = angle.sin() * radius * 0.72;
        canvas.fill_circle([x, y], 2.0, color(0.82, 1.0, 0.86, fade * pulse));
    }
}

fn draw_summoner_servants(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * (elapsed * 3.0).sin();
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        62.0,
        color(1.0, 0.77, 0.28, fade * 0.15),
        color(0.77, 0.42, 0.10, 0.0),
    );
    canvas.stroke_circle(
        [0.0, 0.0],
        35.0 + pulse * 3.0,
        2.0,
        color(1.0, 0.84, 0.42, fade * 0.74),
    );
    for index in 0..3 {
        let angle = elapsed * 1.6 + index as f32 * std::f32::consts::TAU / 3.0;
        let center = [angle.cos() * 47.0, angle.sin() * 36.0];
        canvas.fill_circle(center, 5.0, color(0.92, 0.72, 0.38, fade * 0.88));
        canvas.fill_circle(
            [center[0], center[1] - 2.0],
            2.0,
            color(1.0, 0.93, 0.68, fade),
        );
        canvas.stroke_line(
            [center[0] - 4.0, center[1] + 4.0],
            [center[0] + 4.0, center[1] + 4.0],
            1.2,
            color(1.0, 0.84, 0.42, fade),
        );
    }
}

fn draw_goon_star_volley(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let phase = elapsed * 5.0;
    for index in 0..12 {
        let angle = phase + index as f32 * std::f32::consts::TAU / 12.0;
        let distance = 18.0 + (elapsed * 175.0).min(92.0);
        let center = [angle.cos() * distance, angle.sin() * distance];
        let tail = [
            center[0] - angle.cos() * 10.0,
            center[1] - angle.sin() * 10.0,
        ];
        canvas.stroke_line(tail, center, 2.0, color(1.0, 0.91, 0.56, fade * 0.9));
        for point in 0..4 {
            let star_angle =
                -std::f32::consts::FRAC_PI_2 + point as f32 * std::f32::consts::PI / 2.0;
            let r = if point % 2 == 0 { 4.0 } else { 1.8 };
            canvas.fill_circle(
                [
                    center[0] + star_angle.cos() * r,
                    center[1] + star_angle.sin() * r,
                ],
                1.7,
                color(1.0, 0.94, 0.70, fade),
            );
        }
    }
    canvas.stroke_circle(
        [0.0, 0.0],
        15.0 + phase.sin() * 2.0,
        1.4,
        color(1.0, 0.84, 0.34, fade * 0.7),
    );
}

fn draw_goon_golden_aura(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * (elapsed * 4.0).sin();
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        72.0,
        color(1.0, 0.88, 0.52, fade * (0.18 + pulse * 0.05)),
        color(1.0, 0.70, 0.24, 0.0),
    );
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [34.0 + pulse * 3.0, 42.0 + pulse * 2.0],
        0.0,
        2.8,
        color(1.0, 0.86, 0.42, fade * 0.86),
    );
    for index in 0..10 {
        let angle = elapsed * 0.7 + index as f32 * std::f32::consts::TAU / 10.0;
        canvas.fill_circle(
            [angle.cos() * 42.0, angle.sin() * 48.0],
            2.0 + pulse,
            color(1.0, 0.95, 0.72, fade * 0.92),
        );
    }
}

fn draw_goon_platinum_burst(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let progress = (elapsed / 0.85).clamp(0.0, 1.0);
    let radius = 30.0 + progress * 190.0;
    let alpha = fade * (1.0 - progress) * 0.9;
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        radius,
        color(1.0, 0.95, 0.78, alpha * 0.22),
        color(1.0, 0.78, 0.28, 0.0),
    );
    canvas.stroke_circle([0.0, 0.0], radius, 3.0, color(1.0, 0.91, 0.58, alpha));
    canvas.stroke_circle(
        [0.0, 0.0],
        radius * 0.72,
        1.5,
        color(1.0, 1.0, 0.90, alpha * 0.85),
    );
    for index in 0..20 {
        let angle = index as f32 * std::f32::consts::TAU / 20.0 + elapsed * 1.8;
        let inner = radius * 0.25;
        let outer = radius * (0.76 + 0.18 * (index as f32 * 1.31).sin().abs());
        canvas.stroke_line(
            [angle.cos() * inner, angle.sin() * inner],
            [angle.cos() * outer, angle.sin() * outer],
            1.6,
            color(1.0, 0.96, 0.76, alpha * 0.9),
        );
    }
}

fn draw_slime_pure_aura(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = 0.5 + 0.5 * (elapsed * 4.0).sin();
    let radius_x = 32.0 + pulse * 5.0;
    let radius_y = 27.0 + pulse * 3.0;
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        54.0,
        color(0.30, 1.0, 0.48, fade * 0.22),
        color(0.12, 0.58, 0.32, 0.0),
    );
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [radius_x, radius_y],
        0.0,
        2.4,
        color(0.58, 1.0, 0.60, fade * 0.9),
    );
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [radius_x + 10.0, radius_y + 8.0],
        0.0,
        1.0,
        color(0.28, 0.85, 0.48, fade * 0.62),
    );
    for index in 0..8 {
        let angle = elapsed * 0.8 + index as f32 * std::f32::consts::TAU / 8.0;
        let center = [angle.cos() * 42.0, angle.sin() * 34.0];
        canvas.fill_circle(center, 2.0 + pulse, color(0.72, 1.0, 0.68, fade * 0.92));
    }
}

fn draw_slime_predator_pulse(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let progress = (elapsed / 0.8).clamp(0.0, 1.0);
    let radius = 24.0 + progress * 150.0;
    let alpha = fade * (1.0 - progress);
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        radius,
        color(0.16, 0.92, 0.56, alpha * 0.18),
        color(0.08, 0.44, 0.40, 0.0),
    );
    canvas.stroke_circle([0.0, 0.0], radius, 2.8, color(0.48, 1.0, 0.72, alpha * 0.9));
    canvas.stroke_circle(
        [0.0, 0.0],
        radius * 0.68,
        1.3,
        color(0.26, 0.82, 0.74, alpha * 0.72),
    );
    for index in 0..10 {
        let angle = index as f32 * std::f32::consts::TAU / 10.0 + elapsed * 2.2;
        let outer = radius * 0.92;
        let inner = radius * 0.44;
        canvas.stroke_line(
            [angle.cos() * outer, angle.sin() * outer],
            [angle.cos() * inner, angle.sin() * inner],
            1.8,
            color(0.60, 1.0, 0.76, alpha * 0.82),
        );
    }
}

fn draw_hakai_aura(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = (elapsed * 8.0).sin();
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        68.0,
        color(0.72, 0.28, 1.0, fade * 0.20),
        color(0.28, 0.04, 0.52, 0.0),
    );
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [43.0 + pulse * 3.0, 29.0 + pulse * 2.0],
        0.0,
        2.5,
        color(0.82, 0.43, 1.0, fade * 0.82),
    );
    for segment in 0..12 {
        let start = segment as f32 * std::f32::consts::TAU / 12.0 + elapsed * 1.5;
        canvas.stroke_arc(
            [0.0, 0.0],
            50.0,
            start,
            start + 0.26,
            1.8,
            color(0.72, 0.25, 1.0, fade * 0.72),
        );
    }
    for index in 0..6 {
        let angle = elapsed * 1.2 + index as f32 * std::f32::consts::TAU / 6.0;
        canvas.fill_circle(
            [angle.cos() * 53.0, angle.sin() * 35.0],
            2.2,
            color(0.90, 0.66, 1.0, fade * 0.92),
        );
    }
}

fn draw_hakai_orb(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let pulse = (elapsed * 11.0).sin() * 0.8;
    let radius = 14.0 + pulse;
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        42.0,
        color(0.82, 0.26, 1.0, fade * 0.36),
        color(0.40, 0.05, 0.64, 0.0),
    );
    canvas.fill_circle([0.0, 0.0], radius, color(0.23, 0.04, 0.35, fade));
    canvas.fill_circle(
        [-radius * 0.28, -radius * 0.32],
        radius * 0.42,
        color(0.91, 0.68, 1.0, fade * 0.92),
    );
    canvas.stroke_circle(
        [0.0, 0.0],
        radius + 3.0,
        1.6,
        color(0.92, 0.62, 1.0, fade * 0.9),
    );
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [radius * 1.9, radius * 0.56],
        elapsed * 2.0,
        1.1,
        color(0.78, 0.38, 1.0, fade * 0.74),
    );
}

fn draw_hakai_seed_pulse(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32) {
    let progress = (elapsed / 0.85).clamp(0.0, 1.0);
    let radius = 28.0 + progress * 170.0;
    let alpha = fade * (1.0 - progress);
    canvas.fill_radial_gradient(
        [0.0, 0.0],
        radius,
        color(0.58, 0.16, 0.95, alpha * 0.2),
        color(0.12, 0.02, 0.22, 0.0),
    );
    canvas.stroke_circle(
        [0.0, 0.0],
        radius,
        2.6,
        color(0.75, 0.38, 1.0, alpha * 0.86),
    );
    for index in 0..7 {
        let x = (index as f32 - 3.0) * 24.0;
        let start_y = -radius * (0.65 + (index as f32 * 0.13).rem_euclid(0.25));
        let end_y = start_y + 30.0 + progress * 30.0;
        canvas.stroke_line(
            [x, start_y],
            [x, end_y],
            1.6,
            color(0.85, 0.49, 1.0, alpha * 0.78),
        );
        canvas.fill_circle([x, end_y], 3.0, color(0.93, 0.75, 1.0, alpha));
    }
}

fn draw_god_skill(canvas: &mut Canvas2D<'_>, elapsed: f32, fade: f32, slot: u8) {
    let pulse = 0.5 + 0.5 * (elapsed * 3.5).sin();
    let angle = elapsed * 1.4;
    let violet = color(0.72, 0.25, 1.0, fade);
    let pale = color(0.88, 0.72, 1.0, fade);
    match slot {
        0 => {
            // Hư Vô Xuyên Thủng: 32 void bolts radiating from the player.
            for index in 0..32 {
                let a = angle + index as f32 * std::f32::consts::TAU / 32.0;
                let start = [a.cos() * 10.0, a.sin() * 10.0];
                let end = [a.cos() * 64.0, a.sin() * 64.0];
                canvas.stroke_line(start, end, 2.0, violet);
                canvas.fill_circle(end, 3.0, pale);
            }
        }
        1 => {
            // Hố Đen Hút Vũ Trụ: long-lived gravitational well.
            let radius = 72.0 + pulse * 8.0;
            canvas.fill_radial_gradient(
                [0.0, 0.0],
                radius + 24.0,
                color(0.46, 0.12, 0.88, fade * 0.32),
                color(0.10, 0.01, 0.18, 0.0),
            );
            canvas.fill_circle(
                [0.0, 0.0],
                radius * 0.58,
                color(0.015, 0.005, 0.04, fade * 0.96),
            );
            canvas.stroke_circle([0.0, 0.0], radius, 3.0, violet);
            for index in 0..12 {
                let a = angle + index as f32 * std::f32::consts::TAU / 12.0;
                canvas.stroke_arc([0.0, 0.0], radius * 0.78, a, a + 0.45, 1.4, pale);
            }
        }
        2 | 11 => {
            // Xoáy Tử Thần / Vòng Hủy Diệt Tam Trùng: three concentric spiral volleys.
            for ring in 0..3 {
                let radius = 30.0 + ring as f32 * 34.0;
                for index in 0..(8 + ring * 4) {
                    let a = angle * (1.0 + ring as f32 * 0.22)
                        + index as f32 * std::f32::consts::TAU / (8 + ring * 4) as f32;
                    let start = [a.cos() * radius, a.sin() * radius];
                    let end = [a.cos() * (radius + 14.0), a.sin() * (radius + 14.0)];
                    canvas.stroke_line(start, end, 1.7, if ring == 1 { pale } else { violet });
                    canvas.fill_circle(end, 2.2, pale);
                }
            }
        }
        3 => {
            // Tứ Phương Tuyệt Diệt / Thiên La Địa Võng: radial beam lattice.
            let count = if slot == 3 { 8 } else { 12 };
            for index in 0..count {
                let a = angle * 0.18 + index as f32 * std::f32::consts::TAU / count as f32;
                canvas.stroke_line(
                    [a.cos() * 12.0, a.sin() * 12.0],
                    [a.cos() * 120.0, a.sin() * 120.0],
                    if slot == 3 { 4.0 } else { 2.0 },
                    if index % 2 == 0 { pale } else { violet },
                );
            }
            canvas.stroke_circle([0.0, 0.0], 34.0 + pulse * 5.0, 2.0, pale);
        }
        4 | 13 => {
            // Meteor and blood-rain: falling streaks with impact halos.
            for index in 0..24 {
                let x = (index as f32 * 31.7).rem_euclid(190.0) - 95.0;
                let progress = (elapsed * 0.9 + index as f32 * 0.071).rem_euclid(1.0);
                let y = -116.0 + progress * 220.0;
                let tint = if slot == 13 {
                    color(1.0, 0.12, 0.25, fade)
                } else {
                    color(1.0, 0.48, 0.16, fade)
                };
                canvas.stroke_line([x - 8.0, y - 24.0], [x, y], 3.0, tint);
                canvas.fill_circle([x, y], 3.0 + (1.0 - progress) * 2.0, pale);
            }
        }
        5 | 9 => {
            // Earthquake / grid pattern: crossing horizontal and vertical shock fronts.
            for index in 0..6 {
                let offset = index as f32 * 26.0 + (elapsed * 90.0).rem_euclid(26.0);
                canvas.stroke_line(
                    [-150.0, -90.0 + offset],
                    [150.0, -90.0 + offset],
                    1.8,
                    violet,
                );
                canvas.stroke_line([-90.0 + offset, -150.0], [-90.0 + offset, 150.0], 1.8, pale);
            }
        }
        6 | 14 => {
            // Judgment / ultimate finale: a radiant crown with multiple expanding rings.
            let radius = 46.0 + pulse * 22.0 + elapsed * 24.0;
            canvas.fill_radial_gradient(
                [0.0, 0.0],
                radius + 25.0,
                color(1.0, 0.86, 0.45, fade * 0.24),
                color(0.62, 0.20, 1.0, 0.0),
            );
            for ring in 0..4 {
                canvas.stroke_circle(
                    [0.0, 0.0],
                    radius - ring as f32 * 13.0,
                    if ring == 0 { 3.0 } else { 1.4 },
                    if ring % 2 == 0 { pale } else { violet },
                );
            }
            for index in 0..16 {
                let a = angle + index as f32 * std::f32::consts::TAU / 16.0;
                canvas.stroke_line(
                    [a.cos() * 36.0, a.sin() * 36.0],
                    [a.cos() * (radius + 18.0), a.sin() * (radius + 18.0)],
                    2.0,
                    pale,
                );
            }
        }
        7 | 8 => {
            // Divine silence and dark freeze: a dim field with runic orbit marks.
            let radius = 88.0 + pulse * 5.0;
            canvas.fill_radial_gradient(
                [0.0, 0.0],
                radius,
                color(0.22, 0.05, 0.52, fade * 0.30),
                color(0.04, 0.01, 0.12, 0.0),
            );
            canvas.stroke_circle([0.0, 0.0], radius, 2.2, violet);
            for index in 0..12 {
                let a = angle + index as f32 * std::f32::consts::TAU / 12.0;
                canvas.fill_circle([a.cos() * 72.0, a.sin() * 72.0], 3.0, pale);
            }
        }
        10 => {
            // Cosmic plague: toxic green orbiting spore fields.
            canvas.fill_radial_gradient(
                [0.0, 0.0],
                118.0,
                color(0.28, 1.0, 0.30, fade * 0.20),
                color(0.05, 0.35, 0.08, 0.0),
            );
            for index in 0..28 {
                let a = angle * 0.45 + index as f32 * 2.399_963_1;
                let radius = 24.0 + (index as f32 * 23.0).rem_euclid(84.0);
                canvas.fill_circle(
                    [a.cos() * radius, a.sin() * radius],
                    2.0 + pulse,
                    color(0.55, 1.0, 0.44, fade * 0.9),
                );
            }
        }
        12 => {
            // Total destruction: black hole, radial orbs, beams and meteor marks.
            canvas.fill_radial_gradient(
                [0.0, 0.0],
                110.0,
                color(0.74, 0.24, 1.0, fade * 0.28),
                color(0.12, 0.01, 0.26, 0.0),
            );
            canvas.fill_circle([0.0, 0.0], 28.0, color(0.025, 0.01, 0.06, fade));
            for index in 0..24 {
                let a = angle + index as f32 * std::f32::consts::TAU / 24.0;
                canvas.fill_circle([a.cos() * 88.0, a.sin() * 88.0], 3.2, pale);
                if index % 3 == 0 {
                    canvas.stroke_line(
                        [a.cos() * 30.0, a.sin() * 30.0],
                        [a.cos() * 130.0, a.sin() * 130.0],
                        1.4,
                        violet,
                    );
                }
            }
        }
        _ => {
            // Shared cosmic finale for any future God slot additions.
            canvas.stroke_circle([0.0, 0.0], 52.0 + pulse * 18.0, 2.5, pale);
            canvas.fill_radial_gradient(
                [0.0, 0.0],
                96.0,
                color(0.64, 0.18, 1.0, fade * 0.24),
                color(0.10, 0.01, 0.22, 0.0),
            );
        }
    }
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
    fn mage_and_hero_skills_emit_distinct_native_effect_geometry() {
        let kinds = [
            SkillVisualKind::MageBlackHole,
            SkillVisualKind::MageSilence,
            SkillVisualKind::MageRestore,
            SkillVisualKind::HeroSlash,
            SkillVisualKind::HeroDomain,
            SkillVisualKind::HeroFortify,
        ];
        let mut signatures = Vec::new();
        for kind in kinds {
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            draw_skill_effect(&mut frame, [180.0, 320.0], kind, 0.35);
            let commands = frame.finish().commands;
            assert!(
                commands.len() >= 5,
                "expected a layered visual for {kind:?}"
            );
            assert!(commands.iter().any(|command| matches!(
                command,
                DrawCommand::Ellipse { .. }
                    | DrawCommand::EllipseOutline { .. }
                    | DrawCommand::Polygon { .. }
                    | DrawCommand::Arc { .. }
            )));
            signatures.push(commands.len());
        }
        for i in 0..signatures.len() {
            for j in (i + 1)..signatures.len() {
                assert_ne!(signatures[i], signatures[j], "visuals should differ");
            }
        }
    }

    #[test]
    fn summoner_and_goon_skills_emit_distinct_class_effects() {
        let kinds = [
            SkillVisualKind::SummonerPact,
            SkillVisualKind::SummonerRevive,
            SkillVisualKind::SummonerServants,
            SkillVisualKind::GoonStarVolley,
            SkillVisualKind::GoonGoldenAura,
            SkillVisualKind::GoonPlatinumBurst,
        ];
        for kind in kinds {
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            draw_skill_effect(&mut frame, [180.0, 320.0], kind, 0.35);
            assert!(
                frame.finish().commands.len() >= 8,
                "expected multi-part geometry for {kind:?}"
            );
        }
    }

    #[test]
    fn slime_and_hakaishin_skills_emit_thematic_native_effects() {
        let kinds = [
            SkillVisualKind::SlimePureAura,
            SkillVisualKind::SlimePredatorPulse,
            SkillVisualKind::HakaiAura,
            SkillVisualKind::HakaiOrb,
            SkillVisualKind::HakaiSeedPulse,
        ];
        for kind in kinds {
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            draw_skill_effect(&mut frame, [180.0, 320.0], kind, 0.35);
            let commands = frame.finish().commands;
            assert!(
                commands.len() >= 5,
                "expected layered geometry for {kind:?}"
            );
        }
    }

    #[test]
    fn god_skill_slots_emit_fifteen_cosmic_effect_variants() {
        for slot in 0..15 {
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            draw_skill_effect(
                &mut frame,
                [180.0, 320.0],
                SkillVisualKind::GodSkill(slot),
                0.35,
            );
            assert!(
                frame.finish().commands.len() >= 4,
                "God slot {slot} should create a layered cosmic visual"
            );
        }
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
