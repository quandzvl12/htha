//! Temporary renderer adapter used while the WGPU mobile surface is built.
//!
//! Keep Macroquad calls confined to this file. The game itself emits a
//! renderer-neutral Frame so the later WGPU renderer can replace this adapter
//! without rewriting gameplay or its drawing decisions.

use macroquad::prelude::{
    clear_background, draw_circle, draw_circle_lines, draw_rectangle, draw_text, measure_text,
    Color,
};

use super::frame::{DrawCommand, Frame, Rgba, TextAlign};

pub fn draw(frame: &Frame) {
    clear_background(to_macroquad_color(frame.clear_color));

    for command in &frame.commands {
        match command {
            DrawCommand::Rectangle {
                origin,
                size,
                color,
            } => draw_rectangle(
                origin[0],
                origin[1],
                size[0],
                size[1],
                to_macroquad_color(*color),
            ),
            DrawCommand::Circle {
                center,
                radius,
                color,
            } => draw_circle(
                center[0],
                center[1],
                *radius,
                to_macroquad_color(*color),
            ),
            DrawCommand::CircleOutline {
                center,
                radius,
                thickness,
                color,
            } => draw_circle_lines(
                center[0],
                center[1],
                *radius,
                *thickness,
                to_macroquad_color(*color),
            ),
            DrawCommand::Text {
                value,
                position,
                font_size,
                color,
                alignment,
            } => {
                let x = match alignment {
                    TextAlign::Left => position[0],
                    TextAlign::Center => {
                        let measured = measure_text(value, None, font_size.round() as u16, 1.0);
                        position[0] - measured.width * 0.5
                    }
                };
                draw_text(
                    value,
                    x,
                    position[1],
                    *font_size,
                    to_macroquad_color(*color),
                );
            }
        }
    }
}

fn to_macroquad_color(color: Rgba) -> Color {
    Color::new(color.r, color.g, color.b, color.a)
}
