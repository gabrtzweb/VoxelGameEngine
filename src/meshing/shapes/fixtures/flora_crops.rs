use bevy::prelude::*;

use super::super::push_quad_face_uvs;
use super::geology::push_pebble_element;
use crate::meshing::greedy::MeshBuffers;
use crate::world::{BlockShape, Voxel, VoxelAccess};

pub fn mesh_cactus(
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
    let min_x = fx + 1.0 / 16.0;
    let max_x = fx + 15.0 / 16.0;
    let min_y = fy;
    let max_y = fy + 1.0;
    let min_z = fz + 1.0 / 16.0;
    let max_z = fz + 15.0 / 16.0;
    // Top face
    if !is_neighbor_solid(IVec3::Y) {
        let top_uvs = [
            [1.0 / 16.0, 1.0 / 16.0],
            [1.0 / 16.0, 15.0 / 16.0],
            [15.0 / 16.0, 15.0 / 16.0],
            [15.0 / 16.0, 1.0 / 16.0],
        ];
        push_quad_face_uvs(
            buffers,
            [
                [min_x, max_y, max_z],
                [max_x, max_y, max_z],
                [max_x, max_y, min_z],
                [min_x, max_y, min_z],
            ],
            [0.0, 1.0, 0.0],
            top_layer,
            frame_count,
            top_tint,
            top_uvs,
        );
    }
    // Bottom face
    if !is_neighbor_solid(IVec3::NEG_Y) {
        let bot_uvs = [
            [1.0 / 16.0, 1.0 / 16.0],
            [1.0 / 16.0, 15.0 / 16.0],
            [15.0 / 16.0, 15.0 / 16.0],
            [15.0 / 16.0, 1.0 / 16.0],
        ];
        push_quad_face_uvs(
            buffers,
            [
                [min_x, min_y, min_z],
                [max_x, min_y, min_z],
                [max_x, min_y, max_z],
                [min_x, min_y, max_z],
            ],
            [0.0, -1.0, 0.0],
            bottom_layer,
            frame_count,
            bottom_tint,
            bot_uvs,
        );
    }
    let side_uvs = [
        [1.0 / 16.0, 1.0],
        [1.0 / 16.0, 0.0],
        [15.0 / 16.0, 0.0],
        [15.0 / 16.0, 1.0],
    ];
    // +X (East)
    push_quad_face_uvs(
        buffers,
        [
            [max_x, min_y, min_z],
            [max_x, max_y, min_z],
            [max_x, max_y, max_z],
            [max_x, min_y, max_z],
        ],
        [1.0, 0.0, 0.0],
        side_layer,
        frame_count,
        side_tint,
        side_uvs,
    );
    // -X (West)
    push_quad_face_uvs(
        buffers,
        [
            [min_x, min_y, max_z],
            [min_x, max_y, max_z],
            [min_x, max_y, min_z],
            [min_x, min_y, min_z],
        ],
        [-1.0, 0.0, 0.0],
        side_layer,
        frame_count,
        side_tint,
        side_uvs,
    );
    // +Z (South)
    push_quad_face_uvs(
        buffers,
        [
            [max_x, min_y, max_z],
            [max_x, max_y, max_z],
            [min_x, max_y, max_z],
            [min_x, min_y, max_z],
        ],
        [0.0, 0.0, 1.0],
        side_layer,
        frame_count,
        side_tint,
        side_uvs,
    );
    // -Z (North)
    push_quad_face_uvs(
        buffers,
        [
            [min_x, min_y, min_z],
            [min_x, max_y, min_z],
            [max_x, max_y, min_z],
            [max_x, min_y, min_z],
        ],
        [0.0, 0.0, -1.0],
        side_layer,
        frame_count,
        side_tint,
        side_uvs,
    );
}
pub fn mesh_cross_billboard(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    mesh_cross_billboard_oriented(
        buffers,
        fx,
        fy,
        fz,
        0,
        texture_layer,
        frame_count,
        tint_color,
    );
}

pub fn mesh_cross_billboard_oriented(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    // Orientations (matching WallDecal / 6-face attachment):
    // 0: Floor (+Y growth, base at y = fy, tip at y = fy + 0.998)
    // 1: Ceiling (-Y growth, base at y = fy + 1.0, tip at y = fy + 0.002)
    // 2: North Wall (-Z support, +Z growth, base at z = fz, tip at z = fz + 0.998)
    // 3: South Wall (+Z support, -Z growth, base at z = fz + 1.0, tip at z = fz + 0.002)
    // 4: West Wall (-X support, +X growth, base at x = fx, tip at x = fx + 0.998)
    // 5: East Wall (+X support, -X growth, base at x = fx + 1.0, tip at x = fx + 0.002)
    let (p00, p01, p11, p10, q00, q01, q11, q10) = match orientation % 6 {
        0 => {
            let base_y = fy;
            let tip_y = fy + 0.998;
            (
                [fx, base_y, fz],
                [fx, tip_y, fz],
                [fx + 1.0, tip_y, fz + 1.0],
                [fx + 1.0, base_y, fz + 1.0],
                [fx, base_y, fz + 1.0],
                [fx, tip_y, fz + 1.0],
                [fx + 1.0, tip_y, fz],
                [fx + 1.0, base_y, fz],
            )
        }
        1 => {
            let base_y = fy + 1.0;
            let tip_y = fy + 0.002;
            (
                [fx, base_y, fz + 1.0],
                [fx, tip_y, fz + 1.0],
                [fx + 1.0, tip_y, fz],
                [fx + 1.0, base_y, fz],
                [fx, base_y, fz],
                [fx, tip_y, fz],
                [fx + 1.0, tip_y, fz + 1.0],
                [fx + 1.0, base_y, fz + 1.0],
            )
        }
        2 => {
            let base_z = fz;
            let tip_z = fz + 0.998;
            (
                [fx, fy, base_z],
                [fx, fy, tip_z],
                [fx + 1.0, fy + 1.0, tip_z],
                [fx + 1.0, fy + 1.0, base_z],
                [fx, fy + 1.0, base_z],
                [fx, fy + 1.0, tip_z],
                [fx + 1.0, fy, tip_z],
                [fx + 1.0, fy, base_z],
            )
        }
        3 => {
            let base_z = fz + 1.0;
            let tip_z = fz + 0.002;
            (
                [fx + 1.0, fy, base_z],
                [fx + 1.0, fy, tip_z],
                [fx, fy + 1.0, tip_z],
                [fx, fy + 1.0, base_z],
                [fx + 1.0, fy + 1.0, base_z],
                [fx + 1.0, fy + 1.0, tip_z],
                [fx, fy, tip_z],
                [fx, fy, base_z],
            )
        }
        4 => {
            let base_x = fx;
            let tip_x = fx + 0.998;
            (
                [base_x, fy, fz],
                [tip_x, fy, fz],
                [tip_x, fy + 1.0, fz + 1.0],
                [base_x, fy + 1.0, fz + 1.0],
                [base_x, fy + 1.0, fz],
                [tip_x, fy + 1.0, fz],
                [tip_x, fy, fz + 1.0],
                [base_x, fy, fz + 1.0],
            )
        }
        _ => {
            let base_x = fx + 1.0;
            let tip_x = fx + 0.002;
            (
                [base_x, fy, fz + 1.0],
                [tip_x, fy, fz + 1.0],
                [tip_x, fy + 1.0, fz],
                [base_x, fy + 1.0, fz],
                [base_x, fy + 1.0, fz + 1.0],
                [tip_x, fy + 1.0, fz + 1.0],
                [tip_x, fy, fz],
                [base_x, fy, fz],
            )
        }
    };

    let eps = 0.005;
    let uv_fwd = [
        [eps, 1.0 - eps],
        [eps, eps],
        [1.0 - eps, eps],
        [1.0 - eps, 1.0 - eps],
    ];
    // Back faces must mirror U coordinates so both sides share identical world-space texture orientation
    // (like a physical card in 3D space), preventing flora billboards from
    // unnaturally tracking camera rotation.
    let uv_rev = [
        [1.0 - eps, 1.0 - eps],
        [1.0 - eps, eps],
        [eps, eps],
        [eps, 1.0 - eps],
    ];

    // Upward-facing normal for cross-billboards ensures uniform sky & sunlight illumination
    // on both sides for consistent flora lighting.
    let n_up = [0.0, 1.0, 0.0];
    push_quad_face_uvs(
        buffers,
        [p00, p01, p11, p10],
        n_up,
        texture_layer,
        frame_count,
        tint_color,
        uv_fwd,
    );
    push_quad_face_uvs(
        buffers,
        [p10, p11, p01, p00],
        n_up,
        texture_layer,
        frame_count,
        tint_color,
        uv_rev,
    );

    push_quad_face_uvs(
        buffers,
        [q00, q01, q11, q10],
        n_up,
        texture_layer,
        frame_count,
        tint_color,
        uv_fwd,
    );
    push_quad_face_uvs(
        buffers,
        [q10, q11, q01, q00],
        n_up,
        texture_layer,
        frame_count,
        tint_color,
        uv_rev,
    );
}

/// Meshes an attached cucurbit stem (melon or pumpkin) as a double-sided vertical plane
/// rising from the farmland center and curving directly toward the adjacent fruit block.
/// Orientation: 0 = +X (East), 1 = -X (West), 2 = +Z (South), 3 = -Z (North).
pub fn mesh_attached_stem(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let base_y = fy;
    let tip_y = fy + 0.998;
    // The attached stem texture curves toward u = 0.0 (left edge), so p00/p01 sit on the fruit-facing edge.
    let (p00, p01, p11, p10) = match orientation % 4 {
        0 => (
            // +X (East)
            [fx + 1.0, base_y, fz + 0.5],
            [fx + 1.0, tip_y, fz + 0.5],
            [fx, tip_y, fz + 0.5],
            [fx, base_y, fz + 0.5],
        ),
        1 => (
            // -X (West)
            [fx, base_y, fz + 0.5],
            [fx, tip_y, fz + 0.5],
            [fx + 1.0, tip_y, fz + 0.5],
            [fx + 1.0, base_y, fz + 0.5],
        ),
        2 => (
            // +Z (South)
            [fx + 0.5, base_y, fz + 1.0],
            [fx + 0.5, tip_y, fz + 1.0],
            [fx + 0.5, tip_y, fz],
            [fx + 0.5, base_y, fz],
        ),
        _ => (
            // -Z (North)
            [fx + 0.5, base_y, fz],
            [fx + 0.5, tip_y, fz],
            [fx + 0.5, tip_y, fz + 1.0],
            [fx + 0.5, base_y, fz + 1.0],
        ),
    };

    let n_up = [0.0, 1.0, 0.0];
    let uv_fwd = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
    let uv_rev = [[1.0, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]];
    // Tag alpha with 5.0 so the opaque shader applies cross-billboard lighting (is_cross_mesh)
    let stem_tint = [tint_color[0], tint_color[1], tint_color[2], 5.0];

    push_quad_face_uvs(
        buffers,
        [p00, p01, p11, p10],
        n_up,
        texture_layer,
        frame_count,
        stem_tint,
        uv_fwd,
    );
    push_quad_face_uvs(
        buffers,
        [p10, p11, p01, p00],
        n_up,
        texture_layer,
        frame_count,
        stem_tint,
        uv_rev,
    );
}

pub fn mesh_bamboo(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    offset_x: f32,
    offset_z: f32,
    side_layer: u16,
    top_layer: u16,
    bottom_layer: u16,
    leaf_layer: Option<u16>,
    is_large_leaves: bool,
    frame_count: f32,
    side_tint: [f32; 4],
    top_tint: [f32; 4],
    bottom_tint: [f32; 4],
    cull_top: bool,
    cull_bottom: bool,
) {
    let min_x = fx + 6.5 / 16.0 + offset_x;
    let max_x = fx + 9.5 / 16.0 + offset_x;
    let min_y = fy + 0.0;
    let max_y = fy + 1.0;
    let min_z = fz + 6.5 / 16.0 + offset_z;
    let max_z = fz + 9.5 / 16.0 + offset_z;
    let u_side_min = 6.0 / 16.0;
    let u_side_max = 9.0 / 16.0;
    // +X (East)
    push_quad_face_uvs(
        buffers,
        [
            [max_x, min_y, min_z],
            [max_x, max_y, min_z],
            [max_x, max_y, max_z],
            [max_x, min_y, max_z],
        ],
        [1.0, 0.0, 0.0],
        side_layer,
        frame_count,
        side_tint,
        [
            [u_side_min, 1.0],
            [u_side_min, 0.0],
            [u_side_max, 0.0],
            [u_side_max, 1.0],
        ],
    );
    // -X (West)
    push_quad_face_uvs(
        buffers,
        [
            [min_x, min_y, max_z],
            [min_x, max_y, max_z],
            [min_x, max_y, min_z],
            [min_x, min_y, min_z],
        ],
        [-1.0, 0.0, 0.0],
        side_layer,
        frame_count,
        side_tint,
        [
            [u_side_min, 1.0],
            [u_side_min, 0.0],
            [u_side_max, 0.0],
            [u_side_max, 1.0],
        ],
    );
    // +Z (South)
    push_quad_face_uvs(
        buffers,
        [
            [max_x, min_y, max_z],
            [max_x, max_y, max_z],
            [min_x, max_y, max_z],
            [min_x, min_y, max_z],
        ],
        [0.0, 0.0, 1.0],
        side_layer,
        frame_count,
        side_tint,
        [
            [u_side_min, 1.0],
            [u_side_min, 0.0],
            [u_side_max, 0.0],
            [u_side_max, 1.0],
        ],
    );
    // -Z (North)
    push_quad_face_uvs(
        buffers,
        [
            [min_x, min_y, min_z],
            [min_x, max_y, min_z],
            [max_x, max_y, min_z],
            [max_x, min_y, min_z],
        ],
        [0.0, 0.0, -1.0],
        side_layer,
        frame_count,
        side_tint,
        [
            [u_side_min, 1.0],
            [u_side_min, 0.0],
            [u_side_max, 0.0],
            [u_side_max, 1.0],
        ],
    );
    let u_cap_min = 6.0 / 16.0;
    let u_cap_max = 9.0 / 16.0;
    let v_cap_min = 6.0 / 16.0;
    let v_cap_max = 9.0 / 16.0;
    // +Y (Top)
    if !cull_top {
        push_quad_face_uvs(
            buffers,
            [
                [min_x, max_y, min_z],
                [min_x, max_y, max_z],
                [max_x, max_y, max_z],
                [max_x, max_y, min_z],
            ],
            [0.0, 1.0, 0.0],
            top_layer,
            frame_count,
            top_tint,
            [
                [u_cap_min, v_cap_min],
                [u_cap_min, v_cap_max],
                [u_cap_max, v_cap_max],
                [u_cap_max, v_cap_min],
            ],
        );
    }
    // -Y (Bottom)
    if !cull_bottom {
        push_quad_face_uvs(
            buffers,
            [
                [min_x, min_y, max_z],
                [min_x, min_y, min_z],
                [max_x, min_y, min_z],
                [max_x, min_y, max_z],
            ],
            [0.0, -1.0, 0.0],
            bottom_layer,
            frame_count,
            bottom_tint,
            [
                [u_cap_min, v_cap_min],
                [u_cap_min, v_cap_max],
                [u_cap_max, v_cap_max],
                [u_cap_max, v_cap_min],
            ],
        );
    }

    // Bamboo leaf planes centered on the offset stalk (rigid, no wind sway)
    if let Some(leaf_tex) = leaf_layer {
        let leaf_tint = [1.0, 1.0, 1.0, 6.0];
        let lx = fx + offset_x;
        let lz = fz + offset_z;
        let uv_fwd = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let uv_rev = [[1.0, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]];
        let n_up = [0.0, 1.0, 0.0];
        let emit_double = |buf: &mut MeshBuffers, pts: [[f32; 3]; 4]| {
            push_quad_face_uvs(buf, pts, n_up, leaf_tex, 1.0, leaf_tint, uv_fwd);
            push_quad_face_uvs(
                buf,
                [pts[3], pts[2], pts[1], pts[0]],
                n_up,
                leaf_tex,
                1.0,
                leaf_tint,
                uv_rev,
            );
        };
        // Two diagonal ±45° planes (matching bamboo_singleleaf / bamboo_small_leaves / bamboo_large_leaves)
        emit_double(
            buffers,
            [
                [lx, min_y, lz],
                [lx, max_y, lz],
                [lx + 1.0, max_y, lz + 1.0],
                [lx + 1.0, min_y, lz + 1.0],
            ],
        );
        emit_double(
            buffers,
            [
                [lx, min_y, lz + 1.0],
                [lx, max_y, lz + 1.0],
                [lx + 1.0, max_y, lz],
                [lx + 1.0, min_y, lz],
            ],
        );
        if is_large_leaves {
            // Extra orthogonal N/S and E/W large bamboo leaf planes
            emit_double(
                buffers,
                [
                    [lx + 0.05, min_y, lz + 0.5],
                    [lx + 0.05, max_y, lz + 0.5],
                    [lx + 0.95, max_y, lz + 0.5],
                    [lx + 0.95, min_y, lz + 0.5],
                ],
            );
            emit_double(
                buffers,
                [
                    [lx + 0.5, min_y, lz + 0.05],
                    [lx + 0.5, max_y, lz + 0.05],
                    [lx + 0.5, max_y, lz + 0.95],
                    [lx + 0.5, min_y, lz + 0.95],
                ],
            );
        }
    }
}

/// Meshes a lateral arboreal Cocoa Pod attached to a vertical tree trunk.
/// Orientation: 0 = trunk at North (-Z), 1 = East (+X), 2 = South (+Z), 3 = West (-X).
pub fn mesh_cocoa_pod(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    stage: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let (pod_from, pod_to, stem_from, stem_to, side_uv, top_uv, bot_uv, stem_uv) = match stage {
        0 => (
            [6.0, 7.0, 1.0],
            [10.0, 12.0, 5.0],
            [7.5, 12.0, 0.0],
            [8.5, 14.0, 3.0],
            [11.0, 4.0, 15.0, 9.0],
            [0.0, 0.0, 4.0, 4.0],
            [0.0, 4.0, 4.0, 8.0],
            [12.0, 0.0, 15.0, 4.0],
        ),
        1 => (
            [5.0, 5.0, 1.0],
            [11.0, 12.0, 7.0],
            [7.5, 12.0, 0.0],
            [8.5, 15.0, 4.0],
            [9.0, 4.0, 15.0, 11.0],
            [0.0, 0.0, 6.0, 6.0],
            [0.0, 6.0, 6.0, 12.0],
            [11.0, 0.0, 15.0, 4.0],
        ),
        _ => (
            [4.0, 3.0, 1.0],
            [12.0, 12.0, 9.0],
            [7.5, 12.0, 0.0],
            [8.5, 15.5, 5.0],
            [8.0, 4.0, 16.0, 13.0],
            [0.0, 0.0, 8.0, 8.0],
            [0.0, 8.0, 8.0, 16.0],
            [10.0, 0.0, 16.0, 4.0],
        ),
    };

    // Main cocoa pod body
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        pod_from,
        pod_to,
        side_uv,
        side_uv,
        side_uv,
        side_uv,
        top_uv,
        bot_uv,
        texture_layer,
        frame_count,
        tint_color,
    );

    // Connecting pedicel / stem into the tree trunk
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        stem_from,
        stem_to,
        stem_uv,
        stem_uv,
        stem_uv,
        stem_uv,
        stem_uv,
        stem_uv,
        texture_layer,
        frame_count,
        tint_color,
    );
}

/// Meshes a Hanging Coconut suspended underneath a palm canopy or palm trunk.
pub fn mesh_hanging_coconut(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    stage: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let (body_from, body_to, stem_from, stem_to) = match stage {
        0 => (
            [6.0, 9.0, 6.0],
            [10.0, 13.0, 10.0],
            [7.5, 13.0, 7.5],
            [8.5, 16.0, 8.5],
        ),
        1 => (
            [5.5, 7.5, 5.5],
            [10.5, 12.5, 10.5],
            [7.5, 12.5, 7.5],
            [8.5, 16.0, 8.5],
        ),
        _ => (
            [5.0, 6.0, 5.0],
            [11.0, 12.0, 11.0],
            [7.5, 12.0, 7.5],
            [8.5, 16.0, 8.5],
        ),
    };

    let (top_uv, bot_uv, side_uv, stem_uv) = match stage {
        0 => (
            [1.0, 2.0, 5.0, 6.0],
            [1.0, 9.0, 5.0, 13.0],
            [9.0, 6.0, 13.0, 10.0],
            [10.0, 2.0, 12.0, 5.0],
        ),
        1 => (
            [1.0, 2.0, 6.0, 7.0],
            [1.0, 9.0, 6.0, 14.0],
            [9.0, 6.0, 14.0, 11.0],
            [10.0, 1.0, 12.0, 5.0],
        ),
        _ => (
            [1.0, 2.0, 7.0, 8.0],
            [1.0, 9.0, 7.0, 15.0],
            [9.0, 6.0, 15.0, 12.0],
            [10.0, 1.0, 12.0, 6.0],
        ),
    };

    // Coconut fruit body
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        0,
        body_from,
        body_to,
        side_uv,
        side_uv,
        side_uv,
        side_uv,
        top_uv,
        bot_uv,
        texture_layer,
        frame_count,
        tint_color,
    );

    // Vertical hanging stalk attached to canopy above
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        0,
        stem_from,
        stem_to,
        stem_uv,
        stem_uv,
        stem_uv,
        stem_uv,
        stem_uv,
        stem_uv,
        texture_layer,
        frame_count,
        tint_color,
    );
}

/// Meshes a Coral Fan: 4 low-angle radiating blades when on the floor (`orientation % 5 == 0`)
/// or 2 vertically fanned blades projecting from a wall (`orientation % 5 == 1..=4`).
pub fn mesh_coral_fan(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    // Tip of fan (v=0) is outer edge; base (v=1) is attachment point.
    let uv = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
    let emit_double = |buf: &mut MeshBuffers, pts: [[f32; 3]; 4], norm: [f32; 3]| {
        push_quad_face_uvs(buf, pts, norm, texture_layer, frame_count, tint_color, uv);
        push_quad_face_uvs(
            buf,
            [pts[3], pts[2], pts[1], pts[0]],
            [-norm[0], -norm[1], -norm[2]],
            texture_layer,
            frame_count,
            tint_color,
            uv,
        );
    };

    match orientation % 5 {
        0 => {
            // Floor fan: 4 splayed low-angle petals radiating out from center
            let yc = fy + 0.02;
            let yt = fy + 0.34;
            // North petal (-Z)
            emit_double(
                buffers,
                [
                    [fx, yc, fz + 0.5],
                    [fx, yt, fz + 0.02],
                    [fx + 1.0, yt, fz + 0.02],
                    [fx + 1.0, yc, fz + 0.5],
                ],
                [0.0, 0.85, 0.52],
            );
            // South petal (+Z)
            emit_double(
                buffers,
                [
                    [fx + 1.0, yc, fz + 0.5],
                    [fx + 1.0, yt, fz + 0.98],
                    [fx, yt, fz + 0.98],
                    [fx, yc, fz + 0.5],
                ],
                [0.0, 0.85, -0.52],
            );
            // West petal (-X)
            emit_double(
                buffers,
                [
                    [fx + 0.5, yc, fz + 1.0],
                    [fx + 0.02, yt, fz + 1.0],
                    [fx + 0.02, yt, fz],
                    [fx + 0.5, yc, fz],
                ],
                [0.52, 0.85, 0.0],
            );
            // East petal (+X)
            emit_double(
                buffers,
                [
                    [fx + 0.5, yc, fz],
                    [fx + 0.98, yt, fz],
                    [fx + 0.98, yt, fz + 1.0],
                    [fx + 0.5, yc, fz + 1.0],
                ],
                [-0.52, 0.85, 0.0],
            );
        }
        1 => {
            // North Wall (-Z support -> extends +Z)
            let yb = fy + 0.5;
            let zb = fz + 0.02;
            let zt = fz + 0.86;
            emit_double(
                buffers,
                [
                    [fx, yb, zb],
                    [fx, yb + 0.24, zt],
                    [fx + 1.0, yb + 0.24, zt],
                    [fx + 1.0, yb, zb],
                ],
                [0.0, 0.95, -0.28],
            );
            emit_double(
                buffers,
                [
                    [fx + 1.0, yb, zb],
                    [fx + 1.0, yb - 0.24, zt],
                    [fx, yb - 0.24, zt],
                    [fx, yb, zb],
                ],
                [0.0, -0.95, -0.28],
            );
        }
        2 => {
            // South Wall (+Z support -> extends -Z)
            let yb = fy + 0.5;
            let zb = fz + 0.98;
            let zt = fz + 0.14;
            emit_double(
                buffers,
                [
                    [fx + 1.0, yb, zb],
                    [fx + 1.0, yb + 0.24, zt],
                    [fx, yb + 0.24, zt],
                    [fx, yb, zb],
                ],
                [0.0, 0.95, 0.28],
            );
            emit_double(
                buffers,
                [
                    [fx, yb, zb],
                    [fx, yb - 0.24, zt],
                    [fx + 1.0, yb - 0.24, zt],
                    [fx + 1.0, yb, zb],
                ],
                [0.0, -0.95, 0.28],
            );
        }
        3 => {
            // West Wall (-X support -> extends +X)
            let yb = fy + 0.5;
            let xb = fx + 0.02;
            let xt = fx + 0.86;
            emit_double(
                buffers,
                [
                    [xb, yb, fz + 1.0],
                    [xt, yb + 0.24, fz + 1.0],
                    [xt, yb + 0.24, fz],
                    [xb, yb, fz],
                ],
                [-0.28, 0.95, 0.0],
            );
            emit_double(
                buffers,
                [
                    [xb, yb, fz],
                    [xt, yb - 0.24, fz],
                    [xt, yb - 0.24, fz + 1.0],
                    [xb, yb, fz + 1.0],
                ],
                [-0.28, -0.95, 0.0],
            );
        }
        _ => {
            // East Wall (+X support -> extends -X)
            let yb = fy + 0.5;
            let xb = fx + 0.98;
            let xt = fx + 0.14;
            emit_double(
                buffers,
                [
                    [xb, yb, fz],
                    [xt, yb + 0.24, fz],
                    [xt, yb + 0.24, fz + 1.0],
                    [xb, yb, fz + 1.0],
                ],
                [0.28, 0.95, 0.0],
            );
            emit_double(
                buffers,
                [
                    [xb, yb, fz + 1.0],
                    [xt, yb - 0.24, fz + 1.0],
                    [xt, yb - 0.24, fz],
                    [xb, yb, fz],
                ],
                [0.28, -0.95, 0.0],
            );
        }
    }
}

use crate::meshing::{greedy::FaceDirection, textures::VoxelTextureRegistry};

#[inline]
fn rot_vec3(v: [f32; 3], axis: u8, angle_rad: f32) -> [f32; 3] {
    let (s, c) = angle_rad.sin_cos();
    match axis {
        0 => [v[0], v[1] * c - v[2] * s, v[1] * s + v[2] * c],
        1 => [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c],
        _ => [v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2]],
    }
}

#[inline]
fn transform_mc_pt(
    fx: f32,
    fy: f32,
    fz: f32,
    p: [f32; 3],
    rot: Option<(f32, u8, [f32; 3])>,
) -> [f32; 3] {
    let r = if let Some((angle_deg, axis, origin)) = rot {
        let d = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
        let rd = rot_vec3(d, axis, angle_deg.to_radians());
        [origin[0] + rd[0], origin[1] + rd[1], origin[2] + rd[2]]
    } else {
        p
    };
    [fx + r[0] / 16.0, fy + r[1] / 16.0, fz + r[2] / 16.0]
}

#[inline]
fn transform_mc_normal(n: [f32; 3], rot: Option<(f32, u8, [f32; 3])>) -> [f32; 3] {
    if let Some((angle_deg, axis, _)) = rot {
        rot_vec3(n, axis, angle_deg.to_radians())
    } else {
        n
    }
}

/// Emits a double-sided zero-thickness plane in 0..16 texel coordinates.
fn push_crop_plane(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    from: [f32; 3],
    to: [f32; 3],
    rot: Option<(f32, u8, [f32; 3])>,
    uv: [f32; 4],
    layer: u16,
    fc: f32,
    tint: [f32; 4],
) {
    let dx = (to[0] - from[0]).abs();
    let dy = (to[1] - from[1]).abs();
    let dz = (to[2] - from[2]).abs();
    let (u0, v0, u1, v1) = (uv[0] / 16.0, uv[1] / 16.0, uv[2] / 16.0, uv[3] / 16.0);
    let (p0, p1, p2, p3, uv_fwd, uv_rev) = if dy <= dx && dy <= dz {
        // Horizontal (XZ) plane
        let y = (from[1] + to[1]) * 0.5;
        (
            [from[0], y, to[2]],
            [to[0], y, to[2]],
            [to[0], y, from[2]],
            [from[0], y, from[2]],
            [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
        )
    } else if dx <= dz {
        // Vertical (YZ) plane
        let x = (from[0] + to[0]) * 0.5;
        (
            [x, from[1], from[2]],
            [x, to[1], from[2]],
            [x, to[1], to[2]],
            [x, from[1], to[2]],
            [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
            [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
        )
    } else {
        // Vertical (XY) plane
        let z = (from[2] + to[2]) * 0.5;
        (
            [from[0], from[1], z],
            [from[0], to[1], z],
            [to[0], to[1], z],
            [to[0], from[1], z],
            [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
            [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
        )
    };
    let q0 = transform_mc_pt(fx, fy, fz, p0, rot);
    let q1 = transform_mc_pt(fx, fy, fz, p1, rot);
    let q2 = transform_mc_pt(fx, fy, fz, p2, rot);
    let q3 = transform_mc_pt(fx, fy, fz, p3, rot);
    let n_up = [0.0, 1.0, 0.0];
    let flora_tint = [tint[0], tint[1], tint[2], 5.0];
    push_quad_face_uvs(
        buffers,
        [q0, q1, q2, q3],
        n_up,
        layer,
        fc,
        flora_tint,
        uv_fwd,
    );
    push_quad_face_uvs(
        buffers,
        [q3, q2, q1, q0],
        n_up,
        layer,
        fc,
        flora_tint,
        uv_rev,
    );
}

/// Emits a rigid 3D box (fruit, bulb, mound, cabbage head) in 0..16 texel coordinates.
fn push_crop_box(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    from: [f32; 3],
    to: [f32; 3],
    rot: Option<(f32, u8, [f32; 3])>,
    uv_sides: [f32; 4],
    uv_top: [f32; 4],
    layer: u16,
    fc: f32,
    tint: [f32; 4],
) {
    let [x0, y0, z0] = from;
    let [x1, y1, z1] = to;
    let rigid_tint = [tint[0], tint[1], tint[2], 1.0];
    let su = [
        [uv_sides[0] / 16.0, uv_sides[3] / 16.0],
        [uv_sides[0] / 16.0, uv_sides[1] / 16.0],
        [uv_sides[2] / 16.0, uv_sides[1] / 16.0],
        [uv_sides[2] / 16.0, uv_sides[3] / 16.0],
    ];
    let tu = [
        [uv_top[0] / 16.0, uv_top[3] / 16.0],
        [uv_top[2] / 16.0, uv_top[3] / 16.0],
        [uv_top[2] / 16.0, uv_top[1] / 16.0],
        [uv_top[0] / 16.0, uv_top[1] / 16.0],
    ];
    let pt = |x, y, z| transform_mc_pt(fx, fy, fz, [x, y, z], rot);
    let nm = |n| transform_mc_normal(n, rot);

    // +Y (Top)
    push_quad_face_uvs(
        buffers,
        [
            pt(x0, y1, z1),
            pt(x1, y1, z1),
            pt(x1, y1, z0),
            pt(x0, y1, z0),
        ],
        nm([0.0, 1.0, 0.0]),
        layer,
        fc,
        rigid_tint,
        tu,
    );
    // -Y (Bottom)
    push_quad_face_uvs(
        buffers,
        [
            pt(x0, y0, z0),
            pt(x1, y0, z0),
            pt(x1, y0, z1),
            pt(x0, y0, z1),
        ],
        nm([0.0, -1.0, 0.0]),
        layer,
        fc,
        rigid_tint,
        tu,
    );
    // +X (East)
    push_quad_face_uvs(
        buffers,
        [
            pt(x1, y0, z0),
            pt(x1, y1, z0),
            pt(x1, y1, z1),
            pt(x1, y0, z1),
        ],
        nm([1.0, 0.0, 0.0]),
        layer,
        fc,
        rigid_tint,
        su,
    );
    // -X (West)
    push_quad_face_uvs(
        buffers,
        [
            pt(x0, y0, z1),
            pt(x0, y1, z1),
            pt(x0, y1, z0),
            pt(x0, y0, z0),
        ],
        nm([-1.0, 0.0, 0.0]),
        layer,
        fc,
        rigid_tint,
        su,
    );
    // +Z (South)
    push_quad_face_uvs(
        buffers,
        [
            pt(x1, y0, z1),
            pt(x1, y1, z1),
            pt(x0, y1, z1),
            pt(x0, y0, z1),
        ],
        nm([0.0, 0.0, 1.0]),
        layer,
        fc,
        rigid_tint,
        su,
    );
    // -Z (North)
    push_quad_face_uvs(
        buffers,
        [
            pt(x0, y0, z0),
            pt(x0, y1, z0),
            pt(x1, y1, z0),
            pt(x1, y0, z0),
        ],
        nm([0.0, 0.0, -1.0]),
        layer,
        fc,
        rigid_tint,
        su,
    );
}

/// Emits `#`-grid crop planes at x=4, x=12, z=4, z=12.
#[allow(clippy::too_many_arguments)]
fn push_crop_hash_grid(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    y_min: f32,
    y_max: f32,
    xz_min: f32,
    xz_max: f32,
    layer: u16,
    fc: f32,
    tint: [f32; 4],
) {
    let uv = [0.0, 0.0, 16.0, 16.0];
    push_crop_plane(
        buffers,
        fx,
        fy,
        fz,
        [4.0, y_min, xz_min],
        [4.0, y_max, xz_max],
        None,
        uv,
        layer,
        fc,
        tint,
    );
    push_crop_plane(
        buffers,
        fx,
        fy,
        fz,
        [12.0, y_min, xz_min],
        [12.0, y_max, xz_max],
        None,
        uv,
        layer,
        fc,
        tint,
    );
    push_crop_plane(
        buffers,
        fx,
        fy,
        fz,
        [xz_min, y_min, 4.0],
        [xz_max, y_max, 4.0],
        None,
        uv,
        layer,
        fc,
        tint,
    );
    push_crop_plane(
        buffers,
        fx,
        fy,
        fz,
        [xz_min, y_min, 12.0],
        [xz_max, y_max, 12.0],
        None,
        uv,
        layer,
        fc,
        tint,
    );
}

/// Emits the two tilted base leaves shared by stems and tomato vines.
fn push_stem_bottom_leaves(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    layer: u16,
    fc: f32,
    tint: [f32; 4],
) {
    push_crop_plane(
        buffers,
        fx,
        fy,
        fz,
        [8.0, 0.2, 0.0],
        [20.0, 0.2, 16.0],
        Some((22.5, 2, [8.0, 0.2, 8.0])),
        [0.0, 1.0, 16.0, 16.0],
        layer,
        fc,
        tint,
    );
    push_crop_plane(
        buffers,
        fx,
        fy,
        fz,
        [-4.0, 0.2, 0.0],
        [8.0, 0.2, 16.0],
        Some((-22.5, 2, [8.0, 0.2, 8.0])),
        [0.0, 1.0, 16.0, 16.0],
        layer,
        fc,
        tint,
    );
}

/// Emits tilted base leaves for attached pumpkin/melon stems matching `stem_fruit.json`.
pub fn mesh_attached_stem_leaves(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    voxel: Voxel,
    textures: &VoxelTextureRegistry,
    tint: [f32; 4],
) {
    let leaf_info = if voxel == Voxel::CropMelonStemAttached {
        textures.watermelon_stem_bottom
    } else {
        textures.pumpkin_stem_bottom
    };
    if let Some(info) = leaf_info {
        push_stem_bottom_leaves(
            buffers,
            fx,
            fy,
            fz,
            info.start_layer,
            info.frame_count.max(1) as f32,
            tint,
        );
    }
}

/// Meshes a connected, tapered 3D tree branch extending horizontally outward from a trunk face.
/// Orientation: 0 = attached North (-Z, extends +Z), 1 = South (+Z, extends -Z),
/// Orientations:
/// 0 = North (-Z, extends +Z), 1 = South (+Z, extends -Z),
/// 2 = West (-X, extends +X), 3 = East (+X, extends -X),
/// 4 = Floor (-Y, extends +Y), 5 = Ceiling (+Y, extends -Y).
/// `dist_to_tip`: `0` = thin twig tip with forked leaf/twig cards, `1` = middle, `2+` = thick base.
#[allow(clippy::too_many_arguments)]
pub fn mesh_tree_branch(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    dist_to_tip: u8,
    connect_mask: u8,
    bark_layer: u16,
    layer: u16,
    fc: f32,
    tint: [f32; 4],
) {
    let origin = [8.0, 8.0, 8.0];
    let rot_for_orient = |o: u8| -> Option<(f32, u8, [f32; 3])> {
        match o % 6 {
            0 => Some((0.0, 1, origin)),   // extends +Z (attached to -Z North)
            1 => Some((180.0, 1, origin)), // extends -Z (attached to +Z South)
            2 => Some((90.0, 1, origin)),  // extends +X (attached to -X West)
            3 => Some((-90.0, 1, origin)), // extends -X (attached to +X East)
            4 => Some((-90.0, 0, origin)), // extends +Y (attached to -Y Floor)
            _ => Some((90.0, 0, origin)),  // extends -Y (attached to +Y Ceiling)
        }
    };
    let beam_rot = rot_for_orient(orientation % 6);
    let rigid_box = [tint[0], tint[1], tint[2], 1.0];

    // Tapered full-length beam so consecutive branches connect seamlessly end-to-end.
    // Side faces use 1:1 pixel bark UVs (U across beam thickness, V along beam length) so
    // bark grain runs cleanly along the branch with zero stretching.
    let (half, z_end) = match dist_to_tip {
        0 => (1.0f32, 11.0f32),
        1 => (1.5f32, 16.0f32),
        _ => (2.0f32, 16.0f32),
    };
    let push_branch_box = |buffers: &mut MeshBuffers,
                           from: [f32; 3],
                           to: [f32; 3],
                           rot: Option<(f32, u8, [f32; 3])>| {
        let [x0, y0, z0] = from;
        let [x1, y1, z1] = to;
        let u0 = x0 / 16.0;
        let u1 = x1 / 16.0;
        let yu0 = y0 / 16.0;
        let yu1 = y1 / 16.0;
        let v0 = z0 / 16.0;
        let v1 = z1 / 16.0;
        let cap_uv = [[u0, yu1], [u1, yu1], [u1, yu0], [u0, yu0]];
        let top_bot_uv = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        let side_x_uv = [[yu0, v0], [yu1, v0], [yu1, v1], [yu0, v1]];
        let pt = |x, y, z| transform_mc_pt(fx, fy, fz, [x, y, z], rot);
        let nm = |n| transform_mc_normal(n, rot);

        // +Y (top along Z)
        push_quad_face_uvs(
            buffers,
            [
                pt(x0, y1, z0),
                pt(x0, y1, z1),
                pt(x1, y1, z1),
                pt(x1, y1, z0),
            ],
            nm([0.0, 1.0, 0.0]),
            bark_layer,
            fc,
            rigid_box,
            top_bot_uv,
        );
        // -Y (bottom along Z)
        push_quad_face_uvs(
            buffers,
            [
                pt(x0, y0, z1),
                pt(x0, y0, z0),
                pt(x1, y0, z0),
                pt(x1, y0, z1),
            ],
            nm([0.0, -1.0, 0.0]),
            bark_layer,
            fc,
            rigid_box,
            top_bot_uv,
        );
        // +X (east along Z)
        push_quad_face_uvs(
            buffers,
            [
                pt(x1, y0, z0),
                pt(x1, y1, z0),
                pt(x1, y1, z1),
                pt(x1, y0, z1),
            ],
            nm([1.0, 0.0, 0.0]),
            bark_layer,
            fc,
            rigid_box,
            side_x_uv,
        );
        // -X (west along Z)
        push_quad_face_uvs(
            buffers,
            [
                pt(x0, y0, z1),
                pt(x0, y1, z1),
                pt(x0, y1, z0),
                pt(x0, y0, z0),
            ],
            nm([-1.0, 0.0, 0.0]),
            bark_layer,
            fc,
            rigid_box,
            side_x_uv,
        );
        // +Z (tip cap)
        push_quad_face_uvs(
            buffers,
            [
                pt(x1, y0, z1),
                pt(x1, y1, z1),
                pt(x0, y1, z1),
                pt(x0, y0, z1),
            ],
            nm([0.0, 0.0, 1.0]),
            bark_layer,
            fc,
            rigid_box,
            cap_uv,
        );
        // -Z (base cap)
        push_quad_face_uvs(
            buffers,
            [
                pt(x0, y0, z0),
                pt(x0, y1, z0),
                pt(x1, y1, z0),
                pt(x1, y0, z0),
            ],
            nm([0.0, 0.0, -1.0]),
            bark_layer,
            fc,
            rigid_box,
            cap_uv,
        );
    };

    push_branch_box(
        buffers,
        [8.0 - half, 8.0 - half, 0.0],
        [8.0 + half, 8.0 + half, z_end],
        beam_rot,
    );

    // Emit connecting arms for every perpendicular neighbor branch so L/T/cross joints fuse seamlessly
    for d in 0..6u8 {
        if (connect_mask & (1 << d)) != 0 {
            push_branch_box(
                buffers,
                [8.0 - half, 8.0 - half, 8.0 - half],
                [8.0 + half, 8.0 + half, 16.0],
                rot_for_orient(d),
            );
        }
    }

    // Side twig cards on tip (full forked flare) and subtly on middle section
    if dist_to_tip <= 1 {
        let rigid_tint = [tint[0], tint[1], tint[2], 6.0];
        let uv = [0.0, 0.0, 16.0, 16.0];
        let (u0, v0, u1, v1) = (uv[0] / 16.0, uv[1] / 16.0, uv[2] / 16.0, uv[3] / 16.0);
        let uv_fwd = [[u0, v1], [u0, v0], [u1, v0], [u1, v1]];
        let uv_rev = [[u1, v1], [u1, v0], [u0, v0], [u0, v1]];
        let n_up = [0.0, 1.0, 0.0];
        let (y_span, z_start) = if dist_to_tip == 0 {
            (0.0, 0.0)
        } else {
            (2.5, 3.0)
        };
        let (b_angle, b_axis, _) = beam_rot.unwrap_or((0.0, 1, origin));
        let map_pt = |p: [f32; 3], tilt_deg: f32| -> [f32; 3] {
            let d0 = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
            let dt = rot_vec3(d0, 2, tilt_deg.to_radians());
            let db = rot_vec3(dt, b_axis, b_angle.to_radians());
            [
                fx + (origin[0] + db[0]) / 16.0,
                fy + (origin[1] + db[1]) / 16.0,
                fz + (origin[2] + db[2]) / 16.0,
            ]
        };
        for tilt in [28.0f32, -28.0f32] {
            let q0 = map_pt([8.0, y_span, z_start], tilt);
            let q1 = map_pt([8.0, 16.0 - y_span, z_start], tilt);
            let q2 = map_pt([8.0, 16.0 - y_span, 16.0], tilt);
            let q3 = map_pt([8.0, y_span, 16.0], tilt);
            push_quad_face_uvs(
                buffers,
                [q0, q1, q2, q3],
                n_up,
                layer,
                fc,
                rigid_tint,
                uv_fwd,
            );
            push_quad_face_uvs(
                buffers,
                [q3, q2, q1, q0],
                n_up,
                layer,
                fc,
                rigid_tint,
                uv_rev,
            );
        }
    }
}

/// Meshes 3D sugarcane with jointed stalks and upper leaf clusters:
/// 5 staggered `2x2` px vertical cane stalks + crossed upper leaf blades (`wild_sugar_cane_leaves*`).
#[allow(clippy::too_many_arguments)]
pub fn mesh_sugarcane_3d(
    buffers: &mut MeshBuffers,
    world_voxel: IVec3,
    fx: f32,
    fy: f32,
    fz: f32,
    is_tip: bool,
    show_leaves: bool,
    stalk_layer: u16,
    leaf_info: Option<crate::meshing::textures::FaceTextureInfo>,
    fc: f32,
    tint: [f32; 4],
) {
    let white = [tint[0], tint[1], tint[2], 1.0];
    // 5 staggered 2x2 stalks for full sugarcane volume
    let stalks: [([f32; 2], f32, [f32; 4]); 5] = [
        ([10.0, 13.0], 16.0, [9.0, 0.0, 11.0, 16.0]),
        (
            [12.0, 7.0],
            if is_tip { 13.0 } else { 16.0 },
            [13.0, 0.0, 15.0, 16.0],
        ),
        (
            [2.0, 4.0],
            if is_tip { 14.0 } else { 16.0 },
            [9.0, 0.0, 11.0, 16.0],
        ),
        (
            [8.0, 2.0],
            if is_tip { 15.0 } else { 16.0 },
            [1.0, 0.0, 3.0, 16.0],
        ),
        (
            [3.0, 11.0],
            if is_tip { 13.0 } else { 16.0 },
            [1.0, 0.0, 3.0, 16.0],
        ),
    ];
    for ([sx, sz], h, uv_s) in stalks {
        push_crop_box(
            buffers,
            fx,
            fy,
            fz,
            [sx, 0.0, sz],
            [sx + 2.0, h, sz + 2.0],
            None,
            uv_s,
            [1.0, 0.0, 3.0, 2.0],
            stalk_layer,
            fc,
            white,
        );
    }

    if show_leaves && let Some(info) = leaf_info {
        let mut h = (world_voxel.x as u32).wrapping_mul(0x85EB_CA6B);
        h ^= (world_voxel.y as u32).wrapping_mul(0xC2B2_AE35);
        h ^= (world_voxel.z as u32).wrapping_mul(0x27D4_EB2D);
        h ^= h >> 16;
        let leaf_layer = info.start_layer + (h % info.variant_count.max(1) as u32) as u16;
        let leaf_tint = [tint[0], tint[1], tint[2], 6.0];
        let uv_full = [0.0, 0.0, 16.0, 16.0];

        // Crossed 3D leaf clusters (`±22.5°` / `±45°`)
        let clusters: &[([f32; 2], f32, f32)] = if is_tip {
            &[
                ([11.0, 14.0], 8.0, 0.0),
                ([13.0, 8.0], 5.0, 22.5),
                ([3.0, 5.0], 6.0, 45.0),
                ([9.0, 3.0], 7.0, -22.5),
                ([4.0, 12.0], 5.0, -45.0),
            ]
        } else {
            &[
                ([11.0, 14.0], 2.0, 22.5),
                ([3.0, 5.0], 1.0, -22.5),
                ([9.0, 3.0], 4.0, 45.0),
            ]
        };
        for &([cx, cz], y0, angle) in clusters {
            let orig = [cx, y0 + 8.0, cz];
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [cx - 8.0, y0, cz],
                [cx + 8.0, y0 + 16.0, cz],
                Some((angle, 1, orig)),
                uv_full,
                leaf_layer,
                1.0,
                leaf_tint,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [cx, y0, cz - 8.0],
                [cx, y0 + 16.0, cz + 8.0],
                Some((angle, 1, orig)),
                uv_full,
                leaf_layer,
                1.0,
                leaf_tint,
            );
        }
    }
}

/// Meshes 3D hanging tree fruits (apple, lemon, orange) beneath leaves.
#[allow(clippy::too_many_arguments)]
pub fn mesh_hanging_tree_fruit(
    buffers: &mut MeshBuffers,
    voxel: Voxel,
    fx: f32,
    fy: f32,
    fz: f32,
    layer: u16,
    fc: f32,
    tint: [f32; 4],
) {
    let white = [tint[0], tint[1], tint[2], 1.0];
    let rigid_stem = [tint[0], tint[1], tint[2], 6.0];
    match voxel {
        Voxel::CropHangingAppleStage1 => {
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [6.5, 13.0, 6.5],
                [9.5, 16.0, 9.5],
                None,
                [4.0, 0.0, 5.5, 1.5],
                [4.0, 3.0, 5.5, 4.5],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 12.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((45.0, 1, [8.0, 14.0, 8.0])),
                [5.5, 0.0, 6.5, 2.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 12.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [5.5, 0.0, 6.5, 2.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        Voxel::CropHangingAppleStage2 => {
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [5.5, 10.0, 5.5],
                [10.5, 15.0, 10.5],
                None,
                [0.0, 2.5, 2.5, 5.0],
                [0.0, 5.0, 2.5, 7.5],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((45.0, 1, [8.0, 14.0, 8.0])),
                [2.5, 4.0, 3.5, 5.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [2.5, 4.0, 3.5, 5.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        Voxel::CropHangingAppleStage3 => {
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [5.0, 8.0, 5.0],
                [11.0, 14.0, 11.0],
                None,
                [6.5, 0.0, 9.5, 3.0],
                [6.5, 3.0, 9.5, 6.0],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.0, 8.0],
                [9.0, 16.0, 8.0],
                Some((45.0, 1, [8.0, 14.0, 8.0])),
                [2.5, 4.0, 3.5, 5.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.0, 8.0],
                [9.0, 16.0, 8.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [2.5, 4.0, 3.5, 5.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        Voxel::CropHangingLemonStage1 => {
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [6.5, 13.0, 6.5],
                [9.5, 16.0, 9.5],
                None,
                [8.0, 0.0, 10.5, 3.0],
                [8.0, 3.0, 10.5, 5.5],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.0, 8.0],
                [9.0, 16.0, 8.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        Voxel::CropHangingLemonStage2 => {
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [6.0, 10.0, 6.0],
                [10.0, 15.0, 10.0],
                None,
                [8.0, 0.0, 10.5, 3.0],
                [8.0, 3.0, 10.5, 5.5],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.0, 8.0],
                [9.0, 16.0, 8.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        Voxel::CropHangingLemonStage3 => {
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [5.5, 8.0, 5.5],
                [10.5, 14.0, 10.5],
                None,
                [8.0, 0.0, 10.5, 3.0],
                [8.0, 3.0, 10.5, 5.5],
                layer,
                fc,
                white,
            );
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 7.0, 7.0],
                [9.0, 15.0, 9.0],
                None,
                [7.0, 2.5, 8.0, 3.5],
                [7.0, 2.0, 8.0, 3.0],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.0, 8.0],
                [9.0, 16.0, 8.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        Voxel::CropHangingOrangeStage1 => {
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [6.5, 13.0, 6.5],
                [9.5, 16.0, 9.5],
                None,
                [8.0, 0.0, 11.0, 3.0],
                [8.0, 3.0, 11.0, 6.0],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.0, 8.0],
                [9.0, 16.0, 8.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        Voxel::CropHangingOrangeStage2 => {
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [5.5, 10.0, 5.5],
                [10.5, 15.0, 10.5],
                None,
                [8.0, 0.0, 11.0, 3.0],
                [8.0, 3.0, 11.0, 6.0],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.0, 8.0],
                [9.0, 16.0, 8.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        Voxel::CropHangingPearStage1 => {
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [6.5, 13.0, 6.5],
                [9.5, 16.0, 9.5],
                None,
                [8.0, 0.0, 10.5, 3.0],
                [8.0, 3.0, 10.5, 5.5],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.0, 8.0],
                [9.0, 16.0, 8.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        Voxel::CropHangingPearStage2 => {
            // Medium pear: rounded lower belly + tapered upper neck
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [6.0, 10.0, 6.0],
                [10.0, 14.5, 10.0],
                None,
                [8.0, 0.0, 10.5, 3.0],
                [8.0, 3.0, 10.5, 5.5],
                layer,
                fc,
                white,
            );
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [6.75, 14.0, 6.75],
                [9.25, 15.5, 9.25],
                None,
                [8.0, 0.0, 10.5, 2.0],
                [8.0, 3.0, 10.5, 5.5],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.5, 8.0],
                [9.0, 16.0, 8.0],
                Some((-45.0, 1, [8.0, 14.5, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.5, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.5, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        Voxel::CropHangingPearStage3 => {
            // Full pear: wide lower belly + narrower neck + crossed stem
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [5.5, 8.0, 5.5],
                [10.5, 12.5, 10.5],
                None,
                [8.0, 0.0, 10.5, 3.0],
                [8.0, 3.0, 10.5, 5.5],
                layer,
                fc,
                white,
            );
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [6.5, 12.5, 6.5],
                [9.5, 14.5, 9.5],
                None,
                [8.0, 0.0, 10.5, 2.0],
                [8.0, 3.0, 10.5, 5.5],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.5, 8.0],
                [9.0, 16.0, 8.0],
                Some((-45.0, 1, [8.0, 14.5, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.5, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.5, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
        }
        _ => {
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [5.0, 8.0, 5.0],
                [11.0, 14.0, 11.0],
                None,
                [8.0, 0.0, 11.0, 3.0],
                [8.0, 3.0, 11.0, 6.0],
                layer,
                fc,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 14.0, 8.0],
                [9.0, 16.0, 8.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 14.0, 7.0],
                [8.0, 16.0, 9.0],
                Some((-45.0, 1, [8.0, 14.0, 8.0])),
                [0.0, 3.0, 1.0, 4.0],
                layer,
                fc,
                rigid_stem,
            );
        }
    }
}

/// Emits 3D crop and wild crop geometry.
/// Returns `true` if `voxel` was handled as a 3D crop.
#[allow(clippy::too_many_arguments)]
pub fn mesh_3d_crop(
    buffers: &mut MeshBuffers,
    voxel: Voxel,
    world_voxel: IVec3,
    fx: f32,
    fy: f32,
    fz: f32,
    _orientation: u8,
    side_layer: u16,
    frame_count: f32,
    side_tint: [f32; 4],
    textures: &VoxelTextureRegistry,
) -> bool {
    let white = [1.0, 1.0, 1.0, 1.0];
    let tex_layer = |v: Voxel| -> u16 {
        textures
            .get_face_texture_info(v, world_voxel, FaceDirection::PositiveX)
            .0
    };

    match voxel {
        // --- Carrots ---
        Voxel::CropCarrotsStage0 | Voxel::CropCarrotsStage1 | Voxel::CropCarrotsStage2 => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                0.0,
                16.0,
                0.0,
                16.0,
                side_layer,
                frame_count,
                side_tint,
            );
            true
        }
        Voxel::CropCarrotsStage3 => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                1.0,
                15.0,
                0.0,
                16.0,
                side_layer,
                frame_count,
                side_tint,
            );
            const POS: [[f32; 2]; 8] = [
                [6.5, 11.5],
                [2.5, 2.5],
                [11.5, 7.5],
                [2.5, 6.5],
                [2.5, 11.5],
                [11.5, 2.5],
                [11.5, 11.5],
                [7.5, 2.5],
            ];
            let uv = [7.0, 14.0, 9.0, 16.0];
            for [px, pz] in POS {
                push_crop_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    [px, 0.0, pz],
                    [px + 2.0, 2.0, pz + 2.0],
                    None,
                    uv,
                    uv,
                    side_layer,
                    frame_count,
                    white,
                );
            }
            true
        }

        // --- Beetroots ---
        Voxel::CropBeetrootsStage0 | Voxel::CropBeetrootsStage1 | Voxel::CropBeetrootsStage2 => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                0.0,
                16.0,
                0.0,
                16.0,
                side_layer,
                frame_count,
                side_tint,
            );
            true
        }
        Voxel::CropBeetrootsStage3 => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                1.0,
                15.0,
                0.0,
                16.0,
                side_layer,
                frame_count,
                side_tint,
            );
            let base = tex_layer(Voxel::CropBeetrootsBase);
            const POS: [[f32; 2]; 8] = [
                [6.5, 10.5],
                [2.5, 2.0],
                [10.5, 6.5],
                [2.5, 6.5],
                [2.0, 10.5],
                [11.0, 2.5],
                [10.5, 11.0],
                [6.5, 2.5],
            ];
            for [px, pz] in POS {
                push_crop_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    [px, 0.0, pz],
                    [px + 3.0, 2.0, pz + 3.0],
                    None,
                    [3.0, 14.0, 6.0, 16.0],
                    [2.0, 10.0, 5.0, 13.0],
                    base,
                    1.0,
                    white,
                );
            }
            true
        }

        // --- Potatoes ---
        Voxel::CropPotatoesStage0 | Voxel::CropPotatoesStage1 | Voxel::CropPotatoesStage2 => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                0.0,
                16.0,
                0.0,
                16.0,
                side_layer,
                frame_count,
                side_tint,
            );
            true
        }
        Voxel::CropPotatoesStage3 => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                1.0,
                14.0,
                0.0,
                16.0,
                side_layer,
                frame_count,
                side_tint,
            );
            let uv_full = [0.0, 0.0, 16.0, 16.0];
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 0.0, 0.0],
                [8.0, 13.0, 16.0],
                Some((-45.0, 1, [8.0, 6.5, 8.0])),
                uv_full,
                side_layer,
                frame_count,
                side_tint,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 0.0, 0.0],
                [8.0, 13.0, 16.0],
                Some((45.0, 1, [8.0, 6.5, 8.0])),
                uv_full,
                side_layer,
                frame_count,
                side_tint,
            );
            let base = tex_layer(Voxel::CropPotatoesBase);
            const MOUNDS: [[[f32; 3]; 2]; 4] = [
                [[1.5, 0.0, 5.5], [5.5, 2.0, 10.5]],
                [[5.5, 0.0, 10.5], [10.5, 2.0, 14.5]],
                [[5.5, 0.0, 1.5], [10.5, 2.0, 5.5]],
                [[10.5, 0.0, 5.5], [14.5, 2.0, 10.5]],
            ];
            for [f, t] in MOUNDS {
                push_crop_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    f,
                    t,
                    None,
                    [2.0, 14.0, 7.0, 16.0],
                    [2.0, 9.0, 7.0, 13.0],
                    base,
                    1.0,
                    white,
                );
            }
            true
        }

        // --- Wheat ---
        Voxel::CropWheatStage0 | Voxel::CropWheatStage1 | Voxel::CropWheatStage2 => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                0.0,
                16.0,
                0.0,
                16.0,
                side_layer,
                frame_count,
                side_tint,
            );
            true
        }
        Voxel::CropWheatStage3 => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                0.0,
                19.0,
                -2.0,
                18.0,
                side_layer,
                frame_count,
                side_tint,
            );
            true
        }

        // --- Onions ---
        Voxel::CropOnionsStage0 | Voxel::CropOnionsStage1 | Voxel::CropOnionsStage2 => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                0.0,
                16.0,
                0.0,
                16.0,
                side_layer,
                frame_count,
                side_tint,
            );
            true
        }
        Voxel::CropOnionsStage3 => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                0.5,
                15.0,
                0.0,
                16.0,
                side_layer,
                frame_count,
                side_tint,
            );
            let base = tex_layer(Voxel::CropOnionBase);
            const BULBS: [[f32; 2]; 4] = [[9.5, 2.5], [2.5, 2.5], [2.5, 9.5], [9.5, 9.5]];
            for [px, pz] in BULBS {
                push_crop_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    [px, 0.0, pz],
                    [px + 4.0, 2.0, pz + 4.0],
                    None,
                    [10.0, 9.0, 14.0, 11.0],
                    [5.0, 7.0, 9.0, 11.0],
                    base,
                    1.0,
                    white,
                );
            }
            true
        }

        // --- Cabbages (3-stage + sprout) ---
        Voxel::CropCabbagesStage0 => {
            let leafs = tex_layer(Voxel::CropCabbageBaseLeafs);
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 0.0, 6.5],
                [8.0, 3.5, 9.5],
                Some((45.0, 1, [8.0, 1.5, 8.0])),
                [13.0, 12.0, 15.0, 16.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [6.5, 0.0, 8.0],
                [9.5, 3.5, 8.0],
                Some((45.0, 1, [8.0, 1.5, 8.0])),
                [13.0, 12.0, 15.0, 16.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.5, 0.5, 6.0],
                [10.5, 0.5, 9.0],
                Some((22.5, 2, [7.5, 0.5, 7.5])),
                [13.0, 13.0, 16.0, 16.0],
                leafs,
                1.0,
                white,
            );
            true
        }
        Voxel::CropCabbagesStage1 => {
            let leafs = tex_layer(Voxel::CropCabbageBaseLeafs);
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 0.0, 6.0],
                [8.0, 4.0, 10.0],
                Some((45.0, 1, [8.0, 2.0, 8.0])),
                [13.0, 12.0, 15.0, 16.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [6.0, 0.0, 8.0],
                [10.0, 4.0, 8.0],
                Some((45.0, 1, [8.0, 2.0, 8.0])),
                [13.0, 12.0, 15.0, 16.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [5.0, 0.6, 8.5],
                [11.0, 0.6, 12.5],
                Some((-22.5, 0, [8.0, 0.6, 8.5])),
                [0.0, 7.0, 10.0, 10.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [5.0, 0.6, 3.5],
                [11.0, 0.6, 7.5],
                Some((22.5, 0, [8.0, 0.6, 7.5])),
                [0.0, 13.0, 10.0, 16.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.5, 0.6, 5.0],
                [12.5, 0.6, 11.0],
                Some((22.5, 2, [8.5, 0.6, 8.0])),
                [0.0, 10.0, 10.0, 13.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [3.5, 0.6, 5.0],
                [7.5, 0.6, 11.0],
                Some((-22.5, 2, [7.5, 0.6, 8.0])),
                [0.0, 4.0, 10.0, 7.0],
                leafs,
                1.0,
                white,
            );
            true
        }
        Voxel::CropCabbagesStage2 => {
            let leafs = tex_layer(Voxel::CropCabbageBaseLeafs);
            let head = tex_layer(Voxel::CropCabbage);
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [6.0, 0.0, 6.0],
                [10.0, 4.0, 10.0],
                None,
                [1.0, 4.0, 5.0, 8.0],
                [7.0, 11.0, 11.0, 15.0],
                head,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [3.0, 0.6, 9.5],
                [13.0, 0.6, 12.5],
                Some((-22.5, 0, [8.0, 0.6, 9.5])),
                [0.0, 7.0, 10.0, 10.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [3.0, 0.6, 3.5],
                [13.0, 0.6, 6.5],
                Some((22.5, 0, [8.0, 0.6, 6.5])),
                [0.0, 13.0, 10.0, 16.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [9.5, 0.6, 3.0],
                [12.5, 0.6, 13.0],
                Some((22.5, 2, [9.5, 0.6, 8.0])),
                [0.0, 10.0, 10.0, 13.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [3.5, 0.6, 3.0],
                [6.5, 0.6, 13.0],
                Some((-22.5, 2, [6.5, 0.6, 8.0])),
                [0.0, 4.0, 10.0, 7.0],
                leafs,
                1.0,
                white,
            );
            true
        }
        Voxel::CropCabbagesStage3 => {
            let leafs = tex_layer(Voxel::CropCabbageBaseLeafs);
            let head = tex_layer(Voxel::CropCabbageBase);
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [4.0, 0.0, 4.0],
                [12.0, 7.0, 12.0],
                None,
                [0.0, 9.0, 8.0, 16.0],
                [0.0, 1.0, 8.0, 9.0],
                head,
                1.0,
                white,
            );
            // Outer tilted rosette ring
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [3.0, 0.5, 11.5],
                [13.0, 0.5, 14.5],
                Some((-22.5, 0, [8.0, 0.5, 11.5])),
                [0.0, 7.0, 10.0, 10.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [3.0, 0.5, 1.5],
                [13.0, 0.5, 4.5],
                Some((22.5, 0, [8.0, 0.5, 4.5])),
                [0.0, 13.0, 10.0, 16.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [11.5, 0.5, 3.0],
                [14.5, 0.5, 13.0],
                Some((22.5, 2, [11.5, 0.5, 8.0])),
                [0.0, 10.0, 10.0, 13.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [1.5, 0.5, 3.0],
                [4.5, 0.5, 13.0],
                Some((-22.5, 2, [4.5, 0.5, 8.0])),
                [0.0, 4.0, 10.0, 7.0],
                leafs,
                1.0,
                white,
            );
            // Inner cupping leaves
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [5.0, 0.5, 11.6],
                [11.0, 3.5, 11.6],
                Some((22.5, 0, [8.0, 0.5, 11.6])),
                [13.0, 10.0, 16.0, 16.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [5.0, 0.5, 4.4],
                [11.0, 3.5, 4.4],
                Some((-22.5, 0, [8.0, 0.5, 4.4])),
                [13.0, 10.0, 16.0, 16.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [11.6, 0.5, 5.0],
                [11.6, 3.5, 11.0],
                Some((-22.5, 2, [11.6, 0.5, 8.0])),
                [10.0, 10.0, 13.0, 16.0],
                leafs,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [4.4, 0.5, 5.0],
                [4.4, 3.5, 11.0],
                Some((22.5, 2, [4.4, 0.5, 8.0])),
                [10.0, 10.0, 13.0, 16.0],
                leafs,
                1.0,
                white,
            );
            true
        }

        // --- Budding Tomatoes ---
        Voxel::CropBuddingTomatoesStage0 => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            true
        }
        Voxel::CropBuddingTomatoesStage1
        | Voxel::CropBuddingTomatoesStage2
        | Voxel::CropBuddingTomatoesStage3 => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            if let Some(leaf) = textures.watermelon_stem_bottom {
                push_stem_bottom_leaves(
                    buffers,
                    fx,
                    fy,
                    fz,
                    leaf.start_layer,
                    leaf.frame_count.max(1) as f32,
                    side_tint,
                );
            }
            true
        }

        // --- Tomatoes ---
        Voxel::CropTomatoesStage0 => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            if let Some(leaf) = textures.watermelon_stem_bottom {
                push_stem_bottom_leaves(
                    buffers,
                    fx,
                    fy,
                    fz,
                    leaf.start_layer,
                    leaf.frame_count.max(1) as f32,
                    side_tint,
                );
            }
            true
        }
        Voxel::CropTomatoesStage1 | Voxel::CropTomatoesStage2 | Voxel::CropTomatoesStage3 => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            if let Some(leaf) = textures.watermelon_stem_bottom {
                push_stem_bottom_leaves(
                    buffers,
                    fx,
                    fy,
                    fz,
                    leaf.start_layer,
                    leaf.frame_count.max(1) as f32,
                    side_tint,
                );
            }
            let tomato = tex_layer(Voxel::CropTomatoBase);
            let count = match voxel {
                Voxel::CropTomatoesStage1 => 2,
                Voxel::CropTomatoesStage2 => 3,
                _ => 4,
            };
            const TOMATOES: [([f32; 3], [f32; 3], (f32, u8, [f32; 3])); 4] = [
                (
                    [6.25, 8.8, 8.5],
                    [9.25, 11.8, 11.5],
                    (22.5, 0, [7.75, 10.3, 10.0]),
                ),
                ([3.5, 4.3, 3.0], [6.5, 7.3, 6.0], (22.5, 2, [5.0, 5.8, 4.5])),
                (
                    [9.5, 7.9, 2.6],
                    [12.5, 10.9, 5.6],
                    (-22.5, 0, [11.0, 9.4, 4.1]),
                ),
                (
                    [11.0, 5.8, 9.5],
                    [14.0, 8.8, 12.5],
                    (-22.5, 2, [12.5, 7.3, 11.0]),
                ),
            ];
            for (f, t, rot) in TOMATOES.into_iter().take(count) {
                push_crop_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    f,
                    t,
                    Some(rot),
                    [13.0, 0.0, 16.0, 3.0],
                    [13.0, 3.0, 16.0, 6.0],
                    tomato,
                    1.0,
                    white,
                );
            }
            true
        }

        // --- Watermelon & Pumpkin Stems ---
        Voxel::CropMelonStemStage0 | Voxel::CropPumpkinStemStage0 => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            true
        }
        Voxel::CropMelonStemStage1 | Voxel::CropPumpkinStemStage1 => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            let leaf = if voxel == Voxel::CropMelonStemStage1 {
                textures.watermelon_stem_bottom
            } else {
                textures.pumpkin_stem_bottom
            };
            if let Some(info) = leaf {
                push_stem_bottom_leaves(
                    buffers,
                    fx,
                    fy,
                    fz,
                    info.start_layer,
                    info.frame_count.max(1) as f32,
                    side_tint,
                );
            }
            true
        }
        Voxel::CropMelonStemStage2 | Voxel::CropPumpkinStemStage2 => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            let is_melon = voxel == Voxel::CropMelonStemStage2;
            let (leaf, fruit) = if is_melon {
                (textures.watermelon_stem_bottom, textures.watermelon_growing)
            } else {
                (textures.pumpkin_stem_bottom, textures.pumpkin_growing)
            };
            if let Some(info) = leaf {
                push_stem_bottom_leaves(
                    buffers,
                    fx,
                    fy,
                    fz,
                    info.start_layer,
                    info.frame_count.max(1) as f32,
                    side_tint,
                );
            }
            if let Some(info) = fruit {
                push_crop_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    [5.0, 0.0, 0.5],
                    [11.0, 6.0, 6.5],
                    None,
                    [1.0, 10.0, 7.0, 16.0],
                    [1.0, 1.0, 7.0, 7.0],
                    info.start_layer,
                    info.frame_count.max(1) as f32,
                    white,
                );
            }
            true
        }

        // --- Rice & Wild Rice (fuller lush tufts) ---
        Voxel::CropRiceStage0
        | Voxel::CropRiceStage1
        | Voxel::CropRiceStage2
        | Voxel::CropRiceStage3
        | Voxel::CropRicePaniclesStage0
        | Voxel::CropRicePaniclesStage1
        | Voxel::CropRicePaniclesStage2
        | Voxel::CropRicePaniclesStage3
        | Voxel::CropRiceSupporting
        | Voxel::WildRiceBody
        | Voxel::WildRiceTip => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                0.0,
                16.0,
                0.0,
                16.0,
                side_layer,
                frame_count,
                side_tint,
            );
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            true
        }

        // --- Wild Crops ---
        Voxel::WildCabbages => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            let head = tex_layer(Voxel::WildCabbageBase);
            let leaf = tex_layer(Voxel::WildCabbageLeaf);
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [5.0, 0.0, 5.0],
                [11.0, 4.0, 11.0],
                None,
                [1.0, 14.0, 8.0, 16.0],
                [1.0, 6.0, 8.0, 13.0],
                head,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [2.0, 1.0, 0.5],
                [14.0, 1.0, 8.5],
                Some((22.5, 0, [8.0, 1.0, 8.0])),
                [0.0, 4.0, 16.0, 12.0],
                leaf,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [2.0, 1.0, 7.5],
                [14.0, 1.0, 15.5],
                Some((-22.5, 0, [8.0, 1.0, 8.0])),
                [0.0, 4.0, 16.0, 12.0],
                leaf,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [7.5, 1.0, 2.0],
                [15.5, 1.0, 14.0],
                Some((22.5, 2, [8.0, 1.0, 8.0])),
                [4.0, 0.0, 12.0, 16.0],
                leaf,
                1.0,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [0.5, 1.0, 2.0],
                [8.5, 1.0, 14.0],
                Some((-22.5, 2, [8.0, 1.0, 8.0])),
                [4.0, 0.0, 12.0, 16.0],
                leaf,
                1.0,
                white,
            );
            true
        }
        Voxel::WildPotatoes => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            let base = tex_layer(Voxel::WildPotatoBase);
            const POS: [[f32; 2]; 3] = [[6.0, 5.5], [2.5, 10.0], [10.0, 2.5]];
            for [px, pz] in POS {
                push_crop_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    [px, 0.0, pz],
                    [px + 4.0, 2.0, pz + 4.0],
                    None,
                    [9.0, 14.0, 13.0, 16.0],
                    [10.0, 8.0, 14.0, 13.0],
                    base,
                    1.0,
                    white,
                );
            }
            true
        }
        Voxel::WildOnions => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            let base = tex_layer(Voxel::WildOnionBase);
            const POS: [[f32; 2]; 3] = [[6.0, 6.0], [2.5, 10.0], [10.0, 3.0]];
            for [px, pz] in POS {
                push_crop_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    [px, 0.0, pz],
                    [px + 3.5, 2.0, pz + 3.5],
                    None,
                    [10.0, 10.0, 14.0, 12.0],
                    [5.0, 12.0, 9.0, 16.0],
                    base,
                    1.0,
                    white,
                );
            }
            true
        }
        Voxel::WildBeetroots => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            let base = tex_layer(Voxel::WildBeetrootsBase);
            const POS: [[f32; 2]; 3] = [[6.5, 6.5], [3.0, 10.5], [10.0, 3.0]];
            for [px, pz] in POS {
                push_crop_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    [px, 0.0, pz],
                    [px + 3.0, 2.0, pz + 3.0],
                    None,
                    [5.0, 14.0, 8.0, 16.0],
                    [2.0, 10.0, 5.0, 13.0],
                    base,
                    1.0,
                    white,
                );
            }
            true
        }
        Voxel::WildCarrots => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            push_crop_box(
                buffers,
                fx,
                fy,
                fz,
                [7.0, 0.0, 7.0],
                [9.0, 2.0, 9.0],
                None,
                [7.0, 14.0, 9.0, 16.0],
                [7.0, 14.0, 9.0, 16.0],
                side_layer,
                frame_count,
                white,
            );
            push_crop_plane(
                buffers,
                fx,
                fy,
                fz,
                [8.0, 0.0, 0.0],
                [8.0, 16.0, 16.0],
                None,
                [0.0, 0.0, 16.0, 16.0],
                side_layer,
                frame_count,
                side_tint,
            );
            true
        }
        Voxel::WildTomatoes => {
            mesh_cross_billboard(buffers, fx, fy, fz, side_layer, frame_count, side_tint);
            let tomato = tex_layer(Voxel::CropTomatoBase);
            const TOMATOES: [([f32; 3], [f32; 3], (f32, u8, [f32; 3])); 3] = [
                ([4.0, 5.0, 3.5], [7.0, 8.0, 6.5], (22.5, 2, [5.5, 6.5, 5.0])),
                (
                    [9.5, 7.0, 4.0],
                    [12.5, 10.0, 7.0],
                    (-22.5, 0, [11.0, 8.5, 5.5]),
                ),
                (
                    [7.0, 4.5, 10.0],
                    [10.0, 7.5, 13.0],
                    (22.5, 0, [8.5, 6.0, 11.5]),
                ),
            ];
            for (f, t, rot) in TOMATOES {
                push_crop_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    f,
                    t,
                    Some(rot),
                    [13.0, 0.0, 16.0, 3.0],
                    [13.0, 3.0, 16.0, 6.0],
                    tomato,
                    1.0,
                    white,
                );
            }
            true
        }
        Voxel::WildWheat => {
            push_crop_hash_grid(
                buffers,
                fx,
                fy,
                fz,
                0.0,
                17.0,
                -1.0,
                17.0,
                side_layer,
                frame_count,
                side_tint,
            );
            true
        }

        _ => false,
    }
}

const PX: f32 = 1.0 / 16.0;

#[inline]
fn rot_y_px(p: [f32; 3], rot: u8) -> [f32; 3] {
    match rot & 3 {
        0 => p,
        1 => [16.0 - p[2], p[1], p[0]],
        2 => [16.0 - p[0], p[1], 16.0 - p[2]],
        _ => [p[2], p[1], 16.0 - p[0]],
    }
}

#[inline]
fn rot_y_vec(n: [f32; 3], rot: u8) -> [f32; 3] {
    match rot & 3 {
        0 => n,
        1 => [-n[2], n[1], n[0]],
        2 => [-n[0], n[1], -n[2]],
        _ => [n[2], n[1], -n[0]],
    }
}

/// Pure SO(3) mapping from local floor space (support at y=0, outward normal +Y)
/// to any of the 6 attachment faces:
/// 0=Floor(+Y), 1=Ceiling(-Y), 2=North(-Z wall, +Z out), 3=South(+Z wall, -Z out),
/// 4=West(-X wall, +X out), 5=East(+X wall, -X out).
#[inline]
fn map_floor_to_face_px(p: [f32; 3], face: u8) -> [f32; 3] {
    let dx = p[0] - 8.0;
    let dy = p[1] - 8.0;
    let dz = p[2] - 8.0;
    let (rx, ry, rz) = match face & 7 {
        0 => (dx, dy, dz),
        1 => (dx, -dy, -dz),
        2 => (dx, -dz, dy),
        3 => (dx, dz, -dy),
        4 => (dy, dx, -dz),
        _ => (-dy, dx, dz),
    };
    [rx + 8.0, ry + 8.0, rz + 8.0]
}

#[inline]
fn map_floor_to_face_vec(n: [f32; 3], face: u8) -> [f32; 3] {
    match face & 7 {
        0 => n,
        1 => [n[0], -n[1], -n[2]],
        2 => [n[0], -n[2], n[1]],
        3 => [n[0], n[2], -n[1]],
        4 => [n[1], n[0], -n[2]],
        _ => [-n[1], n[0], n[2]],
    }
}

#[inline]
fn rot_around_axis_deg(p: [f32; 3], origin: [f32; 3], axis: u8, deg: f32) -> [f32; 3] {
    let (s, c) = deg.to_radians().sin_cos();
    let dx = p[0] - origin[0];
    let dy = p[1] - origin[1];
    let dz = p[2] - origin[2];
    let (rx, ry, rz) = match axis {
        0 => (dx, dy * c - dz * s, dy * s + dz * c),  // X
        1 => (dx * c + dz * s, dy, -dx * s + dz * c), // Y
        _ => (dx * c - dy * s, dx * s + dy * c, dz),  // Z
    };
    [origin[0] + rx, origin[1] + ry, origin[2] + rz]
}

#[inline]
fn rot_vec_around_axis_deg(n: [f32; 3], axis: u8, deg: f32) -> [f32; 3] {
    let (s, c) = deg.to_radians().sin_cos();
    match axis {
        0 => [n[0], n[1] * c - n[2] * s, n[1] * s + n[2] * c],
        1 => [n[0] * c + n[2] * s, n[1], -n[0] * s + n[2] * c],
        _ => [n[0] * c - n[1] * s, n[0] * s + n[1] * c, n[2]],
    }
}

#[inline]
fn uv_rect(uv: [f32; 4], scale: f32) -> [[f32; 2]; 4] {
    // [u0, v0, u1, v1] -> quad UVs matching bottom-left, bottom-right, top-right, top-left
    let u0 = uv[0] / scale;
    let v0 = uv[1] / scale;
    let u1 = uv[2] / scale;
    let v1 = uv[3] / scale;
    [[u0, v1], [u1, v1], [u1, v0], [u0, v0]]
}

#[allow(clippy::too_many_arguments)]
pub(super) fn push_uv_box_transformed(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    from: [f32; 3],
    to: [f32; 3],
    tex_scale: f32,
    uv_up: [f32; 4],
    uv_down: [f32; 4],
    uv_north: [f32; 4],
    uv_south: [f32; 4],
    uv_west: [f32; 4],
    uv_east: [f32; 4],
    layer: u16,
    frame_count: f32,
    tint: [f32; 4],
    xform_p: impl Fn([f32; 3]) -> [f32; 3],
    xform_n: impl Fn([f32; 3]) -> [f32; 3],
) {
    let [x0, y0, z0] = from;
    let [x1, y1, z1] = to;
    let world = |p: [f32; 3]| -> [f32; 3] {
        let t = xform_p(p);
        [fx + t[0] * PX, fy + t[1] * PX, fz + t[2] * PX]
    };
    let faces: [([[f32; 3]; 4], [f32; 3], [f32; 4]); 6] = [
        // Up (+Y)
        (
            [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
            [0.0, 1.0, 0.0],
            uv_up,
        ),
        // Down (-Y)
        (
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
            [0.0, -1.0, 0.0],
            uv_down,
        ),
        // North (-Z)
        (
            [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
            [0.0, 0.0, -1.0],
            uv_north,
        ),
        // South (+Z)
        (
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
            [0.0, 0.0, 1.0],
            uv_south,
        ),
        // West (-X)
        (
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
            [-1.0, 0.0, 0.0],
            uv_west,
        ),
        // East (+X)
        (
            [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
            [1.0, 0.0, 0.0],
            uv_east,
        ),
    ];
    for (pts, n, uv) in faces {
        push_quad_face_uvs(
            buffers,
            pts.map(world),
            xform_n(n),
            layer,
            frame_count,
            tint,
            uv_rect(uv, tex_scale),
        );
    }
}

/// Flat 6-face barnacles (1..4 quadrants per block).
/// `orientation`: bits 0..2 = face (0..5), bits 3..4 = count-1 (0..3), bits 5..6 = turn (0..3).
#[allow(clippy::too_many_arguments)]
pub fn mesh_barnacles(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
) {
    let face = orientation & 7;
    let count = (((orientation >> 3) & 3) + 1) as usize;
    let turn = (orientation >> 5) & 3;
    let tint = [1.0, 1.0, 1.0, 2.4]; // alpha cutout, no wind sway, no biome tint
    // Quadrants in clockwise order: NW, NE, SE, SW
    const QUADS: [(f32, f32); 4] = [(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)];
    let y = 0.25;
    let n_up = map_floor_to_face_vec([0.0, 1.0, 0.0], face);
    let n_dn = map_floor_to_face_vec([0.0, -1.0, 0.0], face);
    let world = |p: [f32; 3]| -> [f32; 3] {
        let t = map_floor_to_face_px(p, face);
        [fx + t[0] * PX, fy + t[1] * PX, fz + t[2] * PX]
    };

    for (s, &(u0, v0)) in QUADS.iter().take(count).enumerate() {
        let q_idx = (s + turn as usize) & 3;
        let (qx, qz) = QUADS[q_idx];
        let p00 = world([qx, y, qz + 8.0]);
        let p10 = world([qx + 8.0, y, qz + 8.0]);
        let p11 = world([qx + 8.0, y, qz]);
        let p01 = world([qx, y, qz]);
        let base_uv = [
            [u0 / 16.0, (v0 + 8.0) / 16.0],
            [(u0 + 8.0) / 16.0, (v0 + 8.0) / 16.0],
            [(u0 + 8.0) / 16.0, v0 / 16.0],
            [u0 / 16.0, v0 / 16.0],
        ];
        let uv_top = [
            base_uv[(turn as usize) & 3],
            base_uv[(turn as usize + 1) & 3],
            base_uv[(turn as usize + 2) & 3],
            base_uv[(turn as usize + 3) & 3],
        ];
        let uv_bot = [uv_top[3], uv_top[2], uv_top[1], uv_top[0]];
        push_quad_face_uvs(
            buffers,
            [p00, p10, p11, p01],
            n_up,
            texture_layer,
            frame_count,
            tint,
            uv_top,
        );
        push_quad_face_uvs(
            buffers,
            [p01, p11, p10, p00],
            n_dn,
            texture_layer,
            frame_count,
            tint,
            uv_bot,
        );
    }
}

/// 3D spiky Sea Urchin cluster (1..4 urchins on any of 6 faces).
/// `orientation`: bits 0..2 = face (0..5), bits 3..4 = count-1 (0..3), bits 5..6 = spin (0..3).
#[allow(clippy::too_many_arguments)]
pub fn mesh_sea_urchin(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
) {
    let face = orientation & 7;
    let count = (((orientation >> 3) & 3) + 1) as usize;
    let spin = (orientation >> 5) & 3;
    let tint = [1.0, 1.0, 1.0, 1.0];

    // Body anchor corners (bx, bz) per cluster count
    let bodies: &[(f32, f32)] = match count {
        1 => &[(6.5, 6.5)],
        2 => &[(2.5, 4.0), (9.5, 8.5)],
        3 => &[(1.5, 2.5), (10.0, 5.0), (4.5, 10.5)],
        _ => &[(1.5, 1.0), (9.5, 3.5), (11.0, 10.0), (4.0, 8.5)],
    };

    // Exact 16 needle spine planes relative to template_long_1 body corner (6.5, 2.8, 6.5)
    // (from, to, rot_origin, axis (0=X,1=Y,2=Z), angle_deg, uv_front)
    type SpineSpec = ([f32; 3], [f32; 3], [f32; 3], u8, f32, [f32; 4], bool);
    const SPINES: [SpineSpec; 16] = [
        // Upper angled ring
        (
            [6.5, 5.8, 6.5],
            [9.5, 9.8, 6.5],
            [8.0, 5.8, 6.5],
            0,
            -45.0,
            [0.0, 4.0, 3.0, 8.0],
            false,
        ),
        (
            [6.5, 5.8, 9.5],
            [9.5, 9.8, 9.5],
            [8.0, 5.8, 9.5],
            0,
            45.0,
            [4.0, 4.0, 7.0, 8.0],
            false,
        ),
        (
            [6.5, 5.8, 6.5],
            [6.5, 9.8, 9.5],
            [6.5, 5.8, 8.0],
            2,
            45.0,
            [4.0, 4.0, 7.0, 8.0],
            true,
        ),
        (
            [9.5, 5.8, 6.5],
            [9.5, 9.8, 9.5],
            [9.5, 5.8, 8.0],
            2,
            -45.0,
            [0.0, 4.0, 3.0, 8.0],
            true,
        ),
        // Lower angled ring
        (
            [6.5, -1.2, 6.5],
            [9.5, 2.8, 6.5],
            [8.0, 2.8, 6.5],
            0,
            45.0,
            [8.0, 4.0, 11.0, 8.0],
            false,
        ),
        (
            [6.5, -1.2, 9.5],
            [9.5, 2.8, 9.5],
            [8.0, 2.8, 9.5],
            0,
            -45.0,
            [12.0, 4.0, 15.0, 8.0],
            false,
        ),
        (
            [6.5, -1.2, 6.5],
            [6.5, 2.8, 9.5],
            [6.5, 2.8, 8.0],
            2,
            -45.0,
            [12.0, 4.0, 15.0, 8.0],
            true,
        ),
        (
            [9.5, -1.2, 6.5],
            [9.5, 2.8, 9.5],
            [9.5, 2.8, 8.0],
            2,
            45.0,
            [8.0, 4.0, 11.0, 8.0],
            true,
        ),
        // Equatorial diagonal ring
        (
            [9.5, 2.8, 6.5],
            [13.5, 5.8, 6.5],
            [9.5, 2.8, 6.5],
            1,
            45.0,
            [0.0, 8.0, 4.0, 11.0],
            false,
        ),
        (
            [9.5, 2.8, 9.5],
            [13.5, 5.8, 9.5],
            [9.5, 2.8, 9.5],
            1,
            -45.0,
            [4.0, 8.0, 8.0, 11.0],
            false,
        ),
        (
            [2.5, 2.8, 6.5],
            [6.5, 5.8, 6.5],
            [6.5, 2.8, 6.5],
            1,
            -45.0,
            [8.0, 8.0, 4.0, 11.0],
            false,
        ),
        (
            [2.5, 2.8, 9.5],
            [6.5, 5.8, 9.5],
            [6.5, 2.8, 9.5],
            1,
            45.0,
            [4.0, 8.0, 0.0, 11.0],
            false,
        ),
        // Crown & base vertical crosses
        (
            [6.5, 5.8, 8.0],
            [9.5, 9.8, 8.0],
            [8.0, 5.8, 8.0],
            0,
            0.0,
            [8.0, 8.0, 11.0, 12.0],
            false,
        ),
        (
            [8.0, 5.8, 6.5],
            [8.0, 9.8, 9.5],
            [8.0, 5.8, 8.0],
            0,
            0.0,
            [8.0, 8.0, 11.0, 12.0],
            true,
        ),
        (
            [6.5, -1.2, 8.0],
            [9.5, 2.8, 8.0],
            [8.0, 2.8, 8.0],
            0,
            0.0,
            [12.0, 8.0, 15.0, 12.0],
            false,
        ),
        (
            [8.0, -1.2, 6.5],
            [8.0, 2.8, 9.5],
            [8.0, 2.8, 8.0],
            0,
            0.0,
            [12.0, 8.0, 15.0, 12.0],
            true,
        ),
    ];

    let xform_p = |p: [f32; 3]| map_floor_to_face_px(rot_y_px(p, spin), face);
    let xform_n = |n: [f32; 3]| map_floor_to_face_vec(rot_y_vec(n, spin), face);
    let world = |p: [f32; 3]| -> [f32; 3] {
        let t = xform_p(p);
        [fx + t[0] * PX, fy + t[1] * PX, fz + t[2] * PX]
    };
    let n_up = xform_n([0.0, 1.0, 0.0]);

    for &(bx, bz) in bodies {
        let ox = bx - 6.5;
        let oz = bz - 6.5;
        push_uv_box_transformed(
            buffers,
            fx,
            fy,
            fz,
            [bx, 2.8, bz],
            [bx + 3.0, 5.8, bz + 3.0],
            16.0,
            [0.0, 0.0, 3.0, 3.0],
            [4.0, 0.0, 7.0, 3.0],
            [8.0, 0.0, 11.0, 3.0],
            [12.0, 0.0, 15.0, 3.0],
            [12.0, 0.0, 15.0, 3.0],
            [8.0, 0.0, 11.0, 3.0],
            texture_layer,
            frame_count,
            tint,
            xform_p,
            xform_n,
        );
        for &(f, t, orig, axis, deg, uv, is_yz) in &SPINES {
            let pts_raw = if !is_yz {
                [
                    [f[0], f[1], f[2]],
                    [t[0], f[1], f[2]],
                    [t[0], t[1], f[2]],
                    [f[0], t[1], f[2]],
                ]
            } else {
                [
                    [f[0], f[1], f[2]],
                    [f[0], f[1], t[2]],
                    [f[0], t[1], t[2]],
                    [f[0], t[1], f[2]],
                ]
            };
            let pts = pts_raw.map(|p| {
                let r = if deg != 0.0 {
                    rot_around_axis_deg(p, orig, axis, deg)
                } else {
                    p
                };
                world([r[0] + ox, r[1], r[2] + oz])
            });
            let uv_f = uv_rect(uv, 16.0);
            let uv_b = [uv_f[3], uv_f[2], uv_f[1], uv_f[0]];
            push_quad_face_uvs(buffers, pts, n_up, texture_layer, frame_count, tint, uv_f);
            push_quad_face_uvs(
                buffers,
                [pts[3], pts[2], pts[1], pts[0]],
                n_up,
                texture_layer,
                frame_count,
                tint,
                uv_b,
            );
        }
    }
}

/// 3D Sea Pickle cluster (1..4 pickles, bioluminescent tips when underwater).
/// `orientation`: bits 0..1 = 90° Y rotation (0..3), bits 2..3 = count-1 (0..3).
#[allow(clippy::too_many_arguments)]
pub fn mesh_sea_pickle(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    is_underwater: bool,
    texture_layer: u16,
    frame_count: f32,
) {
    let rot = orientation & 3;
    let count = (((orientation >> 2) & 3) + 1) as usize;
    let tint = [1.0, 1.0, 1.0, 1.0];

    // Cluster slot coordinates: (x0, z0, height)
    let specs: &[(f32, f32, f32)] = match count {
        1 => &[(6.0, 6.0, 6.0)],
        2 => &[(3.0, 3.0, 6.0), (8.0, 8.0, 4.0)],
        3 => &[(6.0, 9.0, 6.0), (2.0, 2.0, 4.0), (8.0, 4.0, 6.0)],
        _ => &[
            (2.0, 2.0, 6.0),
            (9.0, 10.0, 4.0),
            (9.0, 2.0, 6.0),
            (2.0, 8.0, 7.0),
        ],
    };

    let xform_p = |p: [f32; 3]| rot_y_px(p, rot);
    let xform_n = |n: [f32; 3]| rot_y_vec(n, rot);
    let world = |p: [f32; 3]| -> [f32; 3] {
        let t = xform_p(p);
        [fx + t[0] * PX, fy + t[1] * PX, fz + t[2] * PX]
    };

    for &(x0, z0, h) in specs {
        let x1 = x0 + 4.0;
        let z1 = z0 + 4.0;
        push_uv_box_transformed(
            buffers,
            fx,
            fy,
            fz,
            [x0, 0.0, z0],
            [x1, h, z1],
            16.0,
            [4.0, 1.0, 8.0, 5.0],
            [8.0, 1.0, 12.0, 5.0],
            [4.0, 5.0, 8.0, 5.0 + h],
            [0.0, 5.0, 4.0, 5.0 + h],
            [8.0, 5.0, 12.0, 5.0 + h],
            [12.0, 5.0, 16.0, 5.0 + h],
            texture_layer,
            frame_count,
            tint,
            xform_p,
            xform_n,
        );
        // Inner rim cap at h - 0.05
        let cap_y = h - 0.05;
        let cap_pts = [
            [x0, cap_y, z1],
            [x1, cap_y, z1],
            [x1, cap_y, z0],
            [x0, cap_y, z0],
        ]
        .map(world);
        push_quad_face_uvs(
            buffers,
            cap_pts,
            [0.0, 1.0, 0.0],
            texture_layer,
            frame_count,
            tint,
            uv_rect([8.0, 1.0, 12.0, 5.0], 16.0),
        );

        // Glowing crossed tip stem underwater (emissive negative frame_count)
        if is_underwater {
            let cx = x0 + 2.0;
            let cz = z0 + 2.0;
            let y0 = h - 0.8;
            let y1 = h + 2.7;
            let emissive_fc = -1.0;
            let glow_tint = [1.0, 1.0, 1.0, 0.0];
            for (p_a, p_b, uv) in [
                ([cx - 0.7, y0, cz], [cx + 0.7, y1, cz], [1.0, 0.0, 3.0, 5.0]),
                (
                    [cx, y0, cz - 0.7],
                    [cx, y1, cz + 0.7],
                    [13.0, 0.0, 15.0, 5.0],
                ),
            ] {
                let raw = if p_a[2] == p_b[2] {
                    [
                        [p_a[0], p_a[1], p_a[2]],
                        [p_b[0], p_a[1], p_a[2]],
                        [p_b[0], p_b[1], p_a[2]],
                        [p_a[0], p_b[1], p_a[2]],
                    ]
                } else {
                    [
                        [p_a[0], p_a[1], p_a[2]],
                        [p_a[0], p_a[1], p_b[2]],
                        [p_a[0], p_b[1], p_b[2]],
                        [p_a[0], p_b[1], p_a[2]],
                    ]
                };
                let pts = raw.map(|p| world(rot_around_axis_deg(p, [cx, h, cz], 1, 45.0)));
                let uv_f = uv_rect(uv, 16.0);
                let uv_b = [uv_f[3], uv_f[2], uv_f[1], uv_f[0]];
                push_quad_face_uvs(
                    buffers,
                    pts,
                    [0.0, 1.0, 0.0],
                    texture_layer,
                    emissive_fc,
                    glow_tint,
                    uv_f,
                );
                push_quad_face_uvs(
                    buffers,
                    [pts[3], pts[2], pts[1], pts[0]],
                    [0.0, 1.0, 0.0],
                    texture_layer,
                    emissive_fc,
                    glow_tint,
                    uv_b,
                );
            }
        }
    }
}

/// Wall-mounted 3D shelf cluster for Coral Shelves and Shelf Mushrooms.
/// `orientation`: bits 0..1 = wall facing (0=North/-Z, 1=East/+X, 2=South/+Z, 3=West/-X),
/// bit 2 = stage (0=small, 1=large).
#[allow(clippy::too_many_arguments)]
pub fn mesh_shelf(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    is_mushroom: bool,
    stage0_layer: u16,
    stage1_layer: u16,
    frame_count: f32,
) {
    let facing = orientation & 3;
    let stage = (orientation >> 2) & 1;
    // Reference models are anchored against the South wall (z=16):
    // facing 0 (North, z=0) -> rot 2; facing 1 (East, x=16) -> rot 3;
    // facing 2 (South, z=16) -> rot 0; facing 3 (West, x=0) -> rot 1.
    let rot = match facing {
        0 => 2,
        1 => 3,
        2 => 0,
        _ => 1,
    };
    let layer = if stage == 0 {
        stage0_layer
    } else {
        stage1_layer
    };
    let tint = [1.0, 1.0, 1.0, 1.0];
    let xform_p = |p: [f32; 3]| rot_y_px(p, rot);
    let xform_n = |n: [f32; 3]| rot_y_vec(n, rot);

    type ShelfBox = (
        [f32; 3],
        [f32; 3],
        [f32; 4], // up
        [f32; 4], // down
        [f32; 4], // north
        [f32; 4], // south
        [f32; 4], // west
        [f32; 4], // east
    );

    if is_mushroom {
        let boxes: &[ShelfBox] = if stage == 0 {
            &[
                // Main cap 10x2x7
                (
                    [3.0, 9.0, 9.0],
                    [13.0, 11.0, 16.0],
                    [0.0, 0.0, 10.0, 7.0],
                    [0.0, 7.0, 10.0, 14.0],
                    [10.0, 4.0, 20.0, 6.0],
                    [10.0, 6.0, 20.0, 8.0],
                    [10.0, 2.0, 17.0, 4.0],
                    [10.0, 0.0, 17.0, 2.0],
                ),
                // Secondary lower shelf 6x2x4
                (
                    [1.0, 6.0, 12.0],
                    [7.0, 8.0, 16.0],
                    [0.0, 18.0, 6.0, 22.0],
                    [0.0, 18.0, 6.0, 22.0],
                    [10.0, 10.0, 16.0, 12.0],
                    [10.0, 10.0, 16.0, 12.0],
                    [10.0, 8.0, 14.0, 10.0],
                    [10.0, 8.0, 14.0, 10.0],
                ),
            ]
        } else {
            &[
                // Main large cap 14x3x10
                (
                    [1.0, 9.0, 6.0],
                    [15.0, 12.0, 16.0],
                    [0.0, 0.0, 14.0, 10.0],
                    [0.0, 10.0, 14.0, 20.0],
                    [14.0, 6.0, 28.0, 9.0],
                    [14.0, 9.0, 28.0, 12.0],
                    [14.0, 3.0, 24.0, 6.0],
                    [14.0, 0.0, 24.0, 3.0],
                ),
                // Secondary lower shelf 8x2x4
                (
                    [0.0, 5.0, 12.0],
                    [8.0, 7.0, 16.0],
                    [0.0, 28.0, 8.0, 32.0],
                    [0.0, 28.0, 8.0, 32.0],
                    [0.0, 26.0, 8.0, 28.0],
                    [8.0, 26.0, 16.0, 28.0],
                    [8.0, 24.0, 16.0, 26.0],
                    [8.0, 24.0, 16.0, 26.0],
                ),
                // Upper accent shelf 6x2x4
                (
                    [9.0, 12.0, 12.0],
                    [15.0, 14.0, 16.0],
                    [8.0, 20.0, 14.0, 24.0],
                    [8.0, 20.0, 14.0, 24.0],
                    [8.0, 24.0, 14.0, 26.0],
                    [8.0, 24.0, 14.0, 26.0],
                    [8.0, 24.0, 12.0, 26.0],
                    [8.0, 24.0, 12.0, 26.0],
                ),
            ]
        };
        for &(from, to, up, dn, n, s, w, e) in boxes {
            push_uv_box_transformed(
                buffers,
                fx,
                fy,
                fz,
                from,
                to,
                32.0,
                up,
                dn,
                n,
                s,
                w,
                e,
                layer,
                frame_count,
                tint,
                xform_p,
                xform_n,
            );
        }
    } else {
        // Shelf coral box dimensions and UVs (on 0..16 scale)
        let boxes: &[ShelfBox] = if stage == 0 {
            &[
                (
                    [1.0, 10.0, 10.0],
                    [9.0, 11.0, 16.0],
                    [11.0, 6.5, 7.0, 3.5],
                    [15.0, 3.5, 11.0, 6.5],
                    [0.0, 4.0, 4.0, 4.5],
                    [0.0, 4.5, 4.0, 5.0],
                    [4.0, 4.5, 7.0, 5.0],
                    [4.0, 4.0, 7.0, 4.5],
                ),
                (
                    [6.0, 9.0, 9.0],
                    [14.0, 10.0, 16.0],
                    [11.0, 3.5, 7.0, 0.0],
                    [15.0, 0.0, 11.0, 3.5],
                    [0.0, 5.0, 4.0, 5.5],
                    [0.0, 5.5, 4.0, 6.0],
                    [7.5, 6.5, 11.0, 7.0],
                    [4.0, 6.5, 7.5, 7.0],
                ),
                (
                    [2.0, 8.0, 8.0],
                    [9.0, 9.0, 16.0],
                    [3.5, 4.0, 0.0, 0.0],
                    [7.0, 0.0, 3.5, 4.0],
                    [11.0, 6.5, 14.5, 7.0],
                    [0.0, 7.0, 3.5, 7.5],
                    [0.0, 6.5, 4.0, 7.0],
                    [0.0, 6.0, 4.0, 6.5],
                ),
            ]
        } else {
            &[
                (
                    [0.0, 11.0, 8.0],
                    [9.0, 12.0, 16.0],
                    [9.5, 13.5, 5.0, 9.5],
                    [14.0, 9.5, 9.5, 13.5],
                    [0.0, 12.0, 4.5, 12.5],
                    [0.0, 12.5, 4.5, 13.0],
                    [12.0, 5.5, 16.0, 6.0],
                    [12.0, 5.0, 16.0, 5.5],
                ),
                (
                    [6.0, 10.0, 7.0],
                    [16.0, 11.0, 16.0],
                    [12.0, 9.5, 7.0, 5.0],
                    [5.0, 5.5, 0.0, 10.0],
                    [0.0, 10.0, 5.0, 10.5],
                    [0.0, 10.5, 5.0, 11.0],
                    [11.0, 13.5, 15.5, 14.0],
                    [0.0, 13.0, 4.5, 13.5],
                ),
                (
                    [1.0, 9.0, 6.0],
                    [8.0, 10.0, 16.0],
                    [10.5, 5.0, 7.0, 0.0],
                    [14.0, 0.0, 10.5, 5.0],
                    [12.0, 6.0, 15.5, 6.5],
                    [12.0, 6.5, 15.5, 7.0],
                    [0.0, 11.5, 5.0, 12.0],
                    [0.0, 11.0, 5.0, 11.5],
                ),
                (
                    [7.0, 8.0, 5.0],
                    [14.0, 9.0, 16.0],
                    [3.5, 5.5, 0.0, 0.0],
                    [7.0, 0.0, 3.5, 5.5],
                    [12.0, 7.0, 15.5, 7.5],
                    [12.0, 7.5, 15.5, 8.0],
                    [5.5, 13.5, 11.0, 14.0],
                    [0.0, 13.5, 5.5, 14.0],
                ),
            ]
        };
        for &(from, to, up, dn, n, s, w, e) in boxes {
            push_uv_box_transformed(
                buffers,
                fx,
                fy,
                fz,
                from,
                to,
                16.0,
                up,
                dn,
                n,
                s,
                w,
                e,
                layer,
                frame_count,
                tint,
                xform_p,
                xform_n,
            );
        }
    }
}

/// 3D Fan Worm: 6x10 calcareous tube + 5 radial feathery plume petals leaning 40°.
#[allow(clippy::too_many_arguments)]
pub fn mesh_fan_worm(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    tube_layer: u16,
    plume_layer: u16,
    frame_count: f32,
) {
    let rot = orientation & 3;
    let tube_tint = [1.0, 1.0, 1.0, 1.0];
    let plume_tint = [1.0, 1.0, 1.0, 4.0]; // marine flora gentle sway
    let xform_p = |p: [f32; 3]| rot_y_px(p, rot);
    let xform_n = |n: [f32; 3]| rot_y_vec(n, rot);

    // Tube [5, 0, 5] -> [11, 10, 11]
    push_uv_box_transformed(
        buffers,
        fx,
        fy,
        fz,
        [5.0, 0.0, 5.0],
        [11.0, 10.0, 11.0],
        16.0,
        [0.0, 10.0, 6.0, 16.0],
        [0.0, 10.0, 6.0, 16.0],
        [0.0, 0.0, 6.0, 10.0],
        [0.0, 0.0, 6.0, 10.0],
        [0.0, 0.0, 6.0, 10.0],
        [0.0, 0.0, 6.0, 10.0],
        tube_layer,
        frame_count,
        tube_tint,
        xform_p,
        xform_n,
    );

    // 5 radial feathery plumes (Frame 0 open crown cropped 1:1 into 16x16 tile: 8x8 front/back)
    let uv_f = uv_rect([0.0, 0.0, 8.0, 8.0], 16.0);
    let uv_b = uv_rect([8.0, 0.0, 16.0, 8.0], 16.0);
    let center = [8.0, 10.0, 8.0];
    for j in 0..5 {
        let yaw_deg = 10.0 + (j as f32) * 72.0 + (rot as f32) * 90.0;
        // Start with a petal 8 wide x 8 tall rooted at (0, 0, 1.5), leaning outward 40° from vertical
        let local_pts = [
            [-4.0, 0.0, 1.5],
            [4.0, 0.0, 1.5],
            [4.0, 8.0, 1.5],
            [-4.0, 8.0, 1.5],
        ];
        let pts = local_pts.map(|p| {
            let tilted = rot_around_axis_deg(p, [0.0, 0.0, 1.5], 0, 40.0);
            let spun = rot_around_axis_deg(tilted, [0.0, 0.0, 0.0], 1, yaw_deg);
            [
                fx + (center[0] + spun[0]) * PX,
                fy + (center[1] + spun[1]) * PX,
                fz + (center[2] + spun[2]) * PX,
            ]
        });
        push_quad_face_uvs(
            buffers,
            pts,
            [0.0, 1.0, 0.0],
            plume_layer,
            frame_count,
            plume_tint,
            uv_f,
        );
        push_quad_face_uvs(
            buffers,
            [pts[3], pts[2], pts[1], pts[0]],
            [0.0, 1.0, 0.0],
            plume_layer,
            frame_count,
            plume_tint,
            uv_b,
        );
    }
}

/// Wall-attached angled Palm Skirt (body or tip).
/// `orientation`: 0=North(-Z wall), 1=East(+X wall), 2=South(+Z wall), 3=West(-X wall).
#[allow(clippy::too_many_arguments)]
pub fn mesh_palm_skirt(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    is_tip: bool,
    skirt_layer: u16,
    flat_layer: u16,
    frame_count: f32,
) {
    let facing = orientation & 3;
    // Default geometry sits on North wall (z = 0.1..0.4), facing +Z:
    // facing 0 (North) -> rot 0; facing 1 (East) -> rot 1; facing 2 (South) -> rot 2; facing 3 (West) -> rot 3.
    let tint = [1.0, 1.0, 1.0, 6.0]; // untinted rigid cross lighting, no wind sway
    let world = |p: [f32; 3]| -> [f32; 3] {
        let t = rot_y_px(p, facing);
        [fx + t[0] * PX, fy + t[1] * PX, fz + t[2] * PX]
    };
    let n_front = rot_y_vec([0.0, 0.0, 1.0], facing);
    let n_back = rot_y_vec([0.0, 0.0, -1.0], facing);

    let emit_double_plane = |buffers: &mut MeshBuffers,
                             from: [f32; 3],
                             to: [f32; 3],
                             origin: [f32; 3],
                             angle_x: f32,
                             uv: [f32; 4],
                             layer: u16| {
        let z = from[2];
        let raw = [
            [from[0], from[1], z],
            [to[0], from[1], z],
            [to[0], to[1], z],
            [from[0], to[1], z],
        ];
        let pts = raw.map(|p| {
            let r = if angle_x != 0.0 {
                rot_around_axis_deg(p, origin, 0, angle_x)
            } else {
                p
            };
            world(r)
        });
        let uv_f = uv_rect(uv, 16.0);
        let uv_b = [uv_f[3], uv_f[2], uv_f[1], uv_f[0]];
        let nf = if angle_x != 0.0 {
            rot_y_vec(rot_vec_around_axis_deg([0.0, 0.0, 1.0], 0, angle_x), facing)
        } else {
            n_front
        };
        let nb = [-nf[0], -nf[1], -nf[2]];
        push_quad_face_uvs(buffers, pts, nf, layer, frame_count, tint, uv_f);
        push_quad_face_uvs(
            buffers,
            [pts[3], pts[2], pts[1], pts[0]],
            nb,
            layer,
            frame_count,
            tint,
            uv_b,
        );
        let _ = n_back;
    };

    // Flat backing plane glued against the trunk wall at z = 0.1
    emit_double_plane(
        buffers,
        [0.0, 0.0, 0.1],
        [16.0, 16.0, 0.1],
        [8.0, 8.0, 0.1],
        0.0,
        [0.0, 0.0, 16.0, 16.0],
        flat_layer,
    );

    if is_tip {
        emit_double_plane(
            buffers,
            [3.0, 0.0, 0.4],
            [13.0, 8.0, 0.4],
            [8.0, 8.0, 0.4],
            -22.5,
            [3.0, 0.0, 13.0, 8.0],
            skirt_layer,
        );
        emit_double_plane(
            buffers,
            [1.0, 2.0, 0.4],
            [15.0, 16.0, 0.4],
            [8.0, 16.0, 0.4],
            -22.5,
            [1.0, 0.0, 15.0, 14.0],
            skirt_layer,
        );
    } else {
        emit_double_plane(
            buffers,
            [0.0, -6.0, 0.4],
            [16.0, 8.0, 0.4],
            [8.0, 8.0, 0.4],
            -22.5,
            [0.0, 2.0, 16.0, 16.0],
            skirt_layer,
        );
        emit_double_plane(
            buffers,
            [0.0, 0.0, 0.4],
            [16.0, 16.0, 0.4],
            [8.0, 16.0, 0.4],
            -22.5,
            [0.0, 0.0, 16.0, 16.0],
            skirt_layer,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_angled_horizontal_leaf(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    from: [f32; 3],
    to: [f32; 3],
    origin: [f32; 3],
    rx_deg: f32,
    ry_deg: f32,
    block_rot: u8,
    uv: [f32; 4],
    layer: u16,
    frame_count: f32,
    tint: [f32; 4],
) {
    let [x0, y, z0] = from;
    let [x1, _, z1] = to;
    let raw = [[x0, y, z1], [x1, y, z1], [x1, y, z0], [x0, y, z0]];
    let pts = raw.map(|p| {
        let a = if rx_deg != 0.0 {
            rot_around_axis_deg(p, origin, 0, rx_deg)
        } else {
            p
        };
        let b = if ry_deg != 0.0 {
            rot_around_axis_deg(a, origin, 1, ry_deg)
        } else {
            a
        };
        let c = rot_y_px(b, block_rot);
        [fx + c[0] * PX, fy + c[1] * PX, fz + c[2] * PX]
    });
    let uv_top = uv_rect(uv, 16.0);
    let uv_bot = [uv_top[3], uv_top[2], uv_top[1], uv_top[0]];
    let n_up = [0.0, 1.0, 0.0];
    push_quad_face_uvs(buffers, pts, n_up, layer, frame_count, tint, uv_top);
    push_quad_face_uvs(
        buffers,
        [pts[3], pts[2], pts[1], pts[0]],
        n_up,
        layer,
        frame_count,
        tint,
        uv_bot,
    );
}

#[allow(clippy::too_many_arguments)]
fn emit_double_vertical_plane(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    p0: [f32; 3],
    p1: [f32; 3],
    p2: [f32; 3],
    p3: [f32; 3],
    block_rot: u8,
    uv: [f32; 4],
    layer: u16,
    frame_count: f32,
    tint: [f32; 4],
) {
    let pts = [p0, p1, p2, p3].map(|p| {
        let t = rot_y_px(p, block_rot);
        [fx + t[0] * PX, fy + t[1] * PX, fz + t[2] * PX]
    });
    let uv_f = uv_rect(uv, 16.0);
    let uv_b = [uv_f[3], uv_f[2], uv_f[1], uv_f[0]];
    let n_up = [0.0, 1.0, 0.0];
    push_quad_face_uvs(buffers, pts, n_up, layer, frame_count, tint, uv_f);
    push_quad_face_uvs(
        buffers,
        [pts[3], pts[2], pts[1], pts[0]],
        n_up,
        layer,
        frame_count,
        tint,
        uv_b,
    );
}

#[allow(clippy::too_many_arguments)]
fn emit_diagonal_cross(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    block_rot: u8,
    layer: u16,
    frame_count: f32,
    tint: [f32; 4],
) {
    let origin = [8.0, 8.0, 8.0];
    let rot45 = |p: [f32; 3]| rot_around_axis_deg(p, origin, 1, 45.0);
    let a = [
        [0.8, 0.0, 8.0],
        [15.2, 0.0, 8.0],
        [15.2, 16.0, 8.0],
        [0.8, 16.0, 8.0],
    ]
    .map(rot45);
    emit_double_vertical_plane(
        buffers,
        fx,
        fy,
        fz,
        a[0],
        a[1],
        a[2],
        a[3],
        block_rot,
        [0.0, 0.0, 16.0, 16.0],
        layer,
        frame_count,
        tint,
    );
    let b = [
        [8.0, 0.0, 0.8],
        [8.0, 0.0, 15.2],
        [8.0, 16.0, 15.2],
        [8.0, 16.0, 0.8],
    ]
    .map(rot45);
    emit_double_vertical_plane(
        buffers,
        fx,
        fy,
        fz,
        b[0],
        b[1],
        b[2],
        b[3],
        block_rot,
        [0.0, 0.0, 16.0, 16.0],
        layer,
        frame_count,
        tint,
    );
}

/// 3D Jungle Brake: rescaled diagonal cross + 4 arching fronds.
#[allow(clippy::too_many_arguments)]
pub fn mesh_jungle_brake(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    cross_layer: u16,
    frond_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let mut tint = tint_color;
    tint[3] = 5.0; // flora wind sway + player push + lush top-lit foliage shading
    emit_diagonal_cross(buffers, fx, fy, fz, 0, cross_layer, frame_count, tint);

    const FRONDS: [([f32; 3], [f32; 3], [f32; 3], f32, f32); 4] = [
        (
            [0.45, 13.0, 2.05],
            [7.45, 13.0, 14.05],
            [3.95, 13.0, 12.05],
            -24.0,
            155.0,
        ),
        (
            [0.45, 13.0, -6.05],
            [7.45, 13.0, 5.95],
            [3.95, 13.0, 3.95],
            -30.0,
            35.0,
        ),
        (
            [8.55, 10.0, -6.05],
            [15.55, 10.0, 5.95],
            [12.05, 10.0, 3.95],
            -22.0,
            -60.0,
        ),
        (
            [8.55, 10.0, 2.05],
            [15.55, 10.0, 14.05],
            [12.05, 10.0, 12.05],
            -34.0,
            -125.0,
        ),
    ];
    for &(from, to, origin, rx, ry) in &FRONDS {
        emit_angled_horizontal_leaf(
            buffers,
            fx,
            fy,
            fz,
            from,
            to,
            origin,
            rx,
            ry,
            0,
            [0.0, 0.0, 7.0, 12.0],
            frond_layer,
            frame_count,
            tint,
        );
    }
}

/// 2-block tall 3D Elephant Ear.
#[allow(clippy::too_many_arguments)]
pub fn mesh_elephant_ear(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    is_top: bool,
    layers: crate::meshing::textures::ElephantEarLayers,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let rot = orientation & 3;
    // Rigid flora lighting on vertical stem wings and leaves so joints never split under wind sway
    let mut wing_tint = tint_color;
    wing_tint[3] = 6.0;
    let mut leaf_tint = tint_color;
    leaf_tint[3] = 6.0;

    if !is_top {
        emit_diagonal_cross(
            buffers,
            fx,
            fy,
            fz,
            rot,
            layers.bottom_cross,
            frame_count,
            wing_tint,
        );
        emit_double_vertical_plane(
            buffers,
            fx,
            fy,
            fz,
            [-7.5, 0.0, 8.0],
            [8.5, 0.0, 8.0],
            [8.5, 16.0, 8.0],
            [-7.5, 16.0, 8.0],
            rot,
            [0.0, 0.0, 16.0, 16.0],
            layers.west_bottom,
            frame_count,
            wing_tint,
        );
        emit_double_vertical_plane(
            buffers,
            fx,
            fy,
            fz,
            [7.5, 0.0, 8.0],
            [23.5, 0.0, 8.0],
            [23.5, 16.0, 8.0],
            [7.5, 16.0, 8.0],
            rot,
            [0.0, 0.0, 16.0, 16.0],
            layers.east_bottom,
            frame_count,
            wing_tint,
        );
    } else {
        emit_double_vertical_plane(
            buffers,
            fx,
            fy,
            fz,
            [-7.5, 0.0, 8.0],
            [8.5, 0.0, 8.0],
            [8.5, 16.0, 8.0],
            [-7.5, 16.0, 8.0],
            rot,
            [0.0, 0.0, 16.0, 16.0],
            layers.west_top,
            frame_count,
            wing_tint,
        );
        emit_double_vertical_plane(
            buffers,
            fx,
            fy,
            fz,
            [7.5, 0.0, 8.0],
            [23.5, 0.0, 8.0],
            [23.5, 16.0, 8.0],
            [7.5, 16.0, 8.0],
            rot,
            [0.0, 0.0, 16.0, 16.0],
            layers.east_top,
            frame_count,
            wing_tint,
        );
        let leaves: [([f32; 3], [f32; 3], [f32; 3], f32, f32, [f32; 4], u16); 4] = [
            (
                [-9.5, 1.0, -2.0],
                [5.5, 1.0, 14.0],
                [-2.0, 1.0, 8.0],
                -52.0,
                145.0,
                [0.0, 0.0, 15.0, 16.0],
                layers.leaf_big,
            ),
            (
                [-1.5, 11.0, -2.0],
                [13.5, 11.0, 14.0],
                [6.0, 11.0, 8.0],
                -40.0,
                -180.0,
                [0.0, 0.0, 15.0, 16.0],
                layers.leaf_torn,
            ),
            (
                [7.5, 0.0, 1.0],
                [16.5, 0.0, 12.0],
                [12.0, 0.0, 8.0],
                -24.0,
                -176.0,
                [0.0, 0.0, 9.0, 11.0],
                layers.leaf_small,
            ),
            (
                [13.5, 3.0, -2.0],
                [26.5, 3.0, 13.0],
                [20.0, 3.0, 8.0],
                -50.0,
                -146.0,
                [0.0, 0.0, 13.0, 15.0],
                layers.leaf_mid,
            ),
        ];
        for (from, to, origin, rx, ry, uv, layer) in leaves {
            emit_angled_horizontal_leaf(
                buffers,
                fx,
                fy,
                fz,
                from,
                to,
                origin,
                rx,
                ry,
                rot,
                uv,
                layer,
                frame_count,
                leaf_tint,
            );
        }
    }
}

/// 3D Clover cluster with optional blossom.
/// `orientation`: bits 0..1 = facing (0..3), bits 2..3 = count-1 (0..3), bit 4 = flowering.
#[allow(clippy::too_many_arguments)]
pub fn mesh_clover(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    leaf_layer: u16,
    stem_layer: u16,
    flower_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let facing = orientation & 3;
    let count = (((orientation >> 2) & 3) + 1) as usize;
    let flowering = (orientation & 0x10) != 0;

    let mut tint = tint_color;
    tint[3] = 6.0;
    let flower_tint = [1.0, 1.0, 1.0, 6.0];

    let emit_stem_cross = |buffers: &mut MeshBuffers,
                           cx: f32,
                           cz: f32,
                           h: f32,
                           w_half: f32,
                           uv: [f32; 4],
                           layer: u16,
                           col: [f32; 4],
                           y0: f32| {
        let origin = [cx, y0, cz];
        let rot45 = |p: [f32; 3]| rot_around_axis_deg(p, origin, 1, 45.0);
        let a = [
            [cx - w_half, y0, cz],
            [cx + w_half, y0, cz],
            [cx + w_half, y0 + h, cz],
            [cx - w_half, y0 + h, cz],
        ]
        .map(rot45);
        emit_double_vertical_plane(
            buffers,
            fx,
            fy,
            fz,
            a[0],
            a[1],
            a[2],
            a[3],
            facing,
            uv,
            layer,
            frame_count,
            col,
        );
        let b = [
            [cx, y0, cz - w_half],
            [cx, y0, cz + w_half],
            [cx, y0 + h, cz + w_half],
            [cx, y0 + h, cz - w_half],
        ]
        .map(rot45);
        emit_double_vertical_plane(
            buffers,
            fx,
            fy,
            fz,
            b[0],
            b[1],
            b[2],
            b[3],
            facing,
            uv,
            layer,
            frame_count,
            col,
        );
    };

    // Quadrant 1 (NW)
    if count >= 1 {
        emit_angled_horizontal_leaf(
            buffers,
            fx,
            fy,
            fz,
            [0.0, 1.99, 0.0],
            [8.0, 1.99, 8.0],
            [4.0, 1.99, 4.0],
            0.0,
            0.0,
            facing,
            [0.0, 0.0, 8.0, 8.0],
            leaf_layer,
            frame_count,
            tint,
        );
        emit_stem_cross(
            buffers,
            4.5,
            5.5,
            1.99,
            0.5,
            [0.0, 0.0, 1.0, 2.0],
            stem_layer,
            tint,
            0.0,
        );
    }
    // Quadrant 2 (SW)
    if count >= 2 {
        emit_angled_horizontal_leaf(
            buffers,
            fx,
            fy,
            fz,
            [0.0, 1.0, 8.0],
            [8.0, 1.0, 16.0],
            [4.0, 1.0, 12.0],
            0.0,
            0.0,
            facing,
            [0.0, 8.0, 8.0, 16.0],
            leaf_layer,
            frame_count,
            tint,
        );
        emit_stem_cross(
            buffers,
            3.5,
            9.5,
            1.0,
            0.5,
            [0.0, 0.0, 1.0, 1.0],
            stem_layer,
            tint,
            0.0,
        );
        emit_stem_cross(
            buffers,
            4.5,
            14.5,
            1.0,
            0.5,
            [0.0, 0.0, 1.0, 1.0],
            stem_layer,
            tint,
            0.0,
        );
    }
    // Quadrant 3 (SE)
    if count >= 3 {
        emit_angled_horizontal_leaf(
            buffers,
            fx,
            fy,
            fz,
            [8.0, 2.0, 8.0],
            [16.0, 2.0, 16.0],
            [12.0, 2.0, 12.0],
            0.0,
            0.0,
            facing,
            [8.0, 8.0, 16.0, 16.0],
            leaf_layer,
            frame_count,
            tint,
        );
        emit_stem_cross(
            buffers,
            11.5,
            11.5,
            2.0,
            0.5,
            [0.0, 0.0, 1.0, 2.0],
            stem_layer,
            tint,
            0.0,
        );
    }
    // Quadrant 4 (NE + elevated central cap)
    if count >= 4 {
        emit_angled_horizontal_leaf(
            buffers,
            fx,
            fy,
            fz,
            [8.0, 2.0, 0.0],
            [16.0, 2.0, 8.0],
            [12.0, 2.0, 4.0],
            0.0,
            0.0,
            facing,
            [8.0, 0.0, 16.0, 8.0],
            leaf_layer,
            frame_count,
            tint,
        );
        emit_stem_cross(
            buffers,
            10.5,
            2.5,
            2.0,
            0.5,
            [0.0, 0.0, 1.0, 2.0],
            stem_layer,
            tint,
            0.0,
        );
        emit_stem_cross(
            buffers,
            13.5,
            5.5,
            2.0,
            0.5,
            [0.0, 0.0, 1.0, 2.0],
            stem_layer,
            tint,
            0.0,
        );
        emit_angled_horizontal_leaf(
            buffers,
            fx,
            fy,
            fz,
            [5.0, 3.0, 6.0],
            [11.0, 3.0, 10.0],
            [8.0, 3.0, 8.0],
            0.0,
            0.0,
            facing,
            [2.0, 0.0, 8.0, 4.0],
            stem_layer,
            frame_count,
            tint,
        );
        emit_stem_cross(
            buffers,
            7.5,
            8.5,
            3.0,
            0.5,
            [0.0, 0.0, 1.0, 3.0],
            stem_layer,
            tint,
            0.0,
        );
    }
    // Optional white clover blossom
    if flowering {
        emit_stem_cross(
            buffers,
            9.5,
            7.5,
            7.0,
            0.5,
            [15.0, 0.0, 16.0, 7.0],
            stem_layer,
            tint,
            0.0,
        );
        emit_stem_cross(
            buffers,
            9.5,
            7.5,
            4.0,
            2.5,
            [0.0, 0.0, 5.0, 4.0],
            flower_layer,
            flower_tint,
            7.0,
        );
    }
}
/// 3D articulated Giant Clam with hinged upper valve and optional inner pearl.
/// `orientation`: bits 0..1 = Y rotation (0..3), bit 2 = open (1) / closed (0), bit 3 = has pearl (1).
#[allow(clippy::too_many_arguments)]
pub fn mesh_giant_clam(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    shell_layer: u16,
    mantle_layer: u16,
    frame_count: f32,
) {
    let rot = orientation & 3;
    let is_open = (orientation & 0x04) != 0;
    let has_pearl = (orientation & 0x08) != 0;
    let tint = [1.0, 1.0, 1.0, 1.0];

    let xform_p = |p: [f32; 3]| rot_y_px(p, rot);
    let xform_n = |n: [f32; 3]| rot_y_vec(n, rot);

    let uv_shell_plate = [1.0, 0.0, 15.0, 12.0];
    let uv_shell_fb = [1.0, 12.0, 15.0, 14.0];
    let uv_shell_lr = [2.0, 14.0, 14.0, 16.0];
    let uv_mantle = [1.0, 2.0, 15.0, 14.0];

    // Lower valve (up face is cobalt mantle, bottom/sides are ridged shell)
    push_uv_box_transformed(
        buffers,
        fx,
        fy,
        fz,
        [1.0, 0.0, 2.0],
        [15.0, 2.5, 14.0],
        16.0,
        [0.0, 0.0, 0.0, 0.0],
        uv_shell_plate,
        uv_shell_fb,
        uv_shell_fb,
        uv_shell_lr,
        uv_shell_lr,
        shell_layer,
        frame_count,
        tint,
        xform_p,
        xform_n,
    );
    // Lower valve inner mantle top surface
    {
        let pts = [
            [1.0, 2.5, 14.0],
            [15.0, 2.5, 14.0],
            [15.0, 2.5, 2.0],
            [1.0, 2.5, 2.0],
        ]
        .map(|p| {
            let t = xform_p(p);
            [fx + t[0] * PX, fy + t[1] * PX, fz + t[2] * PX]
        });
        push_quad_face_uvs(
            buffers,
            pts,
            xform_n([0.0, 1.0, 0.0]),
            mantle_layer,
            frame_count,
            tint,
            uv_rect(uv_mantle, 16.0),
        );
    }

    // Upper valve hinged along the back edge (z = 13.5, y = 2.5)
    let hinge = [8.0, 2.5, 13.5];
    let pitch_deg = if is_open { 48.0 } else { 0.0 };
    let lid_p = |p: [f32; 3]| {
        let pitched = if pitch_deg != 0.0 {
            rot_around_axis_deg(p, hinge, 0, pitch_deg)
        } else {
            p
        };
        rot_y_px(pitched, rot)
    };
    let lid_n = |n: [f32; 3]| {
        let pitched = if pitch_deg != 0.0 {
            rot_vec_around_axis_deg(n, 0, pitch_deg)
        } else {
            n
        };
        rot_y_vec(pitched, rot)
    };

    push_uv_box_transformed(
        buffers,
        fx,
        fy,
        fz,
        [1.0, 2.5, 2.0],
        [15.0, 5.0, 14.0],
        16.0,
        uv_shell_plate,
        [0.0, 0.0, 0.0, 0.0],
        uv_shell_fb,
        uv_shell_fb,
        uv_shell_lr,
        uv_shell_lr,
        shell_layer,
        frame_count,
        tint,
        lid_p,
        lid_n,
    );
    // Upper valve inner mantle underside
    {
        let pts = [
            [1.0, 2.5, 2.0],
            [15.0, 2.5, 2.0],
            [15.0, 2.5, 14.0],
            [1.0, 2.5, 14.0],
        ]
        .map(|p| {
            let t = lid_p(p);
            [fx + t[0] * PX, fy + t[1] * PX, fz + t[2] * PX]
        });
        push_quad_face_uvs(
            buffers,
            pts,
            lid_n([0.0, -1.0, 0.0]),
            mantle_layer,
            frame_count,
            tint,
            uv_rect(uv_mantle, 16.0),
        );
    }

    // Iridescent 3D pearl nested on the lower mantle when open and ready to harvest
    if is_open && has_pearl {
        let uv_pearl = [0.0, 0.0, 2.0, 2.0];
        push_uv_box_transformed(
            buffers,
            fx,
            fy,
            fz,
            [6.5, 2.5, 6.5],
            [9.5, 5.5, 9.5],
            16.0,
            uv_pearl,
            uv_pearl,
            uv_pearl,
            uv_pearl,
            uv_pearl,
            uv_pearl,
            mantle_layer,
            frame_count,
            tint,
            xform_p,
            xform_n,
        );
    }
}

/// Emits a double-sided arbitrary quad with explicit per-vertex UVs in 0..16 texel space,
/// transformed around an optional axis/origin and rotated by `block_rot` quarter-turns around Y.
#[allow(clippy::too_many_arguments)]
fn emit_transformed_double_quad(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    raw_pts: [[f32; 3]; 4],
    raw_uvs: [[f32; 2]; 4],
    origin: [f32; 3],
    axis: u8,
    angle_deg: f32,
    block_rot: u8,
    layer: u16,
    frame_count: f32,
    tint: [f32; 4],
) {
    let pts = raw_pts.map(|p| {
        let r = if angle_deg != 0.0 {
            rot_around_axis_deg(p, origin, axis, angle_deg)
        } else {
            p
        };
        let t = rot_y_px(r, block_rot);
        [fx + t[0] * PX, fy + t[1] * PX, fz + t[2] * PX]
    });
    let uvs = raw_uvs.map(|uv| [uv[0] / 16.0, uv[1] / 16.0]);
    let uvs_rev = [uvs[3], uvs[2], uvs[1], uvs[0]];
    let n_up = [0.0, 1.0, 0.0];
    push_quad_face_uvs(buffers, pts, n_up, layer, frame_count, tint, uvs);
    push_quad_face_uvs(
        buffers,
        [pts[3], pts[2], pts[1], pts[0]],
        n_up,
        layer,
        frame_count,
        tint,
        uvs_rev,
    );
}

/// 3D Aloe rosette: 4 lower splayed blades + 4 steeper inner blades.
#[allow(clippy::too_many_arguments)]
pub fn mesh_aloe(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    layer: u16,
    frame_count: f32,
) {
    let rot = orientation & 3;
    let tint = [1.0, 1.0, 1.0, 6.0];
    let origin = [8.0, 0.0, 8.0];
    for pitch in [-40.0_f32, -70.0_f32] {
        for yaw in [0.0_f32, 90.0_f32, 180.0_f32, 270.0_f32] {
            emit_angled_horizontal_leaf(
                buffers,
                fx,
                fy,
                fz,
                [0.0, 0.0, 8.0],
                [16.0, 0.0, 24.0],
                origin,
                pitch,
                yaw,
                rot,
                [0.0, 16.0, 16.0, 0.0],
                layer,
                frame_count,
                tint,
            );
        }
    }
}

/// 4-plane star cross flower (2 full-span diagonals + 2 cardinal planes).
#[allow(clippy::too_many_arguments)]
pub fn mesh_flower_star(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    layer: u16,
    frame_count: f32,
) {
    let tint = [1.0, 1.0, 1.0, 5.0];
    let uv = [[0.0, 16.0], [16.0, 16.0], [16.0, 0.0], [0.0, 0.0]];
    let origin = [8.0, 8.0, 8.0];
    // 2 full-width diagonal planes
    for angle in [45.0_f32, -45.0_f32] {
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [-3.3137, 0.0, 8.0],
                [19.3137, 0.0, 8.0],
                [19.3137, 16.0, 8.0],
                [-3.3137, 16.0, 8.0],
            ],
            uv,
            origin,
            1,
            angle,
            0,
            layer,
            frame_count,
            tint,
        );
    }
    // 2 cardinal planes
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [0.0, 0.0, 8.0],
            [16.0, 0.0, 8.0],
            [16.0, 16.0, 8.0],
            [0.0, 16.0, 8.0],
        ],
        uv,
        origin,
        1,
        0.0,
        0,
        layer,
        frame_count,
        tint,
    );
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [8.0, 0.0, 0.0],
            [8.0, 0.0, 16.0],
            [8.0, 16.0, 16.0],
            [8.0, 16.0, 0.0],
        ],
        uv,
        origin,
        1,
        0.0,
        0,
        layer,
        frame_count,
        tint,
    );
}

/// 4 outward-tilted vertical stem planes forming an airy cluster.
#[allow(clippy::too_many_arguments)]
pub fn mesh_flower_splayed(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    layer: u16,
    frame_count: f32,
) {
    let tint = [1.0, 1.0, 1.0, 5.0];
    let uv = [[0.0, 16.0], [16.0, 16.0], [16.0, 0.0], [0.0, 0.0]];
    // West (-X tilt)
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [4.0, -0.5, 0.0],
            [4.0, -0.5, 16.0],
            [4.0, 15.5, 16.0],
            [4.0, 15.5, 0.0],
        ],
        uv,
        [4.0, 6.0, 8.0],
        2,
        22.5,
        0,
        layer,
        frame_count,
        tint,
    );
    // East (+X tilt)
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [12.0, -0.5, 0.0],
            [12.0, -0.5, 16.0],
            [12.0, 15.5, 16.0],
            [12.0, 15.5, 0.0],
        ],
        uv,
        [12.0, 6.0, 8.0],
        2,
        -22.5,
        0,
        layer,
        frame_count,
        tint,
    );
    // North (-Z tilt)
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [0.0, -0.5, 4.0],
            [16.0, -0.5, 4.0],
            [16.0, 15.5, 4.0],
            [0.0, 15.5, 4.0],
        ],
        uv,
        [8.0, 6.0, 4.0],
        0,
        -22.5,
        0,
        layer,
        frame_count,
        tint,
    );
    // South (+Z tilt)
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [0.0, -0.5, 12.0],
            [16.0, -0.5, 12.0],
            [16.0, 15.5, 12.0],
            [0.0, 15.5, 12.0],
        ],
        uv,
        [8.0, 6.0, 12.0],
        0,
        22.5,
        0,
        layer,
        frame_count,
        tint,
    );
}

/// Cupped 4-petal rosette blossom with central diagonal cross.
#[allow(clippy::too_many_arguments)]
pub fn mesh_flower_rosette(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    layer: u16,
    frame_count: f32,
) {
    let tint = [1.0, 1.0, 1.0, 6.0];
    // West petal (-X edge lifted, v=1 at center x=9, v=0 at outer tip x=-7)
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [-7.0, 2.5, 16.0],
            [9.0, 2.5, 16.0],
            [9.0, 2.5, 0.0],
            [-7.0, 2.5, 0.0],
        ],
        [[0.0, 0.0], [0.0, 16.0], [16.0, 16.0], [16.0, 0.0]],
        [2.0, 3.0, 8.0],
        2,
        -22.5,
        0,
        layer,
        frame_count,
        tint,
    );
    // East petal (+X edge lifted, v=1 at center x=7, v=0 at outer tip x=23)
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [7.0, 3.0, 16.0],
            [23.0, 3.0, 16.0],
            [23.0, 3.0, 0.0],
            [7.0, 3.0, 0.0],
        ],
        [[0.0, 16.0], [0.0, 0.0], [16.0, 0.0], [16.0, 16.0]],
        [15.0, 4.0, 8.0],
        2,
        22.5,
        0,
        layer,
        frame_count,
        tint,
    );
    // North petal (-Z edge lifted, v=1 at center z=9, v=0 at outer tip z=-7)
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [0.0, 2.5, 9.0],
            [16.0, 2.5, 9.0],
            [16.0, 2.5, -7.0],
            [0.0, 2.5, -7.0],
        ],
        [[0.0, 16.0], [16.0, 16.0], [16.0, 0.0], [0.0, 0.0]],
        [8.0, 3.0, 2.0],
        0,
        22.5,
        0,
        layer,
        frame_count,
        tint,
    );
    // South petal (+Z edge lifted, v=1 at center z=7, v=0 at outer tip z=23)
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [0.0, 2.5, 23.0],
            [16.0, 2.5, 23.0],
            [16.0, 2.5, 7.0],
            [0.0, 2.5, 7.0],
        ],
        [[16.0, 0.0], [0.0, 0.0], [0.0, 16.0], [16.0, 16.0]],
        [8.0, 3.0, 14.0],
        0,
        -22.5,
        0,
        layer,
        frame_count,
        tint,
    );
    // Central diagonal cross
    let uv = [[0.0, 16.0], [16.0, 16.0], [16.0, 0.0], [0.0, 0.0]];
    for angle in [45.0_f32, -45.0_f32] {
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [8.0, 0.0, 0.0],
                [8.0, 0.0, 16.0],
                [8.0, 16.0, 16.0],
                [8.0, 16.0, 0.0],
            ],
            uv,
            [8.0, 7.0, 8.0],
            1,
            angle,
            0,
            layer,
            frame_count,
            tint,
        );
    }
}

/// Tall diagonal cross flower surrounded by 4 tilted basal leaf or petal cards.
#[allow(clippy::too_many_arguments)]
pub fn mesh_flower_basal(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    side_layer: u16,
    top_layer: u16,
    is_poppy: bool,
    frame_count: f32,
) {
    let cross_tint = [1.0, 1.0, 1.0, 5.0];
    let basal_tint = [1.0, 1.0, 1.0, 6.0];
    let uv_cross = [[0.0, 16.0], [16.0, 16.0], [16.0, 0.0], [0.0, 0.0]];
    let origin = [8.0, 8.0, 8.0];
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [8.0, 0.0, -1.2],
            [8.0, 0.0, 16.8],
            [8.0, 18.0, 16.8],
            [8.0, 18.0, -1.2],
        ],
        uv_cross,
        origin,
        1,
        45.0,
        0,
        side_layer,
        frame_count,
        cross_tint,
    );
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [-1.0, 0.0, 8.0],
            [17.0, 0.0, 8.0],
            [17.0, 18.0, 8.0],
            [-1.0, 18.0, 8.0],
        ],
        uv_cross,
        origin,
        1,
        45.0,
        0,
        side_layer,
        frame_count,
        cross_tint,
    );

    if is_poppy {
        // Poppy fallen/low cupped petal ring
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [-3.0, 3.25, 17.0],
                [7.0, 3.25, 17.0],
                [7.0, 3.25, -1.0],
                [-3.0, 3.25, -1.0],
            ],
            [[0.0, 12.0], [0.0, 4.0], [16.0, 4.0], [16.0, 12.0]],
            [-2.0, 3.25, 8.0],
            2,
            22.5,
            0,
            top_layer,
            frame_count,
            basal_tint,
        );
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [9.0, 3.25, 17.0],
                [19.0, 3.25, 17.0],
                [19.0, 3.25, -1.0],
                [9.0, 3.25, -1.0],
            ],
            [[16.0, 4.0], [16.0, 12.0], [0.0, 12.0], [0.0, 4.0]],
            [18.0, 3.25, 8.0],
            2,
            -22.5,
            0,
            top_layer,
            frame_count,
            basal_tint,
        );
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [-1.0, 2.25, 19.0],
                [17.0, 2.25, 19.0],
                [17.0, 2.25, 9.0],
                [-1.0, 2.25, 9.0],
            ],
            [[16.0, 4.0], [0.0, 4.0], [0.0, 12.0], [16.0, 12.0]],
            [8.0, 2.25, 17.0],
            0,
            22.5,
            0,
            top_layer,
            frame_count,
            basal_tint,
        );
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [-1.0, 2.25, 7.0],
                [17.0, 2.25, 7.0],
                [17.0, 2.25, -3.0],
                [-1.0, 2.25, -3.0],
            ],
            [[0.0, 12.0], [16.0, 12.0], [16.0, 4.0], [0.0, 4.0]],
            [8.0, 2.25, -1.0],
            0,
            -22.5,
            0,
            top_layer,
            frame_count,
            basal_tint,
        );
    } else {
        // Dandelion basal leaf rosette
        let b_origin = [8.0, 0.25, 8.0];
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [-1.0, 0.25, 10.0],
                [17.0, 0.25, 10.0],
                [17.0, 0.25, 0.0],
                [-1.0, 0.25, 0.0],
            ],
            [[0.0, 4.0], [16.0, 4.0], [16.0, 12.0], [0.0, 12.0]],
            b_origin,
            0,
            22.5,
            0,
            top_layer,
            frame_count,
            basal_tint,
        );
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [7.0, 0.25, 17.0],
                [17.0, 0.25, 17.0],
                [17.0, 0.25, -1.0],
                [7.0, 0.25, -1.0],
            ],
            [[4.0, 16.0], [12.0, 16.0], [12.0, 0.0], [4.0, 0.0]],
            b_origin,
            2,
            22.5,
            0,
            top_layer,
            frame_count,
            basal_tint,
        );
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [-1.0, 0.25, 16.0],
                [17.0, 0.25, 16.0],
                [17.0, 0.25, 6.0],
                [-1.0, 0.25, 6.0],
            ],
            [[0.0, 12.0], [16.0, 12.0], [16.0, 4.0], [0.0, 4.0]],
            b_origin,
            0,
            -22.5,
            0,
            top_layer,
            frame_count,
            basal_tint,
        );
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [-1.0, 0.25, 17.0],
                [9.0, 0.25, 17.0],
                [9.0, 0.25, -1.0],
                [-1.0, 0.25, -1.0],
            ],
            [[4.0, 16.0], [12.0, 16.0], [12.0, 0.0], [4.0, 0.0]],
            b_origin,
            2,
            -22.5,
            0,
            top_layer,
            frame_count,
            basal_tint,
        );
    }
}

/// Wall-mounted epiphyte orchid with 2 angled leaf planes and 2 cascading bloom sprays.
#[allow(clippy::too_many_arguments)]
pub fn mesh_flower_epiphyte(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    spray_a_layer: u16,
    spray_b_layer: u16,
    base_layer: u16,
    frame_count: f32,
) {
    let rot = orientation & 3;
    let tint = [1.0, 1.0, 1.0, 6.0];
    let uv = [[0.0, 16.0], [16.0, 16.0], [16.0, 0.0], [0.0, 0.0]];
    // Basal crossed leaf planes anchored against Z=0 wall face
    for angle in [45.0_f32, -45.0_f32] {
        emit_transformed_double_quad(
            buffers,
            fx,
            fy,
            fz,
            [
                [8.0, 0.0, 0.0],
                [8.0, 0.0, 16.0],
                [8.0, 16.0, 16.0],
                [8.0, 16.0, 0.0],
            ],
            uv,
            [8.0, 8.0, 0.0],
            2,
            angle,
            rot,
            base_layer,
            frame_count,
            tint,
        );
    }
    // Spray B
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [3.0, -2.0, 9.5],
            [19.0, -2.0, 9.5],
            [19.0, 14.0, 9.5],
            [3.0, 14.0, 9.5],
        ],
        uv,
        [4.0, 12.0, 9.5],
        1,
        30.0,
        rot,
        spray_b_layer,
        frame_count,
        tint,
    );
    // Spray A
    emit_transformed_double_quad(
        buffers,
        fx,
        fy,
        fz,
        [
            [-2.0, -2.0, 7.0],
            [14.0, -2.0, 7.0],
            [14.0, 14.0, 7.0],
            [-2.0, 14.0, 7.0],
        ],
        uv,
        [8.0, 14.0, 7.0],
        1,
        -30.0,
        rot,
        spray_a_layer,
        frame_count,
        tint,
    );
}

#[inline]
fn sheet_dir_to_bit(dir: IVec3) -> u8 {
    if dir == IVec3::NEG_Z {
        0x01
    } else if dir == IVec3::X {
        0x02
    } else if dir == IVec3::Z {
        0x04
    } else if dir == IVec3::NEG_X {
        0x08
    } else if dir == IVec3::Y {
        0x10
    } else if dir == IVec3::NEG_Y {
        0x20
    } else {
        0
    }
}

#[inline]
fn sheet_effective_mask(voxel: Voxel, shape: BlockShape, orientation: u8) -> u8 {
    if shape == BlockShape::ConnectedSheet {
        let m = orientation & 0x3F;
        if m == 0 { 0x20 } else { m }
    } else if voxel == Voxel::AquaPondweedMat {
        0x20
    } else {
        0
    }
}

#[inline]
fn push_double_sided_uv_quad(
    buffers: &mut MeshBuffers,
    verts: [[f32; 3]; 4],
    normal: [f32; 3],
    uvs: [[f32; 2]; 4],
    layer: u16,
    frame_count: f32,
    tint: [f32; 4],
) {
    push_quad_face_uvs(buffers, verts, normal, layer, frame_count, tint, uvs);
    let rev_verts = [verts[3], verts[2], verts[1], verts[0]];
    let rev_uvs = [uvs[3], uvs[2], uvs[1], uvs[0]];
    let rev_n = [-normal[0], -normal[1], -normal[2]];
    push_quad_face_uvs(buffers, rev_verts, rev_n, layer, frame_count, tint, rev_uvs);
}

/// Renders multi-face 2x2 connected sheets (`AquaAlgae`, `VegeMossClump`, `VegeLichen`,
/// `AquaPondweedMat`) and 3D layered `VegeIvy`.
///
/// Orientation bits:
/// - `0..6`: attached face mask (`0x01=N(-Z)`, `0x02=E(+X)`, `0x04=S(+Z)`, `0x08=W(-X)`, `0x10=Up(+Y)`, `0x20=Down(-Y)`).
/// - `0x40`: special active state (Algae tuft, Lichen sprouted fruiting cups, Ivy flowering).
#[allow(clippy::too_many_arguments)]
pub fn mesh_connected_sheet(
    world: &impl VoxelAccess,
    world_pos: IVec3,
    buffers: &mut MeshBuffers,
    voxel: Voxel,
    shape: BlockShape,
    orientation: u8,
    fx: f32,
    fy: f32,
    fz: f32,
    sheets: &crate::meshing::textures::ConnectedSheetLayers,
    tint: [f32; 4],
) {
    use crate::meshing::textures::ConnectedSheetLayers;

    let mask = sheet_effective_mask(voxel, shape, orientation);
    let active_state = (orientation & 0x40) != 0;
    let base_tint = if voxel == Voxel::AquaAlgae {
        [tint[0], tint[1], tint[2], 2.4]
    } else {
        [1.0, 1.0, 1.0, 2.4]
    };

    // (bit, face_idx, solid_dir, right_dir, up_dir, origin, normal)
    const FACES: [(u8, u8, IVec3, IVec3, IVec3, [f32; 3], [f32; 3]); 6] = [
        (
            0x01,
            0,
            IVec3::NEG_Z,
            IVec3::X,
            IVec3::Y,
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
        ),
        (
            0x02,
            1,
            IVec3::X,
            IVec3::Z,
            IVec3::Y,
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
        ),
        (
            0x04,
            2,
            IVec3::Z,
            IVec3::NEG_X,
            IVec3::Y,
            [1.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ),
        (
            0x08,
            3,
            IVec3::NEG_X,
            IVec3::NEG_Z,
            IVec3::Y,
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
        ),
        (
            0x10,
            4,
            IVec3::Y,
            IVec3::X,
            IVec3::Z,
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
        ),
        (
            0x20,
            5,
            IVec3::NEG_Y,
            IVec3::X,
            IVec3::NEG_Z,
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0],
        ),
    ];

    let emit_face_quad = |buffers: &mut MeshBuffers,
                          origin: [f32; 3],
                          normal: [f32; 3],
                          right: IVec3,
                          up: IVec3,
                          inset: f32,
                          u0: f32,
                          u1: f32,
                          v_bot: f32,
                          v_top: f32,
                          uvs: [[f32; 2]; 4],
                          layer: u16,
                          fc: f32,
                          color: [f32; 4]| {
        let rf = [right.x as f32, right.y as f32, right.z as f32];
        let uf = [up.x as f32, up.y as f32, up.z as f32];
        let pt = |u: f32, v: f32| -> [f32; 3] {
            [
                fx + origin[0] + normal[0] * inset + rf[0] * u + uf[0] * v,
                fy + origin[1] + normal[1] * inset + rf[1] * u + uf[1] * v,
                fz + origin[2] + normal[2] * inset + rf[2] * u + uf[2] * v,
            ]
        };
        push_double_sided_uv_quad(
            buffers,
            [pt(u0, v_bot), pt(u1, v_bot), pt(u1, v_top), pt(u0, v_top)],
            normal,
            uvs,
            layer,
            fc,
            color,
        );
    };

    // --- Case B: 3D Multi-Layer Ivy ---
    if voxel == Voxel::VegeIvy {
        let Some(base_info) = sheets.ivy_base else {
            return;
        };
        for &(bit, face_idx, solid_dir, right, up, origin, normal) in &FACES {
            if (mask & bit) == 0 || bit == 0x10 {
                continue;
            }
            let face_pos = world_pos;
            if bit == 0x20 {
                // Ground ivy: 4 low radiating 22.5-degree bush fans anchored at center
                let bush_info = sheets.ivy_bush.unwrap_or(base_info);
                let (l_bush, fc_bush) = ConnectedSheetLayers::pick_variant(bush_info, face_pos, 5);
                for &(axis, angle, quad, uv_px) in &[
                    (
                        2u8,
                        22.5_f32,
                        [
                            [8.0, 0.25, 0.0],
                            [24.0, 0.25, 0.0],
                            [24.0, 0.25, 16.0],
                            [8.0, 0.25, 16.0],
                        ],
                        [[0.0, 16.0], [0.0, 0.0], [16.0, 0.0], [16.0, 16.0]],
                    ),
                    (
                        2u8,
                        -22.5_f32,
                        [
                            [-8.0, 0.25, 0.0],
                            [8.0, 0.25, 0.0],
                            [8.0, 0.25, 16.0],
                            [-8.0, 0.25, 16.0],
                        ],
                        [[0.0, 0.0], [0.0, 16.0], [16.0, 16.0], [16.0, 0.0]],
                    ),
                    (
                        0u8,
                        -22.5_f32,
                        [
                            [0.0, 0.25, 8.0],
                            [16.0, 0.25, 8.0],
                            [16.0, 0.25, 24.0],
                            [0.0, 0.25, 24.0],
                        ],
                        [[0.0, 16.0], [16.0, 16.0], [16.0, 0.0], [0.0, 0.0]],
                    ),
                    (
                        0u8,
                        22.5_f32,
                        [
                            [0.0, 0.25, -8.0],
                            [16.0, 0.25, -8.0],
                            [16.0, 0.25, 8.0],
                            [0.0, 0.25, 8.0],
                        ],
                        [[0.0, 0.0], [16.0, 0.0], [16.0, 16.0], [0.0, 16.0]],
                    ),
                ] {
                    emit_transformed_double_quad(
                        buffers,
                        fx,
                        fy,
                        fz,
                        quad,
                        uv_px,
                        [8.0, 0.25, 8.0],
                        axis,
                        angle,
                        0,
                        l_bush,
                        fc_bush,
                        base_tint,
                    );
                }
                continue;
            }

            // Detect tip: true if no ivy directly above on this same wall face
            let above_pos = world_pos + IVec3::Y;
            let has_above_same = world.get_voxel(above_pos) == Some(Voxel::VegeIvy) && {
                let (ns, no) = world.get_shape(above_pos);
                (sheet_effective_mask(Voxel::VegeIvy, ns, no) & bit) != 0
            };
            let above_wrap = above_pos + solid_dir;
            let has_above_wrap = world.get_voxel(above_wrap) == Some(Voxel::VegeIvy) && {
                let (ns, no) = world.get_shape(above_wrap);
                (sheet_effective_mask(Voxel::VegeIvy, ns, no) & 0x20) != 0
            };
            let is_tip = !has_above_same && !has_above_wrap;

            let back_info = if is_tip {
                sheets.ivy_top.unwrap_or(base_info)
            } else {
                base_info
            };
            let (l_back, fc_back) =
                ConnectedSheetLayers::pick_variant(back_info, face_pos, face_idx);
            let full_uv = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
            emit_face_quad(
                buffers,
                origin,
                normal,
                right,
                up,
                0.8 / 16.0,
                0.0,
                1.0,
                0.0,
                1.0,
                full_uv,
                l_back,
                fc_back,
                base_tint,
            );

            let front_opt = if is_tip {
                sheets.ivy_top_front.or(sheets.ivy_front)
            } else {
                sheets.ivy_front
            };
            if let Some(front_info) = front_opt {
                let (l_front, fc_front) =
                    ConnectedSheetLayers::pick_variant(front_info, face_pos, face_idx);
                emit_face_quad(
                    buffers,
                    origin,
                    normal,
                    right,
                    up,
                    1.8 / 16.0,
                    0.0,
                    1.0,
                    0.0,
                    1.0,
                    full_uv,
                    l_front,
                    fc_front,
                    base_tint,
                );
            }

            if active_state {
                let flw_opt = if is_tip {
                    sheets.ivy_flowers_top.or(sheets.ivy_flowers)
                } else {
                    sheets.ivy_flowers
                };
                if let Some(flw_info) = flw_opt {
                    let (l_flw, fc_flw) =
                        ConnectedSheetLayers::pick_variant(flw_info, face_pos, face_idx);
                    emit_face_quad(
                        buffers,
                        origin,
                        normal,
                        right,
                        up,
                        2.1 / 16.0,
                        0.0,
                        1.0,
                        0.0,
                        1.0,
                        full_uv,
                        l_flw,
                        fc_flw,
                        base_tint,
                    );
                }
            }
        }
        return;
    }

    // --- Case A: 2x2 Quadrant Connected Sheets (Algae, MossClump, Lichen, PondweedMat) ---
    let quads_opt = match voxel {
        Voxel::AquaAlgae => sheets.algae,
        Voxel::VegeMossClump => sheets.moss_clump,
        Voxel::VegeArcticMossClump => sheets.arctic_moss_clump,
        Voxel::VegeLichen => sheets.lichen,
        Voxel::AquaPondweedMat => sheets.pondweed_mat,
        _ => None,
    };
    let Some(quads) = quads_opt else {
        return;
    };

    let has_face_at = |pos: IVec3, fbit: u8| -> bool {
        world.get_voxel(pos) == Some(voxel) && {
            let (ns, no) = world.get_shape(pos);
            (sheet_effective_mask(voxel, ns, no) & fbit) != 0
        }
    };

    let inset = if voxel == Voxel::AquaPondweedMat {
        0.04
    } else {
        0.22 / 16.0
    };

    for &(bit, face_idx, solid_dir, right, up, origin, normal) in &FACES {
        if (mask & bit) == 0 {
            continue;
        }
        if voxel == Voxel::AquaPondweedMat && bit != 0x20 {
            continue;
        }

        let dir_connected = |d: IVec3| -> bool {
            let inner_bit = sheet_dir_to_bit(d);
            if voxel != Voxel::AquaPondweedMat && (mask & inner_bit) != 0 {
                return true;
            }
            if has_face_at(world_pos + d, bit) {
                return true;
            }
            if voxel != Voxel::AquaPondweedMat {
                let wrap_bit = sheet_dir_to_bit(-d);
                if wrap_bit != 0 && has_face_at(world_pos + d + solid_dir, wrap_bit) {
                    return true;
                }
            }
            false
        };

        let proj_axis = |mn: Vec3, mx: Vec3, axis: IVec3| -> (f32, f32) {
            if axis.x > 0 {
                (mn.x, mx.x)
            } else if axis.x < 0 {
                (1.0 - mx.x, 1.0 - mn.x)
            } else if axis.y > 0 {
                (mn.y, mx.y)
            } else if axis.y < 0 {
                (1.0 - mx.y, 1.0 - mn.y)
            } else if axis.z > 0 {
                (mn.z, mx.z)
            } else {
                (1.0 - mx.z, 1.0 - mn.z)
            }
        };

        let (sup_shape, sup_orient) = world.get_shape(world_pos + solid_dir);
        let conforms = voxel != Voxel::AquaPondweedMat
            && matches!(
                sup_shape,
                BlockShape::Slab | BlockShape::Stair | BlockShape::Column
            );

        if !conforms {
            // Fast path: full opaque support block (or pondweed mat)
            for qy in 0u8..2 {
                for qx in 0u8..2 {
                    let h_dir = if qx == 0 { -right } else { right };
                    let v_dir = if qy == 0 { up } else { -up };
                    let side_conn = dir_connected(h_dir);
                    let end_conn = dir_connected(v_dir);
                    let part_idx = if side_conn && end_conn {
                        if has_face_at(world_pos + h_dir + v_dir, bit) {
                            0 // full dense interior (both orthogonal + diagonal connected)
                        } else {
                            1 // _inner (both orthogonal connected, diagonal missing -> concave corner)
                        }
                    } else if side_conn && !end_conn {
                        if qy == 0 { 4 } else { 5 } // _u (top edge open) / _d (bottom edge open)
                    } else if !side_conn && end_conn {
                        if qx == 0 { 2 } else { 3 } // _w (west edge open) / _e (east edge open)
                    } else {
                        match (qx, qy) {
                            (0, 0) => 6, // _wu (isolated top-left rounded corner)
                            (1, 0) => 7, // _eu (isolated top-right rounded corner)
                            (0, 1) => 8, // _wd (isolated bottom-left rounded corner)
                            _ => 9,      // _ed (isolated bottom-right rounded corner)
                        }
                    };
                    let (layer, fc) = ConnectedSheetLayers::pick_variant(
                        quads.parts[part_idx],
                        world_pos,
                        face_idx,
                    );
                    let u0 = qx as f32 * 0.5;
                    let u1 = u0 + 0.5;
                    let v_bot = (1 - qy) as f32 * 0.5;
                    let v_top = v_bot + 0.5;
                    let tv0 = qy as f32 * 0.5;
                    let tv1 = tv0 + 0.5;
                    let uvs = [[u0, tv1], [u1, tv1], [u1, tv0], [u0, tv0]];
                    emit_face_quad(
                        buffers, origin, normal, right, up, inset, u0, u1, v_bot, v_top, uvs,
                        layer, fc, base_tint,
                    );
                }
            }
        } else {
            // Conforming path: clip & inset quadrants against Slab / Stair / Column local_boxes
            let (b1, b2_opt) = sup_shape.local_boxes(sup_orient);
            let mut boxes = [(0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32); 2];
            let mut box_count = 0usize;
            for b in [Some(b1), b2_opt].into_iter().flatten() {
                let (bu0, bu1) = proj_axis(b[0], b[1], right);
                let (bv0, bv1) = proj_axis(b[0], b[1], up);
                let (d_min, _) = proj_axis(b[0], b[1], solid_dir);
                boxes[box_count] = (bu0, bu1, bv0, bv1, d_min);
                box_count += 1;
            }

            let mut q_depth: [[Option<f32>; 2]; 2] = [[None; 2]; 2];
            for qy in 0u8..2 {
                for qx in 0u8..2 {
                    let u0 = qx as f32 * 0.5;
                    let u1 = u0 + 0.5;
                    let v_bot = (1 - qy) as f32 * 0.5;
                    let v_top = v_bot + 0.5;

                    let mut best: Option<(f32, f32, f32, f32, f32)> = None;
                    for &(bu0, bu1, bv0, bv1, d_min) in &boxes[..box_count] {
                        let cu0 = u0.max(bu0);
                        let cu1 = u1.min(bu1);
                        let cv0 = v_bot.max(bv0);
                        let cv1 = v_top.min(bv1);
                        if cu1 - cu0 > 0.001
                            && cv1 - cv0 > 0.001
                            && best.is_none_or(|b| d_min < b.4)
                        {
                            best = Some((cu0, cu1, cv0, cv1, d_min));
                        }
                    }
                    let Some((cu0, cu1, cv0, cv1, d_min)) = best else {
                        continue;
                    };
                    q_depth[qy as usize][qx as usize] = Some(d_min);

                    let h_dir = if qx == 0 { -right } else { right };
                    let v_dir = if qy == 0 { up } else { -up };
                    let side_conn = dir_connected(h_dir);
                    let end_conn = dir_connected(v_dir);
                    let part_idx = if side_conn && end_conn {
                        if has_face_at(world_pos + h_dir + v_dir, bit) {
                            0
                        } else {
                            1
                        }
                    } else if side_conn && !end_conn {
                        if qy == 0 { 4 } else { 5 }
                    } else if !side_conn && end_conn {
                        if qx == 0 { 2 } else { 3 }
                    } else {
                        match (qx, qy) {
                            (0, 0) => 6,
                            (1, 0) => 7,
                            (0, 1) => 8,
                            _ => 9,
                        }
                    };
                    let (layer, fc) = ConnectedSheetLayers::pick_variant(
                        quads.parts[part_idx],
                        world_pos,
                        face_idx,
                    );
                    let tu0 = cu0;
                    let tu1 = cu1;
                    let tv0 = 1.0 - cv1;
                    let tv1 = 1.0 - cv0;
                    let uvs = [[tu0, tv1], [tu1, tv1], [tu1, tv0], [tu0, tv0]];
                    let eff_inset = inset - d_min;
                    emit_face_quad(
                        buffers, origin, normal, right, up, eff_inset, cu0, cu1, cv0, cv1, uvs,
                        layer, fc, base_tint,
                    );
                }
            }

            // Stair vertical step riser bridging across internal quadrant depth jumps
            if sup_shape == BlockShape::Stair {
                let (l_riser, fc_riser) =
                    ConnectedSheetLayers::pick_variant(quads.parts[0], world_pos, face_idx);
                let rf = [right.x as f32, right.y as f32, right.z as f32];
                let uf = [up.x as f32, up.y as f32, up.z as f32];
                let pt_at = |u: f32, v: f32, off_n: f32| -> [f32; 3] {
                    [
                        fx + origin[0] + rf[0] * u + uf[0] * v + normal[0] * off_n,
                        fy + origin[1] + rf[1] * u + uf[1] * v + normal[1] * off_n,
                        fz + origin[2] + rf[2] * u + uf[2] * v + normal[2] * off_n,
                    ]
                };
                // Horizontal seams (u = 0.5, along v)
                for (qy, row) in q_depth.iter().enumerate() {
                    if let (Some(d0), Some(d1)) = (row[0], row[1])
                        && (d0 - d1).abs() > 0.25
                    {
                        let v_bot = (1 - qy) as f32 * 0.5;
                        let v_top = v_bot + 0.5;
                        let n_hi = inset - d0.min(d1);
                        let n_lo = inset - d0.max(d1);
                        let rn = if d0 < d1 {
                            rf
                        } else {
                            [-rf[0], -rf[1], -rf[2]]
                        };
                        let ruv = [[0.0, 0.5], [0.5, 0.5], [0.5, 0.0], [0.0, 0.0]];
                        push_double_sided_uv_quad(
                            buffers,
                            [
                                pt_at(0.5, v_bot, n_lo),
                                pt_at(0.5, v_top, n_lo),
                                pt_at(0.5, v_top, n_hi),
                                pt_at(0.5, v_bot, n_hi),
                            ],
                            rn,
                            ruv,
                            l_riser,
                            fc_riser,
                            base_tint,
                        );
                    }
                }
                // Vertical seams (v = 0.5, along u)
                for qx in 0usize..2 {
                    if let (Some(d0), Some(d1)) = (q_depth[0][qx], q_depth[1][qx])
                        && (d0 - d1).abs() > 0.25
                    {
                        let u0 = qx as f32 * 0.5;
                        let u1 = u0 + 0.5;
                        let n_hi = inset - d0.min(d1);
                        let n_lo = inset - d0.max(d1);
                        let rn = if d0 < d1 {
                            [-uf[0], -uf[1], -uf[2]]
                        } else {
                            uf
                        };
                        let ruv = [[0.0, 0.5], [0.5, 0.5], [0.5, 0.0], [0.0, 0.0]];
                        push_double_sided_uv_quad(
                            buffers,
                            [
                                pt_at(u0, 0.5, n_lo),
                                pt_at(u1, 0.5, n_lo),
                                pt_at(u1, 0.5, n_hi),
                                pt_at(u0, 0.5, n_hi),
                            ],
                            rn,
                            ruv,
                            l_riser,
                            fc_riser,
                            base_tint,
                        );
                    }
                }
            }
        }

        // Special 3D overlay: Lichen sprouted fruiting cups on active faces
        if voxel == Voxel::VegeLichen
            && active_state
            && let Some(sp_info) = sheets.lichen_sprouted
        {
            let (l_sp, fc_sp) = ConnectedSheetLayers::pick_variant(sp_info, world_pos, face_idx);
            let rf = [right.x as f32, right.y as f32, right.z as f32];
            let uf = [up.x as f32, up.y as f32, up.z as f32];
            for &(cu, cv) in &[(0.28f32, 0.24f32), (0.72f32, 0.76f32)] {
                let s = 0.11f32;
                let h = 0.14f32;
                let pt = |du: f32, dv: f32, dn: f32| -> [f32; 3] {
                    [
                        fx + origin[0]
                            + rf[0] * (cu + du)
                            + uf[0] * (cv + dv)
                            + normal[0] * (inset + dn),
                        fy + origin[1]
                            + rf[1] * (cu + du)
                            + uf[1] * (cv + dv)
                            + normal[1] * (inset + dn),
                        fz + origin[2]
                            + rf[2] * (cu + du)
                            + uf[2] * (cv + dv)
                            + normal[2] * (inset + dn),
                    ]
                };
                let uv_cup = [
                    [11.0 / 16.0, 3.0 / 16.0],
                    [14.0 / 16.0, 3.0 / 16.0],
                    [14.0 / 16.0, 0.0],
                    [11.0 / 16.0, 0.0],
                ];
                push_double_sided_uv_quad(
                    buffers,
                    [
                        pt(-s, 0.0, 0.0),
                        pt(s, 0.0, 0.0),
                        pt(s, h, h * 0.55),
                        pt(-s, h, h * 0.55),
                    ],
                    normal,
                    uv_cup,
                    l_sp,
                    fc_sp,
                    base_tint,
                );
                push_double_sided_uv_quad(
                    buffers,
                    [
                        pt(-s, 0.0, 0.0),
                        pt(s, 0.0, 0.0),
                        pt(s, -h, h * 0.55),
                        pt(-s, -h, h * 0.55),
                    ],
                    normal,
                    uv_cup,
                    l_sp,
                    fc_sp,
                    base_tint,
                );
            }
        }
    }

    let floor_tuft_y = {
        let (fs, fo) = world.get_shape(world_pos - IVec3::Y);
        if fs == BlockShape::Slab && fo % 6 == 0 {
            fy - 0.5
        } else {
            fy
        }
    };

    // Special 3D overlay: Algae tuft on floor
    if voxel == Voxel::AquaAlgae
        && active_state
        && (mask & 0x20) != 0
        && let Some(tuft_info) = sheets.algae_tuft
    {
        let (l_tuft, fc_tuft) = ConnectedSheetLayers::pick_variant(tuft_info, world_pos, 5);
        mesh_cross_billboard_oriented(buffers, fx, floor_tuft_y, fz, 0, l_tuft, fc_tuft, base_tint);
    }

    // Special 3D overlay: Moss Clump tuft on floor
    if voxel == Voxel::VegeMossClump
        && active_state
        && (mask & 0x20) != 0
        && let Some(tuft_info) = sheets.moss_clump_tuft
    {
        let (l_tuft, fc_tuft) = ConnectedSheetLayers::pick_variant(tuft_info, world_pos, 5);
        mesh_cross_billboard_oriented(buffers, fx, floor_tuft_y, fz, 0, l_tuft, fc_tuft, base_tint);
    }

    // Special 3D overlay: Arctic Moss Clump tuft on floor
    if voxel == Voxel::VegeArcticMossClump
        && active_state
        && (mask & 0x20) != 0
        && let Some(tuft_info) = sheets.arctic_moss_clump_tuft
    {
        let (l_tuft, fc_tuft) = ConnectedSheetLayers::pick_variant(tuft_info, world_pos, 5);
        mesh_cross_billboard_oriented(buffers, fx, floor_tuft_y, fz, 0, l_tuft, fc_tuft, base_tint);
    }

    // Special 3D underwater fronds & rooted stem transition for AquaPondweedMat
    if voxel == Voxel::AquaPondweedMat {
        let uv_px = [[0.0, 16.0], [16.0, 16.0], [16.0, 0.0], [0.0, 0.0]];
        if let Some(fronds_info) = sheets.pondweed_mat_fronds {
            let (l_fr, fc_fr) = ConnectedSheetLayers::pick_variant(fronds_info, world_pos, 5);
            // 4 splayed submerged fronds dipping into water below
            for &(axis, angle, quad) in &[
                (
                    2u8,
                    -22.5f32,
                    [
                        [8.0, 0.0, 0.0],
                        [20.0, 0.0, 0.0],
                        [20.0, 0.0, 16.0],
                        [8.0, 0.0, 16.0],
                    ],
                ),
                (
                    2u8,
                    22.5f32,
                    [
                        [-4.0, 0.0, 0.0],
                        [8.0, 0.0, 0.0],
                        [8.0, 0.0, 16.0],
                        [-4.0, 0.0, 16.0],
                    ],
                ),
                (
                    0u8,
                    22.5f32,
                    [
                        [0.0, 0.0, 8.0],
                        [16.0, 0.0, 8.0],
                        [16.0, 0.0, 20.0],
                        [0.0, 0.0, 20.0],
                    ],
                ),
                (
                    0u8,
                    -22.5f32,
                    [
                        [0.0, 0.0, -4.0],
                        [16.0, 0.0, -4.0],
                        [16.0, 0.0, 8.0],
                        [0.0, 0.0, 8.0],
                    ],
                ),
            ] {
                emit_transformed_double_quad(
                    buffers,
                    fx,
                    fy,
                    fz,
                    quad,
                    uv_px,
                    [8.0, 0.0, 8.0],
                    axis,
                    angle,
                    0,
                    l_fr,
                    fc_fr,
                    base_tint,
                );
            }
            // Crossed dipping hanging strands below the water surface
            emit_transformed_double_quad(
                buffers,
                fx,
                fy,
                fz,
                [
                    [1.0, -9.0, 8.0],
                    [15.0, -9.0, 8.0],
                    [15.0, 0.5, 8.0],
                    [1.0, 0.5, 8.0],
                ],
                uv_px,
                [8.0, 0.0, 8.0],
                1,
                22.5,
                0,
                l_fr,
                fc_fr,
                base_tint,
            );
            emit_transformed_double_quad(
                buffers,
                fx,
                fy,
                fz,
                [
                    [8.0, -9.0, 1.0],
                    [8.0, -9.0, 15.0],
                    [8.0, 0.5, 15.0],
                    [8.0, 0.5, 1.0],
                ],
                uv_px,
                [8.0, 0.0, 8.0],
                1,
                22.5,
                0,
                l_fr,
                fc_fr,
                base_tint,
            );
        }

        // Rooted connection when AquaPondweedPlant / AquaPondweed grows right underneath
        let rooted = matches!(
            world.get_voxel(world_pos - IVec3::Y),
            Some(Voxel::AquaPondweedPlant | Voxel::AquaPondweed)
        );
        if rooted && let Some(stem_info) = sheets.pondweed_plant {
            let (l_st, fc_st) = ConnectedSheetLayers::pick_variant(stem_info, world_pos, 5);
            let stem_uv = [[16.0, 16.0], [0.0, 16.0], [0.0, 6.1], [16.0, 6.1]];
            emit_transformed_double_quad(
                buffers,
                fx,
                fy,
                fz,
                [
                    [1.0, -9.9, 8.0],
                    [15.0, -9.9, 8.0],
                    [15.0, 0.5, 8.0],
                    [1.0, 0.5, 8.0],
                ],
                stem_uv,
                [8.0, 0.0, 8.0],
                1,
                -45.0,
                0,
                l_st,
                fc_st,
                base_tint,
            );
            emit_transformed_double_quad(
                buffers,
                fx,
                fy,
                fz,
                [
                    [8.0, -9.9, 1.0],
                    [8.0, -9.9, 15.0],
                    [8.0, 0.5, 15.0],
                    [8.0, 0.5, 1.0],
                ],
                stem_uv,
                [8.0, 0.0, 8.0],
                1,
                -45.0,
                0,
                l_st,
                fc_st,
                base_tint,
            );
        }
        if let Some(under_info) = sheets.pondweed_mat_underside {
            let (l_un, fc_un) = ConnectedSheetLayers::pick_variant(under_info, world_pos, 5);
            emit_transformed_double_quad(
                buffers,
                fx,
                fy,
                fz,
                [
                    [0.0, -15.5, 8.0],
                    [16.0, -15.5, 8.0],
                    [16.0, 0.5, 8.0],
                    [0.0, 0.5, 8.0],
                ],
                uv_px,
                [8.0, 0.0, 8.0],
                1,
                45.0,
                0,
                l_un,
                fc_un,
                base_tint,
            );
            emit_transformed_double_quad(
                buffers,
                fx,
                fy,
                fz,
                [
                    [8.0, -15.5, 0.0],
                    [8.0, -15.5, 16.0],
                    [8.0, 0.5, 16.0],
                    [8.0, 0.5, 0.0],
                ],
                uv_px,
                [8.0, 0.0, 8.0],
                1,
                45.0,
                0,
                l_un,
                fc_un,
                base_tint,
            );
        }
    }
}

/// 1..4 quadrant stackable flower bed (floor or vertical wall) with shared short anchor stems.
///
/// Orientation:
/// - Floor (`!is_wall`): bits `0..1` = facing (`0..3`), bits `2..3` = count - 1 (`0..3`).
/// - Wall (`is_wall`): bits `0..2` = wall face (`2..=5`), bits `3..4` = count - 1 (`0..3`), bits `5..6` = turn (`0..3`).
#[allow(clippy::too_many_arguments)]
pub fn mesh_flower_bed(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    is_wall: bool,
    orientation: u8,
    petal_layer: u16,
    stem_layer: u16,
    frame_count: f32,
) {
    let tint = [1.0, 1.0, 1.0, 2.4];
    const QUADS: [(f32, f32); 4] = [(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)];
    let stem_uv = uv_rect([0.0, 4.0, 1.0, 7.0], 16.0);
    let stem_uv_b = [stem_uv[3], stem_uv[2], stem_uv[1], stem_uv[0]];

    if !is_wall {
        let facing = (orientation & 0x03) as usize;
        let count = (((orientation >> 2) & 0x03) + 1) as usize;
        let y_px = 3.0_f32;
        let y = fy + y_px * PX;
        let n_up = [0.0, 1.0, 0.0];
        let n_dn = [0.0, -1.0, 0.0];

        for (s, &(u0, v0)) in QUADS.iter().take(count).enumerate() {
            let q_idx = (s + facing) & 3;
            let (qx, qz) = QUADS[q_idx];
            let x0 = fx + qx * PX;
            let x1 = x0 + 8.0 * PX;
            let z0 = fz + qz * PX;
            let z1 = z0 + 8.0 * PX;
            let base_uv = [
                [u0 / 16.0, (v0 + 8.0) / 16.0],
                [(u0 + 8.0) / 16.0, (v0 + 8.0) / 16.0],
                [(u0 + 8.0) / 16.0, v0 / 16.0],
                [u0 / 16.0, v0 / 16.0],
            ];
            let uv_top = [
                base_uv[facing & 3],
                base_uv[(facing + 1) & 3],
                base_uv[(facing + 2) & 3],
                base_uv[(facing + 3) & 3],
            ];
            let uv_bot = [uv_top[3], uv_top[2], uv_top[1], uv_top[0]];
            push_quad_face_uvs(
                buffers,
                [[x0, y, z1], [x1, y, z1], [x1, y, z0], [x0, y, z0]],
                n_up,
                petal_layer,
                frame_count,
                tint,
                uv_top,
            );
            push_quad_face_uvs(
                buffers,
                [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]],
                n_dn,
                petal_layer,
                frame_count,
                tint,
                uv_bot,
            );

            // Short crossed green anchor stems underneath quadrant center
            let cx = fx + (qx + 4.0) * PX;
            let cz = fz + (qz + 4.0) * PX;
            let hw = 0.6 * PX;
            let p_a = [
                [cx - hw, fy, cz],
                [cx + hw, fy, cz],
                [cx + hw, y, cz],
                [cx - hw, y, cz],
            ];
            let p_b = [
                [cx, fy, cz - hw],
                [cx, fy, cz + hw],
                [cx, y, cz + hw],
                [cx, y, cz - hw],
            ];
            for pts in [p_a, p_b] {
                push_quad_face_uvs(buffers, pts, n_up, stem_layer, frame_count, tint, stem_uv);
                push_quad_face_uvs(
                    buffers,
                    [pts[3], pts[2], pts[1], pts[0]],
                    n_up,
                    stem_layer,
                    frame_count,
                    tint,
                    stem_uv_b,
                );
            }
        }
    } else {
        let face = orientation & 7;
        let count = (((orientation >> 3) & 3) + 1) as usize;
        let turn = ((orientation >> 5) & 3) as usize;
        let h_px = 1.6_f32;
        let n_up = map_floor_to_face_vec([0.0, 1.0, 0.0], face);
        let n_dn = map_floor_to_face_vec([0.0, -1.0, 0.0], face);
        let world = |p: [f32; 3]| -> [f32; 3] {
            let t = map_floor_to_face_px(p, face);
            [fx + t[0] * PX, fy + t[1] * PX, fz + t[2] * PX]
        };

        for (s, &(u0, v0)) in QUADS.iter().take(count).enumerate() {
            let q_idx = (s + turn) & 3;
            let (qx, qz) = QUADS[q_idx];
            let p00 = world([qx, h_px, qz + 8.0]);
            let p10 = world([qx + 8.0, h_px, qz + 8.0]);
            let p11 = world([qx + 8.0, h_px, qz]);
            let p01 = world([qx, h_px, qz]);
            let base_uv = [
                [u0 / 16.0, (v0 + 8.0) / 16.0],
                [(u0 + 8.0) / 16.0, (v0 + 8.0) / 16.0],
                [(u0 + 8.0) / 16.0, v0 / 16.0],
                [u0 / 16.0, v0 / 16.0],
            ];
            let uv_top = [
                base_uv[turn & 3],
                base_uv[(turn + 1) & 3],
                base_uv[(turn + 2) & 3],
                base_uv[(turn + 3) & 3],
            ];
            let uv_bot = [uv_top[3], uv_top[2], uv_top[1], uv_top[0]];
            push_quad_face_uvs(
                buffers,
                [p00, p10, p11, p01],
                n_up,
                petal_layer,
                frame_count,
                tint,
                uv_top,
            );
            push_quad_face_uvs(
                buffers,
                [p01, p11, p10, p00],
                n_dn,
                petal_layer,
                frame_count,
                tint,
                uv_bot,
            );

            // Short crossed anchor stems connecting petal cluster to the wall
            let cx = qx + 4.0;
            let cz = qz + 4.0;
            let hw = 0.6_f32;
            let p_a = [
                world([cx - hw, 0.0, cz]),
                world([cx + hw, 0.0, cz]),
                world([cx + hw, h_px, cz]),
                world([cx - hw, h_px, cz]),
            ];
            let p_b = [
                world([cx, 0.0, cz - hw]),
                world([cx, 0.0, cz + hw]),
                world([cx, h_px, cz + hw]),
                world([cx, h_px, cz - hw]),
            ];
            for pts in [p_a, p_b] {
                push_quad_face_uvs(buffers, pts, n_up, stem_layer, frame_count, tint, stem_uv);
                push_quad_face_uvs(
                    buffers,
                    [pts[3], pts[2], pts[1], pts[0]],
                    n_up,
                    stem_layer,
                    frame_count,
                    tint,
                    stem_uv_b,
                );
            }
        }
    }
}
