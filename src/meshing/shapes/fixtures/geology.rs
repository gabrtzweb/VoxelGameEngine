use bevy::prelude::*;

use super::super::push_quad_face_uvs;
use crate::{
    meshing::{greedy::MeshBuffers, textures::VoxelTextureRegistry},
    world::{BlockShape, Voxel, VoxelAccess},
};

pub fn mesh_pebble(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    shape: BlockShape,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let facing = orientation & 0x03;
    let count = if shape == BlockShape::PebbleCluster {
        3
    } else {
        ((orientation >> 2) & 0x03) + 1
    };

    // Single pebble uses the classic centered 4x2x5 layout; 2..=4 pebbles arrange organically,
    // sampling pixel-sized patches directly from the mother rock's 16x16 texture.
    let layouts: &[([f32; 3], [f32; 3])] = if count == 1 {
        &[([7.0, 0.0, 5.0], [11.0, 2.0, 10.0])]
    } else {
        &[
            ([7.5, 0.0, 8.0], [12.0, 2.0, 13.0]),
            ([3.0, 0.0, 4.0], [7.0, 1.5, 8.5]),
            ([9.0, 0.0, 2.5], [12.5, 1.2, 6.0]),
            ([3.0, 0.0, 10.0], [6.5, 1.2, 13.5]),
        ]
    };
    const UV_OFFSETS: [(f32, f32); 4] = [(2.0, 2.0), (6.0, 5.0), (1.0, 8.0), (8.0, 1.0)];

    for (idx, &(from, to)) in layouts.iter().take(count as usize).enumerate() {
        let w = (to[0] - from[0]).max(1.0);
        let h = (to[1] - from[1]).max(1.0);
        let d = (to[2] - from[2]).max(1.0);
        let (uo, vo) = UV_OFFSETS[idx % UV_OFFSETS.len()];
        let rect = |rw: f32, rh: f32| [uo, vo, uo + rw, vo + rh];
        push_pebble_element(
            buffers,
            fx,
            fy,
            fz,
            facing,
            from,
            to,
            rect(w, h), // north
            rect(d, h), // east
            rect(w, h), // south
            rect(d, h), // west
            rect(w, d), // up
            rect(w, d), // down
            texture_layer,
            frame_count,
            tint_color,
        );
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn push_pebble_element(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    from: [f32; 3],
    to: [f32; 3],
    north_uv: [f32; 4],
    east_uv: [f32; 4],
    south_uv: [f32; 4],
    west_uv: [f32; 4],
    up_uv: [f32; 4],
    down_uv: [f32; 4],
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let x0 = from[0] / 16.0;
    let x1 = to[0] / 16.0;
    let y0 = from[1] / 16.0;
    let y1 = to[1] / 16.0;
    let z0 = from[2] / 16.0;
    let z1 = to[2] / 16.0;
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
    // North face (-Z)
    {
        let u1 = north_uv[0] / 16.0;
        let v1 = north_uv[1] / 16.0;
        let u2 = north_uv[2] / 16.0;
        let v2 = north_uv[3] / 16.0;
        push_quad_face_uvs(
            buffers,
            [
                rot_vert([x0, y0, z0]),
                rot_vert([x0, y1, z0]),
                rot_vert([x1, y1, z0]),
                rot_vert([x1, y0, z0]),
            ],
            rot_norm([0.0, 0.0, -1.0]),
            texture_layer,
            frame_count,
            tint_color,
            [[u1, v2], [u1, v1], [u2, v1], [u2, v2]],
        );
    }
    // South face (+Z)
    {
        let u1 = south_uv[0] / 16.0;
        let v1 = south_uv[1] / 16.0;
        let u2 = south_uv[2] / 16.0;
        let v2 = south_uv[3] / 16.0;
        push_quad_face_uvs(
            buffers,
            [
                rot_vert([x1, y0, z1]),
                rot_vert([x1, y1, z1]),
                rot_vert([x0, y1, z1]),
                rot_vert([x0, y0, z1]),
            ],
            rot_norm([0.0, 0.0, 1.0]),
            texture_layer,
            frame_count,
            tint_color,
            [[u1, v2], [u1, v1], [u2, v1], [u2, v2]],
        );
    }
    // East face (+X)
    {
        let u1 = east_uv[0] / 16.0;
        let v1 = east_uv[1] / 16.0;
        let u2 = east_uv[2] / 16.0;
        let v2 = east_uv[3] / 16.0;
        push_quad_face_uvs(
            buffers,
            [
                rot_vert([x1, y0, z0]),
                rot_vert([x1, y1, z0]),
                rot_vert([x1, y1, z1]),
                rot_vert([x1, y0, z1]),
            ],
            rot_norm([1.0, 0.0, 0.0]),
            texture_layer,
            frame_count,
            tint_color,
            [[u2, v2], [u2, v1], [u1, v1], [u1, v2]],
        );
    }
    // West face (-X)
    {
        let u1 = west_uv[0] / 16.0;
        let v1 = west_uv[1] / 16.0;
        let u2 = west_uv[2] / 16.0;
        let v2 = west_uv[3] / 16.0;
        push_quad_face_uvs(
            buffers,
            [
                rot_vert([x0, y0, z1]),
                rot_vert([x0, y1, z1]),
                rot_vert([x0, y1, z0]),
                rot_vert([x0, y0, z0]),
            ],
            rot_norm([-1.0, 0.0, 0.0]),
            texture_layer,
            frame_count,
            tint_color,
            [[u2, v2], [u2, v1], [u1, v1], [u1, v2]],
        );
    }
    // Up face (+Y)
    {
        let u1 = up_uv[0] / 16.0;
        let v1 = up_uv[1] / 16.0;
        let u2 = up_uv[2] / 16.0;
        let v2 = up_uv[3] / 16.0;
        push_quad_face_uvs(
            buffers,
            [
                rot_vert([x0, y1, z0]),
                rot_vert([x0, y1, z1]),
                rot_vert([x1, y1, z1]),
                rot_vert([x1, y1, z0]),
            ],
            rot_norm([0.0, 1.0, 0.0]),
            texture_layer,
            frame_count,
            tint_color,
            [[u1, v1], [u1, v2], [u2, v2], [u2, v1]],
        );
    }
    // Down face (-Y)
    {
        let u1 = down_uv[0] / 16.0;
        let v1 = down_uv[1] / 16.0;
        let u2 = down_uv[2] / 16.0;
        let v2 = down_uv[3] / 16.0;
        push_quad_face_uvs(
            buffers,
            [
                rot_vert([x0, y0, z1]),
                rot_vert([x0, y0, z0]),
                rot_vert([x1, y0, z0]),
                rot_vert([x1, y0, z1]),
            ],
            rot_norm([0.0, -1.0, 0.0]),
            texture_layer,
            frame_count,
            tint_color,
            [[u1, v1], [u1, v2], [u2, v2], [u2, v1]],
        );
    }
}
#[allow(clippy::too_many_arguments)]
pub fn mesh_flat_pad(
    buffers: &mut MeshBuffers,
    world_voxel: IVec3,
    on_water: bool,
    fx: f32,
    fy: f32,
    fz: f32,
    voxel: Voxel,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
    textures: &VoxelTextureRegistry,
) {
    if voxel == Voxel::AquaSeaShells {
        // 4-variant 8x8 quadrant sheet (16x16 atlas): pick quadrant, 90° Y rotation,
        // and subtle floor jitter deterministically from world coordinates.
        let mut h = (world_voxel.x as u32).wrapping_mul(0x9E37_79B1);
        h ^= (world_voxel.y as u32).wrapping_mul(0x85EB_CA6B);
        h ^= (world_voxel.z as u32).wrapping_mul(0xC2B2_AE35);
        h ^= h >> 15;
        let q_idx = (h & 3) as usize;
        let qx = (q_idx & 1) as f32;
        let qy = ((q_idx >> 1) & 1) as f32;
        let u_min = qx * 0.5;
        let v_min = qy * 0.5;
        let u_max = u_min + 0.5;
        let v_max = v_min + 0.5;

        let rot = ((h >> 2).wrapping_add(orientation as u32) & 3) as usize;
        let ox = (((h >> 4) & 3) as f32 - 1.5) * (1.5 / 16.0);
        let oz = (((h >> 6) & 3) as f32 - 1.5) * (1.5 / 16.0);
        let base_x = fx + 0.25 + ox;
        let base_z = fz + 0.25 + oz;
        let y_bot = fy + 0.004;
        let y_top = y_bot + 1.0 / 16.0;
        let shell_tint = [1.0, 1.0, 1.0, 0.0];

        let rot_xz = |lx: f32, lz: f32| -> (f32, f32) {
            let (rx, rz) = match rot {
                0 => (lx, lz),
                1 => (0.5 - lz, lx),
                2 => (0.5 - lx, 0.5 - lz),
                _ => (lz, 0.5 - lx),
            };
            (base_x + rx, base_z + rz)
        };
        let rot_normal = |nx: f32, nz: f32| -> [f32; 3] {
            match rot {
                0 => [nx, 0.0, nz],
                1 => [-nz, 0.0, nx],
                2 => [-nx, 0.0, -nz],
                _ => [nz, 0.0, -nx],
            }
        };

        let (tx0, tz0) = rot_xz(0.0, 0.5);
        let (tx1, tz1) = rot_xz(0.5, 0.5);
        let (tx2, tz2) = rot_xz(0.5, 0.0);
        let (tx3, tz3) = rot_xz(0.0, 0.0);

        // Top face (+Y)
        push_quad_face_uvs(
            buffers,
            [
                [tx0, y_top, tz0],
                [tx1, y_top, tz1],
                [tx2, y_top, tz2],
                [tx3, y_top, tz3],
            ],
            [0.0, 1.0, 0.0],
            texture_layer,
            frame_count,
            shell_tint,
            [
                [u_min, v_max],
                [u_max, v_max],
                [u_max, v_min],
                [u_min, v_min],
            ],
        );
        // Bottom face (-Y)
        push_quad_face_uvs(
            buffers,
            [
                [tx3, y_bot, tz3],
                [tx2, y_bot, tz2],
                [tx1, y_bot, tz1],
                [tx0, y_bot, tz0],
            ],
            [0.0, -1.0, 0.0],
            texture_layer,
            frame_count,
            shell_tint,
            [
                [u_min, v_min],
                [u_max, v_min],
                [u_max, v_max],
                [u_min, v_max],
            ],
        );

        // Extruded 1px alpha-silhouette side walls for the selected quadrant
        if let Some(side_quads) = textures.pad_side_edges.get(&texture_layer) {
            for q in side_quads {
                if q.u0 < u_min || q.u0 >= u_max || q.v0 < v_min || q.v0 >= v_max {
                    continue;
                }
                let lx0 = q.x0 - u_min;
                let lx1 = q.x1 - u_min;
                let lz0 = q.z0 - v_min;
                let lz1 = q.z1 - v_min;
                let (verts, normal, uvs) = match q.normal_dir {
                    0 => {
                        let (ax, az) = rot_xz(lx1, lz0);
                        let (bx, bz) = rot_xz(lx0, lz0);
                        (
                            [
                                [ax, y_bot, az],
                                [bx, y_bot, bz],
                                [bx, y_top, bz],
                                [ax, y_top, az],
                            ],
                            rot_normal(0.0, -1.0),
                            [[q.u1, q.v1], [q.u0, q.v1], [q.u0, q.v0], [q.u1, q.v0]],
                        )
                    }
                    1 => {
                        let (ax, az) = rot_xz(lx0, lz0);
                        let (bx, bz) = rot_xz(lx1, lz0);
                        (
                            [
                                [ax, y_bot, az],
                                [bx, y_bot, bz],
                                [bx, y_top, bz],
                                [ax, y_top, az],
                            ],
                            rot_normal(0.0, 1.0),
                            [[q.u0, q.v1], [q.u1, q.v1], [q.u1, q.v0], [q.u0, q.v0]],
                        )
                    }
                    2 => {
                        let (ax, az) = rot_xz(lx0, lz0);
                        let (bx, bz) = rot_xz(lx0, lz1);
                        (
                            [
                                [ax, y_bot, az],
                                [bx, y_bot, bz],
                                [bx, y_top, bz],
                                [ax, y_top, az],
                            ],
                            rot_normal(-1.0, 0.0),
                            [[q.u0, q.v0], [q.u0, q.v1], [q.u1, q.v1], [q.u1, q.v0]],
                        )
                    }
                    _ => {
                        let (ax, az) = rot_xz(lx0, lz1);
                        let (bx, bz) = rot_xz(lx0, lz0);
                        (
                            [
                                [ax, y_bot, az],
                                [bx, y_bot, bz],
                                [bx, y_top, bz],
                                [ax, y_top, az],
                            ],
                            rot_normal(1.0, 0.0),
                            [[q.u0, q.v1], [q.u0, q.v0], [q.u1, q.v0], [q.u1, q.v1]],
                        )
                    }
                };
                push_quad_face_uvs(
                    buffers,
                    verts,
                    normal,
                    texture_layer,
                    frame_count,
                    shell_tint,
                    uvs,
                );
            }
        }
        return;
    }

    if voxel == Voxel::VegeLeafLitter {
        // Segmented Leaf Litter with slight 3D leaf-bed thickness:
        // bits 0..1 = horizontal facing (0..=3), bits 2..3 = segments - 1 (1..=4 quadrants).
        // Tag color.a = 2.4 so voxel_opaque.wesl keeps alpha-cutout discard, skips wind sway,
        // and applies full biome tint to BOTH horizontal and vertical side rim faces.
        let mut litter_tint = tint_color;
        litter_tint[3] = 2.4;
        let facing = (orientation & 0x03) as usize;
        let segments = (((orientation >> 2) & 0x03) + 1) as usize;
        // Quadrants in clockwise order: NW, NE, SE, SW
        const QUADS: [(f32, f32); 4] = [(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (0.0, 0.5)];
        const EDGE_STRIP: f32 = 1.0 / 16.0;

        for (s, &(u0, v0)) in QUADS.iter().take(segments).enumerate() {
            let q_idx = (s + facing) & 3;
            let (qx, qz) = QUADS[q_idx];
            let u1 = u0 + 0.5;
            let v1 = v0 + 0.5;

            let x0 = fx + qx;
            let x1 = x0 + 0.5;
            let z0 = fz + qz;
            let z1 = z0 + 0.5;
            let y_bot = fy + 0.002;
            let y_top = fy + 0.056 + s as f32 * 0.007;

            let base_uv = [[u0, v1], [u1, v1], [u1, v0], [u0, v0]];
            let uv_top = [
                base_uv[facing & 3],
                base_uv[(facing + 1) & 3],
                base_uv[(facing + 2) & 3],
                base_uv[(facing + 3) & 3],
            ];
            let uv_bot = [uv_top[3], uv_top[2], uv_top[1], uv_top[0]];

            // Top face (+Y)
            push_quad_face_uvs(
                buffers,
                [
                    [x0, y_top, z1],
                    [x1, y_top, z1],
                    [x1, y_top, z0],
                    [x0, y_top, z0],
                ],
                [0.0, 1.0, 0.0],
                texture_layer,
                frame_count,
                litter_tint,
                uv_top,
            );
            // Bottom face (-Y)
            push_quad_face_uvs(
                buffers,
                [
                    [x0, y_bot, z0],
                    [x1, y_bot, z0],
                    [x1, y_bot, z1],
                    [x0, y_bot, z1],
                ],
                [0.0, -1.0, 0.0],
                texture_layer,
                frame_count,
                litter_tint,
                uv_bot,
            );

            // 4 thin side rims (1-texel UV strips) for crisp 3D thickness from low angles
            let uv_side_z = [
                [u0, v1],
                [u1, v1],
                [u1, (v1 - EDGE_STRIP).max(v0)],
                [u0, (v1 - EDGE_STRIP).max(v0)],
            ];
            let uv_side_x = [
                [u0, v0 + EDGE_STRIP],
                [u0 + EDGE_STRIP, v0 + EDGE_STRIP],
                [u0 + EDGE_STRIP, v1],
                [u0, v1],
            ];
            // South (+Z)
            push_quad_face_uvs(
                buffers,
                [
                    [x0, y_bot, z1],
                    [x1, y_bot, z1],
                    [x1, y_top, z1],
                    [x0, y_top, z1],
                ],
                [0.0, 0.0, 1.0],
                texture_layer,
                frame_count,
                litter_tint,
                uv_side_z,
            );
            // North (-Z)
            push_quad_face_uvs(
                buffers,
                [
                    [x1, y_bot, z0],
                    [x0, y_bot, z0],
                    [x0, y_top, z0],
                    [x1, y_top, z0],
                ],
                [0.0, 0.0, -1.0],
                texture_layer,
                frame_count,
                litter_tint,
                uv_side_z,
            );
            // East (+X)
            push_quad_face_uvs(
                buffers,
                [
                    [x1, y_bot, z1],
                    [x1, y_bot, z0],
                    [x1, y_top, z0],
                    [x1, y_top, z1],
                ],
                [1.0, 0.0, 0.0],
                texture_layer,
                frame_count,
                litter_tint,
                uv_side_x,
            );
            // West (-X)
            push_quad_face_uvs(
                buffers,
                [
                    [x0, y_bot, z0],
                    [x0, y_bot, z1],
                    [x0, y_top, z1],
                    [x0, y_top, z0],
                ],
                [-1.0, 0.0, 0.0],
                texture_layer,
                frame_count,
                litter_tint,
                uv_side_x,
            );
        }
        return;
    }

    let stem_info = textures.flower_carpet_stem;
    let is_petals = voxel.is_petal_carpet();
    let is_aquatic_pad = matches!(
        voxel,
        Voxel::LilyPad
            | Voxel::Duckweed
            | Voxel::VictoriaAmazonica
            | Voxel::WaterLiliesPink
            | Voxel::WaterLiliesWhite
            | Voxel::WaterLiliesYellow
            | Voxel::AquaConferva
    );
    let y = if on_water {
        // Seated strictly above the animated water surface (water = fy - 0.10 + surface_wave_offset;
        // anim_type = 8 applies the identical surface_wave_offset in both opaque & prepass shaders).
        fy - 0.10 + 0.012
    } else if is_petals {
        fy + 2.5 / 16.0
    } else {
        fy + 0.012
    };
    let mut pad_tint = tint_color;
    if on_water {
        pad_tint[3] = 8.0;
    }

    // If petal/clover carpet, render supporting vertical stem underneath connecting ground to pad
    if is_petals && let Some(stem) = stem_info {
        let stem_tint = [1.0, 1.0, 1.0, 1.0];
        let stem_layer = stem.start_layer;
        let stem_frame_count = stem.frame_count as f32;
        let uv_cross = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let stem_top = y - 0.002;
        // Diagonal quad A (front-left to back-right)
        let a0 = [fx, fy, fz];
        let a1 = [fx, stem_top, fz];
        let a2 = [fx + 1.0, stem_top, fz + 1.0];
        let a3 = [fx + 1.0, fy, fz + 1.0];
        push_quad_face_uvs(
            buffers,
            [a0, a1, a2, a3],
            [0.707, 0.0, -0.707],
            stem_layer,
            stem_frame_count,
            stem_tint,
            uv_cross,
        );
        push_quad_face_uvs(
            buffers,
            [a3, a2, a1, a0],
            [-0.707, 0.0, 0.707],
            stem_layer,
            stem_frame_count,
            stem_tint,
            uv_cross,
        );
        // Diagonal quad B (front-right to back-left)
        let b0 = [fx + 1.0, fy, fz];
        let b1 = [fx + 1.0, stem_top, fz];
        let b2 = [fx, stem_top, fz + 1.0];
        let b3 = [fx, fy, fz + 1.0];
        push_quad_face_uvs(
            buffers,
            [b0, b1, b2, b3],
            [0.707, 0.0, 0.707],
            stem_layer,
            stem_frame_count,
            stem_tint,
            uv_cross,
        );
        push_quad_face_uvs(
            buffers,
            [b3, b2, b1, b0],
            [-0.707, 0.0, -0.707],
            stem_layer,
            stem_frame_count,
            stem_tint,
            uv_cross,
        );
    }

    let uv_top = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let uv_bot = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let pad_top_y = if is_aquatic_pad {
        // True 1-pixel (1/16 m) 3D extruded mesh: top face, bottom face, and greedy-merged
        // vertical pixel side walls matching the exact alpha-cutout silhouette.
        let y_bot = y;
        let y_top = y + 1.0 / 16.0;
        // Top face (+Y)
        push_quad_face_uvs(
            buffers,
            [
                [fx, y_top, fz + 1.0],
                [fx + 1.0, y_top, fz + 1.0],
                [fx + 1.0, y_top, fz],
                [fx, y_top, fz],
            ],
            [0.0, 1.0, 0.0],
            texture_layer,
            frame_count,
            pad_tint,
            uv_top,
        );
        // Bottom face (-Y)
        push_quad_face_uvs(
            buffers,
            [
                [fx, y_bot, fz],
                [fx + 1.0, y_bot, fz],
                [fx + 1.0, y_bot, fz + 1.0],
                [fx, y_bot, fz + 1.0],
            ],
            [0.0, -1.0, 0.0],
            texture_layer,
            frame_count,
            pad_tint,
            uv_bot,
        );
        // Vertical extruded side walls along alpha-mask boundary pixels
        if let Some(side_quads) = textures.pad_side_edges.get(&texture_layer) {
            for q in side_quads {
                let (verts, normal, uvs) = match q.normal_dir {
                    0 => (
                        // -Z (North)
                        [
                            [fx + q.x1, y_bot, fz + q.z0],
                            [fx + q.x0, y_bot, fz + q.z0],
                            [fx + q.x0, y_top, fz + q.z0],
                            [fx + q.x1, y_top, fz + q.z0],
                        ],
                        [0.0, 0.0, -1.0],
                        [[q.u1, q.v1], [q.u0, q.v1], [q.u0, q.v0], [q.u1, q.v0]],
                    ),
                    1 => (
                        // +Z (South)
                        [
                            [fx + q.x0, y_bot, fz + q.z0],
                            [fx + q.x1, y_bot, fz + q.z0],
                            [fx + q.x1, y_top, fz + q.z0],
                            [fx + q.x0, y_top, fz + q.z0],
                        ],
                        [0.0, 0.0, 1.0],
                        [[q.u0, q.v1], [q.u1, q.v1], [q.u1, q.v0], [q.u0, q.v0]],
                    ),
                    2 => (
                        // -X (West)
                        [
                            [fx + q.x0, y_bot, fz + q.z0],
                            [fx + q.x0, y_bot, fz + q.z1],
                            [fx + q.x0, y_top, fz + q.z1],
                            [fx + q.x0, y_top, fz + q.z0],
                        ],
                        [-1.0, 0.0, 0.0],
                        [[q.u0, q.v0], [q.u0, q.v1], [q.u1, q.v1], [q.u1, q.v0]],
                    ),
                    _ => (
                        // +X (East)
                        [
                            [fx + q.x0, y_bot, fz + q.z1],
                            [fx + q.x0, y_bot, fz + q.z0],
                            [fx + q.x0, y_top, fz + q.z0],
                            [fx + q.x0, y_top, fz + q.z1],
                        ],
                        [1.0, 0.0, 0.0],
                        [[q.u0, q.v1], [q.u0, q.v0], [q.u1, q.v0], [q.u1, q.v1]],
                    ),
                };
                push_quad_face_uvs(
                    buffers,
                    verts,
                    normal,
                    texture_layer,
                    frame_count,
                    pad_tint,
                    uvs,
                );
            }
        }
        y_top
    } else {
        // Top face
        push_quad_face_uvs(
            buffers,
            [
                [fx, y, fz + 1.0],
                [fx + 1.0, y, fz + 1.0],
                [fx + 1.0, y, fz],
                [fx, y, fz],
            ],
            [0.0, 1.0, 0.0],
            texture_layer,
            frame_count,
            pad_tint,
            uv_top,
        );
        // Bottom face
        push_quad_face_uvs(
            buffers,
            [
                [fx, y, fz],
                [fx + 1.0, y, fz],
                [fx + 1.0, y, fz + 1.0],
                [fx, y, fz + 1.0],
            ],
            [0.0, -1.0, 0.0],
            texture_layer,
            frame_count,
            pad_tint,
            uv_bot,
        );
        y
    };

    // Submerged hanging roots & Excalibur 3D Lotus flower using native 16x16 sliced quadrants
    if voxel == Voxel::LilyPad {
        let underwater_flag = if frame_count.abs() >= 2048.0 {
            4096.0
        } else {
            0.0
        };
        let root_fc = 1.0 + underwater_flag;
        let pad_anim = if on_water { 8.0 } else { 6.0 };
        let root_tint = [1.0, 1.0, 1.0, pad_anim];
        let uv_full = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];

        if let (Some(root_l), Some(root_r)) =
            (textures.lily_pad_roots[0], textures.lily_pad_roots[1])
        {
            let y_top = y + 0.004;
            let y_bot = y - 0.96;
            let pad = 0.08;
            let diag_a = (
                [fx + pad, y_bot, fz + pad],
                [fx + pad, y_top, fz + pad],
                [fx + 1.0 - pad, y_top, fz + 1.0 - pad],
                [fx + 1.0 - pad, y_bot, fz + 1.0 - pad],
            );
            push_quad_face_uvs(
                buffers,
                [diag_a.0, diag_a.1, diag_a.2, diag_a.3],
                [0.707, 0.0, -0.707],
                root_l,
                root_fc,
                root_tint,
                uv_full,
            );
            push_quad_face_uvs(
                buffers,
                [diag_a.3, diag_a.2, diag_a.1, diag_a.0],
                [-0.707, 0.0, 0.707],
                root_l,
                root_fc,
                root_tint,
                uv_full,
            );

            let diag_b = (
                [fx + 1.0 - pad, y_bot, fz + pad],
                [fx + 1.0 - pad, y_top, fz + pad],
                [fx + pad, y_top, fz + 1.0 - pad],
                [fx + pad, y_bot, fz + 1.0 - pad],
            );
            push_quad_face_uvs(
                buffers,
                [diag_b.0, diag_b.1, diag_b.2, diag_b.3],
                [0.707, 0.0, 0.707],
                root_r,
                root_fc,
                root_tint,
                uv_full,
            );
            push_quad_face_uvs(
                buffers,
                [diag_b.3, diag_b.2, diag_b.1, diag_b.0],
                [-0.707, 0.0, -0.707],
                root_r,
                root_fc,
                root_tint,
                uv_full,
            );
        }

        // Excalibur Lotus Flower (open blossom or closed bud depending on world coordinate hash)
        let hash = (world_voxel.x.wrapping_mul(31) ^ world_voxel.z.wrapping_mul(17)) & 3;
        let lotus_layer = if hash == 0 {
            textures.lily_pad_lotus[1]
        } else if hash == 1 {
            textures.lily_pad_lotus[0]
        } else {
            None
        };
        if let Some(flower_layer) = lotus_layer {
            let fl_fc = 1.0;
            let fl_tint = [1.0, 1.0, 1.0, pad_anim];
            let fl_pad = 0.06;
            let fl_base = pad_top_y - 0.004;
            let fl_top = pad_top_y + 0.88;
            let f_a = (
                [fx + fl_pad, fl_base, fz + fl_pad],
                [fx + fl_pad, fl_top, fz + fl_pad],
                [fx + 1.0 - fl_pad, fl_top, fz + 1.0 - fl_pad],
                [fx + 1.0 - fl_pad, fl_base, fz + 1.0 - fl_pad],
            );
            push_quad_face_uvs(
                buffers,
                [f_a.0, f_a.1, f_a.2, f_a.3],
                [0.707, 0.0, -0.707],
                flower_layer,
                fl_fc,
                fl_tint,
                uv_full,
            );
            push_quad_face_uvs(
                buffers,
                [f_a.3, f_a.2, f_a.1, f_a.0],
                [-0.707, 0.0, 0.707],
                flower_layer,
                fl_fc,
                fl_tint,
                uv_full,
            );
            let f_b = (
                [fx + 1.0 - fl_pad, fl_base, fz + fl_pad],
                [fx + 1.0 - fl_pad, fl_top, fz + fl_pad],
                [fx + fl_pad, fl_top, fz + 1.0 - fl_pad],
                [fx + fl_pad, fl_base, fz + 1.0 - fl_pad],
            );
            push_quad_face_uvs(
                buffers,
                [f_b.0, f_b.1, f_b.2, f_b.3],
                [0.707, 0.0, 0.707],
                flower_layer,
                fl_fc,
                fl_tint,
                uv_full,
            );
            push_quad_face_uvs(
                buffers,
                [f_b.3, f_b.2, f_b.1, f_b.0],
                [-0.707, 0.0, -0.707],
                flower_layer,
                fl_fc,
                fl_tint,
                uv_full,
            );
        }
    } else if voxel == Voxel::Duckweed
        && let (Some(dw_l), Some(dw_r)) = (textures.duckweed_roots[0], textures.duckweed_roots[1])
    {
        let underwater_flag = if frame_count.abs() >= 2048.0 {
            4096.0
        } else {
            0.0
        };
        let root_fc = 1.0 + underwater_flag;
        let root_tint = [1.0, 1.0, 1.0, if on_water { 8.0 } else { 6.0 }];
        let uv_full = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        let y_top = y + 0.002;
        let y_bot = y - 0.85;
        for (idx, (cx, cz, layer)) in [
            (0.32f32, 0.34f32, dw_l),
            (0.68, 0.36, dw_r),
            (0.50, 0.68, dw_l),
        ]
        .into_iter()
        .enumerate()
        {
            let r = 0.24f32;
            let rot = if idx & 1 == 0 { r } else { -r };
            let a = (
                [fx + cx - r, y_bot, fz + cz - rot],
                [fx + cx - r, y_top, fz + cz - rot],
                [fx + cx + r, y_top, fz + cz + rot],
                [fx + cx + r, y_bot, fz + cz + rot],
            );
            push_quad_face_uvs(
                buffers,
                [a.0, a.1, a.2, a.3],
                [0.707, 0.0, -0.707],
                layer,
                root_fc,
                root_tint,
                uv_full,
            );
            push_quad_face_uvs(
                buffers,
                [a.3, a.2, a.1, a.0],
                [-0.707, 0.0, 0.707],
                layer,
                root_fc,
                root_tint,
                uv_full,
            );
            let b = (
                [fx + cx + rot, y_bot, fz + cz - r],
                [fx + cx + rot, y_top, fz + cz - r],
                [fx + cx - rot, y_top, fz + cz + r],
                [fx + cx - rot, y_bot, fz + cz + r],
            );
            push_quad_face_uvs(
                buffers,
                [b.0, b.1, b.2, b.3],
                [0.707, 0.0, 0.707],
                layer,
                root_fc,
                root_tint,
                uv_full,
            );
            push_quad_face_uvs(
                buffers,
                [b.3, b.2, b.1, b.0],
                [-0.707, 0.0, -0.707],
                layer,
                root_fc,
                root_tint,
                uv_full,
            );
        }
    }

    // Submerged hanging stems beneath Water Lilies
    if matches!(
        voxel,
        Voxel::WaterLiliesPink | Voxel::WaterLiliesWhite | Voxel::WaterLiliesYellow
    ) && let Some(stem_info) = textures.water_lilies_stem
    {
        let underwater_flag = if frame_count.abs() >= 2048.0 {
            4096.0
        } else {
            0.0
        };
        let stem_fc = stem_info.frame_count.max(1) as f32 + underwater_flag;
        let pad_anim = if on_water { 8.0 } else { 6.0 };
        let stem_tint = [1.0, 1.0, 1.0, pad_anim];
        let layer = stem_info.start_layer;
        let y_top = y + 0.002;
        let y_bot = y - 0.65;
        let pad = 0.08;
        let uv_full = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];

        let diag_a = (
            [fx + pad, y_bot, fz + pad],
            [fx + pad, y_top, fz + pad],
            [fx + 1.0 - pad, y_top, fz + 1.0 - pad],
            [fx + 1.0 - pad, y_bot, fz + 1.0 - pad],
        );
        push_quad_face_uvs(
            buffers,
            [diag_a.0, diag_a.1, diag_a.2, diag_a.3],
            [0.707, 0.0, -0.707],
            layer,
            stem_fc,
            stem_tint,
            uv_full,
        );
        push_quad_face_uvs(
            buffers,
            [diag_a.3, diag_a.2, diag_a.1, diag_a.0],
            [-0.707, 0.0, 0.707],
            layer,
            stem_fc,
            stem_tint,
            uv_full,
        );

        let diag_b = (
            [fx + 1.0 - pad, y_bot, fz + pad],
            [fx + 1.0 - pad, y_top, fz + pad],
            [fx + pad, y_top, fz + 1.0 - pad],
            [fx + pad, y_bot, fz + 1.0 - pad],
        );
        push_quad_face_uvs(
            buffers,
            [diag_b.0, diag_b.1, diag_b.2, diag_b.3],
            [0.707, 0.0, 0.707],
            layer,
            stem_fc,
            stem_tint,
            uv_full,
        );
        push_quad_face_uvs(
            buffers,
            [diag_b.3, diag_b.2, diag_b.1, diag_b.0],
            [-0.707, 0.0, -0.707],
            layer,
            stem_fc,
            stem_tint,
            uv_full,
        );
    }
}

/// Meshes FreshVines_v1.1 3D vines (`vine_1.json` for walls, `vine_u.json` for ceilings,
/// flat decal fallback for floor `orientation == 0`).
#[allow(clippy::too_many_arguments)]
pub fn mesh_fresh_vines(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    base_layer: u16,
    flap_layer: u16,
    has_air_below: bool,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let orient = orientation % 6;
    if orient == 0 {
        mesh_wall_decal(buffers, fx, fy, fz, 0, base_layer, frame_count, tint_color);
        return;
    }

    let rot_axis = |v: [f32; 3], axis: u8, angle_rad: f32| -> [f32; 3] {
        let (s, c) = angle_rad.sin_cos();
        match axis {
            0 => [v[0], v[1] * c - v[2] * s, v[1] * s + v[2] * c],
            _ => [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c],
        }
    };
    let push_plane_rot = |buffers: &mut MeshBuffers,
                          from: [f32; 3],
                          to: [f32; 3],
                          uv: [f32; 4],
                          layer: u16,
                          tilt: Option<(f32, [f32; 3])>,
                          rot_y_deg: f32,
                          is_horizontal: bool| {
        let (u0, v0, u1, v1) = (uv[0] / 16.0, uv[1] / 16.0, uv[2] / 16.0, uv[3] / 16.0);
        let (pts, uv_fwd, uv_rev, base_n) = if is_horizontal {
            let py = from[1];
            (
                [
                    [from[0], py, to[2]],
                    [to[0], py, to[2]],
                    [to[0], py, from[2]],
                    [from[0], py, from[2]],
                ],
                [[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
                [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
                [0.0, 1.0, 0.0],
            )
        } else {
            let pz = from[2];
            (
                [
                    [to[0], from[1], pz],
                    [to[0], to[1], pz],
                    [from[0], to[1], pz],
                    [from[0], from[1], pz],
                ],
                [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
                [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
                [0.0, 0.0, -1.0],
            )
        };
        let xform = |p: [f32; 3]| -> [f32; 3] {
            let p1 = if let Some((ang_deg, orig)) = tilt {
                let d = [p[0] - orig[0], p[1] - orig[1], p[2] - orig[2]];
                let rd = rot_axis(d, 0, ang_deg.to_radians());
                [orig[0] + rd[0], orig[1] + rd[1], orig[2] + rd[2]]
            } else {
                p
            };
            let d2 = [p1[0] - 8.0, p1[1] - 8.0, p1[2] - 8.0];
            let r2 = rot_axis(d2, 1, rot_y_deg.to_radians());
            [
                fx + (8.0 + r2[0]) / 16.0,
                fy + (8.0 + r2[1]) / 16.0,
                fz + (8.0 + r2[2]) / 16.0,
            ]
        };
        let q0 = xform(pts[0]);
        let q1 = xform(pts[1]);
        let q2 = xform(pts[2]);
        let q3 = xform(pts[3]);
        let n1 = if let Some((ang_deg, _)) = tilt {
            rot_axis(base_n, 0, ang_deg.to_radians())
        } else {
            base_n
        };
        let n_fwd = rot_axis(n1, 1, rot_y_deg.to_radians());
        let n_rev = [-n_fwd[0], -n_fwd[1], -n_fwd[2]];
        push_quad_face_uvs(
            buffers,
            [q0, q1, q2, q3],
            n_fwd,
            layer,
            frame_count,
            tint_color,
            uv_fwd,
        );
        push_quad_face_uvs(
            buffers,
            [q3, q2, q1, q0],
            n_rev,
            layer,
            frame_count,
            tint_color,
            uv_rev,
        );
    };

    if orient == 1 {
        // Ceiling (`vine_u.json`): flat plane at y=15.2 + two angled drapes
        push_plane_rot(
            buffers,
            [0.0, 15.2, 0.0],
            [16.0, 15.2, 16.0],
            [0.0, 0.0, 16.0, 16.0],
            base_layer,
            None,
            0.0,
            true,
        );
        push_plane_rot(
            buffers,
            [0.0, 0.0, 8.2],
            [16.0, 16.0, 8.2],
            [0.0, 0.0, 16.0, 16.0],
            flap_layer,
            Some((-22.5, [8.0, 15.2, 8.2])),
            0.0,
            false,
        );
        push_plane_rot(
            buffers,
            [0.0, 0.0, 2.4],
            [16.0, 16.0, 2.4],
            [0.0, 0.0, 16.0, 16.0],
            flap_layer,
            Some((-45.0, [8.0, 15.2, 2.4])),
            0.0,
            false,
        );
        return;
    }

    // Wall (`vine_1.json`): canonical wall is at z=15.2 facing -Z (orient 3)
    let rot_y = match orient {
        2 => 180.0, // attached to North (-Z) wall, faces +Z
        3 => 0.0,   // attached to South (+Z) wall, faces -Z
        4 => -90.0, // attached to West (-X) wall, faces +X
        _ => 90.0,  // attached to East (+X) wall, faces -X
    };
    // Base vine plane 0.8 px off wall
    push_plane_rot(
        buffers,
        [0.0, 0.0, 15.2],
        [16.0, 16.0, 15.2],
        [0.0, 0.0, 16.0, 16.0],
        base_layer,
        None,
        rot_y,
        false,
    );
    // Lower overhanging flap (y = -0.5..7.5, UV [0, 8, 16, 16], rot +22.5° X)
    push_plane_rot(
        buffers,
        [0.0, -0.5, 15.0],
        [16.0, 7.5, 15.0],
        [0.0, 8.0, 16.0, 16.0],
        flap_layer,
        Some((22.5, [8.0, 7.0, 15.0])),
        rot_y,
        false,
    );
    // Upper overhanging flap (y = 6.5..14.5, UV [0, 0, 16, 8], rot +22.5° X)
    push_plane_rot(
        buffers,
        [0.0, 6.5, 15.0],
        [16.0, 14.5, 15.0],
        [0.0, 0.0, 16.0, 8.0],
        flap_layer,
        Some((22.5, [8.0, 14.0, 15.0])),
        rot_y,
        false,
    );
    // Lower hanging fringe extending below the block when the block beneath is empty/air
    if has_air_below {
        push_plane_rot(
            buffers,
            [0.0, -6.0, 15.2],
            [16.0, 0.0, 15.2],
            [0.0, 0.0, 16.0, 6.0],
            base_layer,
            None,
            rot_y,
            false,
        );
    }
}

pub fn mesh_wall_decal(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let d = 0.015;
    let uv_std = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
    match orientation % 6 {
        0 => {
            // Floor flat pad
            let y = fy + d;
            let uv_top = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
            let uv_bot = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            push_quad_face_uvs(
                buffers,
                [
                    [fx, y, fz + 1.0],
                    [fx + 1.0, y, fz + 1.0],
                    [fx + 1.0, y, fz],
                    [fx, y, fz],
                ],
                [0.0, 1.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_top,
            );
            push_quad_face_uvs(
                buffers,
                [
                    [fx, y, fz],
                    [fx + 1.0, y, fz],
                    [fx + 1.0, y, fz + 1.0],
                    [fx, y, fz + 1.0],
                ],
                [0.0, -1.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_bot,
            );
        }
        1 => {
            // Ceiling flat pad
            let y = fy + 1.0 - d;
            let uv_down = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            let uv_up = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
            push_quad_face_uvs(
                buffers,
                [
                    [fx, y, fz],
                    [fx + 1.0, y, fz],
                    [fx + 1.0, y, fz + 1.0],
                    [fx, y, fz + 1.0],
                ],
                [0.0, -1.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_down,
            );
            push_quad_face_uvs(
                buffers,
                [
                    [fx, y, fz + 1.0],
                    [fx + 1.0, y, fz + 1.0],
                    [fx + 1.0, y, fz],
                    [fx, y, fz],
                ],
                [0.0, 1.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_up,
            );
        }
        2 => {
            // Attached to North face (+Z normal)
            let z = fz + d;
            push_quad_face_uvs(
                buffers,
                [
                    [fx, fy, z],
                    [fx, fy + 1.0, z],
                    [fx + 1.0, fy + 1.0, z],
                    [fx + 1.0, fy, z],
                ],
                [0.0, 0.0, 1.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_std,
            );
            push_quad_face_uvs(
                buffers,
                [
                    [fx + 1.0, fy, z],
                    [fx + 1.0, fy + 1.0, z],
                    [fx, fy + 1.0, z],
                    [fx, fy, z],
                ],
                [0.0, 0.0, -1.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_std,
            );
        }
        3 => {
            // Attached to South face (-Z normal)
            let z = fz + 1.0 - d;
            push_quad_face_uvs(
                buffers,
                [
                    [fx + 1.0, fy, z],
                    [fx + 1.0, fy + 1.0, z],
                    [fx, fy + 1.0, z],
                    [fx, fy, z],
                ],
                [0.0, 0.0, -1.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_std,
            );
            push_quad_face_uvs(
                buffers,
                [
                    [fx, fy, z],
                    [fx, fy + 1.0, z],
                    [fx + 1.0, fy + 1.0, z],
                    [fx + 1.0, fy, z],
                ],
                [0.0, 0.0, 1.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_std,
            );
        }
        4 => {
            // Attached to West face (+X normal)
            let x = fx + d;
            push_quad_face_uvs(
                buffers,
                [
                    [x, fy, fz + 1.0],
                    [x, fy + 1.0, fz + 1.0],
                    [x, fy + 1.0, fz],
                    [x, fy, fz],
                ],
                [1.0, 0.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_std,
            );
            push_quad_face_uvs(
                buffers,
                [
                    [x, fy, fz],
                    [x, fy + 1.0, fz],
                    [x, fy + 1.0, fz + 1.0],
                    [x, fy, fz + 1.0],
                ],
                [-1.0, 0.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_std,
            );
        }
        _ => {
            // Attached to East face (-X normal)
            let x = fx + 1.0 - d;
            push_quad_face_uvs(
                buffers,
                [
                    [x, fy, fz],
                    [x, fy + 1.0, fz],
                    [x, fy + 1.0, fz + 1.0],
                    [x, fy, fz + 1.0],
                ],
                [-1.0, 0.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_std,
            );
            push_quad_face_uvs(
                buffers,
                [
                    [x, fy, fz + 1.0],
                    [x, fy + 1.0, fz + 1.0],
                    [x, fy + 1.0, fz],
                    [x, fy, fz],
                ],
                [1.0, 0.0, 0.0],
                texture_layer,
                frame_count,
                tint_color,
                uv_std,
            );
        }
    }
}

pub fn mesh_rubble(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    // 1. Main slab-like central boulder (size 9 x 6 x 8, from [3.0, 0.0, 3.0] to [12.0, 6.0, 11.0])
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [3.0, 0.0, 3.0],
        [12.0, 6.0, 11.0],
        [0.0, 0.0, 9.0, 6.0], // north (-Z)
        [0.0, 0.0, 8.0, 6.0], // east (+X)
        [0.0, 0.0, 9.0, 6.0], // south (+Z)
        [0.0, 0.0, 8.0, 6.0], // west (-X)
        [0.0, 0.0, 9.0, 8.0], // up (+Y)
        [0.0, 0.0, 9.0, 8.0], // down (-Y)
        texture_layer,
        frame_count,
        tint_color,
    );

    // 2. Secondary side chunk (size 5 x 4 x 6, from [11.0, 0.0, 5.0] to [16.0, 4.0, 11.0])
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [11.0, 0.0, 5.0],
        [16.0, 4.0, 11.0],
        [4.0, 2.0, 9.0, 6.0],
        [2.0, 2.0, 8.0, 6.0],
        [4.0, 2.0, 9.0, 6.0],
        [2.0, 2.0, 8.0, 6.0],
        [4.0, 2.0, 9.0, 8.0],
        [4.0, 2.0, 9.0, 8.0],
        texture_layer,
        frame_count,
        tint_color,
    );

    // 3. Front smaller rock (size 6 x 3 x 5, from [4.0, 0.0, 11.0] to [10.0, 3.0, 16.0])
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [4.0, 0.0, 11.0],
        [10.0, 3.0, 16.0],
        [6.0, 4.0, 12.0, 7.0],
        [5.0, 4.0, 10.0, 7.0],
        [6.0, 4.0, 12.0, 7.0],
        [5.0, 4.0, 10.0, 7.0],
        [6.0, 4.0, 12.0, 9.0],
        [6.0, 4.0, 12.0, 9.0],
        texture_layer,
        frame_count,
        tint_color,
    );

    // 4. Corner splinter rock (size 4 x 2 x 4, from [0.0, 0.0, 2.0] to [4.0, 2.0, 6.0])
    push_pebble_element(
        buffers,
        fx,
        fy,
        fz,
        orientation,
        [0.0, 0.0, 2.0],
        [4.0, 2.0, 6.0],
        [8.0, 8.0, 12.0, 10.0],
        [8.0, 8.0, 12.0, 10.0],
        [8.0, 8.0, 12.0, 10.0],
        [8.0, 8.0, 12.0, 10.0],
        [8.0, 8.0, 12.0, 12.0],
        [8.0, 8.0, 12.0, 12.0],
        texture_layer,
        frame_count,
        tint_color,
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeleothemDirection {
    Down,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeleothemPiece {
    Base,
    Frustum,
    Middle,
    Tip,
    TipMerge,
}

pub fn determine_speleothem_part(
    world: &impl VoxelAccess,
    world_voxel: IVec3,
    voxel: Voxel,
) -> (SpeleothemDirection, SpeleothemPiece) {
    let mut count_above = 0;
    let mut curr = world_voxel + IVec3::Y;
    while count_above < 24 {
        if let Some(v) = world.get_voxel(curr)
            && v == voxel
        {
            count_above += 1;
            curr += IVec3::Y;
            continue;
        }
        break;
    }
    let ceil_is_solid = world.get_voxel(curr).is_some_and(|v| v.is_solid_opaque());

    let mut count_below = 0;
    let mut curr = world_voxel - IVec3::Y;
    while count_below < 24 {
        if let Some(v) = world.get_voxel(curr)
            && v == voxel
        {
            count_below += 1;
            curr -= IVec3::Y;
            continue;
        }
        break;
    }
    let floor_is_solid = world.get_voxel(curr).is_some_and(|v| v.is_solid_opaque());

    let total_length = count_above + 1 + count_below;
    let dist_from_ceil = count_above;
    let dist_from_floor = count_below;

    if ceil_is_solid && !floor_is_solid {
        // Stalactite hanging from ceiling
        let dist_from_tip = count_below;
        let piece = match dist_from_tip {
            0 => SpeleothemPiece::Tip,
            1 => SpeleothemPiece::Frustum,
            _ => {
                if dist_from_ceil == 0 {
                    SpeleothemPiece::Base
                } else {
                    SpeleothemPiece::Middle
                }
            }
        };
        (SpeleothemDirection::Down, piece)
    } else if !ceil_is_solid && floor_is_solid {
        // Stalagmite standing on floor
        let dist_from_tip = count_above;
        let piece = match dist_from_tip {
            0 => SpeleothemPiece::Tip,
            1 => SpeleothemPiece::Frustum,
            _ => {
                if dist_from_floor == 0 {
                    SpeleothemPiece::Base
                } else {
                    SpeleothemPiece::Middle
                }
            }
        };
        (SpeleothemDirection::Up, piece)
    } else if ceil_is_solid && floor_is_solid {
        // Merged column between ceiling and floor
        if total_length == 1 {
            (SpeleothemDirection::Down, SpeleothemPiece::TipMerge)
        } else {
            let split = total_length / 2;
            if dist_from_ceil < split {
                let piece = if dist_from_ceil == split - 1 {
                    SpeleothemPiece::TipMerge
                } else if dist_from_ceil == 0 {
                    SpeleothemPiece::Base
                } else {
                    SpeleothemPiece::Middle
                };
                (SpeleothemDirection::Down, piece)
            } else {
                let piece = if dist_from_floor == total_length - split - 1 {
                    SpeleothemPiece::TipMerge
                } else if dist_from_floor == 0 {
                    SpeleothemPiece::Base
                } else {
                    SpeleothemPiece::Middle
                };
                (SpeleothemDirection::Up, piece)
            }
        }
    } else {
        // Floating / unsupported fallback (hangs downwards)
        let dist_from_tip = count_below;
        let piece = match dist_from_tip {
            0 => SpeleothemPiece::Tip,
            1 => SpeleothemPiece::Frustum,
            _ => SpeleothemPiece::Middle,
        };
        (SpeleothemDirection::Down, piece)
    }
}

/// Returns the exact 3 stepped local AABB boxes (in 0..1 voxel coordinates) matching
/// `mesh_speleothem` for collision and stepping.
pub fn speleothem_local_boxes(
    dir: SpeleothemDirection,
    piece: SpeleothemPiece,
) -> [([f32; 3], [f32; 3]); 3] {
    let raw: [([f32; 3], [f32; 3]); 3] = match piece {
        SpeleothemPiece::Tip => [
            ([6.0, 0.0, 6.0], [10.0, 4.0, 10.0]),
            ([7.0, 4.0, 6.0], [10.0, 8.0, 9.0]),
            ([7.0, 8.0, 7.0], [9.0, 11.0, 9.0]),
        ],
        SpeleothemPiece::Frustum => [
            ([4.0, 0.0, 4.0], [12.0, 7.0, 12.0]),
            ([4.0, 7.0, 4.0], [11.0, 12.0, 11.0]),
            ([5.0, 12.0, 5.0], [11.0, 16.0, 11.0]),
        ],
        SpeleothemPiece::Middle => [
            ([3.0, 0.0, 3.0], [12.0, 4.0, 12.0]),
            ([3.0, 4.0, 3.0], [13.0, 12.0, 13.0]),
            ([3.0, 12.0, 3.0], [12.0, 16.0, 12.0]),
        ],
        SpeleothemPiece::Base => [
            ([2.0, 0.0, 2.0], [14.0, 7.0, 14.0]),
            ([2.0, 7.0, 2.0], [13.0, 12.0, 13.0]),
            ([3.0, 12.0, 3.0], [13.0, 16.0, 13.0]),
        ],
        SpeleothemPiece::TipMerge => [
            ([6.0, 0.0, 6.0], [10.0, 7.0, 10.0]),
            ([6.0, 7.0, 6.0], [9.0, 12.0, 9.0]),
            ([7.0, 12.0, 7.0], [9.0, 16.0, 9.0]),
        ],
    };
    let mut out = [([0.0; 3], [0.0; 3]); 3];
    for i in 0..3 {
        let (f, t) = raw[i];
        let (y0, y1) = match dir {
            SpeleothemDirection::Up => (f[1], t[1]),
            SpeleothemDirection::Down => (16.0 - t[1], 16.0 - f[1]),
        };
        out[i] = (
            [f[0] / 16.0, y0 / 16.0, f[2] / 16.0],
            [t[0] / 16.0, y1 / 16.0, t[2] / 16.0],
        );
    }
    out
}

/// Meshes an Excalibur-style 3D pointed dripstone / rock spike using the mother rock's full
/// 16x16 texture directly (`pointed_dripstone_up_*.json`, mirrored vertically when `Down`).
#[allow(clippy::too_many_arguments)]
pub fn mesh_speleothem(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    dir: SpeleothemDirection,
    piece: SpeleothemPiece,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    // Each entry: (from [x0, y0, z0], to [x1, y1, z1], side_uv, top_uv, bot_uv)
    type BoxSpec = ([f32; 3], [f32; 3], [f32; 4], [f32; 4], [f32; 4]);
    let boxes: &[BoxSpec] = match piece {
        SpeleothemPiece::Tip => &[
            (
                [6.0, 0.0, 6.0],
                [10.0, 4.0, 10.0],
                [6.0, 12.0, 10.0, 16.0],
                [6.0, 12.0, 10.0, 16.0],
                [6.0, 12.0, 10.0, 16.0],
            ),
            (
                [7.0, 4.0, 6.0],
                [10.0, 8.0, 9.0],
                [7.0, 8.0, 10.0, 12.0],
                [7.0, 8.0, 10.0, 11.0],
                [7.0, 8.0, 10.0, 11.0],
            ),
            (
                [7.0, 8.0, 7.0],
                [9.0, 11.0, 9.0],
                [7.0, 0.0, 9.0, 3.0],
                [7.0, 0.0, 9.0, 2.0],
                [7.0, 0.0, 9.0, 2.0],
            ),
        ],
        SpeleothemPiece::Frustum => &[
            (
                [4.0, 0.0, 4.0],
                [12.0, 7.0, 12.0],
                [4.0, 9.0, 12.0, 16.0],
                [4.0, 4.0, 12.0, 12.0],
                [4.0, 4.0, 12.0, 12.0],
            ),
            (
                [4.0, 7.0, 4.0],
                [11.0, 12.0, 11.0],
                [5.0, 4.0, 12.0, 9.0],
                [5.0, 4.0, 12.0, 9.0],
                [5.0, 4.0, 12.0, 9.0],
            ),
            (
                [5.0, 12.0, 5.0],
                [11.0, 16.0, 11.0],
                [5.0, 0.0, 11.0, 4.0],
                [5.0, 5.0, 11.0, 11.0],
                [5.0, 5.0, 11.0, 11.0],
            ),
        ],
        SpeleothemPiece::Middle => &[
            // Split into 3 disjoint Y-slices to eliminate coplanar Z-fighting at x=3 / z=3
            (
                [3.0, 0.0, 3.0],
                [12.0, 4.0, 12.0],
                [3.0, 12.0, 12.0, 16.0],
                [3.0, 3.0, 12.0, 12.0],
                [3.0, 3.0, 12.0, 12.0],
            ),
            (
                [3.0, 4.0, 3.0],
                [13.0, 12.0, 13.0],
                [2.0, 4.0, 12.0, 12.0],
                [3.0, 3.0, 13.0, 13.0],
                [3.0, 3.0, 13.0, 13.0],
            ),
            (
                [3.0, 12.0, 3.0],
                [12.0, 16.0, 12.0],
                [3.0, 0.0, 12.0, 4.0],
                [3.0, 4.0, 12.0, 13.0],
                [3.0, 3.0, 12.0, 12.0],
            ),
        ],
        SpeleothemPiece::Base => &[
            (
                [2.0, 0.0, 2.0],
                [14.0, 7.0, 14.0],
                [0.0, 9.0, 12.0, 16.0],
                [0.0, 4.0, 12.0, 16.0],
                [0.0, 4.0, 12.0, 16.0],
            ),
            (
                [2.0, 7.0, 2.0],
                [13.0, 12.0, 13.0],
                [0.0, 4.0, 11.0, 9.0],
                [0.0, 4.0, 11.0, 15.0],
                [0.0, 4.0, 11.0, 15.0],
            ),
            (
                [3.0, 12.0, 3.0],
                [13.0, 16.0, 13.0],
                [0.0, 0.0, 10.0, 4.0],
                [0.0, 0.0, 10.0, 10.0],
                [0.0, 0.0, 10.0, 10.0],
            ),
        ],
        SpeleothemPiece::TipMerge => &[
            (
                [6.0, 0.0, 6.0],
                [10.0, 7.0, 10.0],
                [0.0, 7.0, 4.0, 14.0],
                [0.0, 7.0, 4.0, 11.0],
                [0.0, 7.0, 4.0, 11.0],
            ),
            (
                [6.0, 7.0, 6.0],
                [9.0, 12.0, 9.0],
                [0.0, 4.0, 3.0, 9.0],
                [0.0, 4.0, 3.0, 7.0],
                [0.0, 4.0, 3.0, 7.0],
            ),
            (
                [7.0, 12.0, 7.0],
                [9.0, 16.0, 9.0],
                [7.0, 0.0, 9.0, 4.0],
                [0.0, 0.0, 2.0, 2.0],
                [0.0, 0.0, 2.0, 2.0],
            ),
        ],
    };

    for &(from, to, side_uv, top_uv, bot_uv) in boxes {
        let (y0, y1, up_uv, dn_uv) = match dir {
            SpeleothemDirection::Up => (from[1], to[1], top_uv, bot_uv),
            SpeleothemDirection::Down => (16.0 - to[1], 16.0 - from[1], bot_uv, top_uv),
        };
        push_pebble_element(
            buffers,
            fx,
            fy,
            fz,
            0,
            [from[0], y0, from[2]],
            [to[0], y1, to[2]],
            side_uv,
            side_uv,
            side_uv,
            side_uv,
            up_uv,
            dn_uv,
            texture_layer,
            frame_count,
            tint_color,
        );
    }
}

/// Meshes a "Pile of Sticks" ground fixture with 3 distinct geometric layouts
/// (3 to 4 wooden branch segments each) selected deterministically by voxel position,
/// combined with 4-way Y rotation (`orientation % 4`) for rich visual variety across the terrain.
pub fn mesh_stick_pile(
    buffers: &mut MeshBuffers,
    world_voxel: IVec3,
    fx: f32,
    fy: f32,
    fz: f32,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let endcap1 = [12.0, 0.0, 16.0, 4.0];
    let endcap2 = [12.0, 4.0, 16.0, 8.0];

    let hash = world_voxel.x.wrapping_mul(73856093)
        ^ world_voxel.y.wrapping_mul(19349663)
        ^ world_voxel.z.wrapping_mul(83492791);
    let layout = (hash.unsigned_abs() % 3) as u8;

    match layout {
        // Layout 0: 3 sticks — open asymmetric cross (2 base + 1 resting on top)
        0 => {
            // Stick 1 (base, X-aligned, left-front)
            push_pebble_element(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                [1.5, 0.0, 8.5],
                [10.5, 1.8, 10.5],
                [0.0, 2.0, 9.0, 3.8],
                endcap1,
                [0.0, 2.0, 9.0, 3.8],
                endcap1,
                [0.0, 0.0, 9.0, 2.0],
                [0.0, 0.0, 9.0, 2.0],
                texture_layer,
                frame_count,
                tint_color,
            );
            // Stick 2 (base, Z-aligned, right-back)
            push_pebble_element(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                [9.5, 0.0, 2.5],
                [11.5, 1.8, 12.0],
                endcap2,
                [1.0, 4.0, 10.5, 5.8],
                endcap2,
                [1.0, 4.0, 10.5, 5.8],
                [1.0, 0.0, 3.0, 9.5],
                [1.0, 0.0, 3.0, 9.5],
                texture_layer,
                frame_count,
                tint_color,
            );
            // Stick 3 (top, Z-aligned, crossing Stick 1)
            push_pebble_element(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                [4.5, 1.8, 4.0],
                [6.5, 3.6, 13.5],
                endcap1,
                [0.0, 9.0, 9.5, 10.8],
                endcap1,
                [0.0, 9.0, 9.5, 10.8],
                [0.0, 9.0, 2.0, 16.0],
                [0.0, 9.0, 2.0, 16.0],
                texture_layer,
                frame_count,
                tint_color,
            );
        }
        // Layout 1: 4 sticks — scattered cluster (3 base + 1 elevated crossing)
        1 => {
            // Stick 1 (base, X-aligned, back-left)
            push_pebble_element(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                [2.0, 0.0, 3.5],
                [10.0, 1.8, 5.5],
                [2.0, 6.0, 10.0, 7.8],
                endcap1,
                [2.0, 6.0, 10.0, 7.8],
                endcap1,
                [2.0, 8.0, 10.0, 10.0],
                [2.0, 8.0, 10.0, 10.0],
                texture_layer,
                frame_count,
                tint_color,
            );
            // Stick 2 (base, Z-aligned, far right)
            push_pebble_element(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                [11.5, 0.0, 4.0],
                [13.5, 1.8, 11.5],
                endcap2,
                [1.0, 4.0, 8.5, 5.8],
                endcap2,
                [1.0, 4.0, 8.5, 5.8],
                [1.0, 0.0, 3.0, 7.5],
                [1.0, 0.0, 3.0, 7.5],
                texture_layer,
                frame_count,
                tint_color,
            );
            // Stick 3 (base, short foreground twig, X-aligned)
            push_pebble_element(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                [3.0, 0.0, 11.5],
                [10.5, 1.8, 13.5],
                [1.0, 12.0, 8.5, 13.8],
                endcap2,
                [1.0, 12.0, 8.5, 13.8],
                endcap2,
                [1.0, 12.0, 8.5, 14.0],
                [1.0, 12.0, 8.5, 14.0],
                texture_layer,
                frame_count,
                tint_color,
            );
            // Stick 4 (top, Z-aligned, bridging Stick 1 and Stick 3)
            push_pebble_element(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                [6.0, 1.8, 3.0],
                [8.0, 3.6, 13.0],
                endcap1,
                [0.0, 9.0, 10.0, 10.8],
                endcap1,
                [0.0, 9.0, 10.0, 10.8],
                [0.0, 9.0, 2.0, 16.0],
                [0.0, 9.0, 2.0, 16.0],
                texture_layer,
                frame_count,
                tint_color,
            );
        }
        // Layout 2: 3 sticks — loose parallel pair + top cross-branch
        _ => {
            // Stick 1 (base, Z-aligned, left)
            push_pebble_element(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                [3.5, 0.0, 2.5],
                [5.5, 1.8, 11.0],
                endcap1,
                [0.0, 2.0, 8.5, 3.8],
                endcap1,
                [0.0, 2.0, 8.5, 3.8],
                [0.0, 0.0, 2.0, 8.5],
                [0.0, 0.0, 2.0, 8.5],
                texture_layer,
                frame_count,
                tint_color,
            );
            // Stick 2 (base, Z-aligned, right-offset)
            push_pebble_element(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                [8.5, 0.0, 5.0],
                [10.5, 1.8, 14.0],
                endcap2,
                [1.0, 4.0, 10.0, 5.8],
                endcap2,
                [1.0, 4.0, 10.0, 5.8],
                [1.0, 0.0, 3.0, 9.0],
                [1.0, 0.0, 3.0, 9.0],
                texture_layer,
                frame_count,
                tint_color,
            );
            // Stick 3 (top, X-aligned, crossing both base sticks)
            push_pebble_element(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                [2.0, 1.8, 6.5],
                [12.5, 3.6, 8.5],
                [1.0, 11.0, 11.5, 12.8],
                endcap1,
                [1.0, 11.0, 11.5, 12.8],
                endcap1,
                [1.0, 11.0, 11.5, 13.0],
                [1.0, 11.0, 11.5, 13.0],
                texture_layer,
                frame_count,
                tint_color,
            );
        }
    }
}
