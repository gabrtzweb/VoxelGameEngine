use bevy::prelude::*;

use crate::meshing::{
    greedy::{FaceDirection, MeshBuffers},
    textures::VoxelTextureRegistry,
};
use crate::world::{BlockShape, VOXEL_SIZE, Voxel, VoxelAccess};

/// Pushes an axis-aligned shape sub-box with unified boundary neighbor culling.
/// cull order: [+X, -X, +Y, -Y, +Z, -Z]
pub fn push_shape_box(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    local_min: Vec3,
    local_max: Vec3,
    internal_cull: [bool; 6],
    top_layer: u16,
    bottom_layer: u16,
    side_layer: u16,
    frame_count: f32,
    top_tint: [f32; 4],
    bottom_tint: [f32; 4],
    side_tint: [f32; 4],
    is_neighbor_solid: &impl Fn(IVec3) -> bool,
    align_side_uv_to_top: bool,
) {
    push_shape_box_with_transition(
        buffers,
        fx,
        fy,
        fz,
        local_min,
        local_max,
        internal_cull,
        top_layer,
        bottom_layer,
        side_layer,
        frame_count,
        top_tint,
        bottom_tint,
        side_tint,
        is_neighbor_solid,
        align_side_uv_to_top,
        None,
        Voxel::Air,
    );
}

pub fn push_shape_box_with_transition(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    local_min: Vec3,
    local_max: Vec3,
    internal_cull: [bool; 6],
    top_layer: u16,
    bottom_layer: u16,
    side_layer: u16,
    frame_count: f32,
    top_tint: [f32; 4],
    bottom_tint: [f32; 4],
    side_tint: [f32; 4],
    is_neighbor_solid: &impl Fn(IVec3) -> bool,
    align_side_uv_to_top: bool,
    top_transition: Option<(u16, u8, u32)>,
    voxel: Voxel,
) {
    let min_x = fx + local_min.x;
    let min_y = fy + local_min.y;
    let min_z = fz + local_min.z;
    let max_x = fx + local_max.x;
    let max_y = fy + local_max.y;
    let max_z = fz + local_max.z;
    let mut cull = internal_cull;
    if local_max.x >= 0.999 && is_neighbor_solid(IVec3::X) {
        cull[0] = true;
    }
    if local_min.x <= 0.001 && is_neighbor_solid(IVec3::NEG_X) {
        cull[1] = true;
    }
    if local_max.y >= 0.999 && is_neighbor_solid(IVec3::Y) {
        cull[2] = true;
    }
    if local_min.y <= 0.001 && is_neighbor_solid(IVec3::NEG_Y) {
        cull[3] = true;
    }
    if local_max.z >= 0.999 && is_neighbor_solid(IVec3::Z) {
        cull[4] = true;
    }
    if local_min.z <= 0.001 && is_neighbor_solid(IVec3::NEG_Z) {
        cull[5] = true;
    }
    let eps = 0.0005;
    let uv_range = |a: f32, b: f32| -> (f32, f32) {
        if a >= -0.001 && b <= 1.001 {
            let u0 = a.clamp(0.0, 1.0) + eps;
            let u1 = (b.clamp(0.0, 1.0) - eps).max(u0);
            (u0, u1)
        } else {
            // Extended connecting column beams tile cleanly via shader fract(uv)
            (a, b)
        }
    };
    let (v_top, v_bot) = if align_side_uv_to_top && local_max.y <= 0.501 {
        (
            eps,
            ((local_max.y - local_min.y).clamp(0.0, 1.0) - eps).max(eps),
        )
    } else if local_min.y >= -0.001 && local_max.y <= 1.001 {
        (
            ((1.0 - local_max.y).clamp(0.0, 1.0) + eps).min(1.0 - eps),
            ((1.0 - local_min.y).clamp(0.0, 1.0) - eps).max(eps),
        )
    } else {
        (1.0 - local_max.y, 1.0 - local_min.y)
    };
    // 1:1 proportional horizontal UVs per side face so stairs, corners, vertical slabs & columns never stretch
    let (uz_px0, uz_px1) = uv_range(local_min.z, local_max.z);
    let side_uvs_px = [
        [uz_px0, v_bot],
        [uz_px0, v_top],
        [uz_px1, v_top],
        [uz_px1, v_bot],
    ];
    let (uz_nx0, uz_nx1) = uv_range(1.0 - local_max.z, 1.0 - local_min.z);
    let side_uvs_nx = [
        [uz_nx0, v_bot],
        [uz_nx0, v_top],
        [uz_nx1, v_top],
        [uz_nx1, v_bot],
    ];
    let (ux_pz0, ux_pz1) = uv_range(1.0 - local_max.x, 1.0 - local_min.x);
    let side_uvs_pz = [
        [ux_pz0, v_bot],
        [ux_pz0, v_top],
        [ux_pz1, v_top],
        [ux_pz1, v_bot],
    ];
    let (ux_nz0, ux_nz1) = uv_range(local_min.x, local_max.x);
    let side_uvs_nz = [
        [ux_nz0, v_bot],
        [ux_nz0, v_top],
        [ux_nz1, v_top],
        [ux_nz1, v_bot],
    ];

    // Preserve full 0..1 end-caps on vertical directional columns (e.g. Cherry Log Column rings)
    let preserve_cap_uv = top_layer != side_layer
        && (local_max.x - local_min.x) <= 0.55
        && (local_max.z - local_min.z) <= 0.55
        && (local_max.y - local_min.y) >= 0.99;
    let (top_uvs, bot_uvs) = if preserve_cap_uv {
        let cap = [
            [eps, eps],
            [eps, 1.0 - eps],
            [1.0 - eps, 1.0 - eps],
            [1.0 - eps, eps],
        ];
        (cap, cap)
    } else {
        let (tx0, tx1) = uv_range(local_min.x, local_max.x);
        let (tz0, tz1) = uv_range(local_min.z, local_max.z);
        let (bz0, bz1) = uv_range(1.0 - local_max.z, 1.0 - local_min.z);
        (
            [[tx0, tz0], [tx0, tz1], [tx1, tz1], [tx1, tz0]],
            [[tx0, bz0], [tx0, bz1], [tx1, bz1], [tx1, bz0]],
        )
    };

    // +X (East, idx 0)
    if !cull[0] {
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
            side_uvs_px,
        );
    }
    // -X (West, idx 1)
    if !cull[1] {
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
            side_uvs_nx,
        );
    }
    // +Y (Top, idx 2)
    if !cull[2] {
        if let Some((overlay_layer, mask_index, packed_tint)) = top_transition {
            if mask_index > 0 {
                push_quad_face_mask_uvs(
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
                    overlay_layer,
                    mask_index,
                    packed_tint,
                    voxel,
                    top_uvs,
                );
            } else {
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
                    top_uvs,
                );
            }
        } else {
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
                top_uvs,
            );
        }
    }
    // -Y (Bottom, idx 3)
    if !cull[3] {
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
            bot_uvs,
        );
    }
    // +Z (South, idx 4)
    if !cull[4] {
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
            side_uvs_pz,
        );
    }
    // -Z (North, idx 5)
    if !cull[5] {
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
            side_uvs_nz,
        );
    }
}

pub fn push_quad_face_mask(
    buffers: &mut MeshBuffers,
    vertices: [[f32; 3]; 4],
    normal: [f32; 3],
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
    overlay_layer: u16,
    mask_index: u8,
    packed_tint: u32,
    voxel: Voxel,
) {
    let eps = 0.0005;
    let uvs = if normal[1].abs() > 0.5 {
        [
            [eps, eps],
            [eps, 1.0 - eps],
            [1.0 - eps, 1.0 - eps],
            [1.0 - eps, eps],
        ]
    } else {
        [
            [eps, 1.0 - eps],
            [eps, eps],
            [1.0 - eps, eps],
            [1.0 - eps, 1.0 - eps],
        ]
    };
    push_quad_face_mask_uvs(
        buffers,
        vertices,
        normal,
        texture_layer,
        frame_count,
        tint_color,
        overlay_layer,
        mask_index,
        packed_tint,
        voxel,
        uvs,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn push_quad_face_mask_uvs(
    buffers: &mut MeshBuffers,
    vertices: [[f32; 3]; 4],
    normal: [f32; 3],
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
    overlay_layer: u16,
    mask_index: u8,
    packed_tint: u32,
    voxel: Voxel,
    uvs: [[f32; 2]; 4],
) {
    let (tint, base_tinted) = if packed_tint != 0 {
        (packed_tint, 0u32)
    } else if voxel.is_grass_soil() {
        (crate::meshing::greedy::pack_tint7(tint_color), 1u32)
    } else {
        (0u32, 0u32)
    };
    let packed = (tint & 0x1F_FFFF) | (base_tinted << 21);
    let mask_alpha = -(1.0 + packed as f32);

    let base_index = buffers.positions.len() as u32;
    for v in &vertices {
        buffers
            .positions
            .push([v[0] * VOXEL_SIZE, v[1] * VOXEL_SIZE, v[2] * VOXEL_SIZE]);
        buffers.normals.push(normal);
        buffers.colors.push([1.0, 1.0, 1.0, mask_alpha]);
        let uv_b_x = texture_layer as f32 + (overlay_layer as f32) * 2048.0;
        let uv_b_y = if mask_index > 0 {
            (mask_index as f32) * 16.0 + frame_count
        } else {
            frame_count
        };
        buffers.uv_bs.push([uv_b_x, uv_b_y]);
    }
    buffers.uvs.extend_from_slice(&uvs);
    buffers.indices.extend_from_slice(&[
        base_index,
        base_index + 1,
        base_index + 2,
        base_index,
        base_index + 2,
        base_index + 3,
    ]);
}

pub fn push_quad_face(
    buffers: &mut MeshBuffers,
    vertices: [[f32; 3]; 4],
    normal: [f32; 3],
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
) {
    let eps = 0.0005;
    let uvs = if normal[1].abs() > 0.5 {
        [
            [eps, eps],
            [eps, 1.0 - eps],
            [1.0 - eps, 1.0 - eps],
            [1.0 - eps, eps],
        ]
    } else {
        [
            [eps, 1.0 - eps],
            [eps, eps],
            [1.0 - eps, eps],
            [1.0 - eps, 1.0 - eps],
        ]
    };
    push_quad_face_uvs(
        buffers,
        vertices,
        normal,
        texture_layer,
        frame_count,
        tint_color,
        uvs,
    );
}

pub fn push_quad_face_uvs(
    buffers: &mut MeshBuffers,
    vertices: [[f32; 3]; 4],
    normal: [f32; 3],
    texture_layer: u16,
    frame_count: f32,
    tint_color: [f32; 4],
    uvs: [[f32; 2]; 4],
) {
    let base_index = buffers.positions.len() as u32;
    for v in &vertices {
        buffers
            .positions
            .push([v[0] * VOXEL_SIZE, v[1] * VOXEL_SIZE, v[2] * VOXEL_SIZE]);
        buffers.normals.push(normal);
        buffers.colors.push(tint_color);
        buffers.uv_bs.push([texture_layer as f32, frame_count]);
    }
    buffers.uvs.extend_from_slice(&uvs);
    buffers.indices.extend_from_slice(&[
        base_index,
        base_index + 1,
        base_index + 2,
        base_index,
        base_index + 2,
        base_index + 3,
    ]);
}

/// Returns the surrounding fluid voxel if a partial/sub-voxel block (rubble, pebble,
/// stick pile, slab, or stair) is submerged under or laterally bordering any fluid.
#[inline]
pub fn submerged_fluid_for(world: &impl VoxelAccess, pos: IVec3, voxel: Voxel) -> Option<Voxel> {
    if voxel.is_empty() || voxel.is_fluid() {
        return None;
    }
    let (shape, _) = world.get_shape(pos);
    let is_waterloggable = match shape {
        BlockShape::Rubble
        | BlockShape::Pebble
        | BlockShape::PebbleCluster
        | BlockShape::StickPile
        | BlockShape::Stair
        | BlockShape::Barnacles
        | BlockShape::SeaUrchin
        | BlockShape::SeaPickle
        | BlockShape::FanWorm
        | BlockShape::GiantClam
        | BlockShape::Spire => true,
        BlockShape::Shelf => voxel.is_shelf_coral_const(),
        BlockShape::ConnectedSheet => voxel == Voxel::AquaAlgae,
        BlockShape::Slab => world.get_extra_slab(pos).is_none(),
        _ => {
            voxel.is_rubble()
                || voxel.is_pebble()
                || voxel.is_stick_pile()
                || voxel.is_shelf_coral_const()
                || voxel.is_fan_worm_const()
                || matches!(
                    voxel,
                    Voxel::AquaSeaShells
                        | Voxel::AquaDeadAlgae
                        | Voxel::AquaBarnacles
                        | Voxel::AquaSeaUrchin
                        | Voxel::AquaSeaPickle
                        | Voxel::AquaGiantClam
                        | Voxel::AquaAlgae
                        | Voxel::CypressKnee
                )
        }
    };
    if !is_waterloggable {
        return None;
    }
    // Submerged if a fluid, marine flora, or coral is directly above it
    if let Some(above) = world.get_voxel(pos + IVec3::Y) {
        if above.is_fluid() {
            return Some(above);
        }
        if above.is_marine_flora() || above.is_coral_plant() || above.is_coral_fan() {
            return Some(Voxel::LiquidWater);
        }
        if (above.is_shelf_coral_const()
            || above.is_fan_worm_const()
            || matches!(
                above,
                Voxel::AquaSeaShells
                    | Voxel::AquaDeadAlgae
                    | Voxel::AquaBarnacles
                    | Voxel::AquaSeaUrchin
                    | Voxel::AquaSeaPickle
                    | Voxel::AquaGiantClam
                    | Voxel::CypressKnee
            ))
            && [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z]
                .into_iter()
                .any(|off| {
                    world
                        .get_voxel(pos + IVec3::Y + off)
                        .is_some_and(Voxel::is_water)
                })
        {
            return Some(Voxel::LiquidWater);
        }
    }
    // Or if a fluid directly borders it laterally
    for offset in [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z] {
        if let Some(n) = world.get_voxel(pos + offset)
            && n.is_fluid()
        {
            return Some(n);
        }
    }
    None
}

/// Determines if a partial/sub-voxel block (rubble, pebble, stick pile, slab, or stair)
/// is submerged under or laterally bordering any fluid (water, spring water, acid, lava, etc.).
#[inline]
pub fn is_submerged_fixture(world: &impl VoxelAccess, pos: IVec3, voxel: Voxel) -> bool {
    submerged_fluid_for(world, pos, voxel).is_some()
}

#[allow(clippy::too_many_arguments)]
pub fn mesh_waterlogged_envelope(
    world: &impl VoxelAccess,
    fluid_buffers: &mut MeshBuffers,
    fluid_voxel: Voxel,
    world_voxel: IVec3,
    fx: f32,
    fy: f32,
    fz: f32,
    textures: &VoxelTextureRegistry,
) {
    // Only emit a waterlogged fluid envelope if at least one adjacent block actually contains fluid
    let has_adjacent_fluid = [
        IVec3::Y,
        IVec3::NEG_Y,
        IVec3::X,
        IVec3::NEG_X,
        IVec3::Z,
        IVec3::NEG_Z,
    ]
    .into_iter()
    .any(|offset| {
        world.get_voxel(world_voxel + offset).is_some_and(|v| {
            (fluid_voxel.is_water() && v.is_water())
                || (!fluid_voxel.is_water() && v == fluid_voxel)
        })
    });
    if !has_adjacent_fluid {
        return;
    }

    let (fluid_layer, fluid_frames) =
        textures.get_face_texture_info(fluid_voxel, world_voxel, FaceDirection::PositiveY);
    let mut fluid_tint = fluid_voxel.tint_color_at(world_voxel);
    fluid_tint[3] = if fluid_voxel.is_water() {
        1.0
    } else if fluid_voxel == Voxel::LiquidLava {
        4.0
    } else {
        2.0
    };
    let frame_count_f32 = fluid_frames as f32;

    let (self_shape, self_orient) = world.get_shape(world_voxel);

    let is_submerged_boundary = |offset: IVec3| -> bool {
        let n_pos = world_voxel + offset;
        let n_voxel = world.get_voxel(n_pos).unwrap_or(Voxel::Air);
        n_voxel == fluid_voxel
            || (fluid_voxel.is_water()
                && (n_voxel.is_water()
                    || n_voxel.is_marine_flora()
                    || n_voxel.is_coral_plant()
                    || n_voxel.is_coral_fan()))
            || submerged_fluid_for(world, n_pos, n_voxel) == Some(fluid_voxel)
    };

    let is_solid_opaque = |offset: IVec3| -> bool {
        let n_pos = world_voxel + offset;
        let n_voxel = world.get_voxel(n_pos).unwrap_or(Voxel::Air);
        let (n_shape, _) = world.get_shape(n_pos);
        n_voxel.is_solid_opaque()
            && (n_shape == BlockShape::Full || world.get_extra_slab(n_pos).is_some())
    };

    let is_at_surface = !is_submerged_boundary(IVec3::Y) && !is_solid_opaque(IVec3::Y);
    let surface_offset = if is_at_surface { 0.10 } else { 0.0 };
    let is_top_slab = self_shape == BlockShape::Slab && self_orient == 1;

    let min_x = fx;
    let max_x = fx + 1.0;
    let min_y = fy;
    let max_y = fy + 1.0 - surface_offset;
    let min_z = fz;
    let max_z = fz + 1.0;

    // +Y (Fluid surface) - rendered if air or non-submerged block is above (skip if covered by a top slab)
    if is_at_surface && !is_top_slab {
        push_quad_face_uvs(
            fluid_buffers,
            [
                [min_x, max_y, min_z],
                [min_x, max_y, max_z],
                [max_x, max_y, max_z],
                [max_x, max_y, min_z],
            ],
            [0.0, 1.0, 0.0],
            fluid_layer,
            frame_count_f32,
            fluid_tint,
            [
                [fx, fz],
                [fx, fz + 1.0],
                [fx + 1.0, fz + 1.0],
                [fx + 1.0, fz],
            ],
        );
    }

    // -Y (Bottom) - only if bordering air below
    if !is_submerged_boundary(IVec3::NEG_Y) && !is_solid_opaque(IVec3::NEG_Y) {
        push_quad_face(
            fluid_buffers,
            [
                [min_x, min_y, max_z],
                [min_x, min_y, min_z],
                [max_x, min_y, min_z],
                [max_x, min_y, max_z],
            ],
            [0.0, -1.0, 0.0],
            fluid_layer,
            frame_count_f32,
            fluid_tint,
        );
    }

    let is_exposed_lateral =
        |offset: IVec3| -> bool { !is_submerged_boundary(offset) && !is_solid_opaque(offset) };

    // +X (East)
    if is_exposed_lateral(IVec3::X) {
        push_quad_face(
            fluid_buffers,
            [
                [max_x, min_y, min_z],
                [max_x, max_y, min_z],
                [max_x, max_y, max_z],
                [max_x, min_y, max_z],
            ],
            [1.0, 0.0, 0.0],
            fluid_layer,
            frame_count_f32,
            fluid_tint,
        );
    }

    // -X (West)
    if is_exposed_lateral(IVec3::NEG_X) {
        push_quad_face(
            fluid_buffers,
            [
                [min_x, min_y, max_z],
                [min_x, max_y, max_z],
                [min_x, max_y, min_z],
                [min_x, min_y, min_z],
            ],
            [-1.0, 0.0, 0.0],
            fluid_layer,
            frame_count_f32,
            fluid_tint,
        );
    }

    // +Z (South)
    if is_exposed_lateral(IVec3::Z) {
        push_quad_face(
            fluid_buffers,
            [
                [max_x, min_y, max_z],
                [max_x, max_y, max_z],
                [min_x, max_y, max_z],
                [min_x, min_y, max_z],
            ],
            [0.0, 0.0, 1.0],
            fluid_layer,
            frame_count_f32,
            fluid_tint,
        );
    }

    // -Z (North)
    if is_exposed_lateral(IVec3::NEG_Z) {
        push_quad_face(
            fluid_buffers,
            [
                [min_x, min_y, min_z],
                [min_x, max_y, min_z],
                [max_x, max_y, min_z],
                [max_x, min_y, min_z],
            ],
            [0.0, 0.0, -1.0],
            fluid_layer,
            frame_count_f32,
            fluid_tint,
        );
    }
}
