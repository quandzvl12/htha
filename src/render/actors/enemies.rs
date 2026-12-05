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
        EnemyKind::Duc => draw_duc(frame, enemy, player, game_time),
        EnemyKind::Quan => draw_quan(frame, enemy, player, game_time),
        EnemyKind::Duy => draw_duy(frame, enemy, player, game_time),
        EnemyKind::Tam => draw_tam(frame, enemy, player, game_time),
        _ => false,
    }
}

fn draw_quan(frame: &mut FrameBuilder, enemy: &Enemy, player: Position, time: f32) -> bool {
    let x = enemy.position.x as f32;
    let y = enemy.position.y as f32;
    let phase = x * 0.1;
    let sway = (time * 8.0 + phase).sin() * 2.6;
    let breathe = (time * 3.0 + phase).sin() * 0.9;
    let axe_sway = 0.75 + (time * 5.0 + phase).sin() * 0.4;

    draw_enemy_shadow_and_elite(frame, enemy, x, y);
    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    canvas.translate(x, y);
    if player.x < enemy.position.x {
        canvas.scale(-1.0, 1.0);
    }

    // Heavy legs and boots.
    canvas.fill_rect([-10.0, 15.0], [8.0, 9.0 + sway], rgb("#2e1c26"));
    canvas.fill_rect([3.0, 15.0], [8.0, 9.0 - sway], rgb("#2e1c26"));
    polygon(
        &mut canvas,
        &[
            [-11.0, 23.0 + sway],
            [-3.0, 23.0 + sway],
            [-4.0, 27.0 + sway],
            [-11.0, 27.0 + sway],
        ],
        "#120a10",
        None,
    );
    polygon(
        &mut canvas,
        &[
            [3.0, 23.0 - sway],
            [11.0, 23.0 - sway],
            [11.0, 27.0 - sway],
            [4.0, 27.0 - sway],
        ],
        "#120a10",
        None,
    );

    // Hunched body, belt, skull buckle and raised mane.
    polygon(
        &mut canvas,
        &[
            [-17.0, -1.0 + breathe],
            [-9.0, -14.0 + breathe],
            [10.0, -13.0 + breathe],
            [18.0, 2.0],
            [13.0, 18.0],
            [-13.0, 18.0],
        ],
        "#8a4655",
        None,
    );
    canvas.fill_rect([-11.0, 5.0], [22.0, 12.0], rgb("#4a2f2a"));
    canvas.fill_rect([-11.0, 9.0], [22.0, 3.0], rgb("#b9a35a"));
    canvas.fill_ellipse([0.0, 10.5], [3.6, 3.6], 0.0, rgb("#e9e2cc"));
    canvas.fill_rect([-1.6, 9.4], [1.2, 1.4], rgb("#1a0a10"));
    canvas.fill_rect([0.6, 9.4], [1.2, 1.4], rgb("#1a0a10"));
    for index in 0..6 {
        let k = index as f32;
        polygon(
            &mut canvas,
            &[
                [-15.0 + k * 5.0, -8.0 + breathe],
                [-13.0 + k * 5.0, -19.0 + breathe - (index % 2) as f32 * 3.0],
                [-10.5 + k * 5.0, -9.0 + breathe],
            ],
            "#1d1118",
            None,
        );
    }

    // Raised arm and the bloodied cleaver.
    canvas.save();
    canvas.translate(11.0, -4.0);
    canvas.rotate(axe_sway * 0.25);
    canvas.stroke_line([0.0, 0.0], [12.0, 6.0], 7.0, rgb("#9b5260"));
    canvas.translate(12.0, 6.0);
    canvas.rotate(axe_sway);
    canvas.fill_rect([-1.5, -3.0], [4.0, 14.0], rgb("#4a2a1c"));
    polygon(
        &mut canvas,
        &[
            [-1.0, -2.0],
            [-1.0, -26.0],
            [9.0, -30.0],
            [15.0, -22.0],
            [11.0, -4.0],
        ],
        "#c9ced1",
        Some("#5d6468"),
    );
    polygon(
        &mut canvas,
        &[[2.0, -8.0], [9.0, -9.0], [8.0, -5.0]],
        "#7a0c1c",
        None,
    );
    polygon(
        &mut canvas,
        &[[0.0, -16.0], [7.0, -18.0], [6.0, -13.0]],
        "#7a0c1c",
        None,
    );
    canvas.restore();

    // Spiked shoulder armor and pointed ears.
    polygon(
        &mut canvas,
        &[
            [2.0, -10.0 + breathe],
            [16.0, -12.0 + breathe],
            [19.0, -6.0 + breathe],
            [10.0, -4.0 + breathe],
        ],
        "#4b4651",
        None,
    );
    for index in 0..3 {
        let k = index as f32;
        polygon(
            &mut canvas,
            &[
                [5.0 + k * 4.0, -10.0 + breathe],
                [6.6 + k * 4.0, -18.0 + breathe],
                [8.2 + k * 4.0, -10.5 + breathe],
            ],
            "#d7d0bd",
            None,
        );
    }
    polygon(
        &mut canvas,
        &[[-1.0, -25.0], [-8.0, -36.0], [6.0, -28.0]],
        "#79414f",
        None,
    );
    polygon(
        &mut canvas,
        &[[17.0, -24.0], [26.0, -34.0], [23.0, -23.0]],
        "#79414f",
        None,
    );

    // Pig head, snout, tusks and expression.
    canvas.fill_ellipse(
        [9.0, -17.0 + breathe * 0.5],
        [11.0, 9.5],
        0.0,
        rgb("#b8606c"),
    );
    canvas.fill_ellipse(
        [18.0, -13.0 + breathe * 0.5],
        [6.8, 5.6],
        0.0,
        rgb("#d98a94"),
    );
    canvas.fill_ellipse(
        [16.5, -14.0 + breathe * 0.5],
        [1.3, 1.8],
        0.0,
        rgb("#2a0a12"),
    );
    canvas.fill_ellipse(
        [20.0, -13.4 + breathe * 0.5],
        [1.3, 1.8],
        0.0,
        rgb("#2a0a12"),
    );
    canvas.fill_ellipse(
        [16.0, -8.5 + breathe * 0.5],
        [7.0, 2.3],
        0.1,
        rgb("#150208"),
    );
    polygon(
        &mut canvas,
        &[[11.0, -10.0 + breathe * 0.5], [13.2, -21.0], [15.4, -10.0]],
        "#f3ecd4",
        None,
    );
    polygon(
        &mut canvas,
        &[[19.0, -9.5 + breathe * 0.5], [22.5, -19.0], [23.4, -9.0]],
        "#f3ecd4",
        None,
    );
    for points in [
        [[13.0, -8.0], [14.4, -3.0], [15.8, -8.0]],
        [[19.0, -8.0], [20.4, -3.5], [21.8, -8.0]],
    ] {
        polygon(&mut canvas, &points, "#f3ecd4", None);
    }
    canvas.stroke_polyline(&[[3.0, -23.0], [11.0, -12.0]], 1.5, rgb("#6a0a1a"));
    canvas.stroke_polyline(&[[5.0, -24.0], [8.0, -19.0]], 1.5, rgb("#6a0a1a"));
    glow_eye(
        &mut canvas,
        [9.0, -19.5 + breathe * 0.5],
        2.8,
        "#ff3a1a",
        0.78,
    );
    glow_eye(
        &mut canvas,
        [16.0, -19.0 + breathe * 0.5],
        2.4,
        "#ff3a1a",
        0.67,
    );
    canvas.stroke_polyline(&[[4.0, -25.0], [12.0, -20.5]], 2.2, rgb("#150208"));
    canvas.stroke_polyline(&[[19.5, -24.0], [13.0, -20.5]], 2.2, rgb("#150208"));
    canvas.restore();
    true
}

fn draw_duy(frame: &mut FrameBuilder, enemy: &Enemy, player: Position, time: f32) -> bool {
    let x = enemy.position.x as f32;
    let y = enemy.position.y as f32;
    let phase = x * 0.1;
    let sway = (time * 5.0 + phase).sin() * 2.0;
    let lunge = (time * 2.6 + phase).sin().max(0.0) * 5.0;
    let pulse = 0.5 + 0.5 * (time * 3.0 + phase).sin();
    let jaw = 0.1 + 0.28 * (time * 2.6 + phase + 0.4).sin().max(0.0);

    draw_enemy_shadow_and_elite(frame, enemy, x, y);
    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    canvas.translate(x, y);
    if player.x < enemy.position.x {
        canvas.scale(-1.0, 1.0);
    }

    // Spiked tail, legs and claws.
    polygon(
        &mut canvas,
        &[[-22.0, 11.0], [-37.0, 15.0], [-23.0, 17.0]],
        "#2f3a24",
        None,
    );
    polygon(
        &mut canvas,
        &[[-30.0, 13.0], [-35.0, 8.0], [-27.0, 12.0]],
        "#d9d0b4",
        None,
    );
    canvas.fill_ellipse([-14.0, 18.0], [6.5, 5.5 + sway * 0.2], 0.0, rgb("#3d4a2e"));
    canvas.fill_ellipse([13.0, 18.0], [6.5, 5.5 - sway * 0.2], 0.0, rgb("#3d4a2e"));
    canvas.fill_ellipse([-5.0, 19.0], [5.0, 4.5], 0.0, rgb("#33402a"));
    for claw_x in [-18.0_f32, -14.0, -10.0] {
        canvas.stroke_line([claw_x, 22.0], [claw_x - 0.8, 25.5], 1.6, rgb("#efe8d0"));
    }
    for claw_x in [9.0_f32, 13.0, 17.0] {
        canvas.stroke_line([claw_x, 22.0], [claw_x + 0.8, 25.5], 1.6, rgb("#efe8d0"));
    }

    // Domed shell with plate seams and hot cracks.
    let mut shell = ellipse_arc_points(
        [-2.0, 6.0],
        [24.0, 17.0],
        std::f32::consts::PI,
        std::f32::consts::TAU,
        32,
    );
    shell.push([-26.0, 6.0]);
    polygon(&mut canvas, &shell, "#242d1c", None);
    canvas.fill_rect([-26.0, 5.0], [48.0, 6.0], rgb("#4a5937"));
    canvas.stroke_polyline(
        &quadratic_points([-14.0, 6.0], [-12.0, -4.0], [-6.0, -9.0], 8),
        1.4,
        rgb("#0e140a"),
    );
    canvas.stroke_line([-2.0, 6.0], [-2.0, -11.0], 1.4, rgb("#0e140a"));
    canvas.stroke_polyline(
        &quadratic_points([10.0, 6.0], [8.0, -4.0], [2.0, -9.0], 8),
        1.4,
        rgb("#0e140a"),
    );
    canvas.stroke_line([-16.0, -3.0], [16.0, -3.0], 1.4, rgb("#0e140a"));

    let crack_color = Rgba::new(1.0, 0.28 + pulse * 0.28, 0.08, 0.95);
    for path in [
        vec![[-12.0, 5.0], [-9.0, -1.0], [-12.0, -5.0], [-7.0, -9.0]],
        vec![[-2.0, 5.0], [1.0, -2.0], [-3.0, -6.0], [0.0, -12.0]],
        vec![[9.0, 5.0], [6.0, -1.0], [10.0, -4.0]],
    ] {
        canvas.stroke_polyline(&path, 1.8, crack_color);
    }
    for index in 0..5 {
        let k = index as f32;
        let spike_x = -18.0 + k * 8.0;
        let u = (spike_x + 2.0) / 24.0;
        let spike_y = 6.0 - 17.0 * (1.0 - u * u).max(0.0).sqrt();
        polygon(
            &mut canvas,
            &[
                [spike_x - 3.4, spike_y + 2.0],
                [spike_x + 0.4 * u, spike_y - 9.0 - (index % 2) as f32 * 2.0],
                [spike_x + 3.4, spike_y + 2.0],
            ],
            "#e3dac0",
            Some("#8a826a"),
        );
    }

    // Flexible neck, hooked beak and snapping jaw.
    canvas.stroke_polyline(
        &quadratic_points(
            [15.0, 7.0],
            [21.0 + lunge * 0.5, 7.0],
            [23.0 + lunge, 1.0],
            9,
        ),
        9.0,
        rgb("#4f6038"),
    );
    canvas.fill_ellipse([27.0 + lunge, 0.0], [8.5, 6.5], 0.0, rgb("#5f7243"));
    polygon(
        &mut canvas,
        &[
            [28.0 + lunge, -3.0],
            [36.0 + lunge, 0.5],
            [28.0 + lunge, 2.5],
        ],
        "#2e3a22",
        None,
    );
    canvas.save();
    canvas.translate(29.0 + lunge, 2.0);
    canvas.rotate(jaw);
    polygon(
        &mut canvas,
        &[[0.0, 0.0], [9.0, 0.5], [0.0, 4.0]],
        "#27321c",
        None,
    );
    for index in 0..3 {
        let k = index as f32;
        polygon(
            &mut canvas,
            &[
                [2.0 + k * 2.8, 0.3],
                [3.6 + k * 2.8, 0.5],
                [2.8 + k * 2.8, -3.2],
            ],
            "#ffffff",
            None,
        );
    }
    canvas.restore();
    for index in 0..3 {
        let k = index as f32;
        polygon(
            &mut canvas,
            &[
                [29.0 + lunge + k * 2.8, 2.6],
                [30.6 + lunge + k * 2.8, 2.6],
                [29.8 + lunge + k * 2.8, 5.8],
            ],
            "#ffffff",
            None,
        );
    }
    polygon(
        &mut canvas,
        &[
            [24.0 + lunge, -6.0],
            [27.0 + lunge, -12.0],
            [29.0 + lunge, -5.0],
        ],
        "#d9d0b4",
        None,
    );
    glow_eye(&mut canvas, [28.5 + lunge, -2.4], 2.8, "#f4ff3a", 0.78);
    canvas.stroke_line(
        [24.0 + lunge, -6.2],
        [32.0 + lunge, -3.8],
        2.0,
        rgb("#0a0f06"),
    );
    canvas.restore();
    true
}

fn draw_tam(frame: &mut FrameBuilder, enemy: &Enemy, player: Position, time: f32) -> bool {
    let x = enemy.position.x as f32;
    let y = enemy.position.y as f32;
    let phase = x * 0.1;
    let wave = (time * 4.0 + phase).sin();
    let wave_two = (time * 5.5 + phase + 1.7).sin();
    let mouth = 0.5 + 0.5 * (time * 6.0 + phase).sin();

    draw_enemy_shadow_and_elite(frame, enemy, x, y);
    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    canvas.translate(x, y);
    if player.x < enemy.position.x {
        canvas.scale(-1.0, 1.0);
    }

    // Acid trail and translucent drips.
    canvas.fill_ellipse(
        [-28.0, 21.0],
        [12.0, 3.0],
        0.0,
        Rgba::new(0.47, 0.92, 0.27, 0.35),
    );
    let drip = (time * 14.0 + phase * 60.0).rem_euclid(14.0);
    canvas.fill_ellipse(
        [-22.0, 22.0 + drip],
        [1.5, 2.4],
        0.0,
        Rgba::new(0.51, 0.94, 0.31, 0.7),
    );
    canvas.fill_ellipse(
        [-30.0, 23.0 + (drip + 7.0).rem_euclid(14.0)],
        [1.2, 2.0],
        0.0,
        Rgba::new(0.51, 0.94, 0.31, 0.7),
    );

    // Slug body, sampled from the source's chain of quadratic segments.
    let mut body = quadratic_points([-30.0, 21.0], [-30.0, 10.0], [-14.0, 10.0], 8);
    body.push([8.0, 7.0]);
    body.extend(
        quadratic_points([8.0, 7.0], [22.0, 2.0], [24.0, -6.0 + wave], 8)
            .into_iter()
            .skip(1),
    );
    body.extend(
        quadratic_points([24.0, -6.0 + wave], [28.0, 4.0], [27.0, 14.0], 8)
            .into_iter()
            .skip(1),
    );
    body.extend(
        quadratic_points([27.0, 14.0], [24.0, 22.0], [6.0, 22.0], 8)
            .into_iter()
            .skip(1),
    );
    polygon(&mut canvas, &body, "#4d5a45", None);
    for index in 0..5 {
        let k = index as f32;
        canvas.stroke_polyline(
            &quadratic_points(
                [-22.0 + k * 8.0, 12.0],
                [-21.0 + k * 8.0, 17.0],
                [-23.0 + k * 8.0, 21.0],
                7,
            ),
            1.4,
            rgb("#32402b"),
        );
    }
    canvas.fill_ellipse([-4.0, 22.0], [26.0, 2.6], 0.0, rgb("#262e22"));
    for index in 0..6 {
        let k = index as f32;
        canvas.fill_ellipse(
            [-20.0 + k * 7.0, 16.0 + (time * 3.0 + k).sin() * 0.6],
            [1.3, 1.3],
            0.0,
            rgb("#9ae06a"),
        );
    }

    // Spiral shell, rings, luminous spiral and bone spikes.
    let shell_center = [-9.0, -3.0];
    canvas.fill_circle(shell_center, 17.0, rgb("#3b2236"));
    canvas.stroke_circle(shell_center, 12.0, 1.6, rgb("#6b3d5c"));
    canvas.stroke_circle(shell_center, 7.5, 1.6, rgb("#6b3d5c"));
    let mut spiral = Vec::new();
    let mut angle = 0.0_f32;
    while angle < 12.5 {
        let radius = 1.5 + angle * 1.2;
        spiral.push([
            shell_center[0] + angle.cos() * radius,
            shell_center[1] + angle.sin() * radius,
        ]);
        angle += 0.3;
    }
    canvas.stroke_polyline(&spiral, 2.0, rgb("#c58bff"));
    canvas.fill_radial_gradient(
        shell_center,
        22.0,
        Rgba::new(0.7, 0.32, 1.0, 0.22),
        Rgba::new(0.7, 0.32, 1.0, 0.0),
    );
    for index in 0..8 {
        let spike_angle =
            -std::f32::consts::PI * 1.05 + index as f32 * (std::f32::consts::PI * 1.05 / 7.0);
        let ux = spike_angle.cos();
        let uy = spike_angle.sin();
        let bx = shell_center[0] + ux * 16.0;
        let by = shell_center[1] + uy * 16.0;
        polygon(
            &mut canvas,
            &[
                [bx - uy * 3.2, by + ux * 3.2],
                [bx + ux * 8.0, by + uy * 8.0],
                [bx + uy * 3.2, by - ux * 3.2],
            ],
            "#e6dcc0",
            Some("#8a806a"),
        );
    }

    // Eye stalks, pale eyeballs and glowing red pupils.
    let left_stalk = quadratic_points(
        [16.0, 0.0],
        [10.0 + wave * 3.0, -14.0],
        [9.0 + wave * 5.0, -26.0],
        9,
    );
    let right_stalk = quadratic_points(
        [22.0, -2.0],
        [28.0 + wave_two * 3.0, -14.0],
        [26.0 + wave_two * 5.0, -25.0],
        9,
    );
    canvas.stroke_polyline(&left_stalk, 3.4, rgb("#4d5a45"));
    canvas.stroke_polyline(&right_stalk, 3.4, rgb("#4d5a45"));
    for eye in [[9.0 + wave * 5.0, -26.0], [26.0 + wave_two * 5.0, -25.0]] {
        canvas.fill_circle(eye, 4.6, rgb("#eadada"));
        glow_eye(&mut canvas, [eye[0] + 1.0, eye[1]], 2.7, "#ff1a2e", 0.78);
        canvas.stroke_line(
            [eye[0] - 4.0, eye[1] - 1.0],
            [eye[0] - 1.5, eye[1]],
            0.8,
            rgb("#c01830"),
        );
        canvas.stroke_line(
            [eye[0] - 3.0, eye[1] + 2.5],
            [eye[0] - 1.0, eye[1] + 1.0],
            0.8,
            rgb("#c01830"),
        );
    }

    // Rotating circular maw and individual teeth.
    canvas.fill_ellipse(
        [24.0, 10.0],
        [6.4 + mouth, 7.4 + mouth],
        0.0,
        rgb("#1c0108"),
    );
    for index in 0..8 {
        let tooth_angle = index as f32 * std::f32::consts::TAU / 8.0 + time * 1.2;
        let ux = tooth_angle.cos();
        let uy = tooth_angle.sin();
        polygon(
            &mut canvas,
            &[
                [
                    24.0 + ux * (6.5 + mouth) - uy * 1.3,
                    10.0 + uy * (7.5 + mouth) + ux * 1.3,
                ],
                [24.0 + ux * 2.0, 10.0 + uy * 2.0],
                [
                    24.0 + ux * (6.5 + mouth) + uy * 1.3,
                    10.0 + uy * (7.5 + mouth) - ux * 1.3,
                ],
            ],
            "#ffffff",
            None,
        );
    }

    let acid_drop = (time * 16.0 + phase * 50.0).rem_euclid(12.0);
    canvas.fill_ellipse(
        [25.0, 16.0 + acid_drop],
        [1.5, 2.4],
        0.0,
        Rgba::new(0.51, 0.94, 0.31, 0.85),
    );
    canvas.restore();
    true
}

fn draw_enemy_shadow_and_elite(frame: &mut FrameBuilder, enemy: &Enemy, x: f32, y: f32) {
    let radius = enemy.radius as f32;
    frame.ellipse(
        [x, y + radius + 7.0],
        [radius, 6.0],
        0.0,
        Rgba::new(0.0, 0.0, 0.0, 0.32),
    );
    if enemy.elite {
        frame.ellipse_outline(
            [x, y],
            [radius + 9.0, radius + 9.0],
            0.0,
            2.0,
            Rgba::new(1.0, 0.83, 0.35, 0.5),
        );
    }
}

fn ellipse_arc_points(
    center: [f32; 2],
    radii: [f32; 2],
    start_angle: f32,
    end_angle: f32,
    steps: usize,
) -> Vec<[f32; 2]> {
    (0..=steps)
        .map(|index| {
            let angle =
                start_angle + (end_angle - start_angle) * index as f32 / steps.max(1) as f32;
            [
                center[0] + angle.cos() * radii[0],
                center[1] + angle.sin() * radii[1],
            ]
        })
        .collect()
}

fn glow_eye(canvas: &mut Canvas2D<'_>, center: [f32; 2], radius: f32, color: &str, slit: f32) {
    canvas.fill_radial_gradient(
        center,
        radius * 2.6,
        rgb(color),
        Rgba::new(rgb(color).r, rgb(color).g, rgb(color).b, 0.0),
    );
    canvas.fill_circle(center, radius, rgb(color));
    canvas.fill_ellipse(
        [center[0] + 0.5, center[1]],
        [slit, radius * 0.85],
        0.0,
        rgb("#12000a"),
    );
}

fn draw_duc(frame: &mut FrameBuilder, enemy: &Enemy, player: Position, game_time: f32) -> bool {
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
    true
}

fn draw_duc_local(canvas: &mut Canvas2D<'_>, time: f32, phase: f32, sway: f32) {
    // Ragged tail feathers.
    polygon(
        canvas,
        &[
            [-9.0, 3.0],
            [-25.0, -5.0],
            [-18.0, 4.0],
            [-28.0, 8.0],
            [-15.0, 11.0],
        ],
        "#3f4a33",
        None,
    );

    canvas.stroke_polyline(&[[-4.0, 12.0], [-5.0, 19.0 + sway]], 3.0, rgb("#5b2f18"));
    canvas.stroke_polyline(&[[5.0, 12.0], [6.0, 19.0 - sway]], 3.0, rgb("#5b2f18"));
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

fn polygon(canvas: &mut Canvas2D<'_>, points: &[[f32; 2]], fill: &str, stroke: Option<&str>) {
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
                inverse * inverse * start[0] + 2.0 * inverse * t * control[0] + t * t * end[0],
                inverse * inverse * start[1] + 2.0 * inverse * t * control[1] + t * t * end[1],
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
        assert!(commands
            .iter()
            .any(|command| matches!(command, DrawCommand::Polygon { .. })));
        assert!(commands
            .iter()
            .any(|command| matches!(command, DrawCommand::Ellipse { .. })));
        assert!(!commands
            .iter()
            .any(|command| matches!(command, DrawCommand::Circle { .. })));
    }

    #[test]
    fn duc_quan_duy_and_tam_profiles_have_distinct_native_art() {
        for kind in [
            EnemyKind::Duc,
            EnemyKind::Quan,
            EnemyKind::Duy,
            EnemyKind::Tam,
        ] {
            let mut enemy = test_enemy();
            enemy.kind = kind;
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            assert!(draw_enemy_art(
                &mut frame,
                &enemy,
                Position { x: 200.0, y: 210.0 },
                1.25
            ));
            let commands = frame.finish().commands;
            assert!(
                commands
                    .iter()
                    .any(|command| matches!(command, DrawCommand::Ellipse { .. })),
                "missing body geometry for {kind:?}"
            );
            assert!(
                commands
                    .iter()
                    .any(|command| matches!(command, DrawCommand::Polygon { .. })),
                "missing procedural polygons for {kind:?}"
            );
        }
    }

    #[test]
    fn boss_and_unported_enemy_kinds_are_left_for_next_migration_stage() {
        for kind in [
            EnemyKind::DinhHanh,
            EnemyKind::TayHung,
            EnemyKind::Nghia,
            EnemyKind::Thanh,
        ] {
            let mut enemy = test_enemy();
            enemy.kind = kind;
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
}
