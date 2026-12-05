//! Procedural playable-class artwork migrated from drawPlayer/drawWarrior/drawArcher.

use crate::{
    game::character::ClassId,
    render::{
        canvas::Canvas2D,
        frame::{FrameBuilder, Rgba},
    },
};

/// Draw a source-derived player painter for classes that have been migrated.
/// Returns false while a class is still waiting for its own original art port.
pub fn draw_player_art(
    frame: &mut FrameBuilder,
    class: ClassId,
    position: [f32; 2],
    facing: [f32; 2],
    game_time: f32,
    invulnerable: bool,
) -> bool {
    if !position
        .iter()
        .chain(facing.iter())
        .all(|value| value.is_finite())
        || !game_time.is_finite()
        || !matches!(class, ClassId::Warrior | ClassId::Archer)
    {
        return false;
    }

    let side = facing[0].abs() > 0.65;
    let back = facing[1] < -0.35;
    let walk = (game_time * 13.0).sin() * 2.0;
    let bob = (game_time * 2.6).sin() * 1.4;

    let mut canvas = Canvas2D::new(frame);
    canvas.save();
    canvas.translate(position[0], position[1]);
    if facing[0] < -0.01 {
        canvas.scale(-1.0, 1.0);
    }

    // The original drawPlayer paints this shadow before the class-specific art.
    canvas.fill_ellipse(
        [0.0, 22.0],
        [22.0, 7.0],
        0.0,
        Rgba::new(0.0, 0.0, 0.0, 0.32),
    );

    match class {
        ClassId::Warrior => draw_warrior(&mut canvas, side, back, walk, bob, game_time),
        ClassId::Archer => draw_archer(&mut canvas, side, back, walk, bob, game_time),
        _ => {
            canvas.restore();
            return false;
        }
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
    fn warrior_and_archer_use_original_procedural_geometry() {
        for class in [ClassId::Warrior, ClassId::Archer] {
            let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
            assert!(draw_player_art(
                &mut frame,
                class,
                [180.0, 320.0],
                [1.0, 0.0],
                1.2,
                false,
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
    }

    #[test]
    fn unported_classes_remain_available_for_later_art_migration() {
        let mut frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        assert!(!draw_player_art(
            &mut frame,
            ClassId::Mage,
            [180.0, 320.0],
            [0.0, -1.0],
            1.2,
            false
        ));
        assert!(frame.finish().commands.is_empty());
    }
}
