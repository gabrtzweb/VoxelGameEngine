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
    side_layer: u16,
    top_layer: u16,
    bottom_layer: u16,
    frame_count: f32,
    side_tint: [f32; 4],
    top_tint: [f32; 4],
    bottom_tint: [f32; 4],
    cull_top: bool,
    cull_bottom: bool,
) {
    let min_x = fx + 6.5 / 16.0;
    let max_x = fx + 9.5 / 16.0;
    let min_y = fy + 0.0;
    let max_y = fy + 1.0;
    let min_z = fz + 6.5 / 16.0;
    let max_z = fz + 9.5 / 16.0;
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

    let top_uv = [1.0, 2.0, 7.0, 8.0];
    let bot_uv = [1.0, 9.0, 7.0, 15.0];
    let side_uv = [9.0, 6.0, 15.0, 12.0];
    let stem_uv = [10.0, 1.0, 12.0, 6.0];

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
