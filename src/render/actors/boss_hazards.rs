//! Native warning/active visuals for the six legacy boss hazard families.
//!
//! Source reference: index.html `updateHazards` / `drawHazard`.
//! This is the renderer side of the port. Runtime collision/effect scheduling
//! remains authoritative in the game session and is migrated independently.

use crate::render::{
    canvas::Canvas2D,
    frame::{FrameBuilder, Rgba},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BossHazardVisualKind {
    /// Expanding circular impact zone.
    Blast,
    /// Full-width horizontal warning/strike lane.
    BoltHorizontal { length: f32 },
    /// Full-height vertical warning/strike lane.
    BoltVertical { length: f32 },
    /// A straight charge path between the boss and its destination.
    Dash { target: [f32; 2] },
    /// A delayed clone/illusion marker that later fires toward the player.
    Clone,
    /// A rotating directional beam.
    Beam {
        angle_radians: f32,
        angular_speed: f32,
    },
    /// A persistent pool; gravity pools pull actors toward the center.
    Pool { gravity: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BossHazardVisual {
    pub kind: BossHazardVisualKind,
    pub center: [f32; 2],
    /// Radius for circular hazards, half-width for lanes, or beam thickness.
    pub radius: f32,
    /// Remaining warning time. Zero means the hazard has activated.
    pub warning_remaining: f32,
    pub warning_duration: f32,
    /// Time since the hazard was created; used for deterministic animation.
    pub elapsed_seconds: f32,
    /// Remaining active lifetime.
    pub remaining_seconds: f32,
    pub color: Rgba,
}

impl BossHazardVisual {
    pub fn is_valid(self) -> bool {
        let finite = |value: f32| value.is_finite();
        if !self.center.iter().copied().all(finite)
            || !finite(self.radius)
            || !finite(self.warning_remaining)
            || !finite(self.warning_duration)
            || !finite(self.elapsed_seconds)
            || !finite(self.remaining_seconds)
            || ![self.color.r, self.color.g, self.color.b, self.color.a]
                .into_iter()
                .all(finite)
            || self.radius <= 0.0
            || self.warning_duration < 0.0
            || self.warning_remaining < 0.0
            || self.elapsed_seconds < 0.0
            || self.remaining_seconds < 0.0
        {
            return false;
        }

        match self.kind {
            BossHazardVisualKind::BoltHorizontal { length }
            | BossHazardVisualKind::BoltVertical { length } => finite(length) && length > 0.0,
            BossHazardVisualKind::Dash { target } => target.into_iter().all(finite),
            BossHazardVisualKind::Beam {
                angle_radians,
                angular_speed,
            } => finite(angle_radians) && finite(angular_speed),
            BossHazardVisualKind::Blast
            | BossHazardVisualKind::Clone
            | BossHazardVisualKind::Pool { .. } => true,
        }
    }

    fn warning_progress(self) -> f32 {
        if self.warning_duration <= f32::EPSILON {
            1.0
        } else {
            (1.0 - self.warning_remaining / self.warning_duration).clamp(0.0, 1.0)
        }
    }
}

/// Draw a source-shaped warning and active phase for a boss hazard.
///
/// Colors and dimensions are supplied by the legacy mechanic definition. The
/// painter intentionally does not decide damage, collision, or lifetime.
pub fn draw_boss_hazard_visual(frame: &mut FrameBuilder, visual: BossHazardVisual) {
    if !visual.is_valid() {
        return;
    }

    let warning = visual.warning_remaining > 0.0;
    let pulse = 0.5 + 0.5 * (visual.elapsed_seconds * 14.0).sin();
    let warning_progress = visual.warning_progress();
    let tint = |alpha: f32| {
        Rgba::new(
            visual.color.r,
            visual.color.g,
            visual.color.b,
            (visual.color.a * alpha).clamp(0.0, 1.0),
        )
    };

    match visual.kind {
        BossHazardVisualKind::Blast => {
            let radius = visual.radius;
            frame.circle(
                visual.center,
                radius,
                tint(if warning { 0.10 + pulse * 0.07 } else { 0.20 }),
            );
            frame.circle_outline(
                visual.center,
                radius,
                if warning { 2.5 } else { 3.0 },
                tint(if warning { 0.66 + pulse * 0.22 } else { 0.96 }),
            );
            let ring_radius = if warning {
                radius * (0.18 + warning_progress * 0.82)
            } else {
                radius + (visual.elapsed_seconds * 34.0).min(24.0)
            };
            frame.circle_outline(
                visual.center,
                ring_radius,
                if warning { 1.8 } else { 2.2 },
                tint(if warning { 0.72 } else { 0.60 }),
            );
            if warning {
                frame.circle_outline(
                    visual.center,
                    radius * (0.48 + warning_progress * 0.32),
                    1.0,
                    tint(0.42 + pulse * 0.24),
                );
            }
            if !warning {
                frame.circle(
                    visual.center,
                    radius * 0.34,
                    tint((1.0 - visual.remaining_seconds.min(0.25) / 0.25) * 0.48),
                );
            }
        }
        BossHazardVisualKind::BoltHorizontal { length } => {
            draw_bolt_lane(
                frame,
                visual.center,
                length,
                visual.radius,
                true,
                warning,
                pulse,
                tint,
            );
        }
        BossHazardVisualKind::BoltVertical { length } => {
            draw_bolt_lane(
                frame,
                visual.center,
                length,
                visual.radius,
                false,
                warning,
                pulse,
                tint,
            );
        }
        BossHazardVisualKind::Dash { target } => {
            let start = visual.center;
            let dx = target[0] - start[0];
            let dy = target[1] - start[1];
            let distance = dx.hypot(dy).max(1.0);
            let direction = [dx / distance, dy / distance];
            if warning {
                // Segmented line reproduces the telegraphed dash track without
                // requiring a renderer-specific dashed-line primitive.
                let segment_count = 10;
                for segment in (0..segment_count).step_by(2) {
                    let a = segment as f32 / segment_count as f32;
                    let b = (segment + 1) as f32 / segment_count as f32;
                    frame.line(
                        [start[0] + dx * a, start[1] + dy * a],
                        [start[0] + dx * b, start[1] + dy * b],
                        2.0 + pulse * 1.2,
                        tint(0.42 + warning_progress * 0.32),
                    );
                }
                frame.circle_outline(start, visual.radius, 2.0, tint(0.75));
                frame.circle_outline(target, visual.radius, 2.0, tint(0.88));
            } else {
                frame.line(start, target, visual.radius * 1.65, tint(0.20));
                frame.line(start, target, visual.radius * 0.72, tint(0.92));
                let head = [
                    target[0] - direction[0] * visual.radius * 0.7,
                    target[1] - direction[1] * visual.radius * 0.7,
                ];
                frame.circle(head, visual.radius * 1.35, tint(0.76));
                frame.circle_outline(target, visual.radius * 1.4, 2.0, tint(1.0));
            }
        }
        BossHazardVisualKind::Clone => {
            let flicker = if warning {
                0.28 + pulse * 0.22
            } else {
                0.52 + pulse * 0.20
            };
            frame.ellipse(
                [visual.center[0], visual.center[1] + visual.radius * 0.44],
                [visual.radius * 0.74, visual.radius * 0.26],
                0.0,
                tint(flicker * 0.48),
            );
            frame.circle(
                [visual.center[0], visual.center[1] - visual.radius * 0.52],
                visual.radius * 0.48,
                tint(flicker),
            );
            frame.rounded_rectangle(
                [
                    visual.center[0] - visual.radius * 0.52,
                    visual.center[1] - visual.radius * 0.30,
                ],
                [visual.radius * 1.04, visual.radius * 1.22],
                visual.radius * 0.28,
                tint(flicker * 0.72),
            );
            frame.circle_outline(
                visual.center,
                visual.radius * (1.22 + pulse * 0.10),
                1.6,
                tint(if warning { 0.54 } else { 0.90 }),
            );
            if !warning {
                frame.circle(
                    [
                        visual.center[0] - visual.radius * 0.18,
                        visual.center[1] - visual.radius * 0.57,
                    ],
                    visual.radius * 0.09,
                    Rgba::rgb(255, 255, 255),
                );
                frame.circle(
                    [
                        visual.center[0] + visual.radius * 0.18,
                        visual.center[1] - visual.radius * 0.57,
                    ],
                    visual.radius * 0.09,
                    Rgba::rgb(255, 255, 255),
                );
            }
        }
        BossHazardVisualKind::Beam {
            angle_radians,
            angular_speed,
        } => {
            // The legacy beam angle advances only after its warning timer expires.
            let active_seconds = if warning {
                0.0
            } else {
                (visual.elapsed_seconds - visual.warning_duration).max(0.0)
            };
            let angle = angle_radians + angular_speed * active_seconds;
            let end = [
                visual.center[0] + angle.cos() * 1200.0,
                visual.center[1] + angle.sin() * 1200.0,
            ];
            if warning {
                frame.line(
                    visual.center,
                    end,
                    (visual.radius * 0.45).max(1.5),
                    tint(0.24 + pulse * 0.16),
                );
                frame.line(visual.center, end, 1.0, tint(0.76));
                frame.circle_outline(visual.center, visual.radius * 1.4, 1.4, tint(0.72));
                frame.circle(
                    [
                        visual.center[0] + angle.cos() * 160.0,
                        visual.center[1] + angle.sin() * 160.0,
                    ],
                    visual.radius * 0.55,
                    tint(0.62),
                );
            } else {
                frame.line(
                    visual.center,
                    end,
                    (visual.radius * 2.2).max(8.0),
                    tint(0.20),
                );
                frame.line(
                    visual.center,
                    end,
                    (visual.radius * 0.9).max(3.0),
                    tint(0.74),
                );
                frame.line(visual.center, end, 1.3, Rgba::rgb(255, 255, 255));
                frame.circle(
                    visual.center,
                    visual.radius * (1.0 + pulse * 0.35),
                    tint(0.78),
                );
            }
        }
        BossHazardVisualKind::Pool { gravity } => {
            draw_pool(frame, visual, warning, pulse, tint, gravity);
        }
    }
}

fn draw_bolt_lane(
    frame: &mut FrameBuilder,
    center: [f32; 2],
    length: f32,
    half_width: f32,
    horizontal: bool,
    warning: bool,
    pulse: f32,
    tint: impl Fn(f32) -> Rgba,
) {
    let (origin, size, core_origin, core_size) = if horizontal {
        (
            [center[0] - length * 0.5, center[1] - half_width],
            [length, half_width * 2.0],
            [center[0] - length * 0.5, center[1] - half_width * 0.28],
            [length, half_width * 0.56],
        )
    } else {
        (
            [center[0] - half_width, center[1] - length * 0.5],
            [half_width * 2.0, length],
            [center[0] - half_width * 0.28, center[1] - length * 0.5],
            [half_width * 0.56, length],
        )
    };
    frame.rectangle(
        origin,
        size,
        tint(if warning { 0.12 + pulse * 0.05 } else { 0.35 }),
    );
    frame.rectangle(
        core_origin,
        core_size,
        tint(if warning { 0.20 } else { 0.88 }),
    );
    let edge_alpha = if warning { 0.74 } else { 0.96 };
    if horizontal {
        frame.line(
            [center[0] - length * 0.5, center[1] - half_width],
            [center[0] + length * 0.5, center[1] - half_width],
            1.5,
            tint(edge_alpha),
        );
        frame.line(
            [center[0] - length * 0.5, center[1] + half_width],
            [center[0] + length * 0.5, center[1] + half_width],
            1.5,
            tint(edge_alpha),
        );
    } else {
        frame.line(
            [center[0] - half_width, center[1] - length * 0.5],
            [center[0] - half_width, center[1] + length * 0.5],
            1.5,
            tint(edge_alpha),
        );
        frame.line(
            [center[0] + half_width, center[1] - length * 0.5],
            [center[0] + half_width, center[1] + length * 0.5],
            1.5,
            tint(edge_alpha),
        );
    }
    if !warning {
        frame.rectangle(
            if horizontal {
                [core_origin[0], center[1] - half_width * 0.10]
            } else {
                [center[0] - half_width * 0.10, core_origin[1]]
            },
            if horizontal {
                [length, half_width * 0.20]
            } else {
                [half_width * 0.20, length]
            },
            Rgba::rgb(255, 255, 255),
        );
    }
}

fn draw_pool(
    frame: &mut FrameBuilder,
    visual: BossHazardVisual,
    warning: bool,
    pulse: f32,
    tint: impl Fn(f32) -> Rgba,
    gravity: bool,
) {
    let radius = visual.radius;
    let center = visual.center;
    let warning_alpha = 0.22 + pulse * 0.20;
    let fill_alpha = if warning { warning_alpha } else { 0.55 };
    let mut canvas = Canvas2D::new(frame);
    canvas.save();

    if gravity {
        canvas.fill_radial_gradient(center, radius * 1.75, tint(fill_alpha * 0.62), tint(0.0));
    }
    canvas.fill_circle(center, radius, tint(fill_alpha));
    canvas.stroke_circle(
        center,
        radius,
        if warning { 2.2 } else { 2.8 },
        tint(if warning { warning_alpha } else { 0.90 }),
    );

    // The legacy warning draws an expanding inner circle for both pool types.
    if warning {
        let warning_radius = radius * visual.warning_progress();
        if warning_radius > f32::EPSILON {
            canvas.stroke_circle(center, warning_radius, 1.8, tint(warning_alpha));
        }
    } else if gravity {
        let elapsed = visual.elapsed_seconds;
        let spin = elapsed * 2.1;
        let dark_core = radius * 0.24;
        canvas.fill_radial_gradient(center, radius * 0.88, tint(0.48), tint(0.0));
        canvas.fill_circle(center, dark_core, Rgba::new(0.025, 0.012, 0.05, 0.90));
        // Rotating vortex bands and orbiting particles are reserved for g=1 pools.
        for ring in 0..3 {
            let r = radius * (0.34 + ring as f32 * 0.19);
            let start =
                spin * (1.0 + ring as f32 * 0.17) + ring as f32 * std::f32::consts::FRAC_PI_2;
            canvas.stroke_arc(
                center,
                r,
                start,
                start + 1.35 + pulse * 0.35,
                2.0,
                tint(0.82),
            );
        }
        for index in 0..10 {
            let angle = spin * 0.78 + index as f32 * std::f32::consts::TAU / 10.0;
            let orbit = radius * (0.43 + (index as f32 * 0.91).sin().abs() * 0.42);
            let dot = [
                center[0] + angle.cos() * orbit,
                center[1] + angle.sin() * orbit,
            ];
            canvas.fill_circle(dot, 1.8 + pulse * 0.7, tint(0.90));
            canvas.stroke_line(
                dot,
                [
                    center[0] + angle.cos() * (orbit - radius * 0.13),
                    center[1] + angle.sin() * (orbit - radius * 0.13),
                ],
                1.1,
                tint(0.56),
            );
        }
    }
    canvas.restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::frame::DrawCommand;

    fn visual(kind: BossHazardVisualKind) -> BossHazardVisual {
        BossHazardVisual {
            kind,
            center: [180.0, 320.0],
            radius: 42.0,
            warning_remaining: 0.5,
            warning_duration: 0.8,
            elapsed_seconds: 0.3,
            remaining_seconds: 2.0,
            color: Rgba::rgb(255, 112, 62),
        }
    }

    #[test]
    fn all_six_legacy_hazard_families_have_native_warning_and_active_art() {
        let kinds = [
            BossHazardVisualKind::Blast,
            BossHazardVisualKind::BoltHorizontal { length: 360.0 },
            BossHazardVisualKind::BoltVertical { length: 640.0 },
            BossHazardVisualKind::Dash {
                target: [260.0, 180.0],
            },
            BossHazardVisualKind::Clone,
            BossHazardVisualKind::Beam {
                angle_radians: 0.7,
                angular_speed: 0.8,
            },
            BossHazardVisualKind::Pool { gravity: false },
            BossHazardVisualKind::Pool { gravity: true },
        ];

        for kind in kinds {
            for warning_remaining in [0.5, 0.0] {
                let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
                let mut item = visual(kind);
                item.warning_remaining = warning_remaining;
                draw_boss_hazard_visual(&mut frame, item);
                let command_count = frame.finish().commands.len();
                let minimum = match kind {
                    BossHazardVisualKind::Pool { gravity: false } => {
                        if warning_remaining > 0.0 {
                            3
                        } else {
                            2
                        }
                    }
                    _ => 4,
                };
                assert!(
                    command_count >= minimum,
                    "hazard {kind:?} in warning phase {warning_remaining} emitted {command_count} commands, expected {minimum}"
                );
            }
        }
    }

    #[test]
    fn bolt_dash_and_beam_use_directional_geometry() {
        let cases = [
            (BossHazardVisualKind::BoltHorizontal { length: 360.0 }, 1),
            (BossHazardVisualKind::BoltVertical { length: 640.0 }, 1),
            (
                BossHazardVisualKind::Dash {
                    target: [260.0, 180.0],
                },
                1,
            ),
            (
                BossHazardVisualKind::Beam {
                    angle_radians: 0.7,
                    angular_speed: 0.8,
                },
                1,
            ),
        ];
        for (kind, minimum_lines) in cases {
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            let mut item = visual(kind);
            item.warning_remaining = 0.0;
            draw_boss_hazard_visual(&mut frame, item);
            let commands = frame.finish().commands;
            let lines = commands
                .iter()
                .filter(|command| matches!(command, DrawCommand::Line { .. }))
                .count();
            let rectangles = commands
                .iter()
                .filter(|command| matches!(command, DrawCommand::Rectangle { .. }))
                .count();
            assert!(lines >= minimum_lines || rectangles >= 2, "{kind:?}");
        }
    }

    #[test]
    fn beam_keeps_its_warning_angle_then_rotates_during_active_phase() {
        let kind = BossHazardVisualKind::Beam {
            angle_radians: 0.4,
            angular_speed: 0.7,
        };
        let endpoint = |elapsed_seconds: f32, warning_remaining: f32| {
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            let mut item = visual(kind);
            item.elapsed_seconds = elapsed_seconds;
            item.warning_duration = 1.0;
            item.warning_remaining = warning_remaining;
            draw_boss_hazard_visual(&mut frame, item);
            frame
                .finish()
                .commands
                .into_iter()
                .find_map(|command| match command {
                    DrawCommand::Line { start, end, .. }
                        if start == [180.0, 320.0]
                            && (end[0] - start[0]).hypot(end[1] - start[1]) > 1_000.0 =>
                    {
                        Some(end)
                    }
                    _ => None,
                })
        };

        let warning_early = endpoint(0.2, 0.8).expect("warning beam line");
        let warning_late = endpoint(0.8, 0.2).expect("late warning beam line");
        assert_eq!(warning_early, warning_late);

        let active_start = endpoint(1.0, 0.0).expect("active beam line");
        let active_later = endpoint(1.5, 0.0).expect("rotated active beam line");
        assert_ne!(active_start, active_later);
    }

    #[test]
    fn invalid_hazard_geometry_is_rejected_without_emitting_commands() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        let mut item = visual(BossHazardVisualKind::Dash {
            target: [f32::NAN, 10.0],
        });
        draw_boss_hazard_visual(&mut frame, item);
        item = visual(BossHazardVisualKind::Blast);
        item.radius = f32::INFINITY;
        draw_boss_hazard_visual(&mut frame, item);
        assert!(frame.finish().commands.is_empty());
    }

    #[test]
    fn ordinary_toxic_pool_has_warning_ring_without_gravity_vortex() {
        for warning_remaining in [0.5, 0.0] {
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            let mut item = visual(BossHazardVisualKind::Pool { gravity: false });
            item.warning_remaining = warning_remaining;
            draw_boss_hazard_visual(&mut frame, item);
            let commands = frame.finish().commands;
            assert!(!commands
                .iter()
                .any(|command| matches!(command, DrawCommand::Arc { .. })));
            assert!(!commands
                .iter()
                .any(|command| matches!(command, DrawCommand::RadialGradient { .. })));
            assert!(commands
                .iter()
                .any(|command| matches!(command, DrawCommand::Ellipse { .. })));
        }
    }

    #[test]
    fn gravity_pool_emits_a_rotating_multi_ring_vortex() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        let mut item = visual(BossHazardVisualKind::Pool { gravity: true });
        item.warning_remaining = 0.0;
        draw_boss_hazard_visual(&mut frame, item);
        let commands = frame.finish().commands;
        assert!(commands.len() >= 22);
        assert!(commands
            .iter()
            .any(|command| matches!(command, DrawCommand::Arc { .. })));
    }
}
