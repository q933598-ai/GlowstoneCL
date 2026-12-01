use std::sync::Arc;

use iced::widget::canvas;
use iced::{mouse, Color, Point, Rectangle};

use crate::capes::CapeFrame;
use crate::store::SkinModel;

#[derive(Debug, Clone)]
pub struct SkinPreview {
    texture: Arc<Vec<[u8; 4]>>,
    model: SkinModel,
    angle: f32,
    walk_phase: f32,
    cape: Option<CapeFrame>,
}

impl SkinPreview {
    pub fn new(texture: Arc<Vec<[u8; 4]>>, model: SkinModel, angle: f32) -> Self {
        Self { texture, model, angle, walk_phase: 0.0, cape: None }
    }

    pub fn with_walk_phase(mut self, phase: f32) -> Self {
        self.walk_phase = phase;
        self
    }

    pub fn with_cape(mut self, cape: Option<CapeFrame>) -> Self {
        self.cape = cape;
        self
    }
}

#[derive(Debug, Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

#[derive(Debug, Clone, Copy)]
struct Tile {
    depth: f32,
    points: [Point; 4],
    color: Color,
}

#[derive(Debug, Clone, Copy)]
struct CubeUv {
    front: (u32, u32),
    back: (u32, u32),
    right: (u32, u32),
    left: (u32, u32),
    top: (u32, u32),
    bottom: (u32, u32),
}

#[derive(Debug, Default)]
pub struct PreviewInteraction {
    dragging: bool,
    last_x: f32,
    rotation: f32,
}

impl<Message> canvas::Program<Message> for SkinPreview {
    type State = PreviewInteraction;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let position = cursor.position_in(bounds)?;
                state.dragging = true;
                state.last_x = position.x;
                Some(canvas::Action::request_redraw().and_capture())
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) if state.dragging => {
                if let Some(position) = cursor.position_in(bounds) {
                    let delta = position.x - state.last_x;
                    state.rotation = (state.rotation + delta * 0.014)
                        .rem_euclid(std::f32::consts::TAU);
                    state.last_x = position.x;
                    Some(canvas::Action::request_redraw().and_capture())
                } else {
                    None
                }
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.dragging {
                    state.dragging = false;
                    Some(canvas::Action::request_redraw().and_capture())
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.dragging {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::Grab
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let background = canvas::Path::rectangle(Point::ORIGIN, bounds.size());
        frame.fill(&background, Color::from_rgb8(29, 32, 38));

        if self.texture.len() < 64 * 32 {
            return vec![frame.into_geometry()];
        }

        let texture_height = (self.texture.len() / 64).min(64) as u32;
        let mut tiles = Vec::with_capacity(2600);
        let (width, height) = (bounds.width, bounds.height);
        let scale = (width / 23.0).min(height / 36.0) * 0.88;
        let center = Point::new(width * 0.5, height * 0.88);
        let yaw = 0.58 + self.angle + state.rotation;

        if let Some(cape) = &self.cape {
            add_cape(&mut tiles, cape, yaw, scale, center, self.walk_phase);
        }

        let head_uv = CubeUv {
            front: (8, 8), back: (24, 8), right: (0, 8), left: (16, 8),
            top: (8, 0), bottom: (16, 0),
        };
        let body_uv = CubeUv {
            front: (20, 20), back: (32, 20), right: (16, 20), left: (28, 20),
            top: (20, 16), bottom: (28, 16),
        };
        let right_arm_uv = CubeUv {
            front: (44, 20), back: (52, 20), right: (40, 20), left: (48, 20),
            top: (44, 16), bottom: (48, 16),
        };
        let left_arm_uv = if texture_height >= 64 {
            CubeUv {
                front: (36, 52), back: (44, 52), right: (32, 52), left: (40, 52),
                top: (36, 48), bottom: (40, 48),
            }
        } else {
            right_arm_uv
        };
        let right_leg_uv = CubeUv {
            front: (4, 20), back: (12, 20), right: (0, 20), left: (8, 20),
            top: (4, 16), bottom: (8, 16),
        };
        let left_leg_uv = if texture_height >= 64 {
            CubeUv {
                front: (20, 52), back: (28, 52), right: (16, 52), left: (24, 52),
                top: (20, 48), bottom: (24, 48),
            }
        } else {
            right_leg_uv
        };

        add_cube(
            &mut tiles, &self.texture, yaw, scale, center,
            Vec3 { x: -4.0, y: 24.0, z: -4.0 },
            Vec3 { x: 4.0, y: 32.0, z: 4.0 },
            head_uv, (8, 8), false,
        );
        add_cube(
            &mut tiles, &self.texture, yaw, scale, center,
            Vec3 { x: -4.0, y: 12.0, z: -2.0 },
            Vec3 { x: 4.0, y: 24.0, z: 2.0 },
            body_uv, (8, 12), false,
        );

        let gait = self.walk_phase.sin() * 1.5;
        let left_arm_z = gait;
        let right_arm_z = -gait;
        let left_leg_z = -gait;
        let right_leg_z = gait;
        let arm_width = if self.model == SkinModel::Slim { 3.0 } else { 4.0 };
        add_cube(
            &mut tiles, &self.texture, yaw, scale, center,
            Vec3 { x: -4.0 - arm_width, y: 12.0, z: -2.0 + left_arm_z },
            Vec3 { x: -4.0, y: 24.0, z: 2.0 + left_arm_z },
            left_arm_uv, (arm_width as u32, 12), false,
        );
        add_cube(
            &mut tiles, &self.texture, yaw, scale, center,
            Vec3 { x: 4.0, y: 12.0, z: -2.0 + right_arm_z },
            Vec3 { x: 4.0 + arm_width, y: 24.0, z: 2.0 + right_arm_z },
            right_arm_uv, (arm_width as u32, 12), false,
        );

        add_cube(
            &mut tiles, &self.texture, yaw, scale, center,
            Vec3 { x: -4.0, y: 0.0, z: -2.0 + left_leg_z },
            Vec3 { x: 0.0, y: 12.0, z: 2.0 + left_leg_z },
            left_leg_uv, (4, 12), false,
        );
        add_cube(
            &mut tiles, &self.texture, yaw, scale, center,
            Vec3 { x: 0.0, y: 0.0, z: -2.0 + right_leg_z },
            Vec3 { x: 4.0, y: 12.0, z: 2.0 + right_leg_z },
            right_leg_uv, (4, 12), false,
        );

        tiles.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        for tile in tiles {
            let path = canvas::Path::new(|builder| {
                builder.move_to(tile.points[0]);
                builder.line_to(tile.points[1]);
                builder.line_to(tile.points[2]);
                builder.line_to(tile.points[3]);
                builder.close();
            });
            frame.fill(&path, tile.color);
        }

        vec![frame.into_geometry()]
    }
}

fn add_cube(
    tiles: &mut Vec<Tile>,
    texture: &[[u8; 4]],
    yaw: f32,
    scale: f32,
    center: Point,
    min: Vec3,
    max: Vec3,
    uv: CubeUv,
    face_size: (u32, u32),
    _overlay: bool,
) {
    let face_width = face_size.0;
    let face_depth = (max.z - min.z) as u32;
    let face_height = (max.y - min.y) as u32;
    add_front_face(
        tiles, texture, uv.front, face_width, face_height,
        min, max, max.z, yaw, scale, center, 1.0,
    );
    add_back_face(
        tiles, texture, uv.back, face_width, face_height,
        min, max, min.z, yaw, scale, center, 0.88,
    );
    add_right_face(
        tiles, texture, uv.right, face_height, face_depth,
        min, max, yaw, scale, center, 0.76,
    );
    add_left_face(
        tiles, texture, uv.left, face_height, face_depth,
        min, max, yaw, scale, center, 0.82,
    );
    add_top_face(
        tiles, texture, uv.top, face_width, face_depth,
        min, max, yaw, scale, center, 0.92,
    );
    add_bottom_face(
        tiles, texture, uv.bottom, face_width, face_depth,
        min, max, yaw, scale, center, 0.62,
    );
}

fn add_cape(
    tiles: &mut Vec<Tile>,
    cape: &CapeFrame,
    yaw: f32,
    scale: f32,
    center: Point,
    walk_phase: f32,
) {
    if cape.width < 64
        || cape.height < 32
        || u64::from(cape.width) != u64::from(cape.height) * 2
        || cape.pixels.len() < cape.width as usize * cape.height as usize
    {
        return;
    }

    // Minecraft cape textures use a 64×32 UV atlas. The outside is the
    // 10×16 region at (1, 1); the reverse side is at (12, 1).
    // HD textures are sampled into that canonical atlas for preview only.
    let mut texture = vec![[0_u8; 4]; (64 * 32) as usize];
    for y in 0..32_u32 {
        for x in 0..64_u32 {
            let source_x = (u64::from(x) * u64::from(cape.width) / 64) as u32;
            let source_y = (u64::from(y) * u64::from(cape.height) / 32) as u32;
            let source_index = (source_y.min(cape.height - 1) * cape.width
                + source_x.min(cape.width - 1)) as usize;
            texture[(y * 64 + x) as usize] = cape.pixels[source_index];
        }
    }

    // A real cape is a cloth panel, not a rigid cuboid: its upper edge stays
    // at the shoulders while the hem hangs backwards under gravity. Each
    // texel is projected as a small mesh cell so the cloth can bend and sway.
    const CAPE_WIDTH: f32 = 10.0;
    const CAPE_HEIGHT: f32 = 16.0;
    const TOP_Y: f32 = 24.0;
    const TOP_Z: f32 = -2.45;
    const HEM_OFFSET_Z: f32 = 3.25;
    const CLOTH_THICKNESS: f32 = 0.075;

    let phase = walk_phase * 0.72;
    for row in 0..16_u32 {
        let p0 = row as f32 / CAPE_HEIGHT;
        let p1 = (row + 1) as f32 / CAPE_HEIGHT;
        let y_top = TOP_Y - row as f32;
        let y_bottom = y_top - 1.0;

        let wave0 = phase + p0 * 2.7;
        let wave1 = phase + p1 * 2.7;
        let x_sway0 = wave0.sin() * p0 * 0.48;
        let x_sway1 = wave1.sin() * p1 * 0.62;
        let z_wave0 = wave0.cos() * p0 * 0.30;
        let z_wave1 = wave1.cos() * p1 * 0.42;
        let z_top = TOP_Z - p0 * HEM_OFFSET_Z + z_wave0;
        let z_bottom = TOP_Z - p1 * HEM_OFFSET_Z + z_wave1;

        for column in 0..10_u32 {
            let p_left = column as f32 / CAPE_WIDTH;
            let p_right = (column + 1) as f32 / CAPE_WIDTH;
            let x_left_top = -5.0 + column as f32 + x_sway0;
            let x_right_top = -5.0 + column as f32 + 1.0 + x_sway0;
            let x_left_bottom = -5.0 + column as f32 + x_sway1;
            let x_right_bottom = -5.0 + column as f32 + 1.0 + x_sway1;

            let outer = texel(&texture, 1 + column, 1 + row, 1.0);
            let inner = texel(&texture, 12 + (9 - column), 1 + row, 0.94);

            if outer.a >= 0.02 {
                // Outside surface: faces away from the torso and is visible
                // immediately when the preview opens from behind.
                push_tile(
                    tiles,
                    [
                        Vec3 { x: x_right_top, y: y_top, z: z_top },
                        Vec3 { x: x_left_top, y: y_top, z: z_top },
                        Vec3 { x: x_left_bottom, y: y_bottom, z: z_bottom },
                        Vec3 { x: x_right_bottom, y: y_bottom, z: z_bottom },
                    ],
                    outer,
                    yaw,
                    scale,
                    center,
                );
            }

            if inner.a >= 0.02 {
                // Inner surface uses the opposite UV strip and sits just
                // in front of the outside face, so the cloth is visible
                // from either side as the model rotates.
                push_tile(
                    tiles,
                    [
                        Vec3 {
                            x: x_left_top,
                            y: y_top,
                            z: z_top + CLOTH_THICKNESS,
                        },
                        Vec3 {
                            x: x_right_top,
                            y: y_top,
                            z: z_top + CLOTH_THICKNESS,
                        },
                        Vec3 {
                            x: x_right_bottom,
                            y: y_bottom,
                            z: z_bottom + CLOTH_THICKNESS,
                        },
                        Vec3 {
                            x: x_left_bottom,
                            y: y_bottom,
                            z: z_bottom + CLOTH_THICKNESS,
                        },
                    ],
                    inner,
                    yaw,
                    scale,
                    center,
                );
            }

            // Narrow side edges keep the cape from looking like a paper
            // billboard when it is turned almost edge-on.
            let side_color = if outer.a >= 0.02 {
                Color::from_rgba(outer.r * 0.72, outer.g * 0.72, outer.b * 0.72, outer.a)
            } else {
                Color::TRANSPARENT
            };
            if side_color.a >= 0.02 && (column == 0 || column == 9) {
                let x = if column == 0 { x_left_top } else { x_right_top };
                let xb = if column == 0 { x_left_bottom } else { x_right_bottom };
                push_tile(
                    tiles,
                    [
                        Vec3 { x, y: y_top, z: z_top },
                        Vec3 { x, y: y_top, z: z_top + CLOTH_THICKNESS },
                        Vec3 { x: xb, y: y_bottom, z: z_bottom + CLOTH_THICKNESS },
                        Vec3 { x: xb, y: y_bottom, z: z_bottom },
                    ],
                    side_color,
                    yaw,
                    scale,
                    center,
                );
            }

            let _ = (p_left, p_right);
        }
    }
}
fn add_front_face(
    tiles: &mut Vec<Tile>,
    texture: &[[u8; 4]],
    uv: (u32, u32),
    face_width: u32,
    face_height: u32,
    min: Vec3,
    max: Vec3,
    z: f32,
    yaw: f32,
    scale: f32,
    center: Point,
    shade: f32,
) {
    for row in 0..face_height {
        for column in 0..face_width {
            let color = texel(texture, uv.0 + column, uv.1 + row, shade);
            if color.a < 0.02 { continue; }
            let x0 = min.x + (max.x - min.x) * column as f32 / face_width as f32;
            let x1 = min.x + (max.x - min.x) * (column + 1) as f32 / face_width as f32;
            let y1 = max.y - (max.y - min.y) * row as f32 / face_height as f32;
            let y0 = max.y - (max.y - min.y) * (row + 1) as f32 / face_height as f32;
            push_tile(tiles, [
                Vec3 { x: x0, y: y1, z },
                Vec3 { x: x1, y: y1, z },
                Vec3 { x: x1, y: y0, z },
                Vec3 { x: x0, y: y0, z },
            ], color, yaw, scale, center);
        }
    }
}

fn add_right_face(
    tiles: &mut Vec<Tile>,
    texture: &[[u8; 4]],
    uv: (u32, u32),
    face_height: u32,
    face_depth: u32,
    min: Vec3,
    max: Vec3,
    yaw: f32,
    scale: f32,
    center: Point,
    shade: f32,
) {
    for row in 0..face_height {
        for column in 0..face_depth {
            let color = texel(texture, uv.0 + column, uv.1 + row, shade);
            if color.a < 0.02 { continue; }
            let z0 = max.z - (max.z - min.z) * column as f32 / face_depth as f32;
            let z1 = max.z - (max.z - min.z) * (column + 1) as f32 / face_depth as f32;
            let y1 = max.y - (max.y - min.y) * row as f32 / face_height as f32;
            let y0 = max.y - (max.y - min.y) * (row + 1) as f32 / face_height as f32;
            push_tile(tiles, [
                Vec3 { x: max.x, y: y1, z: z0 },
                Vec3 { x: max.x, y: y1, z: z1 },
                Vec3 { x: max.x, y: y0, z: z1 },
                Vec3 { x: max.x, y: y0, z: z0 },
            ], color, yaw, scale, center);
        }
    }
}

fn add_back_face(
    tiles: &mut Vec<Tile>,
    texture: &[[u8; 4]],
    uv: (u32, u32),
    face_width: u32,
    face_height: u32,
    min: Vec3,
    max: Vec3,
    z: f32,
    yaw: f32,
    scale: f32,
    center: Point,
    shade: f32,
) {
    for row in 0..face_height {
        for column in 0..face_width {
            let color = texel(texture, uv.0 + (face_width - 1 - column), uv.1 + row, shade);
            if color.a < 0.02 { continue; }
            let x0 = min.x + (max.x - min.x) * column as f32 / face_width as f32;
            let x1 = min.x + (max.x - min.x) * (column + 1) as f32 / face_width as f32;
            let y1 = max.y - (max.y - min.y) * row as f32 / face_height as f32;
            let y0 = max.y - (max.y - min.y) * (row + 1) as f32 / face_height as f32;
            push_tile(tiles, [
                Vec3 { x: x1, y: y1, z },
                Vec3 { x: x0, y: y1, z },
                Vec3 { x: x0, y: y0, z },
                Vec3 { x: x1, y: y0, z },
            ], color, yaw, scale, center);
        }
    }
}

fn add_left_face(
    tiles: &mut Vec<Tile>,
    texture: &[[u8; 4]],
    uv: (u32, u32),
    face_height: u32,
    face_depth: u32,
    min: Vec3,
    max: Vec3,
    yaw: f32,
    scale: f32,
    center: Point,
    shade: f32,
) {
    for row in 0..face_height {
        for column in 0..face_depth {
            let color = texel(texture, uv.0 + (face_depth - 1 - column), uv.1 + row, shade);
            if color.a < 0.02 { continue; }
            let z0 = min.z + (max.z - min.z) * column as f32 / face_depth as f32;
            let z1 = min.z + (max.z - min.z) * (column + 1) as f32 / face_depth as f32;
            let y1 = max.y - (max.y - min.y) * row as f32 / face_height as f32;
            let y0 = max.y - (max.y - min.y) * (row + 1) as f32 / face_height as f32;
            push_tile(tiles, [
                Vec3 { x: min.x, y: y1, z: z1 },
                Vec3 { x: min.x, y: y1, z: z0 },
                Vec3 { x: min.x, y: y0, z: z0 },
                Vec3 { x: min.x, y: y0, z: z1 },
            ], color, yaw, scale, center);
        }
    }
}

fn add_top_face(
    tiles: &mut Vec<Tile>,
    texture: &[[u8; 4]],
    uv: (u32, u32),
    face_width: u32,
    face_depth: u32,
    min: Vec3,
    max: Vec3,
    yaw: f32,
    scale: f32,
    center: Point,
    shade: f32,
) {
    for row in 0..face_depth {
        for column in 0..face_width {
            let color = texel(texture, uv.0 + column, uv.1 + row, shade);
            if color.a < 0.02 { continue; }
            let x0 = min.x + (max.x - min.x) * column as f32 / face_width as f32;
            let x1 = min.x + (max.x - min.x) * (column + 1) as f32 / face_width as f32;
            let z0 = max.z - (max.z - min.z) * row as f32 / face_depth as f32;
            let z1 = max.z - (max.z - min.z) * (row + 1) as f32 / face_depth as f32;
            push_tile(tiles, [
                Vec3 { x: x0, y: max.y, z: z0 },
                Vec3 { x: x1, y: max.y, z: z0 },
                Vec3 { x: x1, y: max.y, z: z1 },
                Vec3 { x: x0, y: max.y, z: z1 },
            ], color, yaw, scale, center);
        }
    }
}

fn add_bottom_face(
    tiles: &mut Vec<Tile>,
    texture: &[[u8; 4]],
    uv: (u32, u32),
    face_width: u32,
    face_depth: u32,
    min: Vec3,
    max: Vec3,
    yaw: f32,
    scale: f32,
    center: Point,
    shade: f32,
) {
    for row in 0..face_depth {
        for column in 0..face_width {
            let color = texel(texture, uv.0 + column, uv.1 + row, shade);
            if color.a < 0.02 { continue; }
            let x0 = min.x + (max.x - min.x) * column as f32 / face_width as f32;
            let x1 = min.x + (max.x - min.x) * (column + 1) as f32 / face_width as f32;
            let z0 = min.z + (max.z - min.z) * row as f32 / face_depth as f32;
            let z1 = min.z + (max.z - min.z) * (row + 1) as f32 / face_depth as f32;
            push_tile(tiles, [
                Vec3 { x: x0, y: min.y, z: z1 },
                Vec3 { x: x1, y: min.y, z: z1 },
                Vec3 { x: x1, y: min.y, z: z0 },
                Vec3 { x: x0, y: min.y, z: z0 },
            ], color, yaw, scale, center);
        }
    }
}

fn push_tile(
    tiles: &mut Vec<Tile>,
    vertices: [Vec3; 4],
    color: Color,
    yaw: f32,
    scale: f32,
    center: Point,
) {
    let mut depth = 0.0;
    let mut points = [Point::ORIGIN; 4];
    for (index, vertex) in vertices.into_iter().enumerate() {
        let (point, camera_depth) = project(vertex, yaw, scale, center);
        points[index] = point;
        depth += camera_depth * 0.25;
    }
    tiles.push(Tile { depth, points, color });
}

fn project(vertex: Vec3, yaw: f32, scale: f32, center: Point) -> (Point, f32) {
    let (sin, cos) = yaw.sin_cos();
    let camera_x = vertex.x * cos + vertex.z * sin;
    let camera_depth = -vertex.x * sin + vertex.z * cos;
    let point = Point::new(
        center.x + camera_x * scale,
        center.y - vertex.y * scale - camera_depth * scale * 0.34,
    );
    (point, camera_depth)
}

fn texel(texture: &[[u8; 4]], x: u32, y: u32, shade: f32) -> Color {
    if x >= 64 || y >= 64 {
        return Color::TRANSPARENT;
    }
    let Some(pixel) = texture.get((y * 64 + x) as usize) else {
        return Color::TRANSPARENT;
    };
    let alpha = pixel[3] as f32 / 255.0;
    Color::from_rgba(
        (pixel[0] as f32 / 255.0 * shade).min(1.0),
        (pixel[1] as f32 / 255.0 * shade).min(1.0),
        (pixel[2] as f32 / 255.0 * shade).min(1.0),
        alpha,
    )
}
