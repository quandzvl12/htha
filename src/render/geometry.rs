//! CPU-side tessellation of renderer-neutral frame commands into WGPU vertices.

use bytemuck::{Pod, Zeroable};

use super::{
    camera::Camera2D,
    font::{FontAtlas, FONT_ATLAS_TEXTURE_KEY},
    frame::{DrawCommand, Frame, Rgba, TextAlign, UvRect},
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
            DrawCommand::Ellipse {
                center,
                radii,
                rotation,
                color,
            } if finite_pair(*center)
                && radii.iter().all(|value| value.is_finite() && *value > 0.0)
                && rotation.is_finite()
                && finite_color(*color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_ellipse(
                    batch,
                    *center,
                    *radii,
                    *rotation,
                    *color,
                    frame.camera,
                    viewport,
                );
            }
            DrawCommand::EllipseOutline {
                center,
                radii,
                rotation,
                thickness,
                color,
            } if finite_pair(*center)
                && radii.iter().all(|value| value.is_finite() && *value > 0.0)
                && rotation.is_finite()
                && thickness.is_finite()
                && *thickness > 0.0
                && finite_color(*color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_ellipse_outline(
                    batch,
                    *center,
                    *radii,
                    *rotation,
                    *thickness,
                    *color,
                    frame.camera,
                    viewport,
                );
            }
            DrawCommand::Line {
                start,
                end,
                thickness,
                color,
            } if finite_pair(*start)
                && finite_pair(*end)
                && thickness.is_finite()
                && *thickness > 0.0
                && finite_color(*color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_line_segment(
                    batch,
                    *start,
                    *end,
                    *thickness,
                    *color,
                    frame.camera,
                    viewport,
                );
            }
            DrawCommand::Polyline {
                points,
                thickness,
                color,
            } if points.len() >= 2
                && points.iter().all(|point| finite_pair(*point))
                && thickness.is_finite()
                && *thickness > 0.0
                && finite_color(*color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_polyline(batch, points, *thickness, *color, frame.camera, viewport);
            }
            DrawCommand::Polygon {
                points,
                fill,
                stroke,
                stroke_width,
            } if points.len() >= 3
                && points.iter().all(|point| finite_pair(*point))
                && fill.map_or(true, finite_color)
                && stroke.map_or(true, finite_color)
                && (stroke.is_none() || (stroke_width.is_finite() && *stroke_width > 0.0))
                && (fill.is_some() || stroke.is_some()) =>
            {
                let batch = batch_for(&mut batches, None);
                push_polygon(
                    batch,
                    points,
                    *fill,
                    *stroke,
                    *stroke_width,
                    frame.camera,
                    viewport,
                );
            }
            DrawCommand::RoundedRectangle {
                origin,
                size,
                radius,
                color,
            } if finite_pair(*origin)
                && finite_pair(*size)
                && size[0] > 0.0
                && size[1] > 0.0
                && radius.is_finite()
                && *radius >= 0.0
                && finite_color(*color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_rounded_rectangle(
                    batch,
                    *origin,
                    *size,
                    *radius,
                    *color,
                    frame.camera,
                    viewport,
                );
            }
            DrawCommand::LinearGradientRect {
                origin,
                size,
                start,
                end,
                start_color,
                end_color,
            } if finite_pair(*origin)
                && finite_pair(*size)
                && size[0] > 0.0
                && size[1] > 0.0
                && finite_pair(*start)
                && finite_pair(*end)
                && finite_color(*start_color)
                && finite_color(*end_color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_linear_gradient_rect(
                    batch,
                    *origin,
                    *size,
                    *start,
                    *end,
                    *start_color,
                    *end_color,
                    frame.camera,
                    viewport,
                );
            }
            DrawCommand::RadialGradient {
                center,
                radius,
                inner_color,
                outer_color,
            } if finite_pair(*center)
                && radius.is_finite()
                && *radius > 0.0
                && finite_color(*inner_color)
                && finite_color(*outer_color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_radial_gradient(
                    batch,
                    *center,
                    *radius,
                    *inner_color,
                    *outer_color,
                    frame.camera,
                    viewport,
                );
            }
            DrawCommand::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                thickness,
                color,
            } if finite_pair(*center)
                && radius.is_finite()
                && *radius > 0.0
                && start_angle.is_finite()
                && end_angle.is_finite()
                && thickness.is_finite()
                && *thickness > 0.0
                && finite_color(*color) =>
            {
                let batch = batch_for(&mut batches, None);
                push_arc(
                    batch,
                    *center,
                    *radius,
                    *start_angle,
                    *end_angle,
                    *thickness,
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

const CURVE_SEGMENTS: usize = 48;

fn ellipse_point(center: [f32; 2], radii: [f32; 2], rotation: f32, angle: f32) -> [f32; 2] {
    let local_x = angle.cos() * radii[0];
    let local_y = angle.sin() * radii[1];
    let (sin_rotation, cos_rotation) = rotation.sin_cos();
    [
        center[0] + local_x * cos_rotation - local_y * sin_rotation,
        center[1] + local_x * sin_rotation + local_y * cos_rotation,
    ]
}

fn push_ellipse(
    vertices: &mut Vec<Vertex>,
    center: [f32; 2],
    radii: [f32; 2],
    rotation: f32,
    color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    if radii[0] <= 0.0 || radii[1] <= 0.0 {
        return;
    }
    let center_vertex = Vertex::new(center, color, [0.5, 0.5], camera, viewport);
    for index in 0..CURVE_SEGMENTS {
        let a0 = index as f32 * std::f32::consts::TAU / CURVE_SEGMENTS as f32;
        let a1 = (index + 1) as f32 * std::f32::consts::TAU / CURVE_SEGMENTS as f32;
        let p0 = ellipse_point(center, radii, rotation, a0);
        let p1 = ellipse_point(center, radii, rotation, a1);
        vertices.extend_from_slice(&[
            center_vertex,
            Vertex::new(p0, color, [0.5, 0.5], camera, viewport),
            Vertex::new(p1, color, [0.5, 0.5], camera, viewport),
        ]);
    }
}

fn push_ellipse_outline(
    vertices: &mut Vec<Vertex>,
    center: [f32; 2],
    radii: [f32; 2],
    rotation: f32,
    thickness: f32,
    color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    let half = thickness * 0.5;
    let inner = [(radii[0] - half).max(0.0), (radii[1] - half).max(0.0)];
    let outer = [radii[0] + half, radii[1] + half];
    for index in 0..CURVE_SEGMENTS {
        let a0 = index as f32 * std::f32::consts::TAU / CURVE_SEGMENTS as f32;
        let a1 = (index + 1) as f32 * std::f32::consts::TAU / CURVE_SEGMENTS as f32;
        let i0 = ellipse_point(center, inner, rotation, a0);
        let i1 = ellipse_point(center, inner, rotation, a1);
        let o0 = ellipse_point(center, outer, rotation, a0);
        let o1 = ellipse_point(center, outer, rotation, a1);
        let vi0 = Vertex::new(i0, color, [0.5, 0.5], camera, viewport);
        let vi1 = Vertex::new(i1, color, [0.5, 0.5], camera, viewport);
        let vo0 = Vertex::new(o0, color, [0.5, 0.5], camera, viewport);
        let vo1 = Vertex::new(o1, color, [0.5, 0.5], camera, viewport);
        vertices.extend_from_slice(&[vi0, vo0, vo1, vi0, vo1, vi1]);
    }
}

fn push_line_segment(
    vertices: &mut Vec<Vertex>,
    start: [f32; 2],
    end: [f32; 2],
    thickness: f32,
    color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let length = (dx * dx + dy * dy).sqrt();
    if !length.is_finite() || length <= f32::EPSILON || thickness <= 0.0 {
        return;
    }

    let half = thickness * 0.5;
    let nx = -dy / length * half;
    let ny = dx / length * half;
    let points = [
        [start[0] + nx, start[1] + ny],
        [start[0] - nx, start[1] - ny],
        [end[0] - nx, end[1] - ny],
        [end[0] + nx, end[1] + ny],
    ];
    let v = points.map(|point| Vertex::new(point, color, [0.5, 0.5], camera, viewport));
    vertices.extend_from_slice(&[v[0], v[1], v[2], v[0], v[2], v[3]]);
}

fn push_polyline(
    vertices: &mut Vec<Vertex>,
    points: &[[f32; 2]],
    thickness: f32,
    color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    for pair in points.windows(2) {
        push_line_segment(vertices, pair[0], pair[1], thickness, color, camera, viewport);
    }
}

fn cross(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn sanitize_polygon(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut cleaned = Vec::with_capacity(points.len());
    for &point in points {
        if !finite_pair(point) {
            return Vec::new();
        }
        let duplicate = cleaned.last().is_some_and(|previous: &[f32; 2]| {
            let dx = previous[0] - point[0];
            let dy = previous[1] - point[1];
            dx * dx + dy * dy <= 1.0e-10
        });
        if !duplicate {
            cleaned.push(point);
        }
    }
    if cleaned.len() > 2 {
        let first = cleaned[0];
        let last = *cleaned.last().expect("polygon has at least three points");
        let dx = first[0] - last[0];
        let dy = first[1] - last[1];
        if dx * dx + dy * dy <= 1.0e-10 {
            cleaned.pop();
        }
    }

    // Collinear points do not contribute area and can prevent ear clipping.
    let mut changed = true;
    while changed && cleaned.len() >= 3 {
        changed = false;
        for index in 0..cleaned.len() {
            let previous = cleaned[(index + cleaned.len() - 1) % cleaned.len()];
            let current = cleaned[index];
            let next = cleaned[(index + 1) % cleaned.len()];
            if cross(previous, current, next).abs() <= 1.0e-6 {
                cleaned.remove(index);
                changed = true;
                break;
            }
        }
    }
    cleaned
}

fn point_in_triangle(point: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    const EPSILON: f32 = 1.0e-6;
    cross(a, b, point) >= -EPSILON
        && cross(b, c, point) >= -EPSILON
        && cross(c, a, point) >= -EPSILON
}

fn triangulate_polygon(points: &[[f32; 2]]) -> Option<Vec<[[f32; 2]; 3]>> {
    let mut polygon = sanitize_polygon(points);
    if polygon.len() < 3 {
        return None;
    }

    let signed_area = polygon
        .iter()
        .enumerate()
        .map(|(index, point)| {
            let next = polygon[(index + 1) % polygon.len()];
            point[0] * next[1] - next[0] * point[1]
        })
        .sum::<f32>();
    if !signed_area.is_finite() || signed_area.abs() <= 1.0e-6 {
        return None;
    }
    if signed_area < 0.0 {
        polygon.reverse();
    }

    let mut remaining: Vec<usize> = (0..polygon.len()).collect();
    let mut triangles = Vec::with_capacity(polygon.len() - 2);
    let mut safety = polygon.len() * polygon.len();

    while remaining.len() > 3 && safety > 0 {
        safety -= 1;
        let mut ear_found = false;

        for index in 0..remaining.len() {
            let previous = remaining[(index + remaining.len() - 1) % remaining.len()];
            let current = remaining[index];
            let next = remaining[(index + 1) % remaining.len()];
            let a = polygon[previous];
            let b = polygon[current];
            let c = polygon[next];

            if cross(a, b, c) <= 1.0e-6 {
                continue;
            }

            let contains_other = remaining.iter().copied().any(|candidate| {
                candidate != previous
                    && candidate != current
                    && candidate != next
                    && point_in_triangle(polygon[candidate], a, b, c)
            });
            if contains_other {
                continue;
            }

            triangles.push([previous, current, next]);
            remaining.remove(index);
            ear_found = true;
            break;
        }

        if !ear_found {
            return None;
        }
    }

    if remaining.len() != 3 {
        return None;
    }
    triangles.push([remaining[0], remaining[1], remaining[2]]);

    Some(
        triangles
            .into_iter()
            .map(|triangle| {
                [
                    polygon[triangle[0]],
                    polygon[triangle[1]],
                    polygon[triangle[2]],
                ]
            })
            .collect(),
    )
}

fn push_polygon(
    vertices: &mut Vec<Vertex>,
    points: &[[f32; 2]],
    fill: Option<Rgba>,
    stroke: Option<Rgba>,
    stroke_width: f32,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    let cleaned = sanitize_polygon(points);
    if cleaned.len() < 3 {
        return;
    }

    if let Some(fill_color) = fill {
        if let Some(triangles) = triangulate_polygon(&cleaned) {
            for triangle in triangles {
                for point in triangle {
                    vertices.push(Vertex::new(
                        point,
                        fill_color,
                        [0.5, 0.5],
                        camera,
                        viewport,
                    ));
                }
            }
        }
    }

    if let Some(stroke_color) = stroke {
        if stroke_width > 0.0 && stroke_width.is_finite() {
            for index in 0..cleaned.len() {
                let start = cleaned[index];
                let end = cleaned[(index + 1) % cleaned.len()];
                push_line_segment(
                    vertices,
                    start,
                    end,
                    stroke_width,
                    stroke_color,
                    camera,
                    viewport,
                );
            }
        }
    }
}

fn rounded_rectangle_points(origin: [f32; 2], size: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    let x = origin[0];
    let y = origin[1];
    let width = size[0];
    let height = size[1];
    let radius = radius.min(width * 0.5).min(height * 0.5);
    if radius <= 0.01 {
        return vec![
            [x, y],
            [x + width, y],
            [x + width, y + height],
            [x, y + height],
        ];
    }

    let corners = [
        (
            [x + radius, y + radius],
            std::f32::consts::PI,
            std::f32::consts::FRAC_PI_2 * 3.0,
        ),
        (
            [x + width - radius, y + radius],
            -std::f32::consts::FRAC_PI_2,
            0.0,
        ),
        (
            [x + width - radius, y + height - radius],
            0.0,
            std::f32::consts::FRAC_PI_2,
        ),
        (
            [x + radius, y + height - radius],
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
        ),
    ];
    let mut points = Vec::with_capacity(36);
    for (center, start, end) in corners {
        for step in 0..=8 {
            let angle = start + (end - start) * step as f32 / 8.0;
            points.push([
                center[0] + angle.cos() * radius,
                center[1] + angle.sin() * radius,
            ]);
        }
    }
    points
}

fn push_rounded_rectangle(
    vertices: &mut Vec<Vertex>,
    origin: [f32; 2],
    size: [f32; 2],
    radius: f32,
    color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    let points = rounded_rectangle_points(origin, size, radius);
    push_polygon(vertices, &points, Some(color), None, 0.0, camera, viewport);
}

fn mix_color(start: Rgba, end: Rgba, amount: f32) -> Rgba {
    let t = amount.clamp(0.0, 1.0);
    Rgba::new(
        start.r + (end.r - start.r) * t,
        start.g + (end.g - start.g) * t,
        start.b + (end.b - start.b) * t,
        start.a + (end.a - start.a) * t,
    )
}

fn gradient_amount(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> f32 {
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let length_squared = dx * dx + dy * dy;
    if length_squared <= f32::EPSILON {
        1.0
    } else {
        ((point[0] - start[0]) * dx + (point[1] - start[1]) * dy) / length_squared
    }
    .clamp(0.0, 1.0)
}

fn push_linear_gradient_rect(
    vertices: &mut Vec<Vertex>,
    origin: [f32; 2],
    size: [f32; 2],
    start: [f32; 2],
    end: [f32; 2],
    start_color: Rgba,
    end_color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    let points = [
        origin,
        [origin[0] + size[0], origin[1]],
        [origin[0] + size[0], origin[1] + size[1]],
        [origin[0], origin[1] + size[1]],
    ];
    let corners = points.map(|point| {
        let amount = gradient_amount(point, start, end);
        Vertex::new(
            point,
            mix_color(start_color, end_color, amount),
            [0.5, 0.5],
            camera,
            viewport,
        )
    });
    vertices.extend_from_slice(&[
        corners[0], corners[1], corners[2], corners[0], corners[2], corners[3],
    ]);
}

fn push_radial_gradient(
    vertices: &mut Vec<Vertex>,
    center: [f32; 2],
    radius: f32,
    inner_color: Rgba,
    outer_color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    const RINGS: usize = 12;
    for ring in 0..RINGS {
        let inner_radius = radius * ring as f32 / RINGS as f32;
        let outer_radius = radius * (ring + 1) as f32 / RINGS as f32;
        let ring_inner_color = mix_color(inner_color, outer_color, ring as f32 / RINGS as f32);
        let ring_outer_color =
            mix_color(inner_color, outer_color, (ring + 1) as f32 / RINGS as f32);
        for segment in 0..CURVE_SEGMENTS {
            let a0 = segment as f32 * std::f32::consts::TAU / CURVE_SEGMENTS as f32;
            let a1 = (segment + 1) as f32 * std::f32::consts::TAU / CURVE_SEGMENTS as f32;
            let inner0 = [
                center[0] + a0.cos() * inner_radius,
                center[1] + a0.sin() * inner_radius,
            ];
            let inner1 = [
                center[0] + a1.cos() * inner_radius,
                center[1] + a1.sin() * inner_radius,
            ];
            let outer0 = [
                center[0] + a0.cos() * outer_radius,
                center[1] + a0.sin() * outer_radius,
            ];
            let outer1 = [
                center[0] + a1.cos() * outer_radius,
                center[1] + a1.sin() * outer_radius,
            ];
            let vi0 = Vertex::new(inner0, ring_inner_color, [0.5, 0.5], camera, viewport);
            let vi1 = Vertex::new(inner1, ring_inner_color, [0.5, 0.5], camera, viewport);
            let vo0 = Vertex::new(outer0, ring_outer_color, [0.5, 0.5], camera, viewport);
            let vo1 = Vertex::new(outer1, ring_outer_color, [0.5, 0.5], camera, viewport);
            vertices.extend_from_slice(&[vi0, vo0, vo1, vi0, vo1, vi1]);
        }
    }
}

fn push_arc(
    vertices: &mut Vec<Vertex>,
    center: [f32; 2],
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    thickness: f32,
    color: Rgba,
    camera: Camera2D,
    viewport: [f32; 2],
) {
    let sweep = end_angle - start_angle;
    if sweep.abs() <= f32::EPSILON {
        return;
    }
    let segments = ((sweep.abs() / std::f32::consts::TAU * CURVE_SEGMENTS as f32).ceil() as usize)
        .clamp(1, CURVE_SEGMENTS * 4);
    let points: Vec<[f32; 2]> = (0..=segments)
        .map(|index| {
            let angle = start_angle + sweep * index as f32 / segments as f32;
            [
                center[0] + angle.cos() * radius,
                center[1] + angle.sin() * radius,
            ]
        })
        .collect();
    push_polyline(&mut *vertices, &points, thickness, color, camera, viewport);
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
    fn ellipse_and_gradient_primitives_generate_finite_alpha_geometry() {
        let mut builder = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        builder.ellipse([40.0, 40.0], [18.0, 8.0], 0.4, Rgba::rgb(255, 255, 255));
        builder.ellipse_outline([40.0, 40.0], [20.0, 10.0], 0.4, 2.0, Rgba::rgb(255, 0, 0));
        builder.radial_gradient(
            [70.0, 50.0],
            24.0,
            Rgba::new(1.0, 0.2, 0.1, 0.8),
            Rgba::new(1.0, 0.2, 0.1, 0.0),
        );
        let vertices = frame_vertices(&builder.finish(), [120.0, 100.0]);
        assert!(vertices.len() > 48 * 3);
        assert!(vertices.iter().all(|vertex| {
            vertex.position.iter().all(|value| value.is_finite())
                && vertex.color.iter().all(|value| value.is_finite())
        }));
        assert!(vertices.iter().any(|vertex| vertex.color[3] < 0.01));
    }

    #[test]
    fn concave_polygon_is_ear_clipped_and_rounded_rect_is_tessellated() {
        let mut builder = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        builder.polygon(
            vec![
                [0.0, 0.0],
                [30.0, 0.0],
                [30.0, 12.0],
                [12.0, 12.0],
                [12.0, 30.0],
                [0.0, 30.0],
            ],
            Some(Rgba::rgb(255, 255, 255)),
            Some(Rgba::rgb(0, 0, 0)),
            1.0,
        );
        builder.rounded_rectangle([40.0, 40.0], [60.0, 30.0], 8.0, Rgba::rgb(30, 100, 160));
        let vertices = frame_vertices(&builder.finish(), [120.0, 100.0]);
        assert!(vertices.len() >= 4 * 6 + 6 * 3);
        assert!(vertices
            .iter()
            .all(|vertex| { vertex.position.iter().all(|value| value.is_finite()) }));
    }

    #[test]
    fn lines_polylines_and_arcs_use_stroke_width_in_tessellation() {
        let mut builder = FrameBuilder::new(Rgba::rgb(0, 0, 0));
        let color = Rgba::rgb(255, 255, 255);
        builder.line([2.0, 2.0], [20.0, 10.0], 3.0, color);
        builder.polyline(vec![[20.0, 10.0], [26.0, 18.0], [30.0, 12.0]], 2.0, color);
        builder.arc([40.0, 40.0], 12.0, 0.0, std::f32::consts::PI, 2.0, color);
        let vertices = frame_vertices(&builder.finish(), [100.0, 100.0]);
        assert_eq!(vertices.len() % 6, 0);
        assert!(vertices.len() >= 6 * 4);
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
