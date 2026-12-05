//! CPU-side tessellation of renderer-neutral frame commands into WGPU vertices.

use bytemuck::{Pod, Zeroable};

use super::{
    camera::Camera2D,
    frame::{DrawCommand, Frame, Rgba, TextAlign, UvRect},
    font::{FontAtlas, FONT_ATLAS_TEXTURE_KEY},
};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 2],
    pub color: [f32; 4],
    pub uv: [f32; 2],
}

impl Vertex {
    fn new(
        position: [f32; 2],
        color: Rgba,
        uv: [f32; 2],
        camera: Camera2D,
        viewport: [f32; 2],
    ) -> Self {
        let screen = camera.world_to_screen(position);
        let width = viewport[0].max(1.0);
        let height = viewport[1].max(1.0);
        Self {
            position: [
                screen[0] / width * 2.0 - 1.0,
                1.0 - screen[1] / height * 2.0,
            ],
            color: [color.r, color.g, color.b, color.a],
            uv,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeometryBatch {
    /// None selects the renderer's built-in 1x1 white texture.
    pub texture_key: Option<String>,
    pub vertices: Vec<Vertex>,
}

pub fn frame_batches(frame: &Frame, viewport: [f32; 2]) -> Vec<GeometryBatch> {
    frame_batches_with_font(frame, viewport, None)
}

/// Build ordered geometry batches, using a TrueType atlas for text when one is available.
/// The legacy bitmap path remains as a deterministic fallback on systems without a font.
pub fn frame_batches_with_font(
    frame: &Frame,
    viewport: [f32; 2],
    font: Option<&FontAtlas>,
) -> Vec<GeometryBatch> {
    if !frame.camera.is_valid()
        || !viewport
            .iter()
            .all(|value| value.is_finite() && *value > 0.0)
    {
        return Vec::new();
    }

    let mut batches: Vec<GeometryBatch> = Vec::new();

    for command in &frame.commands {
        match command {
            DrawCommand::Rectangle {
                origin,
                size,
                color,
            } if finite_pair(*origin)
                && finite_pair(*size)
                && size[0] > 0.0
                && size[1] > 0.0
                && finite_color(*color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_rectangle(batch, *origin, *size, *color, frame.camera, viewport);
            }
            DrawCommand::Circle {
                center,
                radius,
                color,
            } if finite_pair(*center)
                && radius.is_finite()
                && *radius > 0.0
                && finite_color(*color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_circle(batch, *center, *radius, *color, frame.camera, viewport);
            }
            DrawCommand::CircleOutline {
                center,
                radius,
                thickness,
                color,
            } if finite_pair(*center)
                && radius.is_finite()
                && *radius > 0.0
                && thickness.is_finite()
                && *thickness > 0.0
                && finite_color(*color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_ring(
                    batch,
                    *center,
                    (*radius - thickness * 0.5).max(0.0),
                    *radius + thickness * 0.5,
                    *color,
                    frame.camera,
                    viewport,
                );
            }
            DrawCommand::Sprite {
                texture_key,
                destination,
                uv,
                tint,
            } if destination.iter().all(|value| value.is_finite())
                && destination[2] > 0.0
                && destination[3] > 0.0
                && uv.is_valid()
                && finite_color(*tint) =>
            {
                let batch = batch_for(&mut batches, Some(texture_key));
                push_sprite(batch, *destination, *uv, *tint, frame.camera, viewport);
            }
            DrawCommand::Text {
                value,
                position,
                font_size,
                color,
                alignment,
            } if finite_pair(*position)
                && font_size.is_finite()
                && *font_size > 0.0
                && finite_color(*color)
                && !value.is_empty() =>
            {
                if let Some(font) = font {
                    let batch = batch_for(&mut batches, Some(FONT_ATLAS_TEXTURE_KEY));
                    push_font_text(
                        batch,
                        font,
                        value,
                        *position,
                        *font_size,
                        *color,
                        *alignment,
                        frame.camera,
                        viewport,
                    );
                } else {
                    let batch = batch_for(&mut batches, None);
                    push_text(
                        batch,
                        value,
                        *position,
                        *font_size,
                        *color,
                        *alignment,
                        frame.camera,
                        viewport,
                    );
                }
            }
            _ => {}
        }
    }

    batches.retain(|batch| !batch.vertices.is_empty());
    batches
}

fn finite_pair(values: [f32; 2]) -> bool {
    values.iter().all(|value| value.is_finite())
}

fn finite_color(color: Rgba) -> bool {
    [color.r, color.g, color.b, color.a]
        .iter()
        .all(|value| value.is_finite())
}

fn batch_for<'a>(
    batches: &'a mut Vec<GeometryBatch>,
    texture_key: Option<&str>,
) -> &'a mut Vec<Vertex> {
    let key = texture_key.map(str::to_owned);
    if batches
        .last()
        .map_or(true, |batch| batch.texture_key != key)
    {
        batches.push(GeometryBatch {
            texture_key: key,
            vertices: Vec::new(),
        });
    }
    &mut batches.last_mut().expect("batch was just created").vertices
}

pub fn frame_vertices(frame: &Frame, viewport: [f32; 2]) -> Vec<Vertex> {
    frame_batches(frame, viewport)
        .into_iter()
        .flat_map(|batch| batch.vertices)
        .collect()
}

fn push_rectangle(
    vertices: &mut Vec<Vertex>,
    origin: [f32; 2],
    size: [f32; 2],
    color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    if size[0] <= 0.0 || size[1] <= 0.0 {
        return;
    }

    let left = origin[0];
    let top = origin[1];
    let right = left + size[0];
    let bottom = top + size[1];
    let tl = Vertex::new([left, top], color, [0.5, 0.5], camera, viewport);
    let tr = Vertex::new([right, top], color, [0.5, 0.5], camera, viewport);
    let br = Vertex::new([right, bottom], color, [0.5, 0.5], camera, viewport);
    let bl = Vertex::new([left, bottom], color, [0.5, 0.5], camera, viewport);

    vertices.extend_from_slice(&[tl, tr, br, tl, br, bl]);
}

fn push_sprite(
    vertices: &mut Vec<Vertex>,
    destination: [f32; 4],
    uv: UvRect,
    tint: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    if destination[2] <= 0.0 || destination[3] <= 0.0 || !uv.is_valid() {
        return;
    }

    let x0 = destination[0];
    let y0 = destination[1];
    let x1 = x0 + destination[2];
    let y1 = y0 + destination[3];
    let top_left = Vertex::new([x0, y0], tint, uv.min, camera, viewport);
    let top_right = Vertex::new([x1, y0], tint, [uv.max[0], uv.min[1]], camera, viewport);
    let bottom_right = Vertex::new([x1, y1], tint, uv.max, camera, viewport);
    let bottom_left = Vertex::new([x0, y1], tint, [uv.min[0], uv.max[1]], camera, viewport);
    vertices.extend_from_slice(&[
        top_left,
        top_right,
        bottom_right,
        top_left,
        bottom_right,
        bottom_left,
    ]);
}

fn push_circle(
    vertices: &mut Vec<Vertex>,
    center: [f32; 2],
    radius: f32,
    color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    if radius <= 0.0 {
        return;
    }

    const SEGMENTS: usize = 40;
    let center_vertex = Vertex::new(center, color, [0.5, 0.5], camera, viewport);
    for index in 0..SEGMENTS {
        let a0 = index as f32 * std::f32::consts::TAU / SEGMENTS as f32;
        let a1 = (index + 1) as f32 * std::f32::consts::TAU / SEGMENTS as f32;
        let p0 = [center[0] + a0.cos() * radius, center[1] + a0.sin() * radius];
        let p1 = [center[0] + a1.cos() * radius, center[1] + a1.sin() * radius];
        vertices.push(center_vertex);
        vertices.push(Vertex::new(p0, color, [0.5, 0.5], camera, viewport));
        vertices.push(Vertex::new(p1, color, [0.5, 0.5], camera, viewport));
    }
}

fn push_ring(
    vertices: &mut Vec<Vertex>,
    center: [f32; 2],
    inner_radius: f32,
    outer_radius: f32,
    color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    if outer_radius <= 0.0 || outer_radius <= inner_radius {
        return;
    }

    const SEGMENTS: usize = 40;
    for index in 0..SEGMENTS {
        let a0 = index as f32 * std::f32::consts::TAU / SEGMENTS as f32;
        let a1 = (index + 1) as f32 * std::f32::consts::TAU / SEGMENTS as f32;
        let inner0 = [
            center[0] + a0.cos() * inner_radius,
            center[1] + a0.sin() * inner_radius,
        ];
        let outer0 = [
            center[0] + a0.cos() * outer_radius,
            center[1] + a0.sin() * outer_radius,
        ];
        let inner1 = [
            center[0] + a1.cos() * inner_radius,
            center[1] + a1.sin() * inner_radius,
        ];
        let outer1 = [
            center[0] + a1.cos() * outer_radius,
            center[1] + a1.sin() * outer_radius,
        ];

        let i0 = Vertex::new(inner0, color, [0.5, 0.5], camera, viewport);
        let o0 = Vertex::new(outer0, color, [0.5, 0.5], camera, viewport);
        let i1 = Vertex::new(inner1, color, [0.5, 0.5], camera, viewport);
        let o1 = Vertex::new(outer1, color, [0.5, 0.5], camera, viewport);
        vertices.extend_from_slice(&[i0, o0, o1, i0, o1, i1]);
    }
}

fn push_font_text(
    vertices: &mut Vec<Vertex>,
    font: &FontAtlas,
    value: &str,
    position: [f32; 2],
    font_size: f32,
    color: Rgba,
    alignment: TextAlign,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    for glyph in font.layout_text(value, position, font_size, alignment) {
        push_sprite(
            vertices,
            glyph.destination,
            glyph.uv,
            color,
            camera,
            viewport,
        );
    }
}

fn push_text(
    vertices: &mut Vec<Vertex>,
    value: &str,
    position: [f32; 2],
    font_size: f32,
    color: Rgba,
    alignment: TextAlign,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    if font_size <= 0.0 || value.is_empty() {
        return;
    }

    let scale = font_size / 7.0;
    let advance = scale * 6.0;
    let total_width = advance * value.chars().count() as f32 - scale;
    let start_x = match alignment {
        TextAlign::Left => position[0],
        TextAlign::Center => position[0] - total_width * 0.5,
    };
    let top = position[1] - font_size;

    for (character_index, character) in value.chars().enumerate() {
        let glyph = glyph_rows(character);
        let glyph_x = start_x + character_index as f32 * advance;

        for (row, bits) in glyph.iter().enumerate() {
            for column in 0..5 {
                if bits & (1 << (4 - column)) != 0 {
                    let x = glyph_x + column as f32 * scale;
                    let y = top + row as f32 * scale;
                    push_rectangle(
                        vertices,
                        [x, y],
                        [scale * 0.92, scale * 0.92],
                        color,
                        camera,
                        viewport,
                    );
                }
            }
        }
    }
}

fn glyph_rows(character: char) -> [u8; 7] {
    match character.to_ascii_uppercase() {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [31, 4, 4, 4, 4, 4, 31],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        ':' => [0, 4, 4, 0, 4, 4, 0],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        _ => [0; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{FrameBuilder, UvRect};

    #[test]
    fn non_finite_commands_and_invalid_cameras_are_skipped() {
        let mut builder = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        builder.rectangle([f32::NAN, 0.0], [10.0, 10.0], Rgba::rgb(255, 0, 0));
        builder.circle([20.0, 20.0], f32::INFINITY, Rgba::rgb(0, 255, 0));
        assert!(frame_batches(&builder.finish(), [100.0, 100.0]).is_empty());

        let mut invalid_camera_frame = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        invalid_camera_frame.set_camera(Camera2D::new([0.0, 0.0], [f32::NAN, 1.0], [0.0, 0.0]));
        invalid_camera_frame.rectangle([0.0, 0.0], [10.0, 10.0], Rgba::rgb(255, 255, 255));
        assert!(frame_batches(&invalid_camera_frame.finish(), [100.0, 100.0]).is_empty());
    }

    #[test]
    fn rectangle_produces_two_triangles() {
        let mut builder = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        builder.rectangle([0.0, 0.0], [100.0, 50.0], Rgba::rgb(255, 0, 0));
        let vertices = frame_vertices(&builder.finish(), [100.0, 50.0]);
        assert_eq!(vertices.len(), 6);
        assert_eq!(vertices[0].position, [-1.0, 1.0]);
        assert_eq!(vertices[2].position, [1.0, -1.0]);
        assert_eq!(vertices[0].uv, [0.5, 0.5]);
    }

    #[test]
    fn circle_and_outline_are_tessellated() {
        let mut builder = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        builder.circle([40.0, 40.0], 10.0, Rgba::rgb(255, 255, 255));
        builder.circle_outline([40.0, 40.0], 12.0, 2.0, Rgba::rgb(255, 0, 0));
        let vertices = frame_vertices(&builder.finish(), [100.0, 100.0]);
        assert_eq!(vertices.len(), 40 * 3 + 40 * 6);
    }

    #[test]
    fn sprite_vertices_keep_requested_uv_region() {
        let mut builder = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        let uv = UvRect::new([0.25, 0.5], [0.5, 0.75]);
        builder.sprite(
            "hero",
            [10.0, 20.0, 30.0, 40.0],
            uv,
            Rgba::rgb(255, 255, 255),
        );
        let batches = frame_batches(&builder.finish(), [100.0, 100.0]);
        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].texture_key.as_deref(), Some("hero"));
        assert_eq!(batches[0].vertices.len(), 6);
        assert_eq!(batches[0].vertices[0].uv, [0.25, 0.5]);
        assert_eq!(batches[0].vertices[2].uv, [0.5, 0.75]);
    }

    #[test]
    fn camera_transform_is_applied_before_clip_space_conversion() {
        let mut builder = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        builder.set_camera(Camera2D::new([10.0, 20.0], [2.0, 2.0], [50.0, 50.0]));
        builder.rectangle([10.0, 20.0], [10.0, 10.0], Rgba::rgb(255, 255, 255));
        let vertices = frame_vertices(&builder.finish(), [100.0, 100.0]);
        assert_eq!(vertices[0].position, [0.0, 0.0]);
    }

    #[test]
    fn adjacent_commands_with_the_same_texture_are_batched_together() {
        let mut builder = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        let uv = UvRect::new([0.0, 0.0], [1.0, 1.0]);
        builder.sprite("hero", [0.0, 0.0, 10.0, 10.0], uv, Rgba::rgb(255, 255, 255));
        builder.sprite(
            "hero",
            [10.0, 0.0, 10.0, 10.0],
            uv,
            Rgba::rgb(255, 255, 255),
        );
        builder.rectangle([0.0, 0.0], [5.0, 5.0], Rgba::rgb(255, 0, 0));
        let batches = frame_batches(&builder.finish(), [100.0, 100.0]);
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0].vertices.len(), 12);
        assert_eq!(batches[1].vertices.len(), 6);
    }

    #[test]
    fn text_is_rendered_as_bitmap_glyph_geometry() {
        let mut builder = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        builder.text(
            "HTAH",
            [100.0, 30.0],
            14.0,
            Rgba::rgb(255, 255, 255),
            TextAlign::Left,
        );
        let vertices = frame_vertices(&builder.finish(), [200.0, 100.0]);
        assert!(!vertices.is_empty());
        assert_eq!(vertices.len() % 6, 0);
    }
}
