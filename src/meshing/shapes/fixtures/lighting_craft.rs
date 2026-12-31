use bevy::prelude::*;

use super::super::{push_quad_face_uvs, push_shape_box};
use super::geology::push_pebble_element;
use crate::meshing::{greedy::MeshBuffers, textures::FaceTextureInfo};

pub fn mesh_basket(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    top_layer: u16,
    bottom_layer: u16,
    side_layer: u16,
    frame_count: f32,
    top_tint: [f32; 4],
    bottom_tint: [f32; 4],
    side_tint: [f32; 4],
    is_neighbor_solid: &impl Fn(IVec3) -> bool,
) {
    // 1. Exterior 6 faces (culls against adjacent solid blocks)
    push_shape_box(
        buffers,
        fx,
        fy,
        fz,
        Vec3::ZERO,
        Vec3::ONE,
        [false; 6],
        top_layer,
        bottom_layer,
        side_layer,
        frame_count,
        top_tint,
        bottom_tint,
        side_tint,
        is_neighbor_solid,
        false,
    );
    // 2. Interior cavity (rendered if the top is open, so looking inside reveals the walls and floor)
    if !is_neighbor_solid(IVec3::Y) {
        let x0 = fx + 2.0 / 16.0;
        let x1 = fx + 14.0 / 16.0;
        let z0 = fz + 2.0 / 16.0;
        let z1 = fz + 14.0 / 16.0;
        let y_floor = fy + 2.0 / 16.0;
        let y_top = fy + 1.0;
        let uv_min = 2.0 / 16.0;
        let uv_max = 14.0 / 16.0;
        // Interior floor (+Y, facing up inside cavity)
        push_quad_face_uvs(
            buffers,
            [
                [x0, y_floor, z0],
                [x0, y_floor, z1],
                [x1, y_floor, z1],
                [x1, y_floor, z0],
            ],
            [0.0, 1.0, 0.0],
            bottom_layer,
            frame_count,
            bottom_tint,
            [
                [uv_min, uv_min],
                [uv_min, uv_max],
                [uv_max, uv_max],
                [uv_max, uv_min],
            ],
        );
        // Interior North wall (at z = z0, facing +Z inside cavity)
        push_quad_face_uvs(
            buffers,
            [
                [x1, y_floor, z0],
                [x1, y_top, z0],
                [x0, y_top, z0],
                [x0, y_floor, z0],
            ],
            [0.0, 0.0, 1.0],
            side_layer,
            frame_count,
            side_tint,
            [[uv_max, 1.0], [uv_max, 0.0], [uv_min, 0.0], [uv_min, 1.0]],
        );
        // Interior South wall (at z = z1, facing -Z inside cavity)
        push_quad_face_uvs(
            buffers,
            [
                [x0, y_floor, z1],
                [x0, y_top, z1],
                [x1, y_top, z1],
                [x1, y_floor, z1],
            ],
            [0.0, 0.0, -1.0],
            side_layer,
            frame_count,
            side_tint,
            [[uv_min, 1.0], [uv_min, 0.0], [uv_max, 0.0], [uv_max, 1.0]],
        );
        // Interior West wall (at x = x0, facing +X inside cavity)
        push_quad_face_uvs(
            buffers,
            [
                [x0, y_floor, z0],
                [x0, y_top, z0],
                [x0, y_top, z1],
                [x0, y_floor, z1],
            ],
            [1.0, 0.0, 0.0],
            side_layer,
            frame_count,
            side_tint,
            [[uv_min, 1.0], [uv_min, 0.0], [uv_max, 0.0], [uv_max, 1.0]],
        );
        // Interior East wall (at x = x1, facing -X inside cavity)
        push_quad_face_uvs(
            buffers,
            [
                [x1, y_floor, z1],
                [x1, y_top, z1],
                [x1, y_top, z0],
                [x1, y_floor, z0],
            ],
            [-1.0, 0.0, 0.0],
            side_layer,
            frame_count,
            side_tint,
            [[uv_max, 1.0], [uv_max, 0.0], [uv_min, 0.0], [uv_min, 1.0]],
        );
    }
}
fn push_torch_stick_box(
    buffers: &mut MeshBuffers,
    min_x: f32,
    min_y: f32,
    min_z: f32,
    max_x: f32,
    max_y: f32,
    max_z: f32,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let u_min = 0.0;
    let u_max = 2.0 / 16.0;
    let v_min = 0.0;
    let v_max = 14.0 / 16.0;
    // +X face
    push_quad_face_uvs(
        buffers,
        [
            [max_x, min_y, min_z],
            [max_x, max_y, min_z],
            [max_x, max_y, max_z],
            [max_x, min_y, max_z],
        ],
        [1.0, 0.0, 0.0],
        texture_layer,
        frame_count,
        tint_color,
        [
            [u_min, v_max],
            [u_min, v_min],
            [u_max, v_min],
            [u_max, v_max],
        ],
    );
    // -X face
    push_quad_face_uvs(
        buffers,
        [
            [min_x, min_y, max_z],
            [min_x, max_y, max_z],
            [min_x, max_y, min_z],
            [min_x, min_y, min_z],
        ],
        [-1.0, 0.0, 0.0],
        texture_layer,
        frame_count,
        tint_color,
        [
            [u_min, v_max],
            [u_min, v_min],
            [u_max, v_min],
            [u_max, v_max],
        ],
    );
    // +Z face
    push_quad_face_uvs(
        buffers,
        [
            [max_x, min_y, max_z],
            [max_x, max_y, max_z],
            [min_x, max_y, max_z],
            [min_x, min_y, max_z],
        ],
        [0.0, 0.0, 1.0],
        texture_layer,
        frame_count,
        tint_color,
        [
            [u_min, v_max],
            [u_min, v_min],
            [u_max, v_min],
            [u_max, v_max],
        ],
    );
    // -Z face
    push_quad_face_uvs(
        buffers,
        [
            [min_x, min_y, min_z],
            [min_x, max_y, min_z],
            [max_x, max_y, min_z],
            [max_x, min_y, min_z],
        ],
        [0.0, 0.0, -1.0],
        texture_layer,
        frame_count,
        tint_color,
        [
            [u_min, v_max],
            [u_min, v_min],
            [u_max, v_min],
            [u_max, v_max],
        ],
    );
    // +Y face (top flame cap)
    push_quad_face_uvs(
        buffers,
        [
            [min_x, max_y, min_z],
            [min_x, max_y, max_z],
            [max_x, max_y, max_z],
            [max_x, max_y, min_z],
        ],
        [0.0, 1.0, 0.0],
        texture_layer,
        frame_count,
        tint_color,
        [
            [u_min, u_min],
            [u_min, u_max],
            [u_max, u_max],
            [u_max, u_min],
        ],
    );
    // -Y face (bottom base)
    push_quad_face_uvs(
        buffers,
        [
            [min_x, min_y, max_z],
            [min_x, min_y, min_z],
            [max_x, min_y, min_z],
            [max_x, min_y, max_z],
        ],
        [0.0, -1.0, 0.0],
        texture_layer,
        frame_count,
        tint_color,
        [
            [u_min, v_max],
            [u_min, v_max - u_max],
            [u_max, v_max - u_max],
            [u_max, v_max],
        ],
    );
}
#[allow(clippy::too_many_arguments)]
fn push_flame_cross_quads(
    buffers: &mut MeshBuffers,
    cx: f32,
    cy: f32,
    cz: f32,
    half_w: f32,
    height: f32,
    flame: FaceTextureInfo,
    flame_tint: [f32; 4],
) {
    let x0 = cx - half_w;
    let x1 = cx + half_w;
    let y0 = cy;
    let y1 = cy + height;
    let z0 = cz - half_w;
    let z1 = cz + half_w;
    let emissive_frames = -(flame.frame_count.max(1) as f32);
    // Bounding rect of the flame sprite inside each 16x16 frame of deco_torch_fire_flame.png
    let flame_uv = [
        [6.0 / 16.0, 1.0],
        [6.0 / 16.0, 9.0 / 16.0],
        [10.0 / 16.0, 9.0 / 16.0],
        [10.0 / 16.0, 1.0],
    ];
    for verts in [
        [[x0, y0, z0], [x0, y1, z0], [x1, y1, z1], [x1, y0, z1]],
        [[x1, y0, z1], [x1, y1, z1], [x0, y1, z0], [x0, y0, z0]],
        [[x0, y0, z1], [x0, y1, z1], [x1, y1, z0], [x1, y0, z0]],
        [[x1, y0, z0], [x1, y1, z0], [x0, y1, z1], [x0, y0, z1]],
    ] {
        push_quad_face_uvs(
            buffers,
            verts,
            [0.0, 1.0, 0.0],
            flame.start_layer,
            emissive_frames,
            flame_tint,
            flame_uv,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub fn mesh_torch(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
    flame_info: Option<FaceTextureInfo>,
) {
    let stick_w = 2.0 / 16.0;
    let half_w = stick_w * 0.5;
    let b_u_min = 2.0 / 16.0;
    let b_u_max = 6.0 / 16.0;
    let b_v_min = 3.0 / 16.0;
    let b_v_max = 11.0 / 16.0;
    let (flame_cx, flame_cy, flame_cz) = match orientation % 5 {
        0 => {
            // Floor torch (standing centered on floor, compact 10-pixel height)
            let x0 = fx + 0.5 - half_w;
            let x1 = fx + 0.5 + half_w;
            let z0 = fz + 0.5 - half_w;
            let z1 = fz + 0.5 + half_w;
            let y0 = fy;
            let y1 = fy + 10.0 / 16.0;
            push_torch_stick_box(
                buffers,
                x0,
                y0,
                z0,
                x1,
                y1,
                z1,
                texture_layer,
                frame_count,
                tint_color,
            );
            (fx + 0.5, y1 - 0.5 / 16.0, fz + 0.5)
        }
        1 => {
            // Wall North (-Z): wall is at z = fz + 0.0
            let x0 = fx + 0.5 - half_w;
            let x1 = fx + 0.5 + half_w;
            let z0 = fz + 4.0 / 16.0;
            let z1 = fz + 6.0 / 16.0;
            let y0 = fy + 2.0 / 16.0;
            let y1 = fy + 12.0 / 16.0;
            push_torch_stick_box(
                buffers,
                x0,
                y0,
                z0,
                x1,
                y1,
                z1,
                texture_layer,
                frame_count,
                tint_color,
            );
            // Wall bracket connecting wall (z = fz) to torch (z = z0)
            let y_b0 = fy + 3.0 / 16.0;
            let y_b1 = fy + 11.0 / 16.0;
            let bx = fx + 0.5;
            // +X side of bracket
            push_quad_face_uvs(
                buffers,
                [
                    [bx, y_b0, fz],
                    [bx, y_b1, fz],
                    [bx, y_b1, z0],
                    [bx, y_b0, z0],
                ],
                [1.0, 0.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                [
                    [b_u_max, b_v_max],
                    [b_u_max, b_v_min],
                    [b_u_min, b_v_min],
                    [b_u_min, b_v_max],
                ],
            );
            // -X side of bracket
            push_quad_face_uvs(
                buffers,
                [
                    [bx, y_b0, z0],
                    [bx, y_b1, z0],
                    [bx, y_b1, fz],
                    [bx, y_b0, fz],
                ],
                [-1.0, 0.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                [
                    [b_u_min, b_v_max],
                    [b_u_min, b_v_min],
                    [b_u_max, b_v_min],
                    [b_u_max, b_v_max],
                ],
            );
            (fx + 0.5, y1 - 0.5 / 16.0, fz + 5.0 / 16.0)
        }
        2 => {
            // Wall South (+Z): wall is at z = fz + 1.0
            let x0 = fx + 0.5 - half_w;
            let x1 = fx + 0.5 + half_w;
            let z0 = fz + 10.0 / 16.0;
            let z1 = fz + 12.0 / 16.0;
            let y0 = fy + 2.0 / 16.0;
            let y1 = fy + 12.0 / 16.0;
            push_torch_stick_box(
                buffers,
                x0,
                y0,
                z0,
                x1,
                y1,
                z1,
                texture_layer,
                frame_count,
                tint_color,
            );
            // Wall bracket connecting torch (z = z1) to wall (z = fz + 1.0)
            let y_b0 = fy + 3.0 / 16.0;
            let y_b1 = fy + 11.0 / 16.0;
            let bx = fx + 0.5;
            let wall_z = fz + 1.0;
            // +X side of bracket
            push_quad_face_uvs(
                buffers,
                [
                    [bx, y_b0, z1],
                    [bx, y_b1, z1],
                    [bx, y_b1, wall_z],
                    [bx, y_b0, wall_z],
                ],
                [1.0, 0.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                [
                    [b_u_min, b_v_max],
                    [b_u_min, b_v_min],
                    [b_u_max, b_v_min],
                    [b_u_max, b_v_max],
                ],
            );
            // -X side of bracket
            push_quad_face_uvs(
                buffers,
                [
                    [bx, y_b0, wall_z],
                    [bx, y_b1, wall_z],
                    [bx, y_b1, z1],
                    [bx, y_b0, z1],
                ],
                [-1.0, 0.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                [
                    [b_u_max, b_v_max],
                    [b_u_max, b_v_min],
                    [b_u_min, b_v_min],
                    [b_u_min, b_v_max],
                ],
            );
            (fx + 0.5, y1 - 0.5 / 16.0, fz + 11.0 / 16.0)
        }
        3 => {
            // Wall West (-X): wall is at x = fx + 0.0
            let x0 = fx + 4.0 / 16.0;
            let x1 = fx + 6.0 / 16.0;
            let z0 = fz + 0.5 - half_w;
            let z1 = fz + 0.5 + half_w;
            let y0 = fy + 2.0 / 16.0;
            let y1 = fy + 12.0 / 16.0;
            push_torch_stick_box(
                buffers,
                x0,
                y0,
                z0,
                x1,
                y1,
                z1,
                texture_layer,
                frame_count,
                tint_color,
            );
            // Wall bracket connecting wall (x = fx) to torch (x = x0)
            let y_b0 = fy + 3.0 / 16.0;
            let y_b1 = fy + 11.0 / 16.0;
            let bz = fz + 0.5;
            // +Z side of bracket
            push_quad_face_uvs(
                buffers,
                [
                    [x0, y_b0, bz],
                    [x0, y_b1, bz],
                    [fx, y_b1, bz],
                    [fx, y_b0, bz],
                ],
                [0.0, 0.0, 1.0],
                texture_layer,
                frame_count,
                tint_color,
                [
                    [b_u_min, b_v_max],
                    [b_u_min, b_v_min],
                    [b_u_max, b_v_min],
                    [b_u_max, b_v_max],
                ],
            );
            // -Z side of bracket
            push_quad_face_uvs(
                buffers,
                [
                    [fx, y_b0, bz],
                    [fx, y_b1, bz],
                    [x0, y_b1, bz],
                    [x0, y_b0, bz],
                ],
                [0.0, 0.0, -1.0],
                texture_layer,
                frame_count,
                tint_color,
                [
                    [b_u_max, b_v_max],
                    [b_u_max, b_v_min],
                    [b_u_min, b_v_min],
                    [b_u_min, b_v_max],
                ],
            );
            (fx + 5.0 / 16.0, y1 - 0.5 / 16.0, fz + 0.5)
        }
        _ => {
            // Wall East (+X): wall is at x = fx + 1.0
            let x0 = fx + 10.0 / 16.0;
            let x1 = fx + 12.0 / 16.0;
            let z0 = fz + 0.5 - half_w;
            let z1 = fz + 0.5 + half_w;
            let y0 = fy + 2.0 / 16.0;
            let y1 = fy + 12.0 / 16.0;
            push_torch_stick_box(
                buffers,
                x0,
                y0,
                z0,
                x1,
                y1,
                z1,
                texture_layer,
                frame_count,
                tint_color,
            );
            // Wall bracket connecting torch (x = x1) to wall (x = fx + 1.0)
            let y_b0 = fy + 3.0 / 16.0;
            let y_b1 = fy + 11.0 / 16.0;
            let bz = fz + 0.5;
            let wall_x = fx + 1.0;
            // +Z side of bracket
            push_quad_face_uvs(
                buffers,
                [
                    [wall_x, y_b0, bz],
                    [wall_x, y_b1, bz],
                    [x1, y_b1, bz],
                    [x1, y_b0, bz],
                ],
                [0.0, 0.0, 1.0],
                texture_layer,
                frame_count,
                tint_color,
                [
                    [b_u_max, b_v_max],
                    [b_u_max, b_v_min],
                    [b_u_min, b_v_min],
                    [b_u_min, b_v_max],
                ],
            );
            // -Z side of bracket
            push_quad_face_uvs(
                buffers,
                [
                    [x1, y_b0, bz],
                    [x1, y_b1, bz],
                    [wall_x, y_b1, bz],
                    [wall_x, y_b0, bz],
                ],
                [0.0, 0.0, -1.0],
                texture_layer,
                frame_count,
                tint_color,
                [
                    [b_u_min, b_v_max],
                    [b_u_min, b_v_min],
                    [b_u_max, b_v_min],
                    [b_u_max, b_v_max],
                ],
            );
            (fx + 11.0 / 16.0, y1 - 0.5 / 16.0, fz + 0.5)
        }
    };
    if let Some(flame) = flame_info {
        push_flame_cross_quads(
            buffers,
            flame_cx,
            flame_cy,
            flame_cz,
            1.6 / 16.0,
            6.0 / 16.0,
            flame,
            [1.0, 1.0, 1.0, 0.0],
        );
    }
}
/// Renders a 3D Campfire:
/// - 2 bottom horizontal logs along X (4x4x16 px)
///
/// 3D campfire model (lit and unlit):
/// - 2 bottom logs along Z (`[1,0,0]..[5,4,16]` and `[11,0,0]..[15,4,16]`)
/// - 2 upper logs along X (`[0,3,11]..[16,7,15]` and `[0,3,1]..[16,7,5]`)
/// - Flush central glowing coal bed (`[5,0,0]..[11,1,16]`) when lit — zero overlap/flickering
/// - Animated crossed diagonal fire planes (`[0.8..15.2, 1..17]`) when `is_lit` is true
pub fn mesh_campfire(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    is_lit: bool,
    log_layer: u16,
    lit_layer: u16,
    lit_frames: f32,
    fire_layer: u16,
    fire_frames: f32,
) {
    let neutral_tint = [1.0, 1.0, 1.0, 1.0];
    let emissive_lit = -lit_frames.max(1.0);
    let log_end = (log_layer, 1.0, [0.0, 4.0, 4.0, 8.0], 0u8);
    let log_side = (log_layer, 1.0, [0.0, 0.0, 16.0, 4.0], 0u8);
    let log_side_flip = (log_layer, 1.0, [16.0, 0.0, 0.0, 4.0], 0u8);
    let log_up90 = (log_layer, 1.0, [0.0, 0.0, 16.0, 4.0], 1u8);
    let log_up180 = (log_layer, 1.0, [0.0, 0.0, 16.0, 4.0], 2u8);

    let lit_side = (lit_layer, emissive_lit, [0.0, 1.0, 16.0, 5.0], 0u8);
    let lit_side_flip = (lit_layer, emissive_lit, [16.0, 1.0, 0.0, 5.0], 0u8);
    let lit_side_hi = (lit_layer, emissive_lit, [0.0, 0.0, 16.0, 4.0], 0u8);
    let lit_down = (lit_layer, emissive_lit, [0.0, 4.0, 16.0, 8.0], 0u8);

    #[derive(Clone, Copy)]
    struct CfFace(u16, f32, [f32; 4], u8);
    let cf = |t: (u16, f32, [f32; 4], u8)| CfFace(t.0, t.1, t.2, t.3);

    let emit_face_box = |buf: &mut MeshBuffers,
                         from: [f32; 3],
                         to: [f32; 3],
                         north: Option<CfFace>,
                         east: Option<CfFace>,
                         south: Option<CfFace>,
                         west: Option<CfFace>,
                         up: Option<CfFace>,
                         down: Option<CfFace>| {
        let (x0, y0, z0) = (
            fx + from[0] / 16.0,
            fy + from[1] / 16.0,
            fz + from[2] / 16.0,
        );
        let (x1, y1, z1) = (fx + to[0] / 16.0, fy + to[1] / 16.0, fz + to[2] / 16.0);
        let side_uv = |r: [f32; 4]| {
            let (u1, v1, u2, v2) = (r[0] / 16.0, r[1] / 16.0, r[2] / 16.0, r[3] / 16.0);
            [[u1, v2], [u1, v1], [u2, v1], [u2, v2]]
        };
        let side_uv_rev = |r: [f32; 4]| {
            let (u1, v1, u2, v2) = (r[0] / 16.0, r[1] / 16.0, r[2] / 16.0, r[3] / 16.0);
            [[u2, v2], [u2, v1], [u1, v1], [u1, v2]]
        };
        let flat_uv = |r: [f32; 4], rot: u8| {
            let (u1, v1, u2, v2) = (r[0] / 16.0, r[1] / 16.0, r[2] / 16.0, r[3] / 16.0);
            match rot & 3 {
                1 => [[u1, v2], [u2, v2], [u2, v1], [u1, v1]], // 90° CW
                2 => [[u2, v2], [u2, v1], [u1, v1], [u1, v2]], // 180°
                3 => [[u2, v1], [u1, v1], [u1, v2], [u2, v2]], // 270° CW
                _ => [[u1, v1], [u1, v2], [u2, v2], [u2, v1]], // 0°
            }
        };

        if let Some(f) = north {
            push_quad_face_uvs(
                buf,
                [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]],
                [0.0, 0.0, -1.0],
                f.0,
                f.1,
                neutral_tint,
                side_uv(f.2),
            );
        }
        if let Some(f) = south {
            push_quad_face_uvs(
                buf,
                [[x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [x0, y0, z1]],
                [0.0, 0.0, 1.0],
                f.0,
                f.1,
                neutral_tint,
                side_uv(f.2),
            );
        }
        if let Some(f) = east {
            push_quad_face_uvs(
                buf,
                [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
                [1.0, 0.0, 0.0],
                f.0,
                f.1,
                neutral_tint,
                side_uv_rev(f.2),
            );
        }
        if let Some(f) = west {
            push_quad_face_uvs(
                buf,
                [[x0, y0, z1], [x0, y1, z1], [x0, y1, z0], [x0, y0, z0]],
                [-1.0, 0.0, 0.0],
                f.0,
                f.1,
                neutral_tint,
                side_uv_rev(f.2),
            );
        }
        if let Some(f) = up {
            push_quad_face_uvs(
                buf,
                [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
                [0.0, 1.0, 0.0],
                f.0,
                f.1,
                neutral_tint,
                flat_uv(f.2, f.3),
            );
        }
        if let Some(f) = down {
            push_quad_face_uvs(
                buf,
                [[x0, y0, z1], [x0, y0, z0], [x1, y0, z0], [x1, y0, z1]],
                [0.0, -1.0, 0.0],
                f.0,
                f.1,
                neutral_tint,
                flat_uv(f.2, f.3),
            );
        }
    };

    // 1. Bottom log 1 along Z: [1, 0, 0]..[5, 4, 16]
    emit_face_box(
        buffers,
        [1.0, 0.0, 0.0],
        [5.0, 4.0, 16.0],
        Some(cf(log_end)),
        Some(cf(if is_lit { lit_side } else { log_side })),
        Some(cf(log_end)),
        Some(cf(log_side_flip)),
        Some(cf(log_up90)),
        Some(cf(log_up90)),
    );

    // 2. Bottom log 2 along Z: [11, 0, 0]..[15, 4, 16]
    emit_face_box(
        buffers,
        [11.0, 0.0, 0.0],
        [15.0, 4.0, 16.0],
        Some(cf(log_end)),
        Some(cf(log_side)),
        Some(cf(log_end)),
        Some(cf(if is_lit { lit_side_flip } else { log_side_flip })),
        Some(cf(log_up90)),
        Some(cf(log_up90)),
    );

    // 3. Upper log 1 along X: [0, 3, 11]..[16, 7, 15]
    emit_face_box(
        buffers,
        [0.0, 3.0, 11.0],
        [16.0, 7.0, 15.0],
        Some(cf(if is_lit { lit_side_flip } else { log_side_flip })),
        Some(cf(log_end)),
        Some(cf(if is_lit { lit_side_hi } else { log_side })),
        Some(cf(log_end)),
        Some(cf(log_up180)),
        Some(cf(if is_lit { lit_down } else { log_side })),
    );

    // 4. Upper log 2 along X: [0, 3, 1]..[16, 7, 5]
    emit_face_box(
        buffers,
        [0.0, 3.0, 1.0],
        [16.0, 7.0, 5.0],
        Some(cf(if is_lit { lit_side_hi } else { log_side })),
        Some(cf(log_end)),
        Some(cf(if is_lit { lit_side_flip } else { log_side_flip })),
        Some(cf(log_end)),
        Some(cf(log_up180)),
        Some(cf(if is_lit { lit_down } else { log_side })),
    );

    // 5. Flush central glowing coal bed (lit only — zero overlap!)
    if is_lit {
        emit_face_box(
            buffers,
            [5.0, 0.0, 0.0],
            [11.0, 1.0, 16.0],
            Some(cf((log_layer, 1.0, [0.0, 15.0, 6.0, 16.0], 0u8))),
            None,
            Some(cf((log_layer, 1.0, [10.0, 15.0, 16.0, 16.0], 0u8))),
            None,
            Some(cf((lit_layer, emissive_lit, [0.0, 8.0, 16.0, 14.0], 1u8))),
            Some(cf((log_layer, 1.0, [0.0, 8.0, 16.0, 14.0], 1u8))),
        );
    }

    // 6. Animated crossed diagonal fire flames (only when lit)
    if is_lit {
        let fire_tint = [1.0, 1.0, 1.0, 6.0];
        let inset = 0.8 / 16.0;
        let x0 = fx + inset;
        let x1 = fx + 1.0 - inset;
        let y0 = fy + 1.0 / 16.0;
        let y1 = fy + 17.0 / 16.0;
        let z0 = fz + inset;
        let z1 = fz + 1.0 - inset;

        let uvs = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let uvs_rev = [[1.0, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]];

        let emissive_fire_frames = -fire_frames.max(1.0);
        let diag_a = [[x0, y0, z0], [x0, y1, z0], [x1, y1, z1], [x1, y0, z1]];
        let diag_a_rev = [[x1, y0, z1], [x1, y1, z1], [x0, y1, z0], [x0, y0, z0]];
        push_quad_face_uvs(
            buffers,
            diag_a,
            [0.0, 1.0, 0.0],
            fire_layer,
            emissive_fire_frames,
            fire_tint,
            uvs,
        );
        push_quad_face_uvs(
            buffers,
            diag_a_rev,
            [0.0, 1.0, 0.0],
            fire_layer,
            emissive_fire_frames,
            fire_tint,
            uvs_rev,
        );

        let diag_b = [[x0, y0, z1], [x0, y1, z1], [x1, y1, z0], [x1, y0, z0]];
        let diag_b_rev = [[x1, y0, z0], [x1, y1, z0], [x0, y1, z1], [x0, y0, z1]];
        push_quad_face_uvs(
            buffers,
            diag_b,
            [0.0, 1.0, 0.0],
            fire_layer,
            emissive_fire_frames,
            fire_tint,
            uvs,
        );
        push_quad_face_uvs(
            buffers,
            diag_b_rev,
            [0.0, 1.0, 0.0],
            fire_layer,
            emissive_fire_frames,
            fire_tint,
            uvs_rev,
        );
    }
}

/// Emits a 6-faced axis-aligned box in local voxel pixel coordinates (`0..=16`) with per-face UV rectangles.
#[allow(clippy::too_many_arguments)]
fn emit_pixel_box(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    min_px: [f32; 3],
    max_px: [f32; 3],
    layer: u16,
    frame_count: f32,
    tint: [f32; 4],
    uv_top: [f32; 4],
    uv_bot: [f32; 4],
    uv_side: [f32; 4],
) {
    let x0 = fx + min_px[0] / 16.0;
    let y0 = fy + min_px[1] / 16.0;
    let z0 = fz + min_px[2] / 16.0;
    let x1 = fx + max_px[0] / 16.0;
    let y1 = fy + max_px[1] / 16.0;
    let z1 = fz + max_px[2] / 16.0;

    let rect = |r: [f32; 4]| {
        let [u0, v0, u1, v1] = [r[0] / 16.0, r[1] / 16.0, r[2] / 16.0, r[3] / 16.0];
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]]
    };
    let s_uv = rect(uv_side);
    let t_uv = rect(uv_top);
    let b_uv = rect(uv_bot);

    // +Y (top)
    push_quad_face_uvs(
        buffers,
        [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
        [0.0, 1.0, 0.0],
        layer,
        frame_count,
        tint,
        t_uv,
    );
    // -Y (bottom)
    push_quad_face_uvs(
        buffers,
        [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        [0.0, -1.0, 0.0],
        layer,
        frame_count,
        tint,
        b_uv,
    );
    // +Z (south)
    push_quad_face_uvs(
        buffers,
        [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        [0.0, 0.0, 1.0],
        layer,
        frame_count,
        tint,
        s_uv,
    );
    // -Z (north)
    push_quad_face_uvs(
        buffers,
        [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
        [0.0, 0.0, -1.0],
        layer,
        frame_count,
        tint,
        s_uv,
    );
    // +X (east)
    push_quad_face_uvs(
        buffers,
        [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
        [1.0, 0.0, 0.0],
        layer,
        frame_count,
        tint,
        s_uv,
    );
    // -X (west)
    push_quad_face_uvs(
        buffers,
        [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        [-1.0, 0.0, 0.0],
        layer,
        frame_count,
        tint,
        s_uv,
    );
}

/// Emits two crossed double-sided diagonal planes centered inside a flower pot
/// (scaled cleanly in 0..16 texel coordinates with rigid foliage lighting).
#[allow(clippy::too_many_arguments)]
fn emit_potted_cross(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    y_min_px: f32,
    y_max_px: f32,
    half_span_px: f32,
    layer: u16,
    frame_count: f32,
) {
    const PX: f32 = 1.0 / 16.0;
    const INV_SQRT2: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let d = half_span_px * INV_SQRT2;
    let cx = fx + 8.0 * PX;
    let cz = fz + 8.0 * PX;
    let y0 = fy + y_min_px * PX;
    let y1 = fy + y_max_px * PX;
    let dx = d * PX;
    let n_up = [0.0, 1.0, 0.0];
    let tint = [1.0, 1.0, 1.0, 6.0];
    let uv = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let uv_rev = [[1.0, 1.0], [0.0, 1.0], [0.0, 0.0], [1.0, 0.0]];

    let planes = [
        [
            [cx - dx, y0, cz - dx],
            [cx + dx, y0, cz + dx],
            [cx + dx, y1, cz + dx],
            [cx - dx, y1, cz - dx],
        ],
        [
            [cx - dx, y0, cz + dx],
            [cx + dx, y0, cz - dx],
            [cx + dx, y1, cz - dx],
            [cx - dx, y1, cz + dx],
        ],
    ];
    for pts in planes {
        push_quad_face_uvs(buffers, pts, n_up, layer, frame_count, tint, uv);
        push_quad_face_uvs(
            buffers,
            [pts[1], pts[0], pts[3], pts[2]],
            n_up,
            layer,
            frame_count,
            tint,
            uv_rev,
        );
    }
}

/// Terracotta flower pot: 6x6x6 hollow rim with inner soil bed (`y = 4/16`).
#[allow(clippy::too_many_arguments)]
pub fn mesh_flower_pot(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    pot_layer: u16,
    dirt_layer: u16,
    potted_layer: Option<(u16, f32)>,
) {
    let tint = [1.0, 1.0, 1.0, 0.0];
    // 4 outer 1px terracotta walls forming the hollow 6x6x6 pot [5..11, 0..6, 5..11]
    // North wall [5..11, 0..6, 5..6]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [5.0, 0.0, 5.0],
        [11.0, 6.0, 6.0],
        pot_layer,
        1.0,
        tint,
        [5.0, 5.0, 11.0, 6.0],
        [5.0, 10.0, 11.0, 11.0],
        [5.0, 10.0, 11.0, 16.0],
    );
    // South wall [5..11, 0..6, 10..11]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [5.0, 0.0, 10.0],
        [11.0, 6.0, 11.0],
        pot_layer,
        1.0,
        tint,
        [5.0, 10.0, 11.0, 11.0],
        [5.0, 15.0, 11.0, 16.0],
        [5.0, 10.0, 11.0, 16.0],
    );
    // West wall [5..6, 0..6, 6..10]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [5.0, 0.0, 6.0],
        [6.0, 6.0, 10.0],
        pot_layer,
        1.0,
        tint,
        [5.0, 6.0, 6.0, 10.0],
        [5.0, 11.0, 6.0, 15.0],
        [6.0, 10.0, 10.0, 16.0],
    );
    // East wall [10..11, 0..6, 6..10]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [10.0, 0.0, 6.0],
        [11.0, 6.0, 10.0],
        pot_layer,
        1.0,
        tint,
        [10.0, 6.0, 11.0, 10.0],
        [10.0, 11.0, 11.0, 15.0],
        [6.0, 10.0, 10.0, 16.0],
    );
    // Bottom base [6..10, 0..1, 6..10]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [6.0, 0.0, 6.0],
        [10.0, 1.0, 10.0],
        pot_layer,
        1.0,
        tint,
        [6.0, 11.0, 10.0, 15.0],
        [6.0, 11.0, 10.0, 15.0],
        [6.0, 14.0, 10.0, 16.0],
    );
    // Inner soil bed [6..10, 1..4, 6..10]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [6.0, 1.0, 6.0],
        [10.0, 4.0, 10.0],
        dirt_layer,
        1.0,
        tint,
        [4.0, 4.0, 12.0, 12.0],
        [4.0, 4.0, 12.0, 12.0],
        [4.0, 4.0, 12.0, 12.0],
    );
    if let Some((layer, fc)) = potted_layer {
        emit_potted_cross(buffers, fx, fy, fz, 4.0, 16.0, 5.4, layer, fc);
    }
}

/// Wide stepped square terracotta planter (same 6/16 height as regular FlowerPot,
/// 12/16 lower body with overhanging 14/16 rim collar and recessed loam soil bed).
#[allow(clippy::too_many_arguments)]
pub fn mesh_flower_pot_large(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    pot_layer: u16,
    dirt_layer: u16,
    potted_layers: Option<((u16, f32), (u16, f32))>,
) {
    let tint = [1.0, 1.0, 1.0, 0.0];

    // 1. Lower stepped body [2..14, 0..4, 2..14] with 2px thick walls & bottom base
    // North wall
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [2.0, 0.0, 2.0],
        [14.0, 4.0, 4.0],
        pot_layer,
        1.0,
        tint,
        [2.0, 0.0, 14.0, 2.0],
        [2.0, 14.0, 14.0, 16.0],
        [2.0, 10.0, 14.0, 14.0],
    );
    // South wall
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [2.0, 0.0, 12.0],
        [14.0, 4.0, 14.0],
        pot_layer,
        1.0,
        tint,
        [2.0, 0.0, 14.0, 2.0],
        [2.0, 14.0, 14.0, 16.0],
        [2.0, 10.0, 14.0, 14.0],
    );
    // West wall
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [2.0, 0.0, 4.0],
        [4.0, 4.0, 12.0],
        pot_layer,
        1.0,
        tint,
        [1.0, 0.0, 3.0, 8.0],
        [2.0, 14.0, 10.0, 16.0],
        [4.0, 10.0, 12.0, 14.0],
    );
    // East wall
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [12.0, 0.0, 4.0],
        [14.0, 4.0, 12.0],
        pot_layer,
        1.0,
        tint,
        [1.0, 0.0, 3.0, 8.0],
        [2.0, 14.0, 10.0, 16.0],
        [4.0, 10.0, 12.0, 14.0],
    );
    // Bottom base [4..12, 0..1, 4..12]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [4.0, 0.0, 4.0],
        [12.0, 1.0, 12.0],
        pot_layer,
        1.0,
        tint,
        [4.0, 0.0, 12.0, 8.0],
        [4.0, 14.0, 12.0, 16.0],
        [4.0, 14.0, 12.0, 16.0],
    );

    // 2. Upper overhanging rim collar [1..15, 4..6, 1..15] with 2px thick walls & hollow [3..13]
    // North rim
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [1.0, 4.0, 1.0],
        [15.0, 6.0, 3.0],
        pot_layer,
        1.0,
        tint,
        [1.0, 0.0, 15.0, 2.0],
        [1.0, 14.0, 15.0, 16.0],
        [1.0, 8.0, 15.0, 10.0],
    );
    // South rim
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [1.0, 4.0, 13.0],
        [15.0, 6.0, 15.0],
        pot_layer,
        1.0,
        tint,
        [1.0, 2.0, 15.0, 4.0],
        [1.0, 14.0, 15.0, 16.0],
        [1.0, 8.0, 15.0, 10.0],
    );
    // West rim
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [1.0, 4.0, 3.0],
        [3.0, 6.0, 13.0],
        pot_layer,
        1.0,
        tint,
        [1.0, 0.0, 3.0, 8.0],
        [1.0, 14.0, 11.0, 16.0],
        [3.0, 8.0, 13.0, 10.0],
    );
    // East rim
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [13.0, 4.0, 3.0],
        [15.0, 6.0, 13.0],
        pot_layer,
        1.0,
        tint,
        [13.0, 0.0, 15.0, 8.0],
        [1.0, 14.0, 11.0, 16.0],
        [3.0, 8.0, 13.0, 10.0],
    );

    // 3. Recessed inner loam dirt bed [3..13, 1..4.5, 3..13]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [3.0, 1.0, 3.0],
        [13.0, 4.5, 13.0],
        dirt_layer,
        1.0,
        tint,
        [3.0, 3.0, 13.0, 13.0],
        [3.0, 3.0, 13.0, 13.0],
        [3.0, 11.5, 13.0, 15.0],
    );
    if let Some(((body_layer, body_fc), (tip_layer, tip_fc))) = potted_layers {
        emit_potted_cross(buffers, fx, fy, fz, 4.5, 15.5, 5.5, body_layer, body_fc);
        emit_potted_cross(buffers, fx, fy, fz, 15.5, 26.5, 5.5, tip_layer, tip_fc);
    }
}

/// Rotating brass-stand world globe (`deco_globe_stand` stays fixed while the inner globe spins).
#[allow(clippy::too_many_arguments)]
pub fn mesh_globe(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    stand_layer: u16,
    ball_a_layer: u16,
    ball_b_layer: u16,
) {
    let tint = [1.0, 1.0, 1.0, 0.0];

    // 1. Fixed brass base plate [5..11, 0..2, 5..11]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [5.0, 0.0, 5.0],
        [11.0, 2.0, 11.0],
        stand_layer,
        1.0,
        tint,
        [0.0, 8.0, 6.0, 14.0],
        [0.0, 8.0, 6.0, 14.0],
        [5.0, 14.0, 11.0, 16.0],
    );
    // 2. Fixed pedestal stem [7..9, 2..4, 7..9]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [7.0, 2.0, 7.0],
        [9.0, 4.0, 9.0],
        stand_layer,
        1.0,
        tint,
        [7.0, 12.0, 9.0, 14.0],
        [7.0, 12.0, 9.0, 14.0],
        [7.0, 12.0, 9.0, 14.0],
    );
    // 3. Fixed C-bracket cradling the globe (bottom arm, side spine, top arm)
    for (p0, p1, uv) in [
        ([7.0, 4.0, 7.5], [14.0, 5.0, 8.5], [9.0, 9.0, 16.0, 10.0]),
        ([13.0, 4.0, 7.5], [14.0, 14.0, 8.5], [15.0, 0.0, 16.0, 10.0]),
        ([7.0, 13.0, 7.5], [14.0, 14.0, 8.5], [9.0, 0.0, 16.0, 1.0]),
    ] {
        emit_pixel_box(
            buffers,
            fx,
            fy,
            fz,
            p0,
            p1,
            stand_layer,
            1.0,
            tint,
            uv,
            uv,
            uv,
        );
    }

    // 4. 8x8x8 Globe cube [4..12, 5..13, 4..12] mapped across deco_globe_ball_a & deco_globe_ball_b
    let x0 = fx + 4.0 / 16.0;
    let y0 = fy + 5.0 / 16.0;
    let z0 = fz + 4.0 / 16.0;
    let x1 = fx + 12.0 / 16.0;
    let y1 = fy + 13.0 / 16.0;
    let z1 = fz + 12.0 / 16.0;
    let rect = |r: [f32; 4]| {
        let [u0, v0, u1, v1] = [r[0] / 16.0, r[1] / 16.0, r[2] / 16.0, r[3] / 16.0];
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]]
    };

    let shift = (orientation % 4) as usize;
    let rotate_uv = |uv: [[f32; 2]; 4], rot: usize| -> [[f32; 2]; 4] {
        [
            uv[rot & 3],
            uv[(rot + 1) & 3],
            uv[(rot + 2) & 3],
            uv[(rot + 3) & 3],
        ]
    };

    // North Pole (+Y) -> ball_a [8..16, 0..8]
    push_quad_face_uvs(
        buffers,
        [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
        [0.0, 1.0, 0.0],
        ball_a_layer,
        1.0,
        tint,
        rotate_uv(rect([8.0, 0.0, 16.0, 8.0]), (4 - shift) & 3),
    );
    // South Pole (-Y) -> ball_b [0..8, 0..8]
    push_quad_face_uvs(
        buffers,
        [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        [0.0, -1.0, 0.0],
        ball_b_layer,
        1.0,
        tint,
        rotate_uv(rect([0.0, 0.0, 8.0, 8.0]), shift),
    );
    // 4 Equatorial faces (rotated with orientation)
    let faces = [
        (ball_a_layer, rect([0.0, 8.0, 8.0, 16.0])),
        (ball_a_layer, rect([8.0, 8.0, 16.0, 16.0])),
        (ball_b_layer, rect([0.0, 8.0, 8.0, 16.0])),
        (ball_b_layer, rect([8.0, 8.0, 16.0, 16.0])),
    ];
    let side_quads: [([[f32; 3]; 4], [f32; 3]); 4] = [
        (
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
            [0.0, 0.0, 1.0],
        ),
        (
            [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
            [1.0, 0.0, 0.0],
        ),
        (
            [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
            [0.0, 0.0, -1.0],
        ),
        (
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
            [-1.0, 0.0, 0.0],
        ),
    ];
    for (i, (verts, normal)) in side_quads.iter().enumerate() {
        let (layer, uv) = faces[(i + shift) % 4];
        push_quad_face_uvs(buffers, *verts, *normal, layer, 1.0, tint, uv);
    }
}

/// Standing wax candle (`2x6x2` body + crossed wick + optional emissive flame).
/// Unlit candles sample the left U column (`0..2`) of `deco_candle.png`;
/// lit candles sample the right U column (`14..16`) plus an emissive flame.
#[allow(clippy::too_many_arguments)]
pub fn mesh_candle(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    is_lit: bool,
    candle_layer: u16,
    flame_info: Option<FaceTextureInfo>,
) {
    let tint = [1.0, 1.0, 1.0, 0.0];
    let u0 = if is_lit { 14.0 } else { 0.0 };
    let u1 = u0 + 2.0;
    let rot = orientation & 3;
    let count = (((orientation >> 2) & 3) + 1) as usize;

    // Cluster coordinates: (x0, z0, height)
    let specs: &[(f32, f32, f32)] = match count {
        1 => &[(7.0, 7.0, 6.0)],
        2 => &[(5.0, 7.0, 5.0), (9.0, 6.0, 6.0)],
        3 => &[(7.0, 9.0, 3.0), (5.0, 7.0, 5.0), (8.0, 6.0, 6.0)],
        _ => &[
            (6.0, 8.0, 3.0),
            (9.0, 8.0, 5.0),
            (5.0, 5.0, 5.0),
            (8.0, 5.0, 6.0),
        ],
    };

    let rot_xz = |x: f32, z: f32| -> (f32, f32) {
        match rot {
            0 => (x, z),
            1 => (16.0 - z, x),
            2 => (16.0 - x, 16.0 - z),
            _ => (z, 16.0 - x),
        }
    };

    for &(bx0, bz0, h) in specs {
        let (ax, az) = rot_xz(bx0, bz0);
        let (bx, bz) = rot_xz(bx0 + 2.0, bz0 + 2.0);
        let rx0 = ax.min(bx);
        let rx1 = ax.max(bx);
        let rz0 = az.min(bz);
        let rz1 = az.max(bz);

        emit_pixel_box(
            buffers,
            fx,
            fy,
            fz,
            [rx0, 0.0, rz0],
            [rx1, h, rz1],
            candle_layer,
            1.0,
            tint,
            [u0, 6.0, u1, 8.0],
            [u0, 14.0, u1, 16.0],
            [u0, 8.0, u1, 8.0 + h],
        );

        let cx = (rx0 + rx1) * 0.5;
        let cz = (rz0 + rz1) * 0.5;
        // Crossed wick [cx-0.5..cx+0.5, h..h+1, cz-0.5..cz+0.5]
        let wx0 = fx + (cx - 0.5) / 16.0;
        let wx1 = fx + (cx + 0.5) / 16.0;
        let wy0 = fy + h / 16.0;
        let wy1 = fy + (h + 1.0) / 16.0;
        let wz0 = fz + (cz - 0.5) / 16.0;
        let wz1 = fz + (cz + 0.5) / 16.0;
        let wu0 = u0 / 16.0;
        let wu1 = (u0 + 1.0) / 16.0;
        let wick_uv = [
            [wu0, 6.0 / 16.0],
            [wu0, 5.0 / 16.0],
            [wu1, 5.0 / 16.0],
            [wu1, 6.0 / 16.0],
        ];
        for (a, b) in [
            (
                [
                    [wx0, wy0, wz0],
                    [wx0, wy1, wz0],
                    [wx1, wy1, wz1],
                    [wx1, wy0, wz1],
                ],
                [0.707, 0.0, -0.707],
            ),
            (
                [
                    [wx1, wy0, wz1],
                    [wx1, wy1, wz1],
                    [wx0, wy1, wz0],
                    [wx0, wy0, wz0],
                ],
                [-0.707, 0.0, 0.707],
            ),
            (
                [
                    [wx0, wy0, wz1],
                    [wx0, wy1, wz1],
                    [wx1, wy1, wz0],
                    [wx1, wy0, wz0],
                ],
                [0.707, 0.0, 0.707],
            ),
            (
                [
                    [wx1, wy0, wz0],
                    [wx1, wy1, wz0],
                    [wx0, wy1, wz1],
                    [wx0, wy0, wz1],
                ],
                [-0.707, 0.0, -0.707],
            ),
        ] {
            push_quad_face_uvs(buffers, a, b, candle_layer, 1.0, tint, wick_uv);
        }

        if is_lit && let Some(flame) = flame_info {
            push_flame_cross_quads(
                buffers,
                fx + cx / 16.0,
                fy + (h + 0.5) / 16.0,
                fz + cz / 16.0,
                1.4 / 16.0,
                4.8 / 16.0,
                flame,
                [1.0, 1.0, 1.0, 0.0],
            );
        }
    }
}

/// Meshes a 3D Ceramic Pot:
/// tapered 14×16 body (`deco_ceramic_pot_side`) topped by a 6×1 neck and 8×3 rim (`deco_ceramic_pot_base`).
#[allow(clippy::too_many_arguments)]
pub fn mesh_ceramic_pot(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    side_layer: u16,
    base_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    // Helper converting 32x32 pixel UV rects to 0..16 UV coords expected by `push_pebble_element`.
    let uv32 = |x0: f32, y0: f32, x1: f32, y1: f32| -> [f32; 4] {
        [x0 * 0.5, y0 * 0.5, x1 * 0.5, y1 * 0.5]
    };

    // 1. Body walls (side_layer, 14px opaque center of 16x16 texture)
    let full_side = [1.0, 0.0, 15.0, 16.0];
    let body_cap_uv = uv32(1.0, 14.0, 27.0, 25.5);
    // Emit sides with 14x16 inset body bounds [1..15, 0..16, 1..15]
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [1.0, 0.0, 1.0],
        [15.0, 16.0, 15.0],
        full_side,
        full_side,
        full_side,
        full_side,
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
        side_layer,
        frame_count,
        tint_color,
    );
    // Body top & bottom caps from `deco_ceramic_pot_base` (slightly inset vertically to avoid z-fighting)
    let rot_xz = |px: f32, pz: f32| -> (f32, f32) {
        match orientation % 4 {
            0 => (fx + px / 16.0, fz + pz / 16.0),
            1 => (fx + 1.0 - pz / 16.0, fz + px / 16.0),
            2 => (fx + 1.0 - px / 16.0, fz + 1.0 - pz / 16.0),
            _ => (fx + pz / 16.0, fz + 1.0 - px / 16.0),
        }
    };
    let cap_uv = [
        [body_cap_uv[0] / 16.0, body_cap_uv[3] / 16.0],
        [body_cap_uv[2] / 16.0, body_cap_uv[3] / 16.0],
        [body_cap_uv[2] / 16.0, body_cap_uv[1] / 16.0],
        [body_cap_uv[0] / 16.0, body_cap_uv[1] / 16.0],
    ];
    let (bx0, bz0) = rot_xz(1.0, 1.0);
    let (bx1, bz1) = rot_xz(15.0, 15.0);
    let (xmin, xmax) = (bx0.min(bx1), bx0.max(bx1));
    let (zmin, zmax) = (bz0.min(bz1), bz0.max(bz1));
    push_quad_face_uvs(
        buffers,
        [
            [xmin, fy + 1.0, zmax],
            [xmax, fy + 1.0, zmax],
            [xmax, fy + 1.0, zmin],
            [xmin, fy + 1.0, zmin],
        ],
        [0.0, 1.0, 0.0],
        base_layer,
        frame_count,
        tint_color,
        cap_uv,
    );
    push_quad_face_uvs(
        buffers,
        [
            [xmin, fy, zmin],
            [xmax, fy, zmin],
            [xmax, fy, zmax],
            [xmin, fy, zmax],
        ],
        [0.0, -1.0, 0.0],
        base_layer,
        frame_count,
        tint_color,
        cap_uv,
    );

    // 2. Narrow neck [5..11, 15.8..17.2, 5..11] using strictly opaque terracotta band
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [5.0, 15.8, 5.0],
        [11.0, 17.2, 11.0],
        uv32(0.0, 9.0, 12.0, 11.0),
        uv32(0.0, 9.0, 12.0, 11.0),
        uv32(0.0, 9.0, 12.0, 11.0),
        uv32(0.0, 9.0, 12.0, 11.0),
        uv32(8.0, 0.0, 16.0, 8.0),
        uv32(16.0, 0.0, 24.0, 8.0),
        base_layer,
        frame_count,
        tint_color,
    );

    // 3. Flared rim collar [4..12, 17..20, 4..12]
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [4.0, 17.0, 4.0],
        [12.0, 20.0, 12.0],
        uv32(0.0, 8.0, 8.0, 11.0),
        uv32(8.0, 8.0, 16.0, 11.0),
        uv32(16.0, 8.0, 24.0, 11.0),
        uv32(24.0, 8.0, 32.0, 11.0),
        uv32(8.0, 0.0, 16.0, 8.0),
        uv32(16.0, 0.0, 24.0, 8.0),
        base_layer,
        frame_count,
        tint_color,
    );
}

/// Meshes a 3D open Bucket with walls, recessed floor, and angled handle.
#[allow(clippy::too_many_arguments)]
pub fn mesh_bucket(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
    liquid_surface: Option<(u16, f32, [f32; 4])>,
) {
    // Bottom disk [5..11, 0..1, 5..11]
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [5.0, 0.0, 5.0],
        [11.0, 1.0, 11.0],
        [0.0, 1.0, 6.0, 2.0],
        [0.0, 1.0, 6.0, 2.0],
        [0.0, 1.0, 6.0, 2.0],
        [0.0, 1.0, 6.0, 2.0],
        [9.0, 6.0, 15.0, 12.0],
        [1.0, 10.0, 7.0, 16.0],
        texture_layer,
        frame_count,
        tint_color,
    );

    // North wall (-Z) [4..12, 0..8, 4..5]
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [4.0, 0.0, 4.0],
        [12.0, 8.0, 5.0],
        [0.0, 8.0, 8.0, 16.0],
        [7.0, 8.0, 8.0, 16.0],
        [0.0, 8.0, 8.0, 16.0],
        [0.0, 8.0, 1.0, 16.0],
        [0.0, 0.0, 8.0, 1.0],
        [0.0, 15.0, 8.0, 16.0],
        texture_layer,
        frame_count,
        tint_color,
    );

    // South wall (+Z) [4..12, 0..8, 11..12]
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [4.0, 0.0, 11.0],
        [12.0, 8.0, 12.0],
        [0.0, 8.0, 8.0, 16.0],
        [0.0, 8.0, 1.0, 16.0],
        [0.0, 8.0, 8.0, 16.0],
        [7.0, 8.0, 8.0, 16.0],
        [0.0, 7.0, 8.0, 8.0],
        [0.0, 15.0, 8.0, 16.0],
        texture_layer,
        frame_count,
        tint_color,
    );

    // East wall (+X) [11..12, 0..8, 5..11]
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [11.0, 0.0, 5.0],
        [12.0, 8.0, 11.0],
        [0.0, 0.0, 0.0, 0.0],
        [1.0, 8.0, 7.0, 16.0],
        [0.0, 0.0, 0.0, 0.0],
        [1.0, 8.0, 7.0, 16.0],
        [7.0, 1.0, 8.0, 7.0],
        [1.0, 15.0, 7.0, 16.0],
        texture_layer,
        frame_count,
        tint_color,
    );

    // West wall (-X) [4..5, 0..8, 5..11]
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [4.0, 0.0, 5.0],
        [5.0, 8.0, 11.0],
        [0.0, 0.0, 0.0, 0.0],
        [1.0, 8.0, 7.0, 16.0],
        [0.0, 0.0, 0.0, 0.0],
        [1.0, 8.0, 7.0, 16.0],
        [0.0, 1.0, 1.0, 7.0],
        [1.0, 15.0, 7.0, 16.0],
        texture_layer,
        frame_count,
        tint_color,
    );

    // 45-degree slanted handle ([3, -2.1, 5]..[13, -1.1, 11.9] rotated +45 deg around X at origin (8, -1, 15))
    let c = std::f32::consts::FRAC_1_SQRT_2;
    let oy = -1.0f32;
    let oz = 15.0f32;
    let xform = |px: f32, py: f32, pz: f32| -> [f32; 3] {
        let dy = py - oy;
        let dz = pz - oz;
        let ry = (oy + dy * c - dz * c) / 16.0;
        let rz = (oz + dy * c + dz * c) / 16.0;
        let rx = px / 16.0;
        let (ax, az) = match orientation % 4 {
            0 => (rx, rz),
            1 => (1.0 - rz, rx),
            2 => (1.0 - rx, 1.0 - rz),
            _ => (rz, 1.0 - rx),
        };
        [fx + ax, fy + ry.max(0.002), fz + az]
    };
    let h_u0 = 8.0 / 16.0;
    let h_u1 = 1.0;
    let h_v0 = 1.0 / 16.0;
    let h_v1 = 2.0 / 16.0;
    let h_uv = [[h_u0, h_v1], [h_u1, h_v1], [h_u1, h_v0], [h_u0, h_v0]];
    let s_uv = [
        [9.0 / 16.0, 1.0 / 16.0],
        [1.0, 1.0 / 16.0],
        [1.0, 0.0],
        [9.0 / 16.0, 0.0],
    ];

    let emit_handle_part = |buf: &mut MeshBuffers, x0: f32, x1: f32, z0: f32, z1: f32| {
        let y0 = -2.1;
        let y1 = -1.1;
        // Top/Bottom faces of handle bar
        push_quad_face_uvs(
            buf,
            [
                xform(x0, y1, z1),
                xform(x1, y1, z1),
                xform(x1, y1, z0),
                xform(x0, y1, z0),
            ],
            [0.0, c, c],
            texture_layer,
            frame_count,
            tint_color,
            h_uv,
        );
        push_quad_face_uvs(
            buf,
            [
                xform(x0, y0, z0),
                xform(x1, y0, z0),
                xform(x1, y0, z1),
                xform(x0, y0, z1),
            ],
            [0.0, -c, -c],
            texture_layer,
            frame_count,
            tint_color,
            h_uv,
        );
        // Front/Back faces
        push_quad_face_uvs(
            buf,
            [
                xform(x0, y0, z1),
                xform(x1, y0, z1),
                xform(x1, y1, z1),
                xform(x0, y1, z1),
            ],
            [0.0, -c, c],
            texture_layer,
            frame_count,
            tint_color,
            h_uv,
        );
        push_quad_face_uvs(
            buf,
            [
                xform(x1, y0, z0),
                xform(x0, y0, z0),
                xform(x0, y1, z0),
                xform(x1, y1, z0),
            ],
            [0.0, c, -c],
            texture_layer,
            frame_count,
            tint_color,
            h_uv,
        );
        // Left/Right faces
        push_quad_face_uvs(
            buf,
            [
                xform(x1, y0, z1),
                xform(x1, y0, z0),
                xform(x1, y1, z0),
                xform(x1, y1, z1),
            ],
            [1.0, 0.0, 0.0],
            texture_layer,
            frame_count,
            tint_color,
            s_uv,
        );
        push_quad_face_uvs(
            buf,
            [
                xform(x0, y0, z0),
                xform(x0, y0, z1),
                xform(x0, y1, z1),
                xform(x0, y1, z0),
            ],
            [-1.0, 0.0, 0.0],
            texture_layer,
            frame_count,
            tint_color,
            s_uv,
        );
    };

    // Outer grip bar [3..13, 10.9..11.9]
    emit_handle_part(buffers, 3.0, 4.0, 5.0, 11.9);
    emit_handle_part(buffers, 12.0, 13.0, 5.0, 11.9);
    emit_handle_part(buffers, 3.0, 13.0, 10.9, 11.9);

    // Optional filled liquid surface inside the bucket cavity [5..11, 6.5, 5..11]
    if let Some((liq_layer, liq_fc, liq_tint)) = liquid_surface {
        let min_x = fx + 5.0 / 16.0;
        let max_x = fx + 11.0 / 16.0;
        let min_z = fz + 5.0 / 16.0;
        let max_z = fz + 11.0 / 16.0;
        let ly = fy + 6.5 / 16.0;
        push_quad_face_uvs(
            buffers,
            [
                [min_x, ly, max_z],
                [max_x, ly, max_z],
                [max_x, ly, min_z],
                [min_x, ly, min_z],
            ],
            [0.0, 1.0, 0.0],
            liq_layer,
            liq_fc,
            liq_tint,
            [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        );
    }
}

/// Meshes an iron/brass saucer Candle Holder with socket cup, side ring handle,
/// and a seated wax candle inside.
#[allow(clippy::too_many_arguments)]
pub fn mesh_candle_holder(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    is_lit: bool,
    holder_layer: u16,
    candle_layer: u16,
    flame_info: Option<FaceTextureInfo>,
) {
    let tint = [1.0, 1.0, 1.0, 0.0];
    // Saucer base [5..11, 0..1, 5..11]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [5.0, 0.0, 5.0],
        [11.0, 1.0, 11.0],
        holder_layer,
        1.0,
        tint,
        [0.0, 10.0, 6.0, 16.0],
        [0.0, 10.0, 6.0, 16.0],
        [0.0, 12.0, 6.0, 13.0],
    );
    // Socket cup [6.5..9.5, 1..2.5, 6.5..9.5]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [6.5, 1.0, 6.5],
        [9.5, 2.5, 9.5],
        holder_layer,
        1.0,
        tint,
        [7.0, 7.0, 10.0, 10.0],
        [7.0, 7.0, 10.0, 10.0],
        [8.0, 13.0, 12.0, 15.0],
    );
    // Side ring handle [11..13, 0.5..2.5, 7.5..8.5]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [11.0, 0.5, 7.5],
        [13.0, 2.5, 8.5],
        holder_layer,
        1.0,
        tint,
        [0.0, 2.0, 3.0, 3.0],
        [0.0, 4.0, 3.0, 5.0],
        [0.0, 2.0, 3.0, 5.0],
    );
    // Seated candle resting inside the cup
    mesh_candle(
        buffers,
        fx,
        fy + 2.0 / 16.0,
        fz,
        0,
        is_lit,
        candle_layer,
        flame_info,
    );
}

/// Meshes a full-footprint block with a recessed top rim (Barrel, Crates, TNT).
#[allow(clippy::too_many_arguments)]
pub fn mesh_recessed_box(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    rim_px: f32,
    top_layer: u16,
    bottom_layer: u16,
    side_layer: u16,
    frame_count: f32,
    top_tint: [f32; 4],
    bottom_tint: [f32; 4],
    side_tint: [f32; 4],
    is_neighbor_solid: &impl Fn(IVec3) -> bool,
) {
    let r = rim_px / 16.0;
    let y0 = fy;
    let y_top = fy + 1.0;
    let y_in = fy + 1.0 - r;
    let full_uv = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];

    // Outer 4 side walls
    if !is_neighbor_solid(IVec3::X) {
        push_quad_face_uvs(
            buffers,
            [
                [fx + 1.0, y0, fz],
                [fx + 1.0, y_top, fz],
                [fx + 1.0, y_top, fz + 1.0],
                [fx + 1.0, y0, fz + 1.0],
            ],
            [1.0, 0.0, 0.0],
            side_layer,
            frame_count,
            side_tint,
            full_uv,
        );
    }
    if !is_neighbor_solid(IVec3::NEG_X) {
        push_quad_face_uvs(
            buffers,
            [
                [fx, y0, fz + 1.0],
                [fx, y_top, fz + 1.0],
                [fx, y_top, fz],
                [fx, y0, fz],
            ],
            [-1.0, 0.0, 0.0],
            side_layer,
            frame_count,
            side_tint,
            full_uv,
        );
    }
    if !is_neighbor_solid(IVec3::Z) {
        push_quad_face_uvs(
            buffers,
            [
                [fx + 1.0, y0, fz + 1.0],
                [fx + 1.0, y_top, fz + 1.0],
                [fx, y_top, fz + 1.0],
                [fx, y0, fz + 1.0],
            ],
            [0.0, 0.0, 1.0],
            side_layer,
            frame_count,
            side_tint,
            full_uv,
        );
    }
    if !is_neighbor_solid(IVec3::NEG_Z) {
        push_quad_face_uvs(
            buffers,
            [
                [fx, y0, fz],
                [fx, y_top, fz],
                [fx + 1.0, y_top, fz],
                [fx + 1.0, y0, fz],
            ],
            [0.0, 0.0, -1.0],
            side_layer,
            frame_count,
            side_tint,
            full_uv,
        );
    }
    if !is_neighbor_solid(IVec3::NEG_Y) {
        let bot_uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        push_quad_face_uvs(
            buffers,
            [
                [fx, y0, fz],
                [fx + 1.0, y0, fz],
                [fx + 1.0, y0, fz + 1.0],
                [fx, y0, fz + 1.0],
            ],
            [0.0, -1.0, 0.0],
            bottom_layer,
            frame_count,
            bottom_tint,
            bot_uv,
        );
    }

    if !is_neighbor_solid(IVec3::Y) {
        let emit_top =
            |buf: &mut MeshBuffers, u0: f32, v0: f32, u1: f32, v1: f32, y: f32, t: [f32; 4]| {
                let uvs = [[u0, v1], [u1, v1], [u1, v0], [u0, v0]];
                push_quad_face_uvs(
                    buf,
                    [
                        [fx + u0, y, fz + v1],
                        [fx + u1, y, fz + v1],
                        [fx + u1, y, fz + v0],
                        [fx + u0, y, fz + v0],
                    ],
                    [0.0, 1.0, 0.0],
                    top_layer,
                    frame_count,
                    t,
                    uvs,
                );
            };
        // 4 top rim strips
        emit_top(buffers, 0.0, 0.0, r, 1.0, y_top, top_tint);
        emit_top(buffers, 1.0 - r, 0.0, 1.0, 1.0, y_top, top_tint);
        emit_top(buffers, r, 0.0, 1.0 - r, r, y_top, top_tint);
        emit_top(buffers, r, 1.0 - r, 1.0 - r, 1.0, y_top, top_tint);

        // Recessed inner top face (slightly darkened for depth)
        let inner_tint = [
            top_tint[0] * 0.90,
            top_tint[1] * 0.90,
            top_tint[2] * 0.90,
            top_tint[3],
        ];
        emit_top(buffers, r, r, 1.0 - r, 1.0 - r, y_in, inner_tint);

        // 4 inner vertical recess step walls using top rim rows of side_layer
        let step_uv = [[r, r], [r, 0.0], [1.0 - r, 0.0], [1.0 - r, r]];
        let step_tint = [
            side_tint[0] * 0.80,
            side_tint[1] * 0.80,
            side_tint[2] * 0.80,
            side_tint[3],
        ];
        // West step (+X)
        push_quad_face_uvs(
            buffers,
            [
                [fx + r, y_in, fz + r],
                [fx + r, y_top, fz + r],
                [fx + r, y_top, fz + 1.0 - r],
                [fx + r, y_in, fz + 1.0 - r],
            ],
            [1.0, 0.0, 0.0],
            side_layer,
            frame_count,
            step_tint,
            step_uv,
        );
        // East step (-X)
        push_quad_face_uvs(
            buffers,
            [
                [fx + 1.0 - r, y_in, fz + 1.0 - r],
                [fx + 1.0 - r, y_top, fz + 1.0 - r],
                [fx + 1.0 - r, y_top, fz + r],
                [fx + 1.0 - r, y_in, fz + r],
            ],
            [-1.0, 0.0, 0.0],
            side_layer,
            frame_count,
            step_tint,
            step_uv,
        );
        // North step (+Z)
        push_quad_face_uvs(
            buffers,
            [
                [fx + 1.0 - r, y_in, fz + r],
                [fx + 1.0 - r, y_top, fz + r],
                [fx + r, y_top, fz + r],
                [fx + r, y_in, fz + r],
            ],
            [0.0, 0.0, 1.0],
            side_layer,
            frame_count,
            step_tint,
            step_uv,
        );
        // South step (-Z)
        push_quad_face_uvs(
            buffers,
            [
                [fx + r, y_in, fz + 1.0 - r],
                [fx + r, y_top, fz + 1.0 - r],
                [fx + 1.0 - r, y_top, fz + 1.0 - r],
                [fx + 1.0 - r, y_in, fz + 1.0 - r],
            ],
            [0.0, 0.0, -1.0],
            side_layer,
            frame_count,
            step_tint,
            step_uv,
        );
    }
}

/// Emits a 3D pixel-coordinate box allowing separate top, bottom, and side texture layers.
#[allow(clippy::too_many_arguments)]
fn emit_box_layered(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    min_px: [f32; 3],
    max_px: [f32; 3],
    top_layer: u16,
    bot_layer: u16,
    side_layer: u16,
    frame_count: f32,
    top_tint: [f32; 4],
    bot_tint: [f32; 4],
    side_tint: [f32; 4],
    uv_top: [f32; 4],
    uv_bot: [f32; 4],
    uv_side: [f32; 4],
) {
    let x0 = fx + min_px[0] / 16.0;
    let y0 = fy + min_px[1] / 16.0;
    let z0 = fz + min_px[2] / 16.0;
    let x1 = fx + max_px[0] / 16.0;
    let y1 = fy + max_px[1] / 16.0;
    let z1 = fz + max_px[2] / 16.0;

    let rect = |r: [f32; 4]| {
        let [u0, v0, u1, v1] = [r[0] / 16.0, r[1] / 16.0, r[2] / 16.0, r[3] / 16.0];
        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]]
    };
    let s_uv = rect(uv_side);
    let t_uv = rect(uv_top);
    let b_uv = rect(uv_bot);

    // +Y (top)
    push_quad_face_uvs(
        buffers,
        [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
        [0.0, 1.0, 0.0],
        top_layer,
        frame_count,
        top_tint,
        t_uv,
    );
    // -Y (bottom)
    push_quad_face_uvs(
        buffers,
        [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        [0.0, -1.0, 0.0],
        bot_layer,
        frame_count,
        bot_tint,
        b_uv,
    );
    // +Z (south)
    push_quad_face_uvs(
        buffers,
        [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        [0.0, 0.0, 1.0],
        side_layer,
        frame_count,
        side_tint,
        s_uv,
    );
    // -Z (north)
    push_quad_face_uvs(
        buffers,
        [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
        [0.0, 0.0, -1.0],
        side_layer,
        frame_count,
        side_tint,
        s_uv,
    );
    // +X (east)
    push_quad_face_uvs(
        buffers,
        [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
        [1.0, 0.0, 0.0],
        side_layer,
        frame_count,
        side_tint,
        s_uv,
    );
    // -X (west)
    push_quad_face_uvs(
        buffers,
        [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        [-1.0, 0.0, 0.0],
        side_layer,
        frame_count,
        side_tint,
        s_uv,
    );
}

/// Meshes a solid 3D open-slat Empty Crate (`util_crate_side_empty` + inside floor `util_crate_top_empty`)
/// where the bottom floor, 4 corner posts, and every horizontal wooden slat have true 2px 3D depth.
#[allow(clippy::too_many_arguments)]
pub fn mesh_hollow_crate(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    inside_layer: u16,
    bottom_layer: u16,
    side_layer: u16,
    frame_count: f32,
    top_tint: [f32; 4],
    bottom_tint: [f32; 4],
    side_tint: [f32; 4],
    _is_neighbor_solid: &impl Fn(IVec3) -> bool,
) {
    let floor_top_tint = [
        top_tint[0] * 0.90,
        top_tint[1] * 0.90,
        top_tint[2] * 0.90,
        top_tint[3],
    ];
    // 1. Solid 2px-thick base floor [0..16, 0..2, 0..16]
    emit_box_layered(
        buffers,
        fx,
        fy,
        fz,
        [0.0, 0.0, 0.0],
        [16.0, 2.0, 16.0],
        inside_layer,
        bottom_layer,
        side_layer,
        frame_count,
        floor_top_tint,
        bottom_tint,
        side_tint,
        [0.0, 0.0, 16.0, 16.0],
        [0.0, 0.0, 16.0, 16.0],
        [0.0, 14.0, 16.0, 16.0],
    );

    // 2. Four 2x14x2 solid vertical corner posts [y = 2..16]
    for (x0, x1, z0, z1) in [
        (0.0, 2.0, 0.0, 2.0),
        (14.0, 16.0, 0.0, 2.0),
        (0.0, 2.0, 14.0, 16.0),
        (14.0, 16.0, 14.0, 16.0),
    ] {
        emit_box_layered(
            buffers,
            fx,
            fy,
            fz,
            [x0, 2.0, z0],
            [x1, 16.0, z1],
            inside_layer,
            bottom_layer,
            side_layer,
            frame_count,
            top_tint,
            bottom_tint,
            side_tint,
            [x0, z0, x1, z1],
            [x0, z0, x1, z1],
            [0.0, 0.0, 2.0, 14.0],
        );
    }

    // 3. Solid 2px-thick horizontal wooden slats along all 4 walls matching util_crate_side_empty.png
    // (3D Y bands: [2..4] bottom rail, [6..8] lower slat, [10..12] upper slat, [13..16] top rail)
    let slat_bands: [(f32, f32, f32, f32, bool); 4] = [
        (2.0, 4.0, 12.0, 14.0, false),
        (6.0, 8.0, 8.0, 10.0, false),
        (10.0, 12.0, 4.0, 6.0, false),
        (13.0, 16.0, 0.0, 3.0, true),
    ];

    for (y0, y1, v0, v1, is_top_rail) in slat_bands {
        let cap_top_layer = if is_top_rail {
            inside_layer
        } else {
            side_layer
        };
        let cap_top_tint = if is_top_rail { top_tint } else { side_tint };
        // North (-Z: [2..14, y, 0..2]) & South (+Z: [2..14, y, 14..16])
        for (z0, z1) in [(0.0, 2.0), (14.0, 16.0)] {
            let cap_top_uv = if is_top_rail {
                [2.0, z0, 14.0, z1]
            } else {
                [2.0, v0, 14.0, (v0 + 2.0).min(v1)]
            };
            let cap_bot_uv = [2.0, (v1 - 2.0).max(v0), 14.0, v1];
            emit_box_layered(
                buffers,
                fx,
                fy,
                fz,
                [2.0, y0, z0],
                [14.0, y1, z1],
                cap_top_layer,
                side_layer,
                side_layer,
                frame_count,
                cap_top_tint,
                side_tint,
                side_tint,
                cap_top_uv,
                cap_bot_uv,
                [2.0, v0, 14.0, v1],
            );
        }
        // West (-X: [0..2, y, 2..14]) & East (+X: [14..16, y, 2..14])
        for (x0, x1) in [(0.0, 2.0), (14.0, 16.0)] {
            let cap_top_uv = if is_top_rail {
                [x0, 2.0, x1, 14.0]
            } else {
                [2.0, v0, 14.0, (v0 + 2.0).min(v1)]
            };
            let cap_bot_uv = [2.0, (v1 - 2.0).max(v0), 14.0, v1];
            emit_box_layered(
                buffers,
                fx,
                fy,
                fz,
                [x0, y0, 2.0],
                [x1, y1, 14.0],
                cap_top_layer,
                side_layer,
                side_layer,
                frame_count,
                cap_top_tint,
                side_tint,
                side_tint,
                cap_top_uv,
                cap_bot_uv,
                [2.0, v0, 14.0, v1],
            );
        }
    }
}

/// Meshes a 3D recessed Bird/Hay Nest (`4px` height, `2px` woven outer rim, `1px` recessed basin).
#[allow(clippy::too_many_arguments)]
pub fn mesh_nest(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    top_layer: u16,
    bottom_layer: u16,
    side_layer: u16,
    frame_count: f32,
    top_tint: [f32; 4],
    bottom_tint: [f32; 4],
    side_tint: [f32; 4],
    is_neighbor_solid: &impl Fn(IVec3) -> bool,
) {
    let r = 2.0 / 16.0;
    let y0 = fy;
    let y_top = fy + 4.0 / 16.0;
    let y_in = fy + 3.0 / 16.0;
    let side_uv = [
        [0.0, 1.0],
        [0.0, 12.0 / 16.0],
        [1.0, 12.0 / 16.0],
        [1.0, 1.0],
    ];

    if !is_neighbor_solid(IVec3::X) {
        push_quad_face_uvs(
            buffers,
            [
                [fx + 1.0, y0, fz],
                [fx + 1.0, y_top, fz],
                [fx + 1.0, y_top, fz + 1.0],
                [fx + 1.0, y0, fz + 1.0],
            ],
            [1.0, 0.0, 0.0],
            side_layer,
            frame_count,
            side_tint,
            side_uv,
        );
    }
    if !is_neighbor_solid(IVec3::NEG_X) {
        push_quad_face_uvs(
            buffers,
            [
                [fx, y0, fz + 1.0],
                [fx, y_top, fz + 1.0],
                [fx, y_top, fz],
                [fx, y0, fz],
            ],
            [-1.0, 0.0, 0.0],
            side_layer,
            frame_count,
            side_tint,
            side_uv,
        );
    }
    if !is_neighbor_solid(IVec3::Z) {
        push_quad_face_uvs(
            buffers,
            [
                [fx + 1.0, y0, fz + 1.0],
                [fx + 1.0, y_top, fz + 1.0],
                [fx, y_top, fz + 1.0],
                [fx, y0, fz + 1.0],
            ],
            [0.0, 0.0, 1.0],
            side_layer,
            frame_count,
            side_tint,
            side_uv,
        );
    }
    if !is_neighbor_solid(IVec3::NEG_Z) {
        push_quad_face_uvs(
            buffers,
            [
                [fx, y0, fz],
                [fx, y_top, fz],
                [fx + 1.0, y_top, fz],
                [fx + 1.0, y0, fz],
            ],
            [0.0, 0.0, -1.0],
            side_layer,
            frame_count,
            side_tint,
            side_uv,
        );
    }
    if !is_neighbor_solid(IVec3::NEG_Y) {
        let bot_uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        push_quad_face_uvs(
            buffers,
            [
                [fx, y0, fz],
                [fx + 1.0, y0, fz],
                [fx + 1.0, y0, fz + 1.0],
                [fx, y0, fz + 1.0],
            ],
            [0.0, -1.0, 0.0],
            bottom_layer,
            frame_count,
            bottom_tint,
            bot_uv,
        );
    }

    let emit_top =
        |buf: &mut MeshBuffers, u0: f32, v0: f32, u1: f32, v1: f32, y: f32, t: [f32; 4]| {
            let uvs = [[u0, v1], [u1, v1], [u1, v0], [u0, v0]];
            push_quad_face_uvs(
                buf,
                [
                    [fx + u0, y, fz + v1],
                    [fx + u1, y, fz + v1],
                    [fx + u1, y, fz + v0],
                    [fx + u0, y, fz + v0],
                ],
                [0.0, 1.0, 0.0],
                top_layer,
                frame_count,
                t,
                uvs,
            );
        };
    // 4 top 2px rim strips
    emit_top(buffers, 0.0, 0.0, r, 1.0, y_top, top_tint);
    emit_top(buffers, 1.0 - r, 0.0, 1.0, 1.0, y_top, top_tint);
    emit_top(buffers, r, 0.0, 1.0 - r, r, y_top, top_tint);
    emit_top(buffers, r, 1.0 - r, 1.0 - r, 1.0, y_top, top_tint);

    // Recessed inner basin (1px deep)
    let inner_tint = [
        top_tint[0] * 0.88,
        top_tint[1] * 0.88,
        top_tint[2] * 0.88,
        top_tint[3],
    ];
    emit_top(buffers, r, r, 1.0 - r, 1.0 - r, y_in, inner_tint);

    // 4 inner 1px step walls
    let step_uv = [
        [r, 13.0 / 16.0],
        [r, 12.0 / 16.0],
        [1.0 - r, 12.0 / 16.0],
        [1.0 - r, 13.0 / 16.0],
    ];
    let step_tint = [
        side_tint[0] * 0.80,
        side_tint[1] * 0.80,
        side_tint[2] * 0.80,
        side_tint[3],
    ];
    push_quad_face_uvs(
        buffers,
        [
            [fx + r, y_in, fz + r],
            [fx + r, y_top, fz + r],
            [fx + r, y_top, fz + 1.0 - r],
            [fx + r, y_in, fz + 1.0 - r],
        ],
        [1.0, 0.0, 0.0],
        side_layer,
        frame_count,
        step_tint,
        step_uv,
    );
    push_quad_face_uvs(
        buffers,
        [
            [fx + 1.0 - r, y_in, fz + 1.0 - r],
            [fx + 1.0 - r, y_top, fz + 1.0 - r],
            [fx + 1.0 - r, y_top, fz + r],
            [fx + 1.0 - r, y_in, fz + r],
        ],
        [-1.0, 0.0, 0.0],
        side_layer,
        frame_count,
        step_tint,
        step_uv,
    );
    push_quad_face_uvs(
        buffers,
        [
            [fx + 1.0 - r, y_in, fz + r],
            [fx + 1.0 - r, y_top, fz + r],
            [fx + r, y_top, fz + r],
            [fx + r, y_in, fz + r],
        ],
        [0.0, 0.0, 1.0],
        side_layer,
        frame_count,
        step_tint,
        step_uv,
    );
    push_quad_face_uvs(
        buffers,
        [
            [fx + r, y_in, fz + 1.0 - r],
            [fx + r, y_top, fz + 1.0 - r],
            [fx + 1.0 - r, y_top, fz + 1.0 - r],
            [fx + 1.0 - r, y_in, fz + 1.0 - r],
        ],
        [0.0, 0.0, -1.0],
        side_layer,
        frame_count,
        step_tint,
        step_uv,
    );
}

/// Meshes a Bookshelf (`depth_px = 1.0`) or Empty Bookshelf (`depth_px = 5.0`) with a 1px outer frame
/// and two recessed shelf bays on its oriented front face.
#[allow(clippy::too_many_arguments)]
pub fn mesh_bookshelf(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    depth_px: f32,
    front_layer: u16,
    top_layer: u16,
    bottom_layer: u16,
    side_layer: u16,
    frame_count: f32,
    top_tint: [f32; 4],
    bottom_tint: [f32; 4],
    side_tint: [f32; 4],
    is_neighbor_solid: &impl Fn(IVec3) -> bool,
) {
    let rot_pt = |px: f32, py: f32, pz: f32| -> [f32; 3] {
        let (lx, ly, lz) = (px / 16.0, py / 16.0, pz / 16.0);
        let (rx, rz) = match orientation % 4 {
            0 => (lx, lz),
            1 => (lz, 1.0 - lx),
            2 => (1.0 - lx, 1.0 - lz),
            _ => (1.0 - lz, lx),
        };
        [fx + rx, fy + ly, fz + rz]
    };
    let rot_n = |n: [f32; 3]| -> [f32; 3] {
        match orientation % 4 {
            0 => n,
            1 => [n[2], n[1], -n[0]],
            2 => [-n[0], n[1], -n[2]],
            _ => [-n[2], n[1], n[0]],
        }
    };
    let rot_dir = |d: IVec3| -> IVec3 {
        match orientation % 4 {
            0 => d,
            1 => IVec3::new(d.z, d.y, -d.x),
            2 => IVec3::new(-d.x, d.y, -d.z),
            _ => IVec3::new(-d.z, d.y, d.x),
        }
    };

    let full_uv = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

    // Outer top, bottom, back, right, left faces
    if !is_neighbor_solid(rot_dir(IVec3::Y)) {
        push_quad_face_uvs(
            buffers,
            [
                rot_pt(0.0, 16.0, 16.0),
                rot_pt(16.0, 16.0, 16.0),
                rot_pt(16.0, 16.0, 0.0),
                rot_pt(0.0, 16.0, 0.0),
            ],
            rot_n([0.0, 1.0, 0.0]),
            top_layer,
            frame_count,
            top_tint,
            full_uv,
        );
    }
    if !is_neighbor_solid(rot_dir(IVec3::NEG_Y)) {
        push_quad_face_uvs(
            buffers,
            [
                rot_pt(0.0, 0.0, 0.0),
                rot_pt(16.0, 0.0, 0.0),
                rot_pt(16.0, 0.0, 16.0),
                rot_pt(0.0, 0.0, 16.0),
            ],
            rot_n([0.0, -1.0, 0.0]),
            bottom_layer,
            frame_count,
            bottom_tint,
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        );
    }
    if !is_neighbor_solid(rot_dir(IVec3::NEG_Z)) {
        push_quad_face_uvs(
            buffers,
            [
                rot_pt(16.0, 0.0, 0.0),
                rot_pt(0.0, 0.0, 0.0),
                rot_pt(0.0, 16.0, 0.0),
                rot_pt(16.0, 16.0, 0.0),
            ],
            rot_n([0.0, 0.0, -1.0]),
            side_layer,
            frame_count,
            side_tint,
            full_uv,
        );
    }
    if !is_neighbor_solid(rot_dir(IVec3::X)) {
        push_quad_face_uvs(
            buffers,
            [
                rot_pt(16.0, 0.0, 16.0),
                rot_pt(16.0, 0.0, 0.0),
                rot_pt(16.0, 16.0, 0.0),
                rot_pt(16.0, 16.0, 16.0),
            ],
            rot_n([1.0, 0.0, 0.0]),
            side_layer,
            frame_count,
            side_tint,
            full_uv,
        );
    }
    if !is_neighbor_solid(rot_dir(IVec3::NEG_X)) {
        push_quad_face_uvs(
            buffers,
            [
                rot_pt(0.0, 0.0, 0.0),
                rot_pt(0.0, 0.0, 16.0),
                rot_pt(0.0, 16.0, 16.0),
                rot_pt(0.0, 16.0, 0.0),
            ],
            rot_n([-1.0, 0.0, 0.0]),
            side_layer,
            frame_count,
            side_tint,
            full_uv,
        );
    }

    if is_neighbor_solid(rot_dir(IVec3::Z)) {
        return;
    }

    let z_in = 16.0 - depth_px;
    let z_front = 16.0;
    let emit_front_panel =
        |buf: &mut MeshBuffers, x0: f32, y0: f32, x1: f32, y1: f32, pz: f32, t: [f32; 4]| {
            let u0 = x0 / 16.0;
            let u1 = x1 / 16.0;
            let v_bot = 1.0 - y0 / 16.0;
            let v_top = 1.0 - y1 / 16.0;
            push_quad_face_uvs(
                buf,
                [
                    rot_pt(x0, y0, pz),
                    rot_pt(x1, y0, pz),
                    rot_pt(x1, y1, pz),
                    rot_pt(x0, y1, pz),
                ],
                rot_n([0.0, 0.0, 1.0]),
                front_layer,
                frame_count,
                t,
                [[u0, v_bot], [u1, v_bot], [u1, v_top], [u0, v_top]],
            );
        };

    // Outer wood frame on front face (z = 16)
    emit_front_panel(buffers, 0.0, 15.0, 16.0, 16.0, z_front, side_tint); // Top rail
    emit_front_panel(buffers, 0.0, 0.0, 16.0, 1.0, z_front, side_tint); // Bottom rail
    emit_front_panel(buffers, 1.0, 7.0, 15.0, 9.0, z_front, side_tint); // Middle divider
    emit_front_panel(buffers, 0.0, 1.0, 1.0, 15.0, z_front, side_tint); // Left stile
    emit_front_panel(buffers, 15.0, 1.0, 16.0, 15.0, z_front, side_tint); // Right stile

    // Two recessed shelf bays: upper (y: 9..15) and lower (y: 1..7)
    let bay_tint = [
        side_tint[0] * 0.86,
        side_tint[1] * 0.86,
        side_tint[2] * 0.86,
        side_tint[3],
    ];
    let wall_tint = [
        top_tint[0] * 0.78,
        top_tint[1] * 0.78,
        top_tint[2] * 0.78,
        top_tint[3],
    ];
    let d_uv = depth_px / 16.0;
    let wall_h_uv = [
        [1.0 / 16.0, 0.0],
        [15.0 / 16.0, 0.0],
        [15.0 / 16.0, d_uv],
        [1.0 / 16.0, d_uv],
    ];
    let wall_v_uv = [
        [0.0, 1.0 / 16.0],
        [d_uv, 1.0 / 16.0],
        [d_uv, 7.0 / 16.0],
        [0.0, 7.0 / 16.0],
    ];

    for (yb0, yb1) in [(9.0, 15.0), (1.0, 7.0)] {
        // Recessed back panel (books or empty back wall)
        emit_front_panel(buffers, 1.0, yb0, 15.0, yb1, z_in, bay_tint);

        // Inner shelf floor (+Y)
        push_quad_face_uvs(
            buffers,
            [
                rot_pt(1.0, yb0, z_front),
                rot_pt(15.0, yb0, z_front),
                rot_pt(15.0, yb0, z_in),
                rot_pt(1.0, yb0, z_in),
            ],
            rot_n([0.0, 1.0, 0.0]),
            top_layer,
            frame_count,
            wall_tint,
            wall_h_uv,
        );
        // Inner shelf ceiling (-Y)
        push_quad_face_uvs(
            buffers,
            [
                rot_pt(1.0, yb1, z_in),
                rot_pt(15.0, yb1, z_in),
                rot_pt(15.0, yb1, z_front),
                rot_pt(1.0, yb1, z_front),
            ],
            rot_n([0.0, -1.0, 0.0]),
            top_layer,
            frame_count,
            wall_tint,
            wall_h_uv,
        );
        // Inner left wall (+X)
        push_quad_face_uvs(
            buffers,
            [
                rot_pt(1.0, yb0, z_front),
                rot_pt(1.0, yb0, z_in),
                rot_pt(1.0, yb1, z_in),
                rot_pt(1.0, yb1, z_front),
            ],
            rot_n([1.0, 0.0, 0.0]),
            top_layer,
            frame_count,
            wall_tint,
            wall_v_uv,
        );
        // Inner right wall (-X)
        push_quad_face_uvs(
            buffers,
            [
                rot_pt(15.0, yb0, z_in),
                rot_pt(15.0, yb0, z_front),
                rot_pt(15.0, yb1, z_front),
                rot_pt(15.0, yb1, z_in),
            ],
            rot_n([-1.0, 0.0, 0.0]),
            top_layer,
            frame_count,
            wall_tint,
            wall_v_uv,
        );
    }
}

/// Meshes a closed 3D Book.
#[allow(clippy::too_many_arguments)]
pub fn mesh_book(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [4.0, 0.0, 3.0],
        [12.0, 3.0, 13.0],
        [9.0, 13.0, 1.0, 16.0],  // north
        [2.0, 13.0, 12.0, 16.0], // east
        [1.0, 13.0, 9.0, 16.0],  // south
        [1.0, 10.0, 11.0, 13.0], // west
        [4.0, 0.0, 12.0, 10.0],  // up
        [4.0, 10.0, 12.0, 0.0],  // down
        texture_layer,
        frame_count,
        tint_color,
    );
}

/// Meshes an open 3D Book (9 boxes: two page halves, covers, spine).
/// UVs map directly in the model's 0..16 UV space of `deco_book_open.png`.
#[allow(clippy::too_many_arguments)]
pub fn mesh_book_open(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    // (from, to, [north, east, south, west, up, down])
    type Part = ([f32; 3], [f32; 3], [[f32; 4]; 6]);
    const PARTS: [Part; 9] = [
        (
            [0.0, 0.0, 3.0],
            [8.0, 1.0, 13.0],
            [
                [6.0, 0.0, 2.0, 0.5],
                [0.0, 0.0, 10.0, 2.0],
                [2.0, 4.5, 6.0, 5.0],
                [2.0, 0.0, 2.5, 4.0],
                [2.0, 0.0, 6.0, 5.0],
                [6.0, 5.0, 2.0, 0.0],
            ],
        ),
        (
            [8.0, 0.0, 3.0],
            [16.0, 1.0, 13.0],
            [
                [2.0, 0.0, 6.0, 0.5],
                [2.0, 0.0, 2.5, 4.0],
                [6.0, 4.5, 2.0, 5.0],
                [0.0, 0.0, 10.0, 2.0],
                [6.0, 0.0, 2.0, 5.0],
                [2.0, 5.0, 6.0, 0.0],
            ],
        ),
        (
            [1.0, 1.0, 4.0],
            [2.0, 2.0, 13.0],
            [
                [7.5, 9.0, 8.0, 9.5],
                [7.5, 9.0, 8.0, 14.0],
                [7.5, 13.5, 8.0, 14.0],
                [7.5, 14.0, 8.0, 9.0],
                [7.5, 9.0, 8.0, 14.0],
                [7.5, 14.0, 8.0, 9.0],
            ],
        ),
        (
            [14.0, 1.0, 4.0],
            [15.0, 2.0, 13.0],
            [
                [8.0, 9.0, 7.5, 9.5],
                [7.5, 9.0, 8.0, 14.0],
                [8.0, 13.5, 7.5, 14.0],
                [7.5, 14.0, 8.0, 9.0],
                [8.0, 9.0, 7.5, 14.0],
                [8.0, 14.0, 7.5, 9.0],
            ],
        ),
        (
            [2.0, 1.0, 3.0],
            [7.0, 2.0, 13.0],
            [
                [8.0, 8.5, 10.5, 9.0],
                [10.0, 8.5, 10.5, 14.0],
                [8.0, 13.5, 10.5, 14.0],
                [8.0, 8.5, 8.5, 9.0],
                [8.0, 8.5, 10.5, 14.0],
                [8.0, 8.5, 10.5, 14.0],
            ],
        ),
        (
            [9.0, 1.0, 3.0],
            [14.0, 2.0, 13.0],
            [
                [10.5, 8.5, 8.0, 9.0],
                [8.5, 8.5, 8.0, 9.0],
                [10.5, 13.5, 8.0, 14.0],
                [10.0, 14.0, 10.5, 8.5],
                [10.5, 8.5, 8.0, 14.0],
                [10.5, 8.5, 8.0, 14.0],
            ],
        ),
        (
            [7.0, 1.0, 4.0],
            [9.0, 2.0, 13.0],
            [
                [11.5, 9.0, 10.5, 9.5],
                [11.0, 9.0, 11.5, 14.0],
                [10.5, 13.5, 11.5, 14.0],
                [10.5, 14.0, 11.0, 9.0],
                [10.5, 9.0, 11.5, 14.0],
                [10.5, 14.0, 11.5, 9.0],
            ],
        ),
        (
            [0.0, 0.0, 13.0],
            [8.0, 1.0, 14.0],
            [
                [6.0, 5.0, 2.0, 4.5],
                [5.5, 4.5, 6.0, 5.0],
                [2.0, 5.0, 6.0, 4.5],
                [2.0, 4.5, 2.5, 5.0],
                [2.0, 5.0, 6.0, 4.5],
                [2.0, 4.5, 6.0, 5.0],
            ],
        ),
        (
            [8.0, 0.0, 13.0],
            [16.0, 1.0, 14.0],
            [
                [2.0, 5.0, 6.0, 4.5],
                [2.5, 4.5, 2.0, 5.0],
                [6.0, 5.0, 2.0, 4.5],
                [6.0, 4.5, 5.5, 5.0],
                [6.0, 5.0, 2.0, 4.5],
                [6.0, 4.5, 2.0, 5.0],
            ],
        ),
    ];
    for (from, to, uv) in PARTS {
        push_pebble_element(
            buffers,
            fx,
            fy,
            fz,
            orientation,
            from,
            to,
            uv[0],
            uv[1],
            uv[2],
            uv[3],
            uv[4],
            uv[5],
            texture_layer,
            frame_count,
            tint_color,
        );
    }
}

/// Meshes a standing 3D dynamite Explosive bundle using `deco_throwable_explosives.png` (`32x32`).
#[allow(clippy::too_many_arguments)]
pub fn mesh_explosive(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    // Convert 32x32 pixel UV rects to 0..16 UV coords expected by `push_pebble_element`.
    let uv32 = |x0: f32, y0: f32, x1: f32, y1: f32| -> [f32; 4] {
        [x0 * 0.5, y0 * 0.5, x1 * 0.5, y1 * 0.5]
    };

    // Main dynamite stick bundle [5.5..10.5, 0..13, 5.5..10.5]
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [5.5, 0.0, 5.5],
        [10.5, 13.0, 10.5],
        uv32(0.0, 5.0, 5.0, 18.0),   // north
        uv32(5.0, 5.0, 10.0, 18.0),  // east
        uv32(10.0, 5.0, 15.0, 18.0), // south
        uv32(15.0, 5.0, 20.0, 18.0), // west
        uv32(5.0, 0.0, 10.0, 5.0),   // top
        uv32(10.0, 0.0, 15.0, 5.0),  // bottom
        texture_layer,
        frame_count,
        tint_color,
    );

    // Crossed curved fuse protruding from the top [5.5..10.5, 13..18, 5.5..10.5]
    let fuse_uv = [
        [15.0 / 32.0, 5.0 / 32.0],
        [15.0 / 32.0, 0.0],
        [20.0 / 32.0, 0.0],
        [20.0 / 32.0, 5.0 / 32.0],
    ];
    let x0 = fx + 5.5 / 16.0;
    let x1 = fx + 10.5 / 16.0;
    let y0 = fy + 13.0 / 16.0;
    let y1 = fy + 18.0 / 16.0;
    let z0 = fz + 5.5 / 16.0;
    let z1 = fz + 10.5 / 16.0;
    let fuse_tint = [tint_color[0], tint_color[1], tint_color[2], 6.0];
    for (verts, normal) in [
        (
            [[x0, y0, z0], [x0, y1, z0], [x1, y1, z1], [x1, y0, z1]],
            [0.707, 0.0, -0.707],
        ),
        (
            [[x1, y0, z1], [x1, y1, z1], [x0, y1, z0], [x0, y0, z0]],
            [-0.707, 0.0, 0.707],
        ),
        (
            [[x0, y0, z1], [x0, y1, z1], [x1, y1, z0], [x1, y0, z0]],
            [0.707, 0.0, 0.707],
        ),
        (
            [[x1, y0, z0], [x1, y1, z0], [x0, y1, z1], [x0, y0, z1]],
            [-0.707, 0.0, -0.707],
        ),
    ] {
        push_quad_face_uvs(
            buffers,
            verts,
            normal,
            texture_layer,
            frame_count,
            fuse_tint,
            fuse_uv,
        );
    }
}

/// Meshes a ceiling-mounted arch cobweb plane oriented along `orientation % 4`.
#[allow(clippy::too_many_arguments)]
pub fn mesh_cobweb_arch(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let rot_pt = |lx: f32, ly: f32, lz: f32| -> [f32; 3] {
        let (rx, rz) = match orientation % 4 {
            0 => (lx, lz),
            1 => (lz, 1.0 - lx),
            2 => (1.0 - lx, 1.0 - lz),
            _ => (1.0 - lz, lx),
        };
        [fx + rx, fy + ly, fz + rz]
    };
    let rot_n = |n: [f32; 3]| -> [f32; 3] {
        match orientation % 4 {
            0 => n,
            1 => [n[2], n[1], -n[0]],
            2 => [-n[0], n[1], -n[2]],
            _ => [-n[2], n[1], n[0]],
        }
    };
    let web_tint = [tint_color[0], tint_color[1], tint_color[2], 6.0];
    let uv = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    push_quad_face_uvs(
        buffers,
        [
            rot_pt(0.0, 0.0, 0.5),
            rot_pt(1.0, 0.0, 0.5),
            rot_pt(1.0, 1.0, 0.5),
            rot_pt(0.0, 1.0, 0.5),
        ],
        rot_n([0.0, 0.0, 1.0]),
        texture_layer,
        frame_count,
        web_tint,
        uv,
    );
    push_quad_face_uvs(
        buffers,
        [
            rot_pt(1.0, 0.0, 0.5),
            rot_pt(0.0, 0.0, 0.5),
            rot_pt(0.0, 1.0, 0.5),
            rot_pt(1.0, 1.0, 0.5),
        ],
        rot_n([0.0, 0.0, -1.0]),
        texture_layer,
        frame_count,
        web_tint,
        uv,
    );
}

/// Meshes a crossed 3D Iron Chain, oriented along Y (`0`), X (`1`), or Z (`2`),
/// with optional overhead extension under horizontal columns/slabs/stairs, neighbor L/T connections, and pendulum wind sway.
#[allow(clippy::too_many_arguments)]
pub fn mesh_iron_chain(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
    overhead_ext_px: f32,
    pendulum_top_depth: Option<f32>,
    connections: [bool; 6],
) {
    let c = std::f32::consts::FRAC_1_SQRT_2;
    let half_w = 1.5 / 16.0;
    let fc = frame_count.abs().max(1.0);
    let top_y = (16.0 + overhead_ext_px.max(0.0)) / 16.0;
    let axis = orientation % 3;

    let tint_at_y = |ly: f32| -> [f32; 4] {
        let a = if let Some(d_top) = pendulum_top_depth {
            let dist = (d_top + (top_y - ly).max(0.0)).clamp(0.0, 12.0);
            9.0 + dist * 0.25
        } else {
            6.0
        };
        [tint_color[0], tint_color[1], tint_color[2], a]
    };

    // Emits a crossed-strip chain segment along axis (0=+Y, 1=+X, 2=+Z) from `t0` to `t1` centered on (0.5, 0.5, 0.5).
    let emit_chain_seg = |buf: &mut MeshBuffers, seg_axis: u8, t0: f32, t1: f32, v_tile: f32| {
        let xform = |p: [f32; 3]| -> ([f32; 3], f32) {
            let (rx, ry, rz) = match seg_axis {
                1 => (p[1], 1.0 - p[0], p[2]),
                2 => (p[0], 1.0 - p[2], p[1]),
                _ => (p[0], p[1], p[2]),
            };
            ([fx + rx, fy + ry, fz + rz], ry)
        };
        let xform_n = |n: [f32; 3]| -> [f32; 3] {
            match seg_axis {
                1 => [n[1], -n[0], n[2]],
                2 => [n[0], -n[2], n[1]],
                _ => n,
            }
        };

        let strips: [([f32; 3], [f32; 3], [f32; 3], f32, f32); 2] = [
            (
                [0.5 - half_w * c, t0, 0.5 - half_w * c],
                [0.5 + half_w * c, t0, 0.5 + half_w * c],
                [-c, 0.0, c],
                0.0 / 16.0,
                3.0 / 16.0,
            ),
            (
                [0.5 + half_w * c, t0, 0.5 - half_w * c],
                [0.5 - half_w * c, t0, 0.5 + half_w * c],
                [c, 0.0, c],
                3.0 / 16.0,
                6.0 / 16.0,
            ),
        ];

        for (a0, b0, n, u0, u1) in strips {
            let a1 = [a0[0], t1, a0[2]];
            let b1 = [b0[0], t1, b0[2]];
            let (pa0, ya0) = xform(a0);
            let (pb0, yb0) = xform(b0);
            let (pb1, yb1) = xform(b1);
            let (pa1, ya1) = xform(a1);
            let uvs = [[u0, v_tile], [u1, v_tile], [u1, 0.0], [u0, 0.0]];

            let mut push_tinted = |verts: [[f32; 3]; 4], ys: [f32; 4], norm: [f32; 3]| {
                let base_idx = buf.positions.len() as u32;
                let ta = if seg_axis == 0 {
                    tint_at_y((ys[0] + ys[1]) * 0.5)
                } else {
                    tint_at_y(0.5)
                };
                let tb = if seg_axis == 0 {
                    tint_at_y((ys[2] + ys[3]) * 0.5)
                } else {
                    tint_at_y(0.5)
                };
                let colors = [ta, ta, tb, tb];
                let tex_data = [texture_layer as f32, fc];
                for i in 0..4 {
                    buf.positions.push(verts[i]);
                    buf.normals.push(norm);
                    buf.uvs.push(uvs[i]);
                    buf.uv_bs.push(tex_data);
                    buf.colors.push(colors[i]);
                }
                buf.indices.extend_from_slice(&[
                    base_idx,
                    base_idx + 1,
                    base_idx + 2,
                    base_idx,
                    base_idx + 2,
                    base_idx + 3,
                ]);
            };

            push_tinted([pa0, pb0, pb1, pa1], [ya0, yb0, yb1, ya1], xform_n(n));
            push_tinted(
                [pb0, pa0, pa1, pb1],
                [yb0, ya0, ya1, yb1],
                xform_n([-n[0], -n[1], -n[2]]),
            );
        }
    };

    // Main chain span (vertical chains extend upward cleanly to meet horizontal columns/slabs/stairs)
    if axis == 0 {
        emit_chain_seg(buffers, 0, 0.0, 1.0, 1.0);
        let mut cur = 1.0;
        while cur < top_y - 0.001 {
            let next = (cur + 0.5).min(top_y);
            emit_chain_seg(buffers, 0, cur, next, (next - cur).max(0.125));
            cur = next;
        }
    } else {
        emit_chain_seg(buffers, axis, 0.0, 1.0, 1.0);
    }

    // Half-block connector bridges to perpendicular/vertical neighboring chains or hanging lanterns
    // connections: [0=+X, 1=-X, 2=+Z, 3=-Z, 4=+Y, 5=-Y]
    if axis != 1 {
        if connections[0] {
            emit_chain_seg(buffers, 1, 0.5, 1.0, 0.5);
        }
        if connections[1] {
            emit_chain_seg(buffers, 1, 0.0, 0.5, 0.5);
        }
    }
    if axis != 2 {
        if connections[2] {
            emit_chain_seg(buffers, 2, 0.0, 0.5, 0.5);
        }
        if connections[3] {
            emit_chain_seg(buffers, 2, 0.5, 1.0, 0.5);
        }
    }
    if axis != 0 {
        if connections[4] {
            emit_chain_seg(buffers, 0, 0.5, 1.0, 0.5);
        }
        if connections[5] {
            emit_chain_seg(buffers, 0, 0.0, 0.5, 0.5);
        }
    }
}

/// Meshes a 3D Iron Lantern (standing `0`, hanging `1`),
/// with optional overhead chain extension under horizontal columns/slabs/stairs and pendulum wind sway.
#[allow(clippy::too_many_arguments)]
pub fn mesh_iron_lantern(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
    overhead_ext_px: f32,
    pendulum_top_depth: Option<f32>,
) {
    let fc_abs = frame_count.abs().max(1.0);
    let fc_glass = -fc_abs;
    let hanging = orientation % 2 == 1;
    let dy = if hanging { 1.0 } else { 0.0 };
    let ext = if hanging {
        overhead_ext_px.max(0.0)
    } else {
        0.0
    };
    let pivot_y = (16.0 + ext) / 16.0;

    let tint_at = |ly: f32, base_alpha: f32| -> [f32; 4] {
        let a = if hanging && let Some(d_top) = pendulum_top_depth {
            let dist = (d_top + (pivot_y - ly).max(0.0)).clamp(0.0, 12.0);
            9.0 + dist * 0.25
        } else {
            base_alpha
        };
        [tint_color[0], tint_color[1], tint_color[2], a]
    };

    #[allow(clippy::too_many_arguments)]
    let emit_box = |buf: &mut MeshBuffers,
                    from: [f32; 3],
                    to: [f32; 3],
                    side_uv: [f32; 4],
                    cap_uv: [f32; 4],
                    fc: f32| {
        let (x0, y0, z0) = (from[0] / 16.0, from[1] / 16.0, from[2] / 16.0);
        let (x1, y1, z1) = (to[0] / 16.0, to[1] / 16.0, to[2] / 16.0);
        let (su1, sv1, su2, sv2) = (
            side_uv[0] / 16.0,
            side_uv[1] / 16.0,
            side_uv[2] / 16.0,
            side_uv[3] / 16.0,
        );
        let (cu1, cv1, cu2, cv2) = (
            cap_uv[0] / 16.0,
            cap_uv[1] / 16.0,
            cap_uv[2] / 16.0,
            cap_uv[3] / 16.0,
        );
        let t_bot = tint_at(y0, 0.0);
        let t_top = tint_at(y1, 0.0);
        let tex_data = [texture_layer as f32, fc];

        let push_q = |buf: &mut MeshBuffers,
                      verts: [[f32; 3]; 4],
                      norm: [f32; 3],
                      uvs: [[f32; 2]; 4],
                      colors: [[f32; 4]; 4]| {
            let base = buf.positions.len() as u32;
            for i in 0..4 {
                buf.positions.push(verts[i]);
                buf.normals.push(norm);
                buf.uvs.push(uvs[i]);
                buf.uv_bs.push(tex_data);
                buf.colors.push(colors[i]);
            }
            buf.indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        };

        let s_uv = [[su1, sv2], [su1, sv1], [su2, sv1], [su2, sv2]];
        let s_uv_rev = [[su2, sv2], [su2, sv1], [su1, sv1], [su1, sv2]];
        let c_uv = [[cu1, cv1], [cu1, cv2], [cu2, cv2], [cu2, cv1]];
        let s_col = [t_bot, t_top, t_top, t_bot];

        // North (-Z)
        push_q(
            buf,
            [
                [fx + x0, fy + y0, fz + z0],
                [fx + x0, fy + y1, fz + z0],
                [fx + x1, fy + y1, fz + z0],
                [fx + x1, fy + y0, fz + z0],
            ],
            [0.0, 0.0, -1.0],
            s_uv,
            s_col,
        );
        // South (+Z)
        push_q(
            buf,
            [
                [fx + x1, fy + y0, fz + z1],
                [fx + x1, fy + y1, fz + z1],
                [fx + x0, fy + y1, fz + z1],
                [fx + x0, fy + y0, fz + z1],
            ],
            [0.0, 0.0, 1.0],
            s_uv,
            s_col,
        );
        // East (+X)
        push_q(
            buf,
            [
                [fx + x1, fy + y0, fz + z0],
                [fx + x1, fy + y1, fz + z0],
                [fx + x1, fy + y1, fz + z1],
                [fx + x1, fy + y0, fz + z1],
            ],
            [1.0, 0.0, 0.0],
            s_uv_rev,
            s_col,
        );
        // West (-X)
        push_q(
            buf,
            [
                [fx + x0, fy + y0, fz + z1],
                [fx + x0, fy + y1, fz + z1],
                [fx + x0, fy + y1, fz + z0],
                [fx + x0, fy + y0, fz + z0],
            ],
            [-1.0, 0.0, 0.0],
            s_uv_rev,
            s_col,
        );
        // Up (+Y)
        push_q(
            buf,
            [
                [fx + x0, fy + y1, fz + z0],
                [fx + x0, fy + y1, fz + z1],
                [fx + x1, fy + y1, fz + z1],
                [fx + x1, fy + y1, fz + z0],
            ],
            [0.0, 1.0, 0.0],
            c_uv,
            [t_top; 4],
        );
        // Down (-Y)
        push_q(
            buf,
            [
                [fx + x0, fy + y0, fz + z1],
                [fx + x0, fy + y0, fz + z0],
                [fx + x1, fy + y0, fz + z0],
                [fx + x1, fy + y0, fz + z1],
            ],
            [0.0, -1.0, 0.0],
            c_uv,
            [t_bot; 4],
        );
    };

    // 1. Glowing glass lantern core (emissive negative frame_count)
    emit_box(
        buffers,
        [5.0, 1.0 + dy, 5.0],
        [11.0, 8.0 + dy, 11.0],
        [0.0, 2.0, 6.0, 9.0],
        [0.0, 9.0, 7.0, 16.0],
        fc_glass,
    );
    // 2. Upper iron rim
    emit_box(
        buffers,
        [4.5, 7.0 + dy, 4.5],
        [11.5, 9.0 + dy, 11.5],
        [0.0, 0.0, 7.0, 2.0],
        [0.0, 9.0, 7.0, 16.0],
        fc_abs,
    );
    // 3. Top chimney cap
    emit_box(
        buffers,
        [6.0, 8.0 + dy, 6.0],
        [10.0, 10.0 + dy, 10.0],
        [1.0, 0.0, 5.0, 2.0],
        [1.0, 10.0, 5.0, 14.0],
        fc_abs,
    );
    // 4. Lower iron base
    emit_box(
        buffers,
        [4.5, dy, 4.5],
        [11.5, 2.0 + dy, 11.5],
        [0.0, 0.0, 7.0, 2.0],
        [0.0, 9.0, 7.0, 16.0],
        fc_abs,
    );

    // 5. Crossed top handle ring / hanging chain links (45° around Y at block center)
    let c = std::f32::consts::FRAC_1_SQRT_2;
    let rot45 = |px: f32, py: f32, pz: f32| -> ([f32; 3], f32) {
        let dx = px - 8.0;
        let dz = pz - 8.0;
        let rx = 8.0 + dx * c - dz * c;
        let rz = 8.0 + dx * c + dz * c;
        ([fx + rx / 16.0, fy + py / 16.0, fz + rz / 16.0], py / 16.0)
    };
    let push_double_plane = |buf: &mut MeshBuffers,
                             p0: ([f32; 3], f32),
                             p1: ([f32; 3], f32),
                             p2: ([f32; 3], f32),
                             p3: ([f32; 3], f32),
                             n: [f32; 3],
                             uv: [f32; 4]| {
        let uvs = [
            [uv[0], uv[3]],
            [uv[2], uv[3]],
            [uv[2], uv[1]],
            [uv[0], uv[1]],
        ];
        let t0 = tint_at(p0.1, 6.0);
        let t1 = tint_at(p1.1, 6.0);
        let t2 = tint_at(p2.1, 6.0);
        let t3 = tint_at(p3.1, 6.0);
        let tex_data = [texture_layer as f32, fc_abs];
        for (verts, cols, norm) in [
            ([p0.0, p1.0, p2.0, p3.0], [t0, t1, t2, t3], n),
            (
                [p1.0, p0.0, p3.0, p2.0],
                [t1, t0, t3, t2],
                [-n[0], -n[1], -n[2]],
            ),
        ] {
            let base = buf.positions.len() as u32;
            for i in 0..4 {
                buf.positions.push(verts[i]);
                buf.normals.push(norm);
                buf.uvs.push(uvs[i]);
                buf.uv_bs.push(tex_data);
                buf.colors.push(cols[i]);
            }
            buf.indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    };

    let (y0_a, y1_a, uv_a, y0_b, y1_b, uv_b) = if hanging {
        (
            11.0,
            15.0,
            [11.0 / 16.0, 1.0 / 16.0, 14.0 / 16.0, 5.0 / 16.0],
            10.0,
            16.0,
            [11.0 / 16.0, 6.0 / 16.0, 14.0 / 16.0, 12.0 / 16.0],
        )
    } else {
        (
            10.0,
            12.0,
            [11.0 / 16.0, 1.0 / 16.0, 14.0 / 16.0, 3.0 / 16.0],
            10.0,
            12.0,
            [11.0 / 16.0, 10.0 / 16.0, 14.0 / 16.0, 12.0 / 16.0],
        )
    };
    push_double_plane(
        buffers,
        rot45(6.5, y0_a, 8.0),
        rot45(9.5, y0_a, 8.0),
        rot45(9.5, y1_a, 8.0),
        rot45(6.5, y1_a, 8.0),
        [-c, 0.0, c],
        uv_a,
    );
    push_double_plane(
        buffers,
        rot45(8.0, y0_b, 6.5),
        rot45(8.0, y0_b, 9.5),
        rot45(8.0, y1_b, 9.5),
        rot45(8.0, y1_b, 6.5),
        [c, 0.0, c],
        uv_b,
    );

    // Extend hanging chain links upward to meet horizontal columns (+4px) / top slabs & inverted stairs (+8px)
    if hanging && ext > 0.01 {
        let mut cy = 15.0;
        let target_y = 16.0 + ext;
        while cy < target_y - 0.01 {
            let ny = (cy + 4.0).min(target_y);
            let frac_v = ((ny - cy) / 4.0).clamp(0.125, 1.0);
            push_double_plane(
                buffers,
                rot45(6.5, cy, 8.0),
                rot45(9.5, cy, 8.0),
                rot45(9.5, ny, 8.0),
                rot45(6.5, ny, 8.0),
                [-c, 0.0, c],
                [
                    11.0 / 16.0,
                    1.0 / 16.0,
                    14.0 / 16.0,
                    (1.0 + 4.0 * frac_v) / 16.0,
                ],
            );
            push_double_plane(
                buffers,
                rot45(8.0, cy, 6.5),
                rot45(8.0, cy, 9.5),
                rot45(8.0, ny, 9.5),
                rot45(8.0, ny, 6.5),
                [c, 0.0, c],
                [
                    11.0 / 16.0,
                    6.0 / 16.0,
                    14.0 / 16.0,
                    (6.0 + 4.0 * frac_v) / 16.0,
                ],
            );
            cy = ny;
        }
    }
}

/// Meshes a 3D carved Gravestone.
#[allow(clippy::too_many_arguments)]
pub fn mesh_gravestone(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let fc = frame_count.abs().max(1.0);
    let tint = [tint_color[0], tint_color[1], tint_color[2], 0.0];

    let rot_vert = |p: [f32; 3]| -> [f32; 3] {
        let (rx, rz) = match orientation % 4 {
            0 => (p[0], p[2]),
            1 => (1.0 - p[2], p[0]),
            2 => (1.0 - p[0], 1.0 - p[2]),
            _ => (p[2], 1.0 - p[0]),
        };
        [fx + rx, fy + p[1], fz + rz]
    };
    let rot_norm = |n: [f32; 3]| -> [f32; 3] {
        match orientation % 4 {
            0 => n,
            1 => [-n[2], n[1], n[0]],
            2 => [-n[0], n[1], -n[2]],
            _ => [n[2], n[1], -n[0]],
        }
    };

    #[allow(clippy::too_many_arguments)]
    let emit_box = |buf: &mut MeshBuffers,
                    from: [f32; 3],
                    to: [f32; 3],
                    north: [f32; 4],
                    east: [f32; 4],
                    south: [f32; 4],
                    west: [f32; 4],
                    up: [f32; 4],
                    down: [f32; 4],
                    up_rot90: bool| {
        let (x0, y0, z0) = (from[0] / 16.0, from[1] / 16.0, from[2] / 16.0);
        let (x1, y1, z1) = (to[0] / 16.0, to[1] / 16.0, to[2] / 16.0);
        let uv_side = |r: [f32; 4]| {
            let (u1, v1, u2, v2) = (r[0] / 16.0, r[1] / 16.0, r[2] / 16.0, r[3] / 16.0);
            [[u1, v2], [u1, v1], [u2, v1], [u2, v2]]
        };
        let uv_side_rev = |r: [f32; 4]| {
            let (u1, v1, u2, v2) = (r[0] / 16.0, r[1] / 16.0, r[2] / 16.0, r[3] / 16.0);
            [[u2, v2], [u2, v1], [u1, v1], [u1, v2]]
        };
        // North (-Z)
        push_quad_face_uvs(
            buf,
            [
                rot_vert([x0, y0, z0]),
                rot_vert([x0, y1, z0]),
                rot_vert([x1, y1, z0]),
                rot_vert([x1, y0, z0]),
            ],
            rot_norm([0.0, 0.0, -1.0]),
            texture_layer,
            fc,
            tint,
            uv_side(north),
        );
        // South (+Z)
        push_quad_face_uvs(
            buf,
            [
                rot_vert([x1, y0, z1]),
                rot_vert([x1, y1, z1]),
                rot_vert([x0, y1, z1]),
                rot_vert([x0, y0, z1]),
            ],
            rot_norm([0.0, 0.0, 1.0]),
            texture_layer,
            fc,
            tint,
            uv_side(south),
        );
        // East (+X)
        push_quad_face_uvs(
            buf,
            [
                rot_vert([x1, y0, z0]),
                rot_vert([x1, y1, z0]),
                rot_vert([x1, y1, z1]),
                rot_vert([x1, y0, z1]),
            ],
            rot_norm([1.0, 0.0, 0.0]),
            texture_layer,
            fc,
            tint,
            uv_side_rev(east),
        );
        // West (-X)
        push_quad_face_uvs(
            buf,
            [
                rot_vert([x0, y0, z1]),
                rot_vert([x0, y1, z1]),
                rot_vert([x0, y1, z0]),
                rot_vert([x0, y0, z0]),
            ],
            rot_norm([-1.0, 0.0, 0.0]),
            texture_layer,
            fc,
            tint,
            uv_side_rev(west),
        );
        // Up (+Y)
        let (uu1, uv1, uu2, uv2) = (up[0] / 16.0, up[1] / 16.0, up[2] / 16.0, up[3] / 16.0);
        let up_uvs = if up_rot90 {
            [[uu1, uv2], [uu2, uv2], [uu2, uv1], [uu1, uv1]]
        } else {
            [[uu1, uv1], [uu1, uv2], [uu2, uv2], [uu2, uv1]]
        };
        push_quad_face_uvs(
            buf,
            [
                rot_vert([x0, y1, z0]),
                rot_vert([x0, y1, z1]),
                rot_vert([x1, y1, z1]),
                rot_vert([x1, y1, z0]),
            ],
            rot_norm([0.0, 1.0, 0.0]),
            texture_layer,
            fc,
            tint,
            up_uvs,
        );
        // Down (-Y)
        let (du1, dv1, du2, dv2) = (
            down[0] / 16.0,
            down[1] / 16.0,
            down[2] / 16.0,
            down[3] / 16.0,
        );
        push_quad_face_uvs(
            buf,
            [
                rot_vert([x0, y0, z1]),
                rot_vert([x0, y0, z0]),
                rot_vert([x1, y0, z0]),
                rot_vert([x1, y0, z1]),
            ],
            rot_norm([0.0, -1.0, 0.0]),
            texture_layer,
            fc,
            tint,
            [[du1, dv1], [du1, dv2], [du2, dv2], [du2, dv1]],
        );
    };

    // 1. Base [1, 0, 4]..[15, 2, 12]
    emit_box(
        buffers,
        [1.0, 0.0, 4.0],
        [15.0, 2.0, 12.0],
        [1.0, 14.0, 15.0, 16.0],
        [4.0, 0.0, 12.0, 2.0],
        [1.0, 14.0, 15.0, 16.0],
        [4.0, 0.0, 12.0, 2.0],
        [1.0, 0.0, 15.0, 8.0],
        [1.0, 0.0, 15.0, 8.0],
        false,
    );
    // 2. Plinth [2, 1, 5]..[14, 3, 11]
    emit_box(
        buffers,
        [2.0, 1.0, 5.0],
        [14.0, 3.0, 11.0],
        [2.0, 13.0, 14.0, 15.0],
        [5.0, 14.0, 11.0, 16.0],
        [2.0, 13.0, 14.0, 15.0],
        [5.0, 14.0, 11.0, 16.0],
        [5.0, 1.0, 11.0, 13.0],
        [5.0, 1.0, 11.0, 13.0],
        true,
    );
    // 3. Upright stone [3, 3, 6]..[13, 14, 10]
    emit_box(
        buffers,
        [3.0, 3.0, 6.0],
        [13.0, 14.0, 10.0],
        [3.0, 2.0, 13.0, 13.0],
        [0.0, 2.0, 4.0, 13.0],
        [3.0, 2.0, 13.0, 13.0],
        [12.0, 2.0, 16.0, 13.0],
        [6.0, 3.0, 10.0, 13.0],
        [6.0, 3.0, 10.0, 13.0],
        true,
    );
    // 4. Rounded cap [4, 14, 6]..[12, 16, 10]
    emit_box(
        buffers,
        [4.0, 14.0, 6.0],
        [12.0, 16.0, 10.0],
        [4.0, 0.0, 12.0, 2.0],
        [4.0, 0.0, 8.0, 2.0],
        [4.0, 0.0, 12.0, 2.0],
        [4.0, 0.0, 8.0, 2.0],
        [6.0, 4.0, 10.0, 12.0],
        [6.0, 4.0, 10.0, 12.0],
        true,
    );
}
