//! Procedural enemy artwork ported from the original Canvas renderer.

use crate::game::enemy::{Enemy, EnemyKind, Position};
use crate::render::{
    canvas::Canvas2D,
    frame::{FrameBuilder, Rgba},
};

/// Draw an enemy whose original Canvas artwork has been migrated.
/// Returns false for kinds that are still waiting for their own native painter.
pub fn draw_enemy_art(
    frame: &mut FrameBuilder,
    enemy: &Enemy,
    player: Position,
    game_time: f32,
) -> bool {
    match enemy.kind {
        EnemyKind::Duc => {
            draw_duc(frame, enemy, player, game_time);
            true
        }
        _ => false,
    }
}

fn draw_duc(frame: &mut FrameBuilder, enemy: &Enemy, player: Position, game_time: f32) {
    let x = enemy.position.x as f32;
    let y = enemy.position.y as f32;
    let radius = enemy.radius as f32;
    let phase = x * 0.1;
    let wave = game_time * 8.0 + phase;
    let sway = wave.sin() * 2.2;
    let bob = -wave.sin().abs() * 1.6;

    if enemy.elite {
        let alpha = (0.5 + 0.3 * (game_time * 5.0).sin()).clamp(0.0, 1.0);
        frame.ellipse_outline(
            [x, y],
            [radius + 9.0, radius + 9.0],
            0.0,
            2.0,
            Rgba::new(1.0, 0.83, 0.35, alpha),
        );
    }

    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    canvas.translate(x, y);
    // The original drawEnemy paints a soft ground shadow before mirroring the art.
    canvas.fill_ellipse(
        [0.0, radius + 7.0],
        [radius, 6.0],
        0.0,
        Rgba::new(0.0, 0.0, 0.0, 0.32),
    );
    if player.x < enemy.position.x {
        canvas.scale(-1.0, 1.0);
    }
    canvas.translate(0.0, bob);
    draw_duc_local(&mut canvas, game_time, phase, sway);
    canvas.restore();
}

fn draw_duc_local(canvas: &mut Canvas2D<'_>, time: f32, phase: f32, sway: f32) {
    // Ragged tail feathers.
    polygon(
        canvas,
        &[[-9.0, 3.0], [-25.0, -5.0], [-18.0, 4.0], [-28.0, 8.0], [-15.0, 11.0]],
        "#3f4a33",
        None,
    );

    canvas.stroke_polyline(
        &[[-4.0, 12.0], [-5.0, 19.0 + sway]],
        3.0,
        rgb("#5b2f18"),
    );
    canvas.stroke_polyline(
        &[[5.0, 12.0], [6.0, 19.0 - sway]],
        3.0,
        rgb("#5b2f18"),
    );
    polygon(
        canvas,
        &[
            [-5.0, 18.0 + sway],
            [-15.0, 21.0 + sway],
            [-12.0, 23.0 + sway],
            [-4.0, 23.0 + sway],
        ],
        "#a4521a",
        None,
    );
    polygon(
        canvas,
        &[
            [5.0, 18.0 - sway],
            [7.0, 21.0 - sway],
            [15.0, 23.0 - sway],
            [6.0, 23.0 - sway],
        ],
        "#a4521a",
        None,
    );
    for x in [-16.0_f32, -13.0, -10.0] {
        canvas.stroke_line(
            [x + 1.0, 22.0 + sway],
            [x - 2.0, 25.0 + sway],
            1.4,
            rgb("#f2ecd8"),
        );
    }
    for x in [13.0_f32, 16.0, 19.0] {
        canvas.stroke_line(
            [x - 1.0, 22.0 - sway],
            [x + 2.0, 25.0 - sway],
            1.4,
            rgb("#f2ecd8"),
        );
    }

    // Rotting body and open wound.
    canvas.fill_ellipse([0.0, 5.0], [14.5, 11.5], 0.0, rgb("#6f7c52"));
    canvas.fill_ellipse([2.0, 8.0], [9.0, 7.0], 0.0, rgb("#98a272"));
    canvas.fill_ellipse([-6.0, 1.0], [4.5, 3.0], 0.0, rgb("#7d0c1c"));
    canvas.fill_ellipse([-6.0, 1.0], [2.6, 1.6], 0.0, rgb("#2a0008"));

    // Exposed ribs, approximating the original quadratic strokes with sampled curves.
    for index in 0..3 {
        let start_x = 1.0 + index as f32 * 4.0;
        let end_x = start_x;
        let rib = quadratic_points(
            [start_x, 3.0],
            [3.0 + index as f32 * 4.0, 8.0],
            [end_x, 13.0],
            7,
        );
        canvas.stroke_polyline(&rib, 1.6, rgb("#ece4cc"));
    }

    // Broken wing.
    canvas.save();
    canvas.translate(-3.0, -1.0);
    canvas.rotate((time * 6.0 + phase).sin() * 0.18);
    polygon(
        canvas,
        &[
            [0.0, 0.0],
            [-9.0, -16.0],
            [-5.0, -9.0],
            [-4.0, -18.0],
            [1.0, -9.0],
            [5.0, -15.0],
            [6.0, -2.0],
        ],
        "#2f3828",
        Some("#14180f"),
    );
    canvas.restore();

    // Neck and blood-red crest.
    let neck = quadratic_points([6.0, 2.0], [15.0, -3.0], [11.0, -12.0], 8);
    canvas.stroke_polyline(&neck, 7.0, rgb("#6f7c52"));
    canvas.fill_ellipse([11.0, -14.0], [8.5, 7.5], 0.0, rgb("#869460"));
    polygon(
        canvas,
        &[
            [5.0, -19.0],
            [5.0, -28.0],
            [9.0, -21.0],
            [11.0, -30.0],
            [13.0, -21.0],
            [17.0, -27.0],
            [16.0, -18.0],
        ],
        "#6a0f1d",
        None,
    );
    canvas.stroke_line([6.0, -12.0], [12.0, -18.0], 1.4, rgb("#4a0010"));

    // Upper beak and teeth.
    polygon(
        canvas,
        &[[16.0, -18.0], [31.0, -14.5], [16.0, -12.5]],
        "#cf8a22",
        None,
    );
    for index in 0..4 {
        let k = index as f32;
        polygon(
            canvas,
            &[
                [19.0 + k * 3.0, -13.6 + k * 0.3],
                [20.8 + k * 3.0, -13.5 + k * 0.3],
                [19.9 + k * 3.0, -9.6],
            ],
            "#ffffff",
            None,
        );
    }

    let jaw = 0.12 + 0.2 * (0.5 + 0.5 * (time * 9.0 + phase * 2.0).sin());
    canvas.save();
    canvas.translate(16.0, -11.5);
    canvas.rotate(jaw);
    polygon(
        canvas,
        &[[0.0, 0.0], [15.0, 1.0], [0.0, 4.5]],
        "#a8681a",
        None,
    );
    for index in 0..4 {
        let k = index as f32;
        polygon(
            canvas,
            &[
                [3.0 + k * 3.0, 0.4],
                [4.8 + k * 3.0, 0.6],
                [3.9 + k * 3.0, -3.6],
            ],
            "#ffffff",
            None,
        );
    }
    canvas.restore();

    // Blood drop and glowing eye with its dark vertical slit.
    let drop = (time * 18.0 + phase * 40.0).rem_euclid(11.0);
    canvas.fill_ellipse([24.0, -8.0 + drop], [1.3, 2.0], 0.0, rgb("#b00c28"));
    canvas.fill_rect([22.8, -10.0], [1.4, 2.0 + drop * 0.5], rgb("#b00c28"));
    let eye_center = [12.5, -17.0];
    canvas.fill_radial_gradient(
        eye_center,
        8.0,
        rgb("#ff1f35"),
        Rgba::new(1.0, 0.12, 0.2, 0.0),
    );
    canvas.fill_circle(eye_center, 3.2, rgb("#ff1f35"));
    canvas.fill_ellipse([13.0, -17.0], [0.9, 2.72], 0.0, rgb("#12000a"));
    canvas.stroke_line([7.5, -22.0], [17.0, -18.5], 2.0, rgb("#12000a"));

    // Keep the other dynamic inputs in the signature so art ports can share one dispatcher.
    let _ = (phase, sway);
}

fn polygon(
    canvas: &mut Canvas2D<'_>,
    points: &[[f32; 2]],
    fill: &str,
    stroke: Option<&str>,
) {
    canvas.fill_polygon(points, rgb(fill));
    if let Some(stroke) = stroke {
        canvas.stroke_polygon(points, 1.0, rgb(stroke));
    }
}

fn quadratic_points(
    start: [f32; 2],
    control: [f32; 2],
    end: [f32; 2],
    steps: usize,
) -> Vec<[f32; 2]> {
    let steps = steps.max(2);
    (0..=steps)
        .map(|index| {
            let t = index as f32 / steps as f32;
            let inverse = 1.0 - t;
            [
                inverse * inverse * start[0]
                    + 2.0 * inverse * t * control[0]
                    + t * t * end[0],
                inverse * inverse * start[1]
                    + 2.0 * inverse * t * control[1]
                    + t * t * end[1],
            ]
        })
        .collect()
}

fn rgb(hex: &str) -> Rgba {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() != 6 {
        return Rgba::rgb(255, 255, 255);
    }
    let parse = |index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap_or(255);
    Rgba::rgb(parse(0), parse(2), parse(4))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::frame::DrawCommand;

    fn test_enemy() -> Enemy {
        Enemy {
            kind: EnemyKind::Duc,
            name: "Đức",
            position: Position { x: 140.0, y: 210.0 },
            radius: 15.0,
            hp: 30,
            max_hp: 30,
            speed: 48.0,
            damage: 7,
            attack_rate_ms: 1700.0,
            color: "#e9dfd2",
            is_boss: false,
            hidden_boss: false,
            boss_tier: 0,
            damage_taken_multiplier: 1.0,
            damage_out_multiplier: 1.0,
            elite: false,
            freeze_resist: false,
            bad_effect_resist: false,
            reflect: false,
            lifesteal: 0.0,
            teleport_timer: None,
            time_stop_timer: None,
            black_hole_timer: None,
            last_attack: 0.0,
        }
    }

    #[test]
    fn duc_enemy_uses_original_procedural_art_not_placeholder_circle() {
        let enemy = test_enemy();
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        assert!(draw_enemy_art(
            &mut frame,
            &enemy,
            Position { x: 200.0, y: 210.0 },
            1.25
        ));
        let commands = frame.finish().commands;
        assert!(commands.iter().any(|command| matches!(command, DrawCommand::Polygon { .. })));
        assert!(commands.iter().any(|command| matches!(command, DrawCommand::Ellipse { .. })));
        assert!(!commands.iter().any(|command| matches!(command, DrawCommand::Circle { .. })));
    }

    #[test]
    fn unported_enemy_kind_is_left_for_next_migration_stage() {
        let mut enemy = test_enemy();
        enemy.kind = EnemyKind::TayHung;
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        assert!(!draw_enemy_art(
            &mut frame,
            &enemy,
            Position { x: 200.0, y: 210.0 },
            1.25
        ));
        assert!(frame.finish().commands.is_empty());
    }
}
