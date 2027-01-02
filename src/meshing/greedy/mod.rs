pub mod culling_masks;
pub mod transitions;

pub use culling_masks::{
    compute_chunk_visibility_mask, face_uv_to_voxel, greedy_merge_mask, mask_index, mask_to_voxel,
    quad_vertices, should_render_face,
};
pub use transitions::{
    TransitionCategory, compute_block_transition, face_in_plane_offsets, pack_tint7,
    transition_priority_rank,
};

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::{IVec3, Mesh},
};

use super::{
    shapes::{is_submerged_fixture, mesh_shaped_voxels},
    textures::VoxelTextureRegistry,
};
use crate::world::{
    BlockShape, CHUNK_SIZE, CHUNK_VOLUME, Chunk, VOXEL_SIZE, Voxel, VoxelAccess,
    compute_fluid_corner_offsets, water_surface_height_offset,
};

pub(super) const MASK_SIZE: usize = CHUNK_SIZE * CHUNK_SIZE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceDirection {
    PositiveX,
    NegativeX,
    PositiveY,
    NegativeY,
    PositiveZ,
    NegativeZ,
}

pub const FACE_NORMALS_IVEC3: [IVec3; 6] = [
    IVec3::new(1, 0, 0),
    IVec3::new(-1, 0, 0),
    IVec3::new(0, 1, 0),
    IVec3::new(0, -1, 0),
    IVec3::new(0, 0, 1),
    IVec3::new(0, 0, -1),
];

pub const FACE_NORMALS_F32: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

impl FaceDirection {
    #[inline(always)]
    pub fn normal(self) -> IVec3 {
        FACE_NORMALS_IVEC3[self as usize]
    }

    #[inline(always)]
    pub fn normal_f32(self) -> [f32; 3] {
        FACE_NORMALS_F32[self as usize]
    }

    #[inline(always)]
    pub fn u_axis(self) -> IVec3 {
        match self {
            FaceDirection::PositiveX | FaceDirection::NegativeX => IVec3::new(0, 0, 1),
            FaceDirection::PositiveY | FaceDirection::NegativeY => IVec3::new(1, 0, 0),
            FaceDirection::PositiveZ | FaceDirection::NegativeZ => IVec3::new(1, 0, 0),
        }
    }

    #[inline(always)]
    pub fn v_axis(self) -> IVec3 {
        match self {
            FaceDirection::PositiveX | FaceDirection::NegativeX => IVec3::new(0, 1, 0),
            FaceDirection::PositiveY | FaceDirection::NegativeY => IVec3::new(0, 0, 1),
            FaceDirection::PositiveZ | FaceDirection::NegativeZ => IVec3::new(0, 1, 0),
        }
    }
}

pub const FACE_DIRECTIONS: [FaceDirection; 6] = [
    FaceDirection::PositiveX,
    FaceDirection::NegativeX,
    FaceDirection::PositiveY,
    FaceDirection::NegativeY,
    FaceDirection::PositiveZ,
    FaceDirection::NegativeZ,
];

/// Calibrated soft Ambient Occlusion multipliers: Level 0 (76%), Level 1 (84%), Level 2 (92%), Level 3 (100%).
pub const AO_TABLE: [f32; 4] = [0.76, 0.84, 0.92, 1.00];

/// Returns the (su, sv) coordinate offset direction for each vertex of the face.
#[inline(always)]
pub fn vertex_uv_sign(direction: FaceDirection, vertex_idx: usize) -> (i32, i32) {
    match direction {
        FaceDirection::PositiveX | FaceDirection::PositiveY | FaceDirection::NegativeZ => {
            match vertex_idx {
                0 => (-1, -1),
                1 => (-1, 1),
                2 => (1, 1),
                _ => (1, -1),
            }
        }
        FaceDirection::NegativeX | FaceDirection::PositiveZ => match vertex_idx {
            0 => (1, -1),
            1 => (1, 1),
            2 => (-1, 1),
            _ => (-1, -1),
        },
        FaceDirection::NegativeY => match vertex_idx {
            0 => (-1, 1),
            1 => (-1, -1),
            2 => (1, -1),
            _ => (1, 1),
        },
    }
}

#[inline(always)]
pub(super) fn is_block_occluding(world: &impl VoxelAccess, world_coord: IVec3) -> bool {
    if let Some(v) = world.get_voxel(world_coord)
        && (v.is_solid_opaque() || v == Voxel::DecoGlassTinted)
    {
        let (shape, _) = world.get_shape(world_coord);
        return shape == BlockShape::Full;
    }
    false
}

/// Evaluates per-vertex voxel ambient occlusion by sampling the 3 neighboring blocks (Side 1, Side 2, Corner).
#[inline]
pub fn compute_vertex_ao(
    world: &impl VoxelAccess,
    world_voxel: IVec3,
    direction: FaceDirection,
    vertex_idx: usize,
) -> u8 {
    let (su, sv) = vertex_uv_sign(direction, vertex_idx);
    let n = direction.normal();
    let u_axis = direction.u_axis();
    let v_axis = direction.v_axis();

    let t1 = u_axis * su;
    let t2 = v_axis * sv;

    let s1 = is_block_occluding(world, world_voxel + n + t1);
    let s2 = is_block_occluding(world, world_voxel + n + t2);
    let c = is_block_occluding(world, world_voxel + n + t1 + t2);

    if s1 && s2 {
        0
    } else {
        3 - (s1 as u8 + s2 as u8 + c as u8)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceKey {
    pub voxel: Voxel,
    pub texture_layer: u16,
    pub frame_count: u16,
    pub tint_color: [f32; 4],
    pub surface_offset_cm: u8,
    pub corner_offsets_cm: [u8; 4],
    pub step_bottom_offset_cm: u8,
    pub is_isolated_voxel: bool,
    pub orientation: u8,
    pub ao: [u8; 4],
    pub overlay_layer: u16,
    pub mask_index: u8,
    /// 21-bit packed (7 bits per channel) biome tint of the overlay block (0 = untinted overlay).
    pub packed_tint: u32,
    /// True when this opaque block face directly borders a water voxel (for projected underwater caustics).
    pub is_underwater: bool,
}

impl FaceKey {
    pub fn matches(self, other: Self) -> bool {
        self.voxel == other.voxel
            && self.texture_layer == other.texture_layer
            && self.frame_count == other.frame_count
            && self.tint_color == other.tint_color
            && self.surface_offset_cm == other.surface_offset_cm
            && self.corner_offsets_cm == other.corner_offsets_cm
            && self.step_bottom_offset_cm == other.step_bottom_offset_cm
            && self.is_isolated_voxel == other.is_isolated_voxel
            && self.orientation == other.orientation
            && self.ao == other.ao
            && self.overlay_layer == other.overlay_layer
            && self.mask_index == other.mask_index
            && self.packed_tint == other.packed_tint
            && self.is_underwater == other.is_underwater
    }
}

pub struct ChunkMeshes {
    pub opaque: Option<Mesh>,
    pub transparent: Option<Mesh>,
    pub glass: Option<(Mesh, bevy::prelude::Vec3)>,
    pub glass_colored: Option<(Mesh, bevy::prelude::Vec3)>,
    pub tinted_glass_shadow: Option<Mesh>,
    pub grass: Option<Mesh>,
    pub visibility_mask: u64,
}

pub struct MesherScratchBuffers {
    pub opaque: MeshBuffers,
    pub transparent: MeshBuffers,
    pub glass: MeshBuffers,
    pub glass_colored: MeshBuffers,
    pub tinted_glass_shadow: MeshBuffers,
    pub grass: MeshBuffers,
}

impl MesherScratchBuffers {
    pub fn new() -> Self {
        Self {
            opaque: MeshBuffers::with_capacity(512),
            transparent: MeshBuffers::with_capacity(64),
            glass: MeshBuffers::with_capacity(16),
            glass_colored: MeshBuffers::with_capacity(16),
            tinted_glass_shadow: MeshBuffers::with_capacity(16),
            grass: MeshBuffers::with_capacity(128),
        }
    }

    pub fn reset(&mut self) {
        self.opaque.clear();
        self.transparent.clear();
        self.glass.clear();
        self.glass_colored.clear();
        self.tinted_glass_shadow.clear();
        self.grass.clear();
    }
}

impl Default for MesherScratchBuffers {
    fn default() -> Self {
        Self::new()
    }
}

std::thread_local! {
    static THREAD_SCRATCH_BUFFERS: std::cell::RefCell<Option<MesherScratchBuffers>> = const { std::cell::RefCell::new(None) };
}

pub struct MeshBuffers {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub uv_bs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl Default for MeshBuffers {
    fn default() -> Self {
        Self::new()
    }
}

impl MeshBuffers {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::with_capacity(128)
    }

    pub fn with_capacity(quads: usize) -> Self {
        let verts = quads * 4;
        let idxs = quads * 6;
        Self {
            positions: Vec::with_capacity(verts),
            normals: Vec::with_capacity(verts),
            uvs: Vec::with_capacity(verts),
            uv_bs: Vec::with_capacity(verts),
            colors: Vec::with_capacity(verts),
            indices: Vec::with_capacity(idxs),
        }
    }

    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.positions.clear();
        self.normals.clear();
        self.uvs.clear();
        self.uv_bs.clear();
        self.colors.clear();
        self.indices.clear();
    }

    pub fn push_quad(
        &mut self,
        direction: FaceDirection,
        key: FaceKey,
        slice: usize,
        u: usize,
        v: usize,
        width: usize,
        height: usize,
    ) {
        let base_index = self.positions.len() as u32;

        let vertices = quad_vertices(direction, slice, u, v, width, height);

        let mut color = key.tint_color;
        color[3] = if key.voxel.is_water() {
            1.0
        } else if key.voxel == Voxel::LiquidLava {
            4.0
        } else if key.voxel.is_fluid() {
            2.0
        } else if key.voxel.is_leaves() {
            3.0
        } else if key.voxel.is_transparent() {
            0.0
        } else if key.voxel.is_painted() {
            0.6
        } else if key.tint_color[3] > 1.2 && key.tint_color[3] < 1.5 {
            1.35
        } else {
            1.0
        };
        let layer = key.texture_layer as f32;
        let rot_mode = key.voxel.natural_rotation_mode() as u8;
        let frame_count = if key.voxel.is_light() {
            -(key.frame_count.max(1) as f32)
        } else if key.frame_count == 1 && rot_mode > 0 {
            1.0 + (rot_mode as f32) * 0.25
        } else {
            key.frame_count as f32
        };

        let step_bottom_offset = key.step_bottom_offset_cm as f32 / 100.0;

        let should_swap_uv = if key.voxel.is_axis_aligned() {
            match key.orientation % 3 {
                1 => matches!(
                    direction,
                    FaceDirection::PositiveY
                        | FaceDirection::NegativeY
                        | FaceDirection::PositiveZ
                        | FaceDirection::NegativeZ
                ),
                2 => matches!(
                    direction,
                    FaceDirection::PositiveX | FaceDirection::NegativeX
                ),
                _ => false,
            }
        } else {
            false
        };

        // Connected-texture (mask overlay) faces: the shader tints base and overlay layers
        // separately, so the vertex color only carries AO and the alpha channel carries a
        // negative flag + packed data:
        //   alpha = -(1 + tint21 | base_is_tinted << 21 | uv_swapped << 22)
        // Only one of base/overlay can be biome-tinted (grass), since grass never spills on grass.
        let mask_face_alpha = if key.mask_index > 0 {
            let (tint, base_tinted) = if key.packed_tint != 0 {
                (key.packed_tint, 0u32)
            } else if key.voxel.is_grass_soil()
                && (direction == FaceDirection::PositiveY || key.tint_color[3] > 1.2)
            {
                (pack_tint7(key.tint_color), 1u32)
            } else {
                (0u32, 0u32)
            };
            let packed = (tint & 0x1F_FFFF) | (base_tinted << 21) | ((should_swap_uv as u32) << 22);
            Some(-(1.0 + packed as f32))
        } else {
            None
        };

        for (i, vertex) in vertices.iter().enumerate() {
            let mut pos = [
                vertex[0] * VOXEL_SIZE,
                vertex[1] * VOXEL_SIZE,
                vertex[2] * VOXEL_SIZE,
            ];

            if key.voxel.is_fluid() {
                match direction {
                    FaceDirection::PositiveY => {
                        // Smooth Flow fluid top face: each vertex drops by its specific corner offset
                        let corner_offset = key.corner_offsets_cm[i] as f32 / 100.0;
                        pos[1] -= corner_offset;
                    }
                    FaceDirection::PositiveX
                    | FaceDirection::NegativeX
                    | FaceDirection::PositiveZ
                    | FaceDirection::NegativeZ => {
                        if i == 1 || i == 2 {
                            // Smooth Flow side trapezoid top edge: exact matching corner offsets
                            let corner_offset = key.corner_offsets_cm[i] as f32 / 100.0;
                            pos[1] -= corner_offset;
                        } else if key.step_bottom_offset_cm > 0 {
                            pos[1] += VOXEL_SIZE - step_bottom_offset;
                        }
                    }
                    FaceDirection::NegativeY => {}
                }
            }

            let ao_mult = AO_TABLE[key.ao[i] as usize];
            let vertex_color = if let Some(alpha) = mask_face_alpha {
                [ao_mult, ao_mult, ao_mult, alpha]
            } else {
                [
                    color[0] * ao_mult,
                    color[1] * ao_mult,
                    color[2] * ao_mult,
                    color[3],
                ]
            };

            self.positions.push(pos);
            self.normals.push(direction.normal_f32());
            self.colors.push(vertex_color);
            let uv_b_x = layer + (key.overlay_layer as f32) * 2048.0;
            let base_uv_b_y = if key.mask_index > 0 {
                (key.mask_index as f32) * 16.0 + frame_count
            } else {
                frame_count
            };
            let uv_b_y = if key.is_underwater {
                base_uv_b_y.signum() * (base_uv_b_y.abs() + 4096.0)
            } else {
                base_uv_b_y
            };
            self.uv_bs.push([uv_b_x, uv_b_y]);
        }

        let eps = 0.0005;

        let uvs_to_push = if key.mask_index > 0 {
            // Connected texture faces are strictly 1x1 quads.
            // Push exact normalized [eps, 1.0 - eps] coordinates without chunk u/v offset
            // so mask_uv and local_uv in the shader never wrap across edges.
            match direction {
                FaceDirection::PositiveY | FaceDirection::NegativeY => [
                    [eps, eps],
                    [eps, 1.0 - eps],
                    [1.0 - eps, 1.0 - eps],
                    [1.0 - eps, eps],
                ],
                _ => [
                    [eps, 1.0 - eps],
                    [eps, eps],
                    [1.0 - eps, eps],
                    [1.0 - eps, 1.0 - eps],
                ],
            }
        } else {
            let u_min = u as f32 + eps;
            let u_max = (u + width) as f32 - eps;
            let v_min = v as f32 + eps;
            let v_max = (v + height) as f32 - eps;

            match direction {
                FaceDirection::PositiveY | FaceDirection::NegativeY => [
                    [u_min, v_min],
                    [u_min, v_max],
                    [u_max, v_max],
                    [u_max, v_min],
                ],
                _ => {
                    let side_v_min = eps;
                    let side_v_max = height as f32 - eps;
                    [
                        [u_min, side_v_max],
                        [u_min, side_v_min],
                        [u_max, side_v_min],
                        [u_max, side_v_max],
                    ]
                }
            }
        };

        let uvs_to_push = if should_swap_uv {
            [
                [uvs_to_push[0][1], uvs_to_push[0][0]],
                [uvs_to_push[1][1], uvs_to_push[1][0]],
                [uvs_to_push[2][1], uvs_to_push[2][0]],
                [uvs_to_push[3][1], uvs_to_push[3][0]],
            ]
        } else {
            uvs_to_push
        };

        self.uvs.extend_from_slice(&uvs_to_push);

        let flip_diagonal = if key.voxel.is_fluid() && direction == FaceDirection::PositiveY {
            // Smooth Flow: choose triangulation diagonal that produces the smoothest surface gradient
            let diff_0_2 =
                (key.corner_offsets_cm[0] as i16 - key.corner_offsets_cm[2] as i16).abs();
            let diff_1_3 =
                (key.corner_offsets_cm[1] as i16 - key.corner_offsets_cm[3] as i16).abs();
            diff_1_3 < diff_0_2
        } else {
            (key.ao[1] as u16 + key.ao[3] as u16) > (key.ao[0] as u16 + key.ao[2] as u16)
        };

        if flip_diagonal {
            self.indices.extend_from_slice(&[
                base_index + 1,
                base_index + 2,
                base_index + 3,
                base_index + 1,
                base_index + 3,
                base_index,
            ]);
        } else {
            self.indices.extend_from_slice(&[
                base_index,
                base_index + 1,
                base_index + 2,
                base_index,
                base_index + 2,
                base_index + 3,
            ]);
        }

        // NOTE: Fluid surfaces are a single double-sided quad (cull_mode: None). A second coplanar
        // underside quad would double the blended alpha and make waterlogged-flora cells (which
        // only emit one layer) look like they have no water on top.
    }

    pub fn into_mesh(self) -> Option<Mesh> {
        if self.positions.is_empty() {
            return None;
        }

        let indices = if self.positions.len() <= 65535 {
            Indices::U16(self.indices.iter().map(|&i| i as u16).collect())
        } else {
            Indices::U32(self.indices)
        };

        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.uv_bs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(indices),
        )
    }

    /// Moves owned geometry buffers out into a `Mesh` without cloning underlying vectors.
    pub fn take_mesh(&mut self) -> Option<Mesh> {
        if self.positions.is_empty() {
            return None;
        }

        let indices = if self.positions.len() <= 65535 {
            let u16_indices = Indices::U16(self.indices.iter().map(|&i| i as u16).collect());
            self.indices.clear();
            u16_indices
        } else {
            Indices::U32(std::mem::take(&mut self.indices))
        };

        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_POSITION,
                std::mem::take(&mut self.positions),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, std::mem::take(&mut self.normals))
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, std::mem::take(&mut self.uvs))
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, std::mem::take(&mut self.uv_bs))
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, std::mem::take(&mut self.colors))
            .with_inserted_indices(indices),
        )
    }

    /// Shifts vertices relative to their bounding-box centroid so Bevy's depth sorter orders
    /// transmissive glass meshes accurately back-to-front even inside the same chunk.
    pub fn take_mesh_centered(&mut self) -> Option<(Mesh, bevy::prelude::Vec3)> {
        if self.positions.is_empty() {
            return None;
        }
        let mut min_p = bevy::prelude::Vec3::splat(f32::INFINITY);
        let mut max_p = bevy::prelude::Vec3::splat(f32::NEG_INFINITY);
        for p in &self.positions {
            let v = bevy::prelude::Vec3::from_array(*p);
            min_p = min_p.min(v);
            max_p = max_p.max(v);
        }
        let centroid = (min_p + max_p) * 0.5;
        for p in &mut self.positions {
            p[0] -= centroid.x;
            p[1] -= centroid.y;
            p[2] -= centroid.z;
        }
        self.take_mesh().map(|mesh| (mesh, centroid))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SliceBitmask {
    pub opaque: [u16; CHUNK_SIZE],
    pub special: [u16; CHUNK_SIZE],
}

#[inline(always)]
fn is_lit_solid_lamp(v: Voxel) -> bool {
    matches!(
        v,
        Voxel::LampWarm
            | Voxel::LampCold
            | Voxel::LampBlue
            | Voxel::LampGreen
            | Voxel::LampRed
    )
}

pub fn extract_all_axis_slices(chunk: &Chunk) -> [[SliceBitmask; CHUNK_SIZE]; 3] {
    if chunk.is_empty() {
        return [[SliceBitmask::default(); CHUNK_SIZE]; 3];
    }

    if chunk.is_fully_solid_opaque() {
        return [[SliceBitmask {
            opaque: [0xFFFF; CHUNK_SIZE],
            special: [0; CHUNK_SIZE],
        }; CHUNK_SIZE]; 3];
    }

    let mut axes = [[SliceBitmask::default(); CHUNK_SIZE]; 3];
    for ly in 0..CHUNK_SIZE {
        for lz in 0..CHUNK_SIZE {
            for lx in 0..CHUNK_SIZE {
                let voxel = chunk.get(lx, ly, lz);
                if voxel.is_empty()
                    || chunk.get_shape(lx, ly, lz).0 != BlockShape::Full
                    || (voxel.has_custom_mesh() && !voxel.is_leaves())
                {
                    continue;
                }
                if voxel.is_solid_opaque() && !is_lit_solid_lamp(voxel) {
                    axes[0][lx].opaque[ly] |= 1u16 << lz;
                    axes[1][ly].opaque[lz] |= 1u16 << lx;
                    axes[2][lz].opaque[ly] |= 1u16 << lx;
                } else {
                    axes[0][lx].special[ly] |= 1u16 << lz;
                    axes[1][ly].special[lz] |= 1u16 << lx;
                    axes[2][lz].special[ly] |= 1u16 << lx;
                }
            }
        }
    }
    axes
}

pub fn extract_slice_bitmask(
    chunk: &Chunk,
    direction: FaceDirection,
    slice: usize,
) -> SliceBitmask {
    if chunk.is_empty() {
        return SliceBitmask::default();
    }

    if chunk.is_fully_solid_opaque() {
        return SliceBitmask {
            opaque: [0xFFFF; CHUNK_SIZE],
            special: [0; CHUNK_SIZE],
        };
    }

    let mut mask = SliceBitmask::default();

    for v in 0..CHUNK_SIZE {
        let mut row_opaque = 0u16;
        let mut row_special = 0u16;

        for u in 0..CHUNK_SIZE {
            let local_voxel = mask_to_voxel(direction, slice, u, v);
            let lx = local_voxel.x as usize;
            let ly = local_voxel.y as usize;
            let lz = local_voxel.z as usize;
            let voxel = chunk.get(lx, ly, lz);

            if voxel.is_empty()
                || chunk.get_shape(lx, ly, lz).0 != BlockShape::Full
                || (voxel.has_custom_mesh() && !voxel.is_leaves())
            {
                continue;
            }

            let bit = 1u16 << u;
            if voxel.is_solid_opaque() && !is_lit_solid_lamp(voxel) {
                row_opaque |= bit;
            } else {
                row_special |= bit;
            }
        }

        mask.opaque[v] = row_opaque;
        mask.special[v] = row_special;
    }

    mask
}

/// Emits a connected-glass face directly into `transparent_buffers` using a compact 5-tile CTM set.
/// Adjacent glass blocks merge borders seamlessly while inner corners retain concave 2x2 bevels.
fn emit_connected_glass_face(
    world: &impl VoxelAccess,
    world_voxel: IVec3,
    local_voxel: IVec3,
    voxel: Voxel,
    direction: FaceDirection,
    textures: &VoxelTextureRegistry,
    transparent_buffers: &mut MeshBuffers,
) {
    let normal = direction.normal();
    let normal_f32 = direction.normal_f32();

    // Viewer-oriented basis where `origin` is top-left (UV 0,0), `right` goes to (1,0),
    // and `down` goes to (0,1). Verified outward CCW winding [TL, BL, BR, TR] = [0,1,2,0,2,3].
    let (origin, right_f, down_f, right_i, down_i) = match direction {
        FaceDirection::PositiveX => (
            [1.0f32, 1.0, 1.0],
            [0.0f32, 0.0, -1.0],
            [0.0f32, -1.0, 0.0],
            IVec3::new(0, 0, -1),
            IVec3::new(0, -1, 0),
        ),
        FaceDirection::NegativeX => (
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, -1.0, 0.0],
            IVec3::new(0, 0, 1),
            IVec3::new(0, -1, 0),
        ),
        FaceDirection::PositiveZ => (
            [0.0, 1.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, -1.0, 0.0],
            IVec3::new(1, 0, 0),
            IVec3::new(0, -1, 0),
        ),
        FaceDirection::NegativeZ => (
            [1.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, -1.0, 0.0],
            IVec3::new(-1, 0, 0),
            IVec3::new(0, -1, 0),
        ),
        FaceDirection::PositiveY => (
            [0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            IVec3::new(1, 0, 0),
            IVec3::new(0, 0, 1),
        ),
        FaceDirection::NegativeY => (
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, -1.0],
            IVec3::new(1, 0, 0),
            IVec3::new(0, 0, -1),
        ),
    };

    let (fallback_layer, _) = textures.get_face_texture_info(voxel, world_voxel, direction);
    let tiles = textures.get_connected_glass(voxel);
    let isolated_layer = tiles.map_or(fallback_layer, |t| t.isolated);
    // Surface types: 6.0 = clear/stained connected glass, 7.0 = dark tinted glass,
    // 8.0 = white frosted glass, 9.0 = black charcoal glass.
    let glass_surface_type = match voxel {
        Voxel::DecoGlassTinted => 7.0f32,
        Voxel::DecoGlassWhite => 8.0f32,
        Voxel::DecoGlassBlack => 9.0f32,
        _ => 6.0f32,
    };

    let quad_layers: [u16; 4] = if let (true, Some(t)) = (textures.connected_textures, tiles) {
        let is_conn = |off: IVec3| -> bool {
            let nb_pos = world_voxel + off;
            world.get_voxel(nb_pos) == Some(voxel)
                && world.get_voxel(nb_pos + normal) != Some(voxel)
        };
        let mut out = [isolated_layer; 4];
        for qy in 0..2 {
            for qx in 0..2 {
                let h_dir = if qx == 0 { -right_i } else { right_i };
                let v_dir = if qy == 0 { -down_i } else { down_i };
                let h = is_conn(h_dir);
                let v = is_conn(v_dir);
                let d = h && v && is_conn(h_dir + v_dir);
                out[qy * 2 + qx] = match (h, v, d) {
                    (false, false, _) => t.isolated,
                    (true, true, true) => t.interior,
                    (false, true, _) => t.vertical,
                    (true, false, _) => t.horizontal,
                    (true, true, false) => t.corner,
                };
            }
        }
        out
    } else {
        [isolated_layer; 4]
    };

    let lx = local_voxel.x as f32;
    let ly = local_voxel.y as f32;
    let lz = local_voxel.z as f32;
    let eps = 0.0005f32;

    let mut push_sub_quad = |u0: f32, v0: f32, u1: f32, v1: f32, layer: u16| {
        let base_idx = transparent_buffers.positions.len() as u32;
        let corner = |tu: f32, tv: f32| -> [f32; 3] {
            [
                (lx + origin[0] + right_f[0] * tu + down_f[0] * tv) * VOXEL_SIZE,
                (ly + origin[1] + right_f[1] * tu + down_f[1] * tv) * VOXEL_SIZE,
                (lz + origin[2] + right_f[2] * tu + down_f[2] * tv) * VOXEL_SIZE,
            ]
        };
        let uv_u0 = if u0 <= 0.0 { eps } else { u0 };
        let uv_u1 = if u1 >= 1.0 { 1.0 - eps } else { u1 };
        let uv_v0 = if v0 <= 0.0 { eps } else { v0 };
        let uv_v1 = if v1 >= 1.0 { 1.0 - eps } else { v1 };

        // [TL, BL, BR, TR]
        transparent_buffers.positions.push(corner(u0, v0));
        transparent_buffers.positions.push(corner(u0, v1));
        transparent_buffers.positions.push(corner(u1, v1));
        transparent_buffers.positions.push(corner(u1, v0));
        transparent_buffers.uvs.push([uv_u0, uv_v0]);
        transparent_buffers.uvs.push([uv_u0, uv_v1]);
        transparent_buffers.uvs.push([uv_u1, uv_v1]);
        transparent_buffers.uvs.push([uv_u1, uv_v0]);
        for _ in 0..4 {
            transparent_buffers.normals.push(normal_f32);
            transparent_buffers.colors.push([1.0, 1.0, 1.0, glass_surface_type]);
            transparent_buffers.uv_bs.push([layer as f32, 1.0]);
        }
        transparent_buffers.indices.extend_from_slice(&[
            base_idx,
            base_idx + 1,
            base_idx + 2,
            base_idx,
            base_idx + 2,
            base_idx + 3,
        ]);
    };

    if quad_layers[0] == quad_layers[1]
        && quad_layers[1] == quad_layers[2]
        && quad_layers[2] == quad_layers[3]
    {
        push_sub_quad(0.0, 0.0, 1.0, 1.0, quad_layers[0]);
    } else {
        for qy in 0..2 {
            for qx in 0..2 {
                let u0 = qx as f32 * 0.5;
                let v0 = qy as f32 * 0.5;
                push_sub_quad(u0, v0, u0 + 0.5, v0 + 0.5, quad_layers[qy * 2 + qx]);
            }
        }
    }
}

pub struct ChunkMesher;

impl ChunkMesher {
    pub fn build_meshes(
        world: &impl VoxelAccess,
        chunk_coordinate: IVec3,
        textures: &VoxelTextureRegistry,
    ) -> ChunkMeshes {
        Self::build_meshes_with_lod(world, chunk_coordinate, textures, None)
    }

    pub fn build_meshes_with_lod(
        world: &impl VoxelAccess,
        chunk_coordinate: IVec3,
        textures: &VoxelTextureRegistry,
        player_chunk: Option<IVec3>,
    ) -> ChunkMeshes {
        let Some(chunk) = world.get_chunk(chunk_coordinate) else {
            return ChunkMeshes {
                opaque: None,
                transparent: None,
                glass: None,
                glass_colored: None,
                tinted_glass_shadow: None,
                grass: None,
                visibility_mask: (1u64 << 36) - 1,
            };
        };

        // Early-exit 1: A chunk with zero non-air voxels contains no geometry.
        if chunk.is_empty() {
            return ChunkMeshes {
                opaque: None,
                transparent: None,
                glass: None,
                glass_colored: None,
                tinted_glass_shadow: None,
                grass: None,
                visibility_mask: (1u64 << 36) - 1,
            };
        }

        // Early-exit 2: A chunk that is 100% solid opaque and surrounded on all 6 faces by
        // other 100% solid opaque chunks has zero exposed boundary or internal faces.
        let is_fully_solid = chunk.is_fully_solid_opaque();
        if is_fully_solid {
            let all_neighbors_solid = FACE_DIRECTIONS.iter().all(|&direction| {
                let neighbor_chunk_coord = chunk_coordinate + direction.normal();
                world
                    .get_chunk(neighbor_chunk_coord)
                    .is_some_and(Chunk::is_fully_solid_opaque)
            });

            if all_neighbors_solid {
                return ChunkMeshes {
                    opaque: None,
                    transparent: None,
                    glass: None,
                    glass_colored: None,
                    tinted_glass_shadow: None,
                    grass: None,
                    visibility_mask: 0,
                };
            }
        }

        let chunk_voxel_origin = chunk_coordinate * CHUNK_SIZE as i32;

        THREAD_SCRATCH_BUFFERS.with(|scratch_cell| {
            let mut scratch_opt = scratch_cell.borrow_mut();
            let scratch = scratch_opt.get_or_insert_with(MesherScratchBuffers::new);
            scratch.reset();

            let MesherScratchBuffers {
                opaque: ref mut opaque_buffers,
                transparent: ref mut transparent_buffers,
                glass: ref mut glass_buffers,
                glass_colored: ref mut glass_colored_buffers,
                tinted_glass_shadow: ref mut tinted_glass_shadow_buffers,
                grass: ref mut grass_buffers,
            } = *scratch;

        let axis_slices = extract_all_axis_slices(chunk);

        for direction in FACE_DIRECTIONS {
            // Optimization for solid chunks: if the chunk is solid opaque and the neighbor
            // in `direction` is also solid opaque, the boundary slice towards it has 0 faces.
            if is_fully_solid {
                let neighbor_chunk_coord = chunk_coordinate + direction.normal();
                if world
                    .get_chunk(neighbor_chunk_coord)
                    .is_some_and(Chunk::is_fully_solid_opaque)
                {
                    continue;
                }
            }

            let slice_range = if is_fully_solid {
                match direction {
                    FaceDirection::PositiveX
                    | FaceDirection::PositiveY
                    | FaceDirection::PositiveZ => (CHUNK_SIZE - 1)..CHUNK_SIZE,
                    FaceDirection::NegativeX
                    | FaceDirection::NegativeY
                    | FaceDirection::NegativeZ => 0..1,
                }
            } else {
                0..CHUNK_SIZE
            };

            let axis_idx = match direction {
                FaceDirection::PositiveX | FaceDirection::NegativeX => 0,
                FaceDirection::PositiveY | FaceDirection::NegativeY => 1,
                FaceDirection::PositiveZ | FaceDirection::NegativeZ => 2,
            };
            let chunk_slices = &axis_slices[axis_idx];

            // Boundary neighbor slice bitmask (from adjacent chunk)
            let neighbor_boundary_slice = {
                let neighbor_chunk_coord = chunk_coordinate + direction.normal();
                if let Some(neighbor_chunk) = world.get_chunk(neighbor_chunk_coord) {
                    let boundary_s = match direction {
                        FaceDirection::PositiveX
                        | FaceDirection::PositiveY
                        | FaceDirection::PositiveZ => 0,
                        FaceDirection::NegativeX
                        | FaceDirection::NegativeY
                        | FaceDirection::NegativeZ => CHUNK_SIZE - 1,
                    };
                    extract_slice_bitmask(neighbor_chunk, direction, boundary_s)
                } else {
                    SliceBitmask::default()
                }
            };

            for slice in slice_range {
                let current_slice = chunk_slices[slice];
                let neighbor_slice = match direction {
                    FaceDirection::PositiveX
                    | FaceDirection::PositiveY
                    | FaceDirection::PositiveZ => {
                        if slice + 1 < CHUNK_SIZE {
                            chunk_slices[slice + 1]
                        } else {
                            neighbor_boundary_slice
                        }
                    }
                    FaceDirection::NegativeX
                    | FaceDirection::NegativeY
                    | FaceDirection::NegativeZ => {
                        if slice > 0 {
                            chunk_slices[slice - 1]
                        } else {
                            neighbor_boundary_slice
                        }
                    }
                };

                let mut mask: [Option<FaceKey>; MASK_SIZE] = [None; MASK_SIZE];

                for v in 0..CHUNK_SIZE {
                    let current_opaque = current_slice.opaque[v];
                    let neighbor_opaque = neighbor_slice.opaque[v];

                    // Bitwise Face Culling across all 16 voxels in the row:
                    // An opaque face is visible ONLY if neighbor is NOT opaque.
                    let visible_opaque = current_opaque & !neighbor_opaque;
                    let special_voxels = current_slice.special[v];

                    let mut candidate_bits = visible_opaque | special_voxels;
                    if candidate_bits == 0 {
                        // Entire 16-voxel row has 0 exposed faces: skip all world queries
                        continue;
                    }

                    // Extract candidate positions using CPU intrinsic trailing_zeros
                    while candidate_bits != 0 {
                        let u = candidate_bits.trailing_zeros() as usize;
                        candidate_bits &= candidate_bits - 1; // Clear lowest set bit

                        let local_voxel = mask_to_voxel(direction, slice, u, v);
                        let lx = local_voxel.x as usize;
                        let ly = local_voxel.y as usize;
                        let lz = local_voxel.z as usize;
                        let voxel = chunk.get(lx, ly, lz);
                        let (shape, orientation) = chunk.get_shape(lx, ly, lz);

                        let skip_custom = if voxel.is_leaves() {
                            textures.leaves_style == crate::core::LeavesStyle::Fancy
                        } else {
                            voxel.has_custom_mesh()
                        };
                        if voxel.is_empty() || shape != BlockShape::Full || skip_custom {
                            continue;
                        }

                        let world_voxel = chunk_voxel_origin + local_voxel;
                        let neighbor_coordinate = world_voxel + direction.normal();
                        let neighbor_opt = world.get_voxel(neighbor_coordinate);
                        let neighbor = neighbor_opt.unwrap_or(Voxel::Air);
                        let (neighbor_shape, _) = world.get_shape(neighbor_coordinate);
                        let mut step_bottom_offset_cm = 0u8;

                        if voxel.is_fluid()
                            && (neighbor.is_marine_flora()
                                || neighbor.is_coral_plant()
                                || neighbor.is_coral_fan()
                                || is_submerged_fixture(world, neighbor_coordinate, neighbor))
                        {
                            continue;
                        }

                        if voxel.is_fluid()
                            && direction != FaceDirection::PositiveY
                            && neighbor_opt.is_none()
                        {
                            // Never emit artificial fluid seam faces bordering unloaded horizontal or lower chunks.
                            // PositiveY is intentionally excluded because unallocated sky chunks above sea level are Air.
                            continue;
                        }

                        if voxel.is_fluid()
                            && direction != FaceDirection::PositiveY
                            && direction != FaceDirection::NegativeY
                        {
                            if neighbor == voxel || (voxel.is_water() && neighbor.is_water()) {
                                let v_offset = (water_surface_height_offset(world, world_voxel)
                                    * 100.0)
                                    .round() as u8;
                                let n_offset =
                                    (water_surface_height_offset(world, neighbor_coordinate)
                                        * 100.0)
                                        .round() as u8;
                                if v_offset < n_offset {
                                    step_bottom_offset_cm = n_offset;
                                } else {
                                    continue;
                                }
                            } else if !should_render_face(voxel, neighbor) {
                                continue;
                            }
                        } else if voxel.is_fluid() && direction == FaceDirection::PositiveY {
                            // Fluids have lowered top surfaces (Smooth Flow ~0.90m), so always render their
                            // top face unless directly submerged under the same fluid (or waterlogged marine flora).
                            let same_fluid = neighbor == voxel || (voxel.is_water() && neighbor.is_water());
                            if same_fluid {
                                // Preserve the flat water surface where an exposed falling waterfall column
                                // enters a horizontal lake/river pool, preventing a transparent hole straight down.
                                let keep_waterfall_pool_cap = if voxel.is_water() {
                                    const CARDINALS: [IVec3; 4] = [
                                        IVec3::X,
                                        IVec3::NEG_X,
                                        IVec3::Z,
                                        IVec3::NEG_Z,
                                    ];
                                    let above_exposed_to_air = CARDINALS
                                        .iter()
                                        .any(|&d| world.get_voxel(neighbor_coordinate + d) == Some(Voxel::Air));
                                    let self_has_water_neighbor = CARDINALS.iter().any(|&d| {
                                        world
                                            .get_voxel(world_voxel + d)
                                            .is_some_and(Voxel::is_water)
                                    });
                                    above_exposed_to_air && self_has_water_neighbor
                                } else {
                                    false
                                };
                                if !keep_waterfall_pool_cap {
                                    continue;
                                }
                            } else if neighbor.is_solid_opaque()
                                && neighbor_shape == BlockShape::Full
                                && compute_fluid_corner_offsets(world, world_voxel)
                                    .iter()
                                    .all(|&c| c <= 0.001)
                            {
                                continue;
                            }
                        } else {
                            if voxel == Voxel::DecoGlassTinted && neighbor != Voxel::DecoGlassTinted {
                                let (origin, right_f, down_f) = match direction {
                                    FaceDirection::PositiveX => ([1.0f32, 1.0, 1.0], [0.0f32, 0.0, -1.0], [0.0f32, -1.0, 0.0]),
                                    FaceDirection::NegativeX => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]),
                                    FaceDirection::PositiveZ => ([0.0, 1.0, 1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
                                    FaceDirection::NegativeZ => ([1.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
                                    FaceDirection::PositiveY => ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
                                    FaceDirection::NegativeY => ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
                                };
                                let lx = local_voxel.x as f32;
                                let ly = local_voxel.y as f32;
                                let lz = local_voxel.z as f32;
                                let normal_f32 = direction.normal_f32();
                                let base_idx = tinted_glass_shadow_buffers.positions.len() as u32;
                                let corner = |tu: f32, tv: f32| -> [f32; 3] {
                                    [
                                        (lx + origin[0] + right_f[0] * tu + down_f[0] * tv) * VOXEL_SIZE,
                                        (ly + origin[1] + right_f[1] * tu + down_f[1] * tv) * VOXEL_SIZE,
                                        (lz + origin[2] + right_f[2] * tu + down_f[2] * tv) * VOXEL_SIZE,
                                    ]
                                };
                                tinted_glass_shadow_buffers.positions.push(corner(0.0, 0.0));
                                tinted_glass_shadow_buffers.positions.push(corner(0.0, 1.0));
                                tinted_glass_shadow_buffers.positions.push(corner(1.0, 1.0));
                                tinted_glass_shadow_buffers.positions.push(corner(1.0, 0.0));
                                tinted_glass_shadow_buffers.uvs.push([0.0, 0.0]);
                                tinted_glass_shadow_buffers.uvs.push([0.0, 1.0]);
                                tinted_glass_shadow_buffers.uvs.push([1.0, 1.0]);
                                tinted_glass_shadow_buffers.uvs.push([1.0, 0.0]);
                                for _ in 0..4 {
                                    tinted_glass_shadow_buffers.normals.push(normal_f32);
                                    tinted_glass_shadow_buffers.colors.push([1.0, 1.0, 1.0, 1.0]);
                                    tinted_glass_shadow_buffers.uv_bs.push([0.0, 1.0]);
                                }
                                tinted_glass_shadow_buffers.indices.extend_from_slice(&[
                                    base_idx,
                                    base_idx + 1,
                                    base_idx + 2,
                                    base_idx,
                                    base_idx + 2,
                                    base_idx + 3,
                                ]);
                            }
                            let neighbor_has_custom = neighbor.has_custom_mesh()
                                && !(neighbor.is_leaves()
                                    && textures.leaves_style != crate::core::LeavesStyle::Fancy);
                            if neighbor_shape == BlockShape::Full
                                && !neighbor_has_custom
                                && !should_render_face(voxel, neighbor)
                            {
                                continue;
                            }
                        }

                        // Optional Smart Interior Core Leaf Culling: only culls internal leaf-to-leaf
                        // faces for core blocks completely surrounded on all 6 sides, leaving the outer
                        // canopy shell double-walled so trees never look transparent against the sky.
                        if textures.leaf_culling
                            && voxel.is_leaves()
                            && neighbor.is_leaves()
                            && neighbor_shape == BlockShape::Full
                        {
                            let is_interior_core = FACE_DIRECTIONS.iter().all(|dir| {
                                world
                                    .get_voxel(world_voxel + dir.normal())
                                    .is_some_and(|adj| adj.is_leaves() || adj.is_solid_opaque())
                            });
                            if is_interior_core {
                                continue;
                            }
                        }

                        if voxel.is_connected_glass() {
                            let target_buf: &mut MeshBuffers = if voxel == Voxel::DecoGlass {
                                &mut *glass_buffers
                            } else {
                                &mut *glass_colored_buffers
                            };
                            emit_connected_glass_face(
                                world,
                                world_voxel,
                                local_voxel,
                                voxel,
                                direction,
                                textures,
                                target_buf,
                            );
                            continue;
                        }

                        let (texture_layer, frame_count) = textures.get_face_texture_info_oriented(
                            voxel,
                            world_voxel,
                            direction,
                            orientation,
                        );
                        let is_grass = voxel == Voxel::Grass;
                        let mut tint_color = voxel.tint_color_at(world_voxel);

                        // Quantize smoothly blended RGB biome tints to 1/32 steps so adjacent grass/leaf
                        // blocks merge cleanly into wide greedy quads.
                        if voxel.is_leaves() {
                            let above1 = world
                                .get_voxel(world_voxel + IVec3::Y)
                                .is_some_and(|v| v.is_leaves() || v.is_solid_opaque());
                            let above2 = world
                                .get_voxel(world_voxel + IVec3::Y * 2)
                                .is_some_and(|v| v.is_leaves() || v.is_solid_opaque());
                            let mut leaf_ao = 1.0f32;
                            if above1 {
                                leaf_ao -= 0.16;
                            }
                            if above1 && above2 {
                                leaf_ao -= 0.14;
                            }
                            let leaf_ao = leaf_ao.clamp(0.68, 1.0);
                            tint_color[0] *= leaf_ao;
                            tint_color[1] *= leaf_ao;
                            tint_color[2] *= leaf_ao;
                        }
                        for c in &mut tint_color[0..3] {
                            *c = (*c * 32.0).round() / 32.0;
                        }

                        tint_color[3] = if voxel.is_water() {
                            1.0
                        } else if voxel == Voxel::LiquidLava {
                            4.0
                        } else if voxel.is_fluid() {
                            2.0
                        } else if voxel.is_leaves() {
                            3.0
                        } else if voxel.is_transparent() {
                            0.0
                        } else if voxel.is_painted() {
                            0.6
                        } else if is_grass && direction != FaceDirection::PositiveY {
                            1.35
                        } else {
                            1.0
                        };

                        let (surface_offset_cm, corner_offsets_cm) = if voxel.is_fluid() {
                            let raw_corners = compute_fluid_corner_offsets(world, world_voxel);
                            let c_nw = (raw_corners[0] * 100.0).round() as u8;
                            let c_sw = (raw_corners[1] * 100.0).round() as u8;
                            let c_se = (raw_corners[2] * 100.0).round() as u8;
                            let c_ne = (raw_corners[3] * 100.0).round() as u8;
                            let avg = ((c_nw as u16 + c_sw as u16 + c_se as u16 + c_ne as u16) / 4) as u8;
                            let mapped_corners = match direction {
                                FaceDirection::PositiveY => [c_nw, c_sw, c_se, c_ne],
                                FaceDirection::PositiveX => [0, c_ne, c_se, 0],
                                FaceDirection::NegativeX => [0, c_sw, c_nw, 0],
                                FaceDirection::PositiveZ => [0, c_se, c_sw, 0],
                                FaceDirection::NegativeZ => [0, c_nw, c_ne, 0],
                                FaceDirection::NegativeY => [0, 0, 0, 0],
                            };
                            (avg, mapped_corners)
                        } else {
                            (0, [0; 4])
                        };

                        let ao = if voxel.is_fluid() || voxel.is_light() {
                            [3, 3, 3, 3]
                        } else {
                            [
                                compute_vertex_ao(world, world_voxel, direction, 0),
                                compute_vertex_ao(world, world_voxel, direction, 1),
                                compute_vertex_ao(world, world_voxel, direction, 2),
                                compute_vertex_ao(world, world_voxel, direction, 3),
                            ]
                        };

                        let (overlay_layer, mask_index_val, packed_tint) = match direction {
                            FaceDirection::PositiveY
                            | FaceDirection::PositiveX
                            | FaceDirection::NegativeX
                            | FaceDirection::PositiveZ
                            | FaceDirection::NegativeZ => {
                                compute_block_transition(world, world_voxel, voxel, direction, textures)
                            }
                            _ => (0, 0, 0),
                        };

                        // Fluid faces and faces with transition overlays stay 1x1 so shader masks
                        // align perfectly per-block, while uniform faces merge greedily.
                        let is_isolated_voxel =
                            (voxel.is_fluid() && direction != FaceDirection::NegativeY)
                            || mask_index_val > 0;

                        mask[mask_index(u, v)] = Some(FaceKey {
                            voxel,
                            texture_layer,
                            frame_count,
                            tint_color,
                            surface_offset_cm,
                            corner_offsets_cm,
                            step_bottom_offset_cm,
                            is_isolated_voxel,
                            orientation,
                            ao,
                            overlay_layer,
                            mask_index: mask_index_val,
                            packed_tint,
                            is_underwater: !voxel.is_fluid()
                                && (neighbor.is_water()
                                    || neighbor.is_marine_flora()
                                    || neighbor.is_coral_plant()
                                    || neighbor.is_coral_fan()
                                    || is_submerged_fixture(world, neighbor_coordinate, neighbor)),
                        });
                    }
                }

                greedy_merge_mask(
                    &mut mask,
                    direction,
                    slice,
                    opaque_buffers,
                    transparent_buffers,
                );
            }
        }

        if chunk.has_shapes() {
            mesh_shaped_voxels(
                world,
                chunk,
                chunk_coordinate,
                textures,
                opaque_buffers,
                transparent_buffers,
            );
        }

        if !is_fully_solid && textures.leaves_style != crate::core::LeavesStyle::Blocky {
            crate::meshing::shapes::mesh_bushy_leaves(
                world,
                chunk,
                chunk_coordinate,
                textures,
                opaque_buffers,
            );
        }

        let should_emit_grass = textures.grass_enabled
            && !chunk.is_subterranean()
            && chunk.has_any_grass_turf();

        if should_emit_grass {
            let base_density = textures.grass_density.clamp(16, 64);
            let cheb_dist = player_chunk.map_or(0, |p| {
                (chunk_coordinate.x - p.x)
                    .abs()
                    .max((chunk_coordinate.z - p.z).abs())
            });
            let (blade_count, lod_quads) = if cheb_dist <= 2 {
                (base_density, 2usize)
            } else if cheb_dist == 3 {
                ((base_density * 5 / 8).max(10), 2usize)
            } else {
                ((base_density / 3).max(6), 1usize)
            };

            if blade_count > 0 {
                for z in 0..CHUNK_SIZE {
                    for x in 0..CHUNK_SIZE {
                        for y in 0..CHUNK_SIZE {
                            let voxel = chunk.get(x, y, z);
                            if voxel.has_grass_turf() {
                                let above = if y + 1 < CHUNK_SIZE {
                                    chunk.get(x, y + 1, z)
                                } else {
                                    let above_chunk_coord = chunk_coordinate + IVec3::Y;
                                    world
                                        .get_chunk(above_chunk_coord)
                                        .map(|c| c.get(x, 0, z))
                                        .unwrap_or(Voxel::Air)
                                };

                                if !above.is_solid_opaque() && !above.is_fluid() {
                                    let block_local = IVec3::new(x as i32, y as i32, z as i32);
                                    let world_pos = chunk_voxel_origin + block_local;
                                    let tint = if voxel.is_tundra_grass() {
                                        // Reddish/rusty tundra grass blade tint matching `soil_tundra_grass_top.png`
                                        [0.66, 0.36, 0.16, 1.0]
                                    } else {
                                        voxel.tint_color_at(world_pos)
                                    };
                                    let (shape, orientation) = chunk.get_shape(x, y, z);
                                    crate::environment::foliage::generator::emit_block_grass_blades(
                                        grass_buffers,
                                        block_local,
                                        chunk_voxel_origin,
                                        blade_count,
                                        lod_quads,
                                        [tint[0], tint[1], tint[2]],
                                        0.0,
                                        shape,
                                        orientation,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        let visibility_mask = if chunk.is_subterranean() {
            compute_chunk_visibility_mask(chunk)
        } else {
            (1u64 << 36) - 1
        };

        ChunkMeshes {
            opaque: opaque_buffers.take_mesh(),
            transparent: transparent_buffers.take_mesh(),
            glass: glass_buffers.take_mesh_centered(),
            glass_colored: glass_colored_buffers.take_mesh_centered(),
            tinted_glass_shadow: tinted_glass_shadow_buffers.take_mesh(),
            grass: grass_buffers.take_mesh(),
            visibility_mask,
        }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mesher_scratch_buffers_reset() {
        let mut scratch = MesherScratchBuffers::new();
        scratch.opaque.positions.push([1.0, 2.0, 3.0]);
        assert!(!scratch.opaque.positions.is_empty());
        scratch.reset();
        assert!(scratch.opaque.positions.is_empty());
        assert!(scratch.opaque.positions.capacity() > 0);
    }
}
