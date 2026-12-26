use bevy::prelude::*;

use super::super::push_quad_face_uvs;
use super::geology::push_pebble_element;
use crate::meshing::greedy::MeshBuffers;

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

    // Excalibur-style bamboo leaf planes centered on the offset stalk (rigid, no wind sway)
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
            // Extra orthogonal N/S and E/W planes matching Excalibur bamboo_large_leaves.json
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
use crate::world::Voxel;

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

/// Emits a double-sided zero-thickness plane in Minecraft 0..16 pixel coordinates.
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

/// Emits a rigid 3D box (fruit, bulb, mound, cabbage head) in Minecraft 0..16 pixel coordinates.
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

/// Emits Minecraft/Excalibur `#`-grid crop planes at x=4, x=12, z=4, z=12.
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

/// Emits the two tilted base leaves shared by Excalibur/Farmer's Delight stems and tomato vines.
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

/// Meshes 3D sugarcane inspired by `Rays_Better_Sugarcane_v1.6.5`:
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
    // 5 staggered 2x2 stalks matching Rays_Better_Sugarcane `sugar_cane.json`
    let stalks: [([f32; 2], f32, [f32; 4]); 5] = [
        (
            [10.0, 13.0],
            if is_tip { 16.0 } else { 16.0 },
            [9.0, 0.0, 11.0, 16.0],
        ),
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

        // Crossed 3D leaf clusters matching Rays_Better_Sugarcane (`±22.5°` / `±45°`)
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

/// Meshes Bountiful Fares-style 3D hanging tree fruits (apple, lemon, orange) beneath leaves.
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

/// Emits Excalibur / Farmer's Delight 3D crop and wild crop geometry.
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
