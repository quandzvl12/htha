//! Procedural artwork for all nine playable classes, ported from the legacy Canvas painters.

use crate::{
    game::character::ClassId,
    render::{
        canvas::Canvas2D,
        frame::{FrameBuilder, Rgba},
    },
};

/// Draw the source-derived procedural painter for a playable class.
/// Returns false for invalid pose/time data or an unhandled class.
pub fn draw_player_art(
    frame: &mut FrameBuilder,
    class: ClassId,
    position: [f32; 2],
    facing: [f32; 2],
    game_time: f32,
    invulnerable: bool,
    damage_flash: bool,
    buff_active: bool,
) -> bool {
    draw_player_art_with_slime_mode(
        frame,
        class,
        position,
        facing,
        game_time,
        invulnerable,
        damage_flash,
        buff_active,
        0,
    )
}

pub fn draw_player_art_with_slime_mode(
    frame: &mut FrameBuilder,
    class: ClassId,
    position: [f32; 2],
    facing: [f32; 2],
    game_time: f32,
    invulnerable: bool,
    damage_flash: bool,
    buff_active: bool,
    slime_mode: u8,
) -> bool {
    if !position
        .iter()
        .chain(facing.iter())
        .all(|value| value.is_finite())
        || !game_time.is_finite()
        || !matches!(
            class,
            ClassId::Warrior
                | ClassId::Archer
                | ClassId::Mage
                | ClassId::Hero
                | ClassId::Summoner
                | ClassId::Goon
                | ClassId::Slime
                | ClassId::Hakaishin
                | ClassId::God
        )
    {
        return false;
    }

    let side = facing[0].abs() > 0.65;
    let back = facing[1] < -0.35;
    let walk = (game_time * 13.0).sin() * 2.0;
    let bob = (game_time * 2.6).sin() * 1.4;

    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    if damage_flash {
        canvas.set_global_alpha(0.5);
    }
    canvas.translate(position[0], position[1]);
    if facing[0] < -0.01 {
        canvas.scale(-1.0, 1.0);
    }

    // drawSlime owns its squash-shaped shadow; human/humanoid classes share drawPlayer's.
    if class != ClassId::Slime {
        canvas.fill_ellipse(
            [0.0, 22.0],
            [22.0, 7.0],
            0.0,
            Rgba::new(0.0, 0.0, 0.0, 0.32),
        );
    }

    match class {
        ClassId::Warrior => draw_warrior(&mut canvas, side, back, walk, bob, game_time),
        ClassId::Archer => draw_archer(&mut canvas, side, back, walk, bob, game_time),
        ClassId::Mage => draw_mage(&mut canvas, side, back, walk, game_time),
        ClassId::Hero => draw_hero(&mut canvas, side, back, walk, game_time),
        ClassId::Summoner => draw_summoner(&mut canvas, side, back, walk, game_time),
        ClassId::Goon => draw_goon(&mut canvas, side, back, walk, game_time),
        ClassId::Slime => draw_slime(&mut canvas, game_time, slime_mode),
        ClassId::Hakaishin => draw_hakaishin(&mut canvas, back, game_time),
        ClassId::God => draw_god(&mut canvas, walk, game_time),
    }

    if invulnerable {
        canvas.stroke_circle(
            [0.0, 0.0],
            29.0 + (game_time * 10.0).sin() * 2.0,
            3.0,
            rgb("#c8eaff"),
        );
    }
    canvas.restore();

    // Legacy drawPlayer keeps the temporary buff timer visible as a pulsing gold ring.
    if buff_active {
        canvas.stroke_circle(
            position,
            33.0 + (game_time * 14.0).sin() * 2.0,
            3.0,
            rgb("#ffe16a"),
        );
    }
    true
}

fn draw_warrior(
    canvas: &mut Canvas2D<'_>,
    side: bool,
    back: bool,
    walk: f32,
    bob: f32,
    game_time: f32,
) {
    canvas.save();
    canvas.translate(0.0, bob);

    // Red split cape.
    polygon(
        canvas,
        &[
            [-15.0, -2.0],
            [-24.0, 21.0],
            [-8.0, 18.0],
            [0.0, 8.0],
            [9.0, 20.0],
            [24.0, 21.0],
            [15.0, -3.0],
        ],
        "#ba3447",
        None,
    );

    // Dark chest plate and steel shoulder guards.
    canvas.fill_rect([-11.0, -1.0], [22.0, 22.0], rgb("#151925"));
    canvas.fill_rect([-15.0, -1.0], [7.0, 13.0], rgb("#323948"));
    canvas.fill_rect([8.0, -1.0], [7.0, 13.0], rgb("#323948"));
    canvas.stroke_line([-13.0, -1.0], [-13.0, 10.0], 1.2, rgb("#677080"));
    canvas.stroke_line([13.0, -1.0], [13.0, 10.0], 1.2, rgb("#677080"));

    // Alternating legs and boots.
    canvas.fill_rect([-11.0, 18.0], [8.0, 10.0 + walk], rgb("#171925"));
    canvas.fill_rect([3.0, 18.0], [8.0, 10.0 - walk], rgb("#171925"));
    canvas.fill_rect([-14.0, 27.0 + walk], [12.0, 4.0], rgb("#0b0d15"));
    canvas.fill_rect([1.0, 27.0 - walk], [13.0, 4.0], rgb("#0b0d15"));

    draw_face(canvas, "#181923", "#cf4857", back, side, game_time);

    // Steel blade with a leather-brown grip, placed according to the facing pose.
    canvas.stroke_line(
        [if side { 10.0 } else { -13.0 }, 4.0],
        [if side { 20.0 } else { -20.0 }, -17.0],
        3.0,
        rgb("#e3e9f0"),
    );
    canvas.stroke_line(
        [if side { 7.0 } else { -10.0 }, 3.0],
        [if side { 17.0 } else { -17.0 }, -19.0],
        2.0,
        rgb("#8a4e34"),
    );
    canvas.stroke_line(
        [if side { 8.0 } else { -11.0 }, 1.0],
        [if side { 13.0 } else { -15.0 }, -8.0],
        0.8,
        rgb("#ffffff"),
    );
    canvas.restore();
}

fn draw_archer(
    canvas: &mut Canvas2D<'_>,
    side: bool,
    back: bool,
    walk: f32,
    bob: f32,
    game_time: f32,
) {
    canvas.save();
    canvas.translate(0.0, bob);

    // Moss-green tunic and cream chest panel.
    polygon(
        canvas,
        &[
            [-14.0, -2.0],
            [-22.0, 20.0],
            [-9.0, 17.0],
            [0.0, 9.0],
            [10.0, 18.0],
            [22.0, 20.0],
            [14.0, -3.0],
        ],
        "#477e58",
        None,
    );
    canvas.fill_rect([-8.0, -1.0], [16.0, 9.0], rgb("#f4f0e5"));
    canvas.fill_rect([-11.0, 9.0], [22.0, 4.0], rgb("#2d513e"));
    canvas.stroke_line([-8.0, 0.0], [8.0, 0.0], 1.0, rgb("#b6d0aa"));

    // Leather arms and stepping boots.
    canvas.fill_rect([-10.0, 13.0], [6.0, 9.0 + walk], rgb("#d6b89e"));
    canvas.fill_rect([4.0, 13.0], [6.0, 9.0 - walk], rgb("#d6b89e"));
    canvas.fill_rect([-12.0, 21.0 + walk], [9.0, 10.0], rgb("#263e36"));
    canvas.fill_rect([3.0, 21.0 - walk], [9.0, 10.0], rgb("#263e36"));
    canvas.stroke_line([-10.0, 15.0], [-11.0, 20.0 + walk], 1.0, rgb("#f3e5cb"));

    draw_face(canvas, "#e6d2b5", "#55ad77", back, side, game_time);

    // Light shoulder pads and a curved wooden bow with its pale string.
    canvas.fill_circle([-9.0, 0.0], 5.0, rgb("#e6d2b5"));
    canvas.fill_circle([9.0, 0.0], 5.0, rgb("#e6d2b5"));
    let bow_x = if side { 14.0 } else { -14.0 };
    canvas.stroke_arc([bow_x, 1.0], 17.0, -1.15, 1.15, 2.0, rgb("#573d3d"));
    canvas.stroke_line([bow_x, -15.0], [bow_x, 17.0], 1.0, rgb("#f6e7ca"));
    canvas.stroke_line([bow_x - 3.0, 0.0], [bow_x + 3.0, 0.0], 0.9, rgb("#9a7958"));
    canvas.restore();
}

fn draw_mage(canvas: &mut Canvas2D<'_>, side: bool, back: bool, walk: f32, game_time: f32) {
    // Port of drawMage(): violet robe, pale chest triangle and pointed hat.
    polygon(
        canvas,
        &[
            [-17.0, -2.0],
            [-24.0, 22.0],
            [-8.0, 18.0],
            [0.0, 9.0],
            [9.0, 19.0],
            [24.0, 22.0],
            [17.0, -3.0],
        ],
        "#4e326d",
        None,
    );
    canvas.fill_polygon(&[[-8.0, -1.0], [0.0, 13.0], [8.0, -1.0]], rgb("#f5eef6"));
    canvas.fill_rect([-8.0, 13.0], [16.0, 8.0], rgb("#35244f"));
    canvas.fill_rect([-11.0, 18.0], [7.0, 10.0 + walk], rgb("#f0c5d4"));
    canvas.fill_rect([4.0, 18.0], [7.0, 10.0 - walk], rgb("#f0c5d4"));
    canvas.fill_rect([-13.0, 27.0 + walk], [10.0, 4.0], rgb("#292238"));
    canvas.fill_rect([3.0, 27.0 - walk], [10.0, 4.0], rgb("#292238"));

    draw_face(canvas, "#7653b1", "#9f70e8", back, side, game_time);

    // Angular violet hat and its small jewel.
    polygon(
        canvas,
        &[[-15.0, -17.0], [15.0, -17.0], [2.0, -34.0], [-5.0, -30.0]],
        "#41265e",
        None,
    );
    canvas.fill_circle([-1.0, -18.0], 2.0, rgb("#b27ad5"));

    // Wooden staff, violet orb and pale inner core.
    let staff_x = if side { 14.0 } else { -14.0 };
    canvas.stroke_line([staff_x, 5.0], [staff_x + 2.0, 29.0], 3.0, rgb("#6b4234"));
    canvas.fill_radial_gradient(
        [staff_x, 3.0],
        10.0,
        Rgba::new(0.73, 0.50, 0.96, 0.42),
        Rgba::new(0.73, 0.50, 0.96, 0.0),
    );
    canvas.fill_circle([staff_x, 3.0], 5.0, rgb("#ba80f4"));
    canvas.fill_circle([staff_x, 3.0], 2.0, rgb("#f1c8ff"));
}

fn draw_hero(canvas: &mut Canvas2D<'_>, side: bool, back: bool, walk: f32, _game_time: f32) {
    // Port of drawHero(): royal-blue armor, gold trim, shield and bright sword.
    polygon(
        canvas,
        &[
            [-14.0, -2.0],
            [-23.0, 22.0],
            [-7.0, 19.0],
            [0.0, 10.0],
            [8.0, 20.0],
            [23.0, 22.0],
            [14.0, -3.0],
        ],
        "#2a5fc4",
        None,
    );
    canvas.fill_rect([-10.0, 17.0], [8.0, 11.0 + walk], rgb("#1e3a78"));
    canvas.fill_rect([2.0, 17.0], [8.0, 11.0 - walk], rgb("#1e3a78"));
    canvas.fill_rect([-12.0, 26.0 + walk], [11.0, 5.0], rgb("#d9a62f"));
    canvas.fill_rect([1.0, 26.0 - walk], [12.0, 5.0], rgb("#d9a62f"));

    canvas.fill_rect([-11.0, -1.0], [22.0, 20.0], rgb("#e2b53f"));
    canvas.fill_rect([-6.0, 1.0], [12.0, 10.0], rgb("#fff1b8"));
    canvas.fill_rect([-1.0, 1.0], [2.0, 10.0], rgb("#b8862a"));
    canvas.fill_rect([-11.0, 13.0], [22.0, 4.0], rgb("#2a5fc4"));
    canvas.fill_rect([-3.0, 13.0], [6.0, 4.0], rgb("#ffe27a"));

    canvas.fill_circle([-13.0, 2.0], 6.0, rgb("#f0c24a"));
    canvas.fill_circle([13.0, 2.0], 6.0, rgb("#f0c24a"));
    canvas.fill_circle([-13.0, 2.0], 2.0, rgb("#b8862a"));
    canvas.fill_circle([13.0, 2.0], 2.0, rgb("#b8862a"));

    draw_face(canvas, "#f2c744", "#2f7bff", back, side, _game_time);

    // Gold circlet and blue central gem.
    canvas.stroke_line([-11.0, -16.0], [11.0, -16.0], 2.0, rgb("#ffe27a"));
    canvas.fill_circle([0.0, -16.0], 2.2, rgb("#58a6ff"));

    // The legacy art shows a shield in front/back poses, but not the side pose.
    if !side {
        polygon(
            canvas,
            &[
                [-23.0, 2.0],
                [-13.0, 2.0],
                [-13.0, 13.0],
                [-18.0, 19.0],
                [-23.0, 13.0],
            ],
            "#3b6fd8",
            Some("#ffe27a"),
        );
        canvas.fill_rect([-19.0, 5.0], [2.0, 9.0], rgb("#ffe27a"));
        canvas.fill_rect([-22.0, 8.0], [8.0, 2.0], rgb("#ffe27a"));
    }

    // Bright blade with a cool halo and gold crossguard.
    let blade_x = if side { 16.0 } else { 15.0 };
    canvas.fill_radial_gradient(
        [blade_x + 3.0, -9.0],
        17.0,
        Rgba::new(0.62, 0.88, 1.0, 0.35),
        Rgba::new(0.62, 0.88, 1.0, 0.0),
    );
    canvas.stroke_line([blade_x, 6.0], [blade_x + 7.0, -24.0], 4.0, rgb("#e8f8ff"));
    canvas.stroke_line(
        [blade_x - 4.0, 5.0],
        [blade_x + 5.0, 7.0],
        3.0,
        rgb("#ffd45c"),
    );
    canvas.stroke_line([blade_x, 6.0], [blade_x - 1.0, 12.0], 3.0, rgb("#7a4a2e"));
}

fn draw_summoner(canvas: &mut Canvas2D<'_>, side: bool, back: bool, walk: f32, game_time: f32) {
    // Source-derived teal robe, wolf ears, fangs and animated cyan spirit relic.
    polygon(
        canvas,
        &[
            [-15.0, -3.0],
            [-22.0, 24.0],
            [-6.0, 20.0],
            [0.0, 12.0],
            [7.0, 21.0],
            [22.0, 24.0],
            [15.0, -3.0],
        ],
        "#1d6b66",
        None,
    );
    polygon(
        canvas,
        &[[-11.0, -1.0], [11.0, -1.0], [14.0, 22.0], [-14.0, 22.0]],
        "#2e9a8f",
        None,
    );
    canvas.fill_rect([-4.0, 0.0], [8.0, 20.0], rgb("#e9f4ee"));
    canvas.fill_rect([-11.0, 11.0], [22.0, 4.0], rgb("#8a5a36"));
    canvas.fill_rect([-2.0, 10.0], [4.0, 6.0], rgb("#ffd45c"));
    canvas.fill_rect([-9.0, 22.0], [7.0, 8.0 + walk], rgb("#5a3b25"));
    canvas.fill_rect([2.0, 22.0], [7.0, 8.0 - walk], rgb("#5a3b25"));

    draw_face(canvas, "#dfe9f2", "#37d1c0", back, side, game_time);

    // Wolf ears, including their rose-colored inner triangles.
    polygon(
        canvas,
        &[[-12.0, -18.0], [-8.0, -31.0], [-3.0, -20.0]],
        "#9aa7b5",
        None,
    );
    polygon(
        canvas,
        &[[12.0, -18.0], [8.0, -31.0], [3.0, -20.0]],
        "#9aa7b5",
        None,
    );
    polygon(
        canvas,
        &[[-9.0, -20.0], [-8.0, -27.0], [-5.0, -21.0]],
        "#f3b4b4",
        None,
    );
    polygon(
        canvas,
        &[[9.0, -20.0], [8.0, -27.0], [5.0, -21.0]],
        "#f3b4b4",
        None,
    );

    // Three small fangs are visible in the front pose.
    if !back {
        for index in -1_i32..=1_i32 {
            let x = index as f32 * 4.0;
            polygon(
                canvas,
                &[
                    [x - 1.5, 0.0],
                    [x + 1.5, 0.0],
                    [x, 5.0 - index.abs() as f32],
                ],
                "#fff4d6",
                None,
            );
        }
    }

    // Floating spirit relic on the flank. Its bob and orbiting sparks follow game time.
    let bob = (game_time * 3.0).sin() * 3.0;
    let relic_x = if side { 17.0 } else { -17.0 };
    canvas.save();
    canvas.set_global_alpha(1.0);
    canvas.fill_rect([relic_x - 7.0, -9.0 + bob], [14.0, 17.0], rgb("#6a3f2a"));
    canvas.fill_rect([relic_x - 5.0, -7.0 + bob], [10.0, 13.0], rgb("#2a7f78"));
    canvas.fill_radial_gradient(
        [relic_x, -1.0 + bob],
        12.0,
        Rgba::new(0.62, 1.0, 0.91, 0.64),
        Rgba::new(0.36, 0.96, 0.86, 0.0),
    );
    canvas.fill_circle([relic_x, -1.0 + bob], 3.0, rgb("#9ff7ea"));
    canvas.restore();
    for index in 0..3 {
        let angle = game_time * 2.0 + index as f32 * 2.1;
        canvas.fill_circle(
            [relic_x + angle.cos() * 11.0, -1.0 + bob + angle.sin() * 7.0],
            1.6,
            rgb("#9ff7ea"),
        );
    }
}

fn draw_goon(canvas: &mut Canvas2D<'_>, side: bool, back: bool, walk: f32, game_time: f32) {
    // The original character has a soft white halo around its clean white outfit.
    canvas.save();
    canvas.multiply_global_alpha(0.25);
    canvas.fill_ellipse([0.0, 6.0], [26.0, 28.0], 0.0, Rgba::rgb(255, 255, 255));
    canvas.restore();

    canvas.fill_rect([-10.0, 17.0], [8.0, 11.0 + walk], rgb("#cfd3dc"));
    canvas.fill_rect([2.0, 17.0], [8.0, 11.0 - walk], rgb("#cfd3dc"));
    canvas.fill_rect([-12.0, 27.0 + walk], [11.0, 5.0], rgb("#15171f"));
    canvas.fill_rect([1.0, 27.0 - walk], [12.0, 5.0], rgb("#15171f"));
    canvas.fill_rect([-11.0, -2.0], [22.0, 22.0], rgb("#f6f7fb"));
    canvas.fill_rect([-11.0, 14.0], [22.0, 3.0], rgb("#15171f"));

    if !back {
        let mut star = Vec::with_capacity(10);
        for index in 0..10 {
            let angle = -std::f32::consts::FRAC_PI_2 + index as f32 * std::f32::consts::PI / 5.0;
            let radius = if index % 2 == 0 { 5.0 } else { 2.2 };
            star.push([angle.cos() * radius, 6.0 + angle.sin() * radius]);
        }
        canvas.fill_polygon(&star, rgb("#ffd45c"));
    }

    let sway = (game_time * 13.0).sin() * 1.5;
    canvas.fill_rect([-18.0, 0.0], [7.0, 13.0], rgb("#f6f7fb"));
    canvas.fill_rect([11.0, 0.0], [7.0, 13.0], rgb("#f6f7fb"));

    // Bright white hands and gold wrist bands.
    canvas.fill_radial_gradient(
        [-14.5, 16.0 + sway],
        9.0,
        Rgba::new(1.0, 1.0, 1.0, 0.5),
        Rgba::new(1.0, 1.0, 1.0, 0.0),
    );
    canvas.fill_radial_gradient(
        [14.5, 16.0 - sway],
        9.0,
        Rgba::new(1.0, 1.0, 1.0, 0.5),
        Rgba::new(1.0, 1.0, 1.0, 0.0),
    );
    canvas.fill_circle([-14.5, 16.0 + sway], 5.0, rgb("#ffd2b8"));
    canvas.fill_circle([14.5, 16.0 - sway], 5.0, rgb("#ffd2b8"));
    canvas.fill_rect([-19.0, 12.0 + sway], [9.0, 3.0], rgb("#ffd45c"));
    canvas.fill_rect([10.0, 12.0 - sway], [9.0, 3.0], rgb("#ffd45c"));

    draw_face(canvas, "#f7f7f7", "#ffcf3a", back, side, game_time);
    if !back {
        canvas.fill_rect([-10.0, -18.0], [20.0, 3.0], rgb("#15171f"));
    }
}

fn draw_slime(canvas: &mut Canvas2D<'_>, game_time: f32, mode: u8) {
    // Source-derived base slime: green, cyan Predator, or pink Beelzebuth.
    let (body_color, highlight_color, drip_color) = match mode {
        1 => ("#4aa8cc", "#6ddfff", "#6ddfff"),
        2 => ("#cc4a88", "#ff6daa", "#ff6daa"),
        _ => ("#4acc6a", "#6dff8a", "#4acc6a"),
    };
    let phase = game_time * 2.8;
    let bob = phase.sin() * 2.5;
    let squash = phase.sin().abs() * 0.18;
    let horizontal = 1.0 + squash;
    let vertical = 1.0 - squash;

    canvas.save();
    canvas.fill_ellipse(
        [0.0, 22.0],
        [22.0 * horizontal, 7.0 * (1.0 - squash * 0.4)],
        0.0,
        Rgba::new(0.0, 0.0, 0.0, 0.32),
    );
    canvas.fill_ellipse(
        [0.0, bob],
        [18.0 * horizontal, 20.0 * vertical],
        0.0,
        rgb(body_color),
    );
    canvas.fill_ellipse(
        [0.0, -2.0 + bob],
        [16.0 * horizontal, 17.0 * vertical],
        0.0,
        rgb(highlight_color),
    );

    // White eyes, dark pupils and a wet highlight.
    for eye_x in [-5.0_f32, 5.0] {
        canvas.fill_ellipse([eye_x, -6.0 + bob], [3.5, 4.5], 0.0, rgb("#ffffff"));
        canvas.fill_ellipse([eye_x, -6.0 + bob], [2.0, 3.0], 0.0, rgb("#1a0a2a"));
    }
    canvas.fill_circle([-7.0, -10.0 + bob], 2.5, Rgba::new(1.0, 1.0, 1.0, 0.55));

    // Four short lower tentacles ripple independently as the slime moves.
    for index in 0..4 {
        let angle = std::f32::consts::PI + index as f32 * (std::f32::consts::PI / 3.0) - 0.5;
        let radius = 14.0 * horizontal;
        let x = angle.cos() * radius;
        let y = 18.0 + angle.sin() * 6.0 + bob;
        let drip = (game_time * 3.0 + index as f32).sin() * 1.5;
        canvas.fill_ellipse(
            [x, y],
            [3.5, 5.0 + drip],
            0.3,
            color_for_slime_drip(drip_color),
        );
    }
    canvas.restore();
}

fn color_for_slime_drip(hex: &str) -> Rgba {
    match hex {
        "#6ddfff" => Rgba::new(0.43, 0.87, 1.0, 0.88),
        "#ff6daa" => Rgba::new(1.0, 0.42, 0.67, 0.88),
        _ => Rgba::new(0.29, 0.80, 0.42, 0.88),
    }
}

fn draw_hakaishin(canvas: &mut Canvas2D<'_>, back: bool, game_time: f32) {
    let bob = (game_time * 2.6).sin() * 1.4;
    let step = (game_time * 13.0).sin() * 2.0;

    // Purple aura behind the fighter and a long flexible tail.
    canvas.fill_radial_gradient(
        [0.0, -4.0],
        44.0,
        Rgba::new(0.65, 0.26, 0.87, 0.30 + 0.12 * (game_time * 5.0).sin()),
        Rgba::new(0.65, 0.26, 0.87, 0.0),
    );
    let tail = (0..=8)
        .map(|index| {
            let t = index as f32 / 8.0;
            let inverse = 1.0 - t;
            let start = [-10.0, 10.0];
            let control_a = [-31.0, 20.0 + (game_time * 3.0).sin() * 4.0];
            let control_b = [-28.0, 31.0 + (game_time * 2.0).sin() * 3.0];
            let end = [-16.0, 28.0 + (game_time * 2.0).sin() * 3.0];
            [
                inverse.powi(3) * start[0]
                    + 3.0 * inverse.powi(2) * t * control_a[0]
                    + 3.0 * inverse * t.powi(2) * control_b[0]
                    + t.powi(3) * end[0],
                inverse.powi(3) * start[1]
                    + 3.0 * inverse.powi(2) * t * control_a[1]
                    + 3.0 * inverse * t.powi(2) * control_b[1]
                    + t.powi(3) * end[1],
            ]
        })
        .collect::<Vec<_>>();
    canvas.stroke_polyline(&tail, 3.3, rgb("#8f42b8"));

    // Blue split robe and heavy dark-blue / brown boots.
    polygon(
        canvas,
        &[
            [-12.0, 4.0 + bob],
            [-18.0, 22.0 + step * 0.4],
            [-8.0, 28.0 + step * 0.4],
            [-1.0, 15.0 + bob],
            [4.0, 28.0 - step * 0.4],
            [16.0, 23.0 - step * 0.4],
            [11.0, 3.0 + bob],
        ],
        "#1577bd",
        None,
    );
    canvas.fill_rect([-16.0, 24.0 + step * 0.4], [10.0, 5.0], rgb("#0b3b69"));
    canvas.fill_rect([4.0, 24.0 - step * 0.4], [11.0, 5.0], rgb("#0b3b69"));
    canvas.fill_rect([-16.0, 28.0 + step * 0.4], [12.0, 4.0], rgb("#8c542e"));
    canvas.fill_rect([3.0, 28.0 - step * 0.4], [13.0, 4.0], rgb("#8c542e"));

    // Purple shoulders, high crest and pale inner horn markings.
    polygon(
        canvas,
        &[
            [-13.0, -10.0 + bob],
            [-21.0, 1.0 + bob],
            [-13.0, 8.0 + bob],
            [-8.0, bob],
        ],
        "#8c4cc3",
        None,
    );
    polygon(
        canvas,
        &[
            [13.0, -10.0 + bob],
            [21.0, 1.0 + bob],
            [13.0, 8.0 + bob],
            [8.0, bob],
        ],
        "#8c4cc3",
        None,
    );
    polygon(
        canvas,
        &[
            [-10.0, -12.0 + bob],
            [-17.0, -52.0 + bob],
            [-4.0, -39.0 + bob],
            [0.0, -42.0 + bob],
            [4.0, -39.0 + bob],
            [17.0, -52.0 + bob],
            [10.0, -12.0 + bob],
        ],
        "#7f40b4",
        None,
    );
    polygon(
        canvas,
        &[
            [-12.0, -45.0 + bob],
            [-7.0, -26.0 + bob],
            [-4.0, -39.0 + bob],
        ],
        "#ad70d4",
        None,
    );
    polygon(
        canvas,
        &[[12.0, -45.0 + bob], [7.0, -26.0 + bob], [4.0, -39.0 + bob]],
        "#ad70d4",
        None,
    );

    // Purple face with gold eyes and the dark central robe panel.
    canvas.fill_ellipse([0.0, -17.0 + bob], [12.0, 15.0], 0.0, rgb("#8a4abf"));
    canvas.fill_ellipse([0.0, -8.0 + bob], [8.0, 5.0], 0.0, rgb("#a66bd0"));
    if !back {
        for eye_x in [-5.0_f32, 5.0] {
            canvas.fill_ellipse([eye_x, -18.0 + bob], [2.4, 3.0], 0.0, rgb("#f4d45a"));
            canvas.fill_rect([eye_x - 0.6, -18.0 + bob], [1.2, 3.0], rgb("#351643"));
        }
        canvas.stroke_line([-3.0, -10.0 + bob], [0.0, -8.0 + bob], 1.4, rgb("#53215d"));
        canvas.stroke_line([0.0, -8.0 + bob], [3.0, -10.0 + bob], 1.4, rgb("#53215d"));
    }
    polygon(
        canvas,
        &[[-9.0, -4.0 + bob], [0.0, 13.0 + bob], [9.0, -4.0 + bob]],
        "#151a29",
        None,
    );
    polygon(
        canvas,
        &[
            [-13.0, -7.0 + bob],
            [0.0, 6.0 + bob],
            [13.0, -7.0 + bob],
            [9.0, 3.0 + bob],
            [0.0, 11.0 + bob],
            [-9.0, 3.0 + bob],
        ],
        "#1787c8",
        None,
    );
    canvas.stroke_polyline(
        &[[-14.0, -7.0 + bob], [0.0, 9.0 + bob], [14.0, -7.0 + bob]],
        2.0,
        rgb("#e9c65a"),
    );

    // Gold chest clasp and paired trim plates.
    canvas.fill_rect([-3.0, 10.0 + bob], [6.0, 3.0], rgb("#e5c453"));
    canvas.fill_rect([-1.5, 10.5 + bob], [3.0, 2.0], rgb("#d72f42"));
    canvas.fill_rect([-18.0, 1.0 + bob], [7.0, 3.0], rgb("#e7c754"));
    canvas.fill_rect([11.0, 1.0 + bob], [7.0, 3.0], rgb("#e7c754"));
    canvas.fill_rect([-15.0, 7.0 + bob], [5.0, 2.0], rgb("#e7c754"));
    canvas.fill_rect([10.0, 7.0 + bob], [5.0, 2.0], rgb("#e7c754"));
}

fn draw_god(canvas: &mut Canvas2D<'_>, walk: f32, game_time: f32) {
    let pulse = 0.5 + 0.5 * (game_time * 3.0).sin();
    let spin = game_time * 0.65;
    let reverse_spin = -game_time * 0.52;
    let bob = (game_time * 2.1).sin() * 2.0;

    // Three additive-style cosmic halos, each with its own falloff and opacity.
    for index in 0..3 {
        let radius = 38.0 + index as f32 * 14.0;
        let alpha = (0.18 - index as f32 * 0.04) * pulse;
        canvas.fill_radial_gradient(
            [0.0, bob],
            radius,
            Rgba::new(0.53, 0.13, 1.0, alpha),
            Rgba::new(0.53, 0.13, 1.0, 0.0),
        );
    }

    // Two broad cosmic wings with four feather strokes apiece.
    for side in [-1.0_f32, 1.0] {
        let wing_wave = (game_time * 2.0).sin() * 6.0;
        let wing_color = if side > 0.0 { "#5510b0" } else { "#4418a0" };
        canvas.fill_polygon(
            &[
                [0.0, -4.0 + bob],
                [side * 24.0, -22.0 + bob],
                [side * 42.0, -30.0 + bob + wing_wave * 0.6],
                [side * 62.0, -48.0 + bob + wing_wave],
                [side * 53.0, -20.0 + bob],
                [side * 24.0, 10.0 + bob],
            ],
            rgb(wing_color),
        );
        for feather in 0..4 {
            let index = feather as f32;
            let alpha = (1.0 - index * 0.2) * (0.4 + 0.2 * pulse);
            let x = side * (18.0 + index * 10.0);
            let y = -10.0 - index * 8.0 + bob + (game_time * 2.0 + index).sin() * 0.3 * side;
            let points = [
                [x, y],
                [x + side * 14.0, y - 14.0],
                [x + side * 22.0, y - 8.0],
            ];
            canvas.stroke_polyline(
                &points,
                1.5,
                if side > 0.0 {
                    Rgba::new(0.56, 0.19, 1.0, alpha)
                } else {
                    Rgba::new(0.44, 0.19, 0.80, alpha)
                },
            );
        }
    }

    // Dark robe, with a translucent violet inner panel and moving stardust.
    polygon(
        canvas,
        &[
            [-14.0, -2.0 + bob],
            [-20.0, 22.0 + walk * 0.4],
            [-8.0, 19.0 + walk * 0.3],
            [0.0, 10.0 + bob],
            [9.0, 20.0 + walk * 0.3],
            [20.0, 22.0 - walk * 0.4],
            [14.0, -2.0 + bob],
        ],
        "#0d0025",
        None,
    );
    canvas.fill_polygon(
        &[
            [-8.0, -2.0 + bob],
            [8.0, -2.0 + bob],
            [11.0, 22.0 + walk * 0.3],
            [-11.0, 22.0 - walk * 0.3],
        ],
        Rgba::new(0.80, 0.53, 1.0, 0.15),
    );
    for index in 0..9 {
        let j = index as f32;
        let x = (j * 1.4 + game_time * 0.7).sin() * 5.5;
        let y = (j * 1.1 + game_time * 0.5).cos() * 4.5 + 8.0 + bob;
        let alpha = (0.55 + 0.35 * (game_time * 2.0 + j).sin()).clamp(0.0, 1.0);
        let radius = 0.9 + (index % 2) as f32 * 0.5;
        let star_color = match index % 3 {
            0 => Rgba::new(0.80, 0.53, 1.0, alpha),
            1 => Rgba::new(0.53, 0.27, 0.93, alpha),
            _ => Rgba::new(1.0, 1.0, 1.0, alpha * 0.72),
        };
        canvas.fill_circle([x, y], radius, star_color);
    }

    // Three rotating orbital rings around the torso.
    canvas.save();
    canvas.translate(0.0, -6.0 + bob);
    canvas.save();
    canvas.rotate(spin);
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [24.0, 6.0],
        0.0,
        2.2,
        Rgba::new(0.44, 0.25, 0.88, 0.75),
    );
    canvas.restore();
    canvas.save();
    canvas.rotate(reverse_spin);
    canvas.stroke_ellipse(
        [0.0, 0.0],
        [20.0, 5.0],
        0.4,
        1.6,
        Rgba::new(0.63, 0.38, 1.0, 0.55),
    );
    canvas.restore();
    canvas.save();
    canvas.rotate(spin * 0.6);
    for segment in 0..10 {
        let start = segment as f32 * std::f32::consts::TAU / 10.0 + 0.08;
        canvas.stroke_arc(
            [0.0, 0.0],
            27.0,
            start,
            start + 0.22,
            1.0,
            Rgba::new(1.0, 1.0, 1.0, 0.3 + 0.2 * pulse),
        );
    }
    canvas.restore();
    canvas.restore();

    // Dark divine head, bright eyes and white-hot centers.
    canvas.fill_ellipse([0.0, -14.0 + bob], [11.5, 11.5], 0.0, rgb("#08001a"));
    for eye_x in [-4.0_f32, 4.0] {
        canvas.fill_radial_gradient(
            [eye_x, -14.0 + bob],
            8.0,
            Rgba::new(0.80, 0.27, 1.0, 0.52),
            Rgba::new(0.80, 0.27, 1.0, 0.0),
        );
        canvas.fill_circle([eye_x, -14.0 + bob], 2.6, rgb("#cc44ff"));
        canvas.fill_circle([eye_x + 0.4, -14.3 + bob], 1.0, rgb("#ffffff"));
    }

    // Five floating crown gems, pulsing in gold and rose.
    for index in 0..5 {
        let k = index as f32;
        let angle = -std::f32::consts::FRAC_PI_2 + k * std::f32::consts::TAU / 5.0;
        let radius = 3.0 + ((game_time * 3.0 + k).sin()).abs() * 2.0;
        let gem_x = angle.cos() * 9.0;
        let gem_y = -24.0 + bob + angle.sin() * 3.5;
        let gem_color = if index % 2 == 0 {
            rgb("#ffd45c")
        } else {
            rgb("#ff88cc")
        };
        canvas.fill_radial_gradient(
            [gem_x, gem_y],
            radius * 2.4,
            Rgba::new(gem_color.r, gem_color.g, gem_color.b, 0.3),
            Rgba::new(gem_color.r, gem_color.g, gem_color.b, 0.0),
        );
        canvas.fill_circle([gem_x, gem_y], radius * 0.7, gem_color);
    }

    // Rear rotating halo, broken into dashes like the original setLineDash ring.
    canvas.save();
    canvas.translate(0.0, -6.0 + bob);
    canvas.rotate(spin * 0.5);
    for segment in 0..12 {
        let start = segment as f32 * std::f32::consts::TAU / 12.0;
        canvas.stroke_arc(
            [0.0, 0.0],
            33.0,
            start,
            start + 0.28,
            2.5,
            Rgba::new(0.33, 0.13, 0.80, 0.28 + 0.18 * pulse),
        );
    }
    canvas.restore();
}

fn draw_face(
    canvas: &mut Canvas2D<'_>,
    hair: &str,
    eye: &str,
    back: bool,
    side: bool,
    game_time: f32,
) {
    canvas.fill_ellipse(
        [if side { 0.0 } else { -1.0 }, -10.0],
        [10.0, 11.0],
        0.0,
        rgb("#ffd2b8"),
    );
    if back {
        canvas.fill_ellipse([0.0, -13.0], [12.0, 12.0], 0.0, rgb(hair));
        canvas.fill_rect([-11.0, -14.0], [22.0, 13.0], rgb(hair));
        return;
    }

    canvas.fill_ellipse([0.0, -14.0], [12.0, 12.0], 0.0, rgb(hair));
    polygon(
        canvas,
        &[
            [-11.0, -14.0],
            [-6.0, -24.0],
            [-2.0, -16.0],
            [3.0, -25.0],
            [7.0, -15.0],
            [12.0, -18.0],
            [9.0, -5.0],
            [-10.0, -5.0],
        ],
        hair,
        None,
    );

    let blink = (game_time * 1.7).sin() > 0.96;
    if !blink {
        canvas.fill_ellipse(
            [if side { 2.0 } else { -4.0 }, -10.0],
            [2.0, 3.0],
            0.0,
            rgb(eye),
        );
        if !side {
            canvas.fill_ellipse([5.0, -10.0], [2.0, 3.0], 0.0, rgb(eye));
        }
    } else {
        canvas.stroke_line([-7.0, -10.0], [-2.0, -10.0], 1.5, rgb(eye));
        canvas.stroke_line([3.0, -10.0], [8.0, -10.0], 1.5, rgb(eye));
    }
    canvas.stroke_arc(
        [1.0, -5.0],
        3.0,
        0.15,
        std::f32::consts::PI - 0.15,
        1.0,
        rgb("#aa5961"),
    );
}

fn polygon(canvas: &mut Canvas2D<'_>, points: &[[f32; 2]], fill: &str, stroke: Option<&str>) {
    canvas.fill_polygon(points, rgb(fill));
    if let Some(stroke) = stroke {
        canvas.stroke_polygon(points, 1.0, rgb(stroke));
    }
}

fn rgb(hex: &str) -> Rgba {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() != 6 {
        return Rgba::rgb(255, 255, 255);
    }
    let channel = |index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap_or(255);
    Rgba::rgb(channel(0), channel(2), channel(4))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::frame::DrawCommand;

    #[test]
    fn all_nine_playable_classes_have_source_derived_procedural_painters() {
        for class in [
            ClassId::Warrior,
            ClassId::Archer,
            ClassId::Mage,
            ClassId::Hero,
            ClassId::Summoner,
            ClassId::Goon,
            ClassId::Slime,
            ClassId::Hakaishin,
            ClassId::God,
        ] {
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            assert!(draw_player_art(
                &mut frame,
                class,
                [180.0, 320.0],
                [1.0, 0.0],
                1.2,
                false,
                false,
                false,
            ));
            let commands = frame.finish().commands;
            if class == ClassId::Slime {
                assert!(commands
                    .iter()
                    .any(|command| matches!(command, DrawCommand::Ellipse { .. })));
            } else {
                assert!(commands
                    .iter()
                    .any(|command| matches!(command, DrawCommand::Polygon { .. })));
                assert!(commands
                    .iter()
                    .any(|command| matches!(command, DrawCommand::Ellipse { .. })));
            }
            assert!(!commands
                .iter()
                .any(|command| matches!(command, DrawCommand::Circle { .. })));
        }
    }

    #[test]
    fn god_player_art_rejects_non_finite_pose_without_emitting_geometry() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        assert!(!draw_player_art(
            &mut frame,
            ClassId::God,
            [f32::NAN, 320.0],
            [0.0, -1.0],
            1.2,
            false,
            false,
            false
        ));
        assert!(frame.finish().commands.is_empty());
    }
}
