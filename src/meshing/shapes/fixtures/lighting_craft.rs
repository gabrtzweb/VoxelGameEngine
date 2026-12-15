use bevy::prelude::*;

use super::super::{push_quad_face_uvs, push_shape_box};
use super::geology::push_pebble_element;
use crate::meshing::greedy::MeshBuffers;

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
pub fn mesh_torch(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let stick_w = 2.0 / 16.0;
    let half_w = stick_w * 0.5;
    let b_u_min = 2.0 / 16.0;
    let b_u_max = 6.0 / 16.0;
    let b_v_min = 3.0 / 16.0;
    let b_v_max = 11.0 / 16.0;
    match orientation % 5 {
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
        }
    }
}
/// Renders a 3D Campfire:
/// - 2 bottom horizontal logs along X (4x4x16 px)
/// - 2 upper crossed horizontal logs along Z (4x4x16 px, glowing embers when lit)
/// - Central ash / glowing animated coal bed (1 px high)
/// - Animated crossed diagonal fire planes when `is_lit` is true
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
    let log_side_uv = [0.0, 0.0, 16.0, 4.0];
    let log_end_uv = [0.0, 4.0, 4.0, 8.0];
    let ash_uv = [0.0, 8.0, 16.0, 16.0];
    let lit_log_uv = [0.0, 0.0, 16.0, 4.0];

    // 1. Central ash / glowing animated coal bed (1px high)
    // Negative frame count triggers self-illuminated HDR emissive shading in voxel_opaque.wesl.
    let (bed_layer, bed_frames) = if is_lit {
        (lit_layer, -lit_frames.max(1.0))
    } else {
        (log_layer, 1.0)
    };
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        0,
        [1.0, 0.0, 1.0],
        [15.0, 1.0, 15.0],
        ash_uv,
        ash_uv,
        ash_uv,
        ash_uv,
        ash_uv,
        ash_uv,
        bed_layer,
        bed_frames,
        neutral_tint,
    );

    // 2. Two bottom logs along X axis (North & South edges)
    for (z0, z1) in [(1.0, 5.0), (11.0, 15.0)] {
        push_pebble_element(
            buffers,
            fx,
            fy,
            fz,
            0,
            [0.0, 0.0, z0],
            [16.0, 4.0, z1],
            log_side_uv,
            log_side_uv,
            log_end_uv,
            log_end_uv,
            log_side_uv,
            log_side_uv,
            log_layer,
            1.0,
            neutral_tint,
        );
    }

    // 3. Two upper crossed logs along Z axis (West & East edges)
    let (upper_layer, upper_frames, upper_side_uv) = if is_lit {
        (lit_layer, lit_frames, lit_log_uv)
    } else {
        (log_layer, 1.0, log_side_uv)
    };
    for (x0, x1) in [(1.0, 5.0), (11.0, 15.0)] {
        push_pebble_element(
            buffers,
            fx,
            fy,
            fz,
            0,
            [x0, 3.0, 0.0],
            [x1, 7.0, 16.0],
            log_end_uv,
            log_end_uv,
            upper_side_uv,
            upper_side_uv,
            upper_side_uv,
            log_side_uv,
            upper_layer,
            upper_frames,
            neutral_tint,
        );
    }

    // 4. Animated crossed diagonal fire flames (only when lit)
    if is_lit {
        // Tag alpha with 6.0 so voxel_opaque.wesl treats it as a rigid cutout cross-mesh
        // without wind sway, bright and vivid day & night.
        let fire_tint = [1.0, 1.0, 1.0, 6.0];
        let inset = 1.0 / 16.0;
        let x0 = fx + inset;
        let x1 = fx + 1.0 - inset;
        let y0 = fy + 2.0 / 16.0;
        let y1 = fy + 1.06;
        let z0 = fz + inset;
        let z1 = fz + 1.0 - inset;

        let uvs = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let uvs_rev = [[1.0, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]];

        // Diagonal plane A (front + back) — negative fire_frames activates HDR emissive glow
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

        // Diagonal plane B (front + back)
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

/// Minecraft-exact terracotta flower pot: 6x6x6 hollow rim with inner soil bed (`y = 4/16`).
#[allow(clippy::too_many_arguments)]
pub fn mesh_flower_pot(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    pot_layer: u16,
    dirt_layer: u16,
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

/// Minecraft-style standing wax candle (`2x6x2` body + crossed wick + optional emissive flame).
#[allow(clippy::too_many_arguments)]
pub fn mesh_candle(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    is_lit: bool,
    candle_layer: u16,
    fire_layer: u16,
    fire_frames: u16,
) {
    let tint = [1.0, 1.0, 1.0, 0.0];
    // Wax cylinder [7..9, 0..6, 7..9]
    emit_pixel_box(
        buffers,
        fx,
        fy,
        fz,
        [7.0, 0.0, 7.0],
        [9.0, 6.0, 9.0],
        candle_layer,
        1.0,
        tint,
        [0.0, 6.0, 2.0, 8.0],
        [0.0, 14.0, 2.0, 16.0],
        [0.0, 8.0, 2.0, 14.0],
    );

    // Crossed wick [7.5..8.5, 6..7, 7.5..8.5]
    let wx0 = fx + 7.5 / 16.0;
    let wx1 = fx + 8.5 / 16.0;
    let wy0 = fy + 6.0 / 16.0;
    let wy1 = fy + 7.0 / 16.0;
    let wz0 = fz + 7.5 / 16.0;
    let wz1 = fz + 8.5 / 16.0;
    let wick_uv = [
        [0.0, 6.0 / 16.0],
        [0.0, 5.0 / 16.0],
        [1.0 / 16.0, 5.0 / 16.0],
        [1.0 / 16.0, 6.0 / 16.0],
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

    // Warm glowing flame cross-quad when lit
    if is_lit {
        let fl_x0 = fx + 7.1 / 16.0;
        let fl_x1 = fx + 8.9 / 16.0;
        let fl_y0 = fy + 6.8 / 16.0;
        let fl_y1 = fy + 9.4 / 16.0;
        let fl_z0 = fz + 7.1 / 16.0;
        let fl_z1 = fz + 8.9 / 16.0;
        let emissive_frames = -(fire_frames.max(1) as f32);
        let flame_uv = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let flame_tint = [1.0, 0.96, 0.85, 0.0];
        for verts in [
            [
                [fl_x0, fl_y0, fl_z0],
                [fl_x0, fl_y1, fl_z0],
                [fl_x1, fl_y1, fl_z1],
                [fl_x1, fl_y0, fl_z1],
            ],
            [
                [fl_x1, fl_y0, fl_z1],
                [fl_x1, fl_y1, fl_z1],
                [fl_x0, fl_y1, fl_z0],
                [fl_x0, fl_y0, fl_z0],
            ],
            [
                [fl_x0, fl_y0, fl_z1],
                [fl_x0, fl_y1, fl_z1],
                [fl_x1, fl_y1, fl_z0],
                [fl_x1, fl_y0, fl_z0],
            ],
            [
                [fl_x1, fl_y0, fl_z0],
                [fl_x1, fl_y1, fl_z0],
                [fl_x0, fl_y1, fl_z1],
                [fl_x0, fl_y0, fl_z1],
            ],
        ] {
            push_quad_face_uvs(
                buffers,
                verts,
                [0.0, 1.0, 0.0],
                fire_layer,
                emissive_frames,
                flame_tint,
                flame_uv,
            );
        }
    }
}
