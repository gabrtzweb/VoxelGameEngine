use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::{IVec3, Mesh},
};

use super::{
    shapes::{is_submerged_fixture, mesh_shaped_voxels},
    textures::VoxelTextureRegistry,
};
use crate::{
    simulation::fluid::{compute_fluid_corner_offsets, water_surface_height_offset},
    world::{BlockShape, CHUNK_SIZE, CHUNK_VOLUME, Chunk, VOXEL_SIZE, Voxel, VoxelAccess},
};

const MASK_SIZE: usize = CHUNK_SIZE * CHUNK_SIZE;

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
fn is_block_occluding(world: &impl VoxelAccess, world_coord: IVec3) -> bool {
    if let Some(v) = world.get_voxel(world_coord)
        && v.is_solid_opaque() {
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
    pub grass: Option<Mesh>,
    pub visibility_mask: u64,
}

/// Bit-packed vertex layout for voxel geometry (Milestone 16.3).
/// Compresses the legacy 56-byte vertex format down to 16 bytes:
/// - `pos_and_normal_ao`: local coordinate [0..16] (3 bytes) + face normal (3 bits) & AO (2 bits) in byte 4.
/// - `uv`: fixed-point packed texture coordinates [0..32.0] into two `u16` values.
/// - `material_and_flags`: texture array layer (16 bits) + animation/fluid/foliage wind flags (16 bits).
/// - `color_tint`: 4 bytes RGBA (biome color tint and water absorption factor).
///
/// Total: 16 bytes per vertex (~71.4% reduction in VRAM bandwidth and mesh buffer size).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VoxelVertexPacked {
    pub pos_and_normal_ao: u32,
    pub uv: u32,
    pub material_and_flags: u32,
    pub color_tint: [u8; 4],
}

impl VoxelVertexPacked {
    #[inline(always)]
    pub fn pack(
        x: u8,
        y: u8,
        z: u8,
        normal_idx: u8,
        ao: u8,
        u: f32,
        v: f32,
        texture_layer: u16,
        flags: u16,
        color: [f32; 4],
    ) -> Self {
        let pos_and_normal_ao = (x as u32)
            | ((y as u32) << 8)
            | ((z as u32) << 16)
            | (((normal_idx & 0x7) as u32 | (((ao & 0x3) as u32) << 3)) << 24);

        let u_fixed = ((u.clamp(0.0, 32.0) * 1024.0) as u32) & 0xFFFF;
        let v_fixed = ((v.clamp(0.0, 32.0) * 1024.0) as u32) & 0xFFFF;
        let uv = u_fixed | (v_fixed << 16);

        let material_and_flags = (texture_layer as u32) | ((flags as u32) << 16);

        let color_tint = [
            (color[0].clamp(0.0, 1.0) * 255.0) as u8,
            (color[1].clamp(0.0, 1.0) * 255.0) as u8,
            (color[2].clamp(0.0, 1.0) * 255.0) as u8,
            (color[3].clamp(0.0, 1.0) * 255.0) as u8,
        ];

        Self {
            pos_and_normal_ao,
            uv,
            material_and_flags,
            color_tint,
        }
    }

    #[inline(always)]
    pub fn unpack_position(&self) -> [f32; 3] {
        [
            (self.pos_and_normal_ao & 0xFF) as f32,
            ((self.pos_and_normal_ao >> 8) & 0xFF) as f32,
            ((self.pos_and_normal_ao >> 16) & 0xFF) as f32,
        ]
    }

    #[inline(always)]
    pub fn unpack_normal_idx(&self) -> u8 {
        ((self.pos_and_normal_ao >> 24) & 0x7) as u8
    }

    #[inline(always)]
    pub fn unpack_ao(&self) -> u8 {
        ((self.pos_and_normal_ao >> 27) & 0x3) as u8
    }

    #[inline(always)]
    pub fn unpack_uv(&self) -> [f32; 2] {
        let u = (self.uv & 0xFFFF) as f32 / 1024.0;
        let v = ((self.uv >> 16) & 0xFFFF) as f32 / 1024.0;
        [u, v]
    }

    #[inline(always)]
    pub fn unpack_texture_layer(&self) -> u16 {
        (self.material_and_flags & 0xFFFF) as u16
    }

    #[inline(always)]
    pub fn unpack_flags(&self) -> u16 {
        ((self.material_and_flags >> 16) & 0xFFFF) as u16
    }

    #[inline(always)]
    pub fn unpack_color(&self) -> [f32; 4] {
        [
            self.color_tint[0] as f32 / 255.0,
            self.color_tint[1] as f32 / 255.0,
            self.color_tint[2] as f32 / 255.0,
            self.color_tint[3] as f32 / 255.0,
        ]
    }
}

pub struct MesherScratchBuffers {
    pub opaque: MeshBuffers,
    pub transparent: MeshBuffers,
    pub grass: MeshBuffers,
}

impl MesherScratchBuffers {
    pub fn new() -> Self {
        Self {
            opaque: MeshBuffers::with_capacity(512),
            transparent: MeshBuffers::with_capacity(64),
            grass: MeshBuffers::with_capacity(128),
        }
    }

    pub fn reset(&mut self) {
        self.opaque.clear();
        self.transparent.clear();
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

    /// Builds a mesh from the buffers while retaining the underlying buffer allocations for reuse.
    pub fn to_mesh(&self) -> Option<Mesh> {
        if self.positions.is_empty() {
            return None;
        }

        let indices = if self.positions.len() <= 65535 {
            Indices::U16(self.indices.iter().map(|&i| i as u16).collect())
        } else {
            Indices::U32(self.indices.clone())
        };

        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.uv_bs.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors.clone())
            .with_inserted_indices(indices),
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SliceBitmask {
    pub opaque: [u16; CHUNK_SIZE],
    pub special: [u16; CHUNK_SIZE],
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
                || voxel.has_custom_mesh()
            {
                continue;
            }

            let bit = 1u16 << u;
            if voxel.is_solid_opaque() {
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
                grass: None,
                visibility_mask: (1u64 << 36) - 1,
            };
        };

        // Early-exit 1: A chunk with zero non-air voxels contains no geometry.
        if chunk.is_empty() {
            return ChunkMeshes {
                opaque: None,
                transparent: None,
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
                grass: ref mut grass_buffers,
            } = *scratch;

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

            // Pre-extract slice bitmasks for the current chunk along this direction
            let chunk_slices: [SliceBitmask; CHUNK_SIZE] =
                std::array::from_fn(|s| extract_slice_bitmask(chunk, direction, s));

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

                        if voxel.is_empty() || shape != BlockShape::Full || voxel.has_custom_mesh()
                        {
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
                                continue;
                            }
                        } else if neighbor_shape == BlockShape::Full
                            && !neighbor.has_custom_mesh()
                            && !should_render_face(voxel, neighbor)
                        {
                            continue;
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

                        let (texture_layer, frame_count) = textures.get_face_texture_info_oriented(
                            voxel,
                            world_voxel,
                            direction,
                            orientation,
                        );
                        let is_grass = voxel.is_grass_soil();
                        let mut tint_color = if is_grass {
                            match direction {
                                FaceDirection::PositiveY => voxel.tint_color_at(world_voxel),
                                FaceDirection::NegativeY => [1.0, 1.0, 1.0, 1.0],
                                _ => voxel.tint_color_at(world_voxel),
                            }
                        } else {
                            voxel.tint_color_at(world_voxel)
                        };

                        // Quantize smoothly blended RGB biome tints to 1/32 steps so adjacent grass/leaf
                        // blocks merge cleanly into wide greedy quads.
                        for c in &mut tint_color[0..3] {
                            *c = (*c * 32.0).round() / 32.0;
                        }

                        tint_color[3] = if voxel.is_water() {
                            1.0
                        } else if voxel == Voxel::LiquidLava {
                            4.0
                        } else if voxel.is_fluid() {
                            2.0
                        } else if voxel.is_transparent() {
                            0.0
                        } else if voxel.is_painted() {
                            0.6
                        } else if is_grass
                            && textures.full_grass
                            && direction != FaceDirection::PositiveY
                            && direction != FaceDirection::NegativeY
                        {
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

        let visibility_mask = compute_chunk_visibility_mask(chunk);

        ChunkMeshes {
            opaque: opaque_buffers.to_mesh(),
            transparent: transparent_buffers.to_mesh(),
            grass: grass_buffers.to_mesh(),
            visibility_mask,
        }
        })
    }
}

pub fn should_render_face(voxel: Voxel, neighbor: Voxel) -> bool {
    if voxel.is_fluid() {
        if neighbor.is_marine_flora()
            || neighbor.is_coral_fan()
            || neighbor.is_rubble()
            || neighbor.is_pebble()
        {
            return false;
        }
        return neighbor.is_empty()
            || neighbor == Voxel::Occupied
            || (neighbor.is_fluid() && neighbor != voxel && !(voxel.is_water() && neighbor.is_water()))
            || (!neighbor.is_fluid() && (neighbor.is_transparent() || neighbor.is_leaves()));
    }

    if voxel.is_transparent() {
        return neighbor.is_empty()
            || neighbor == Voxel::Occupied
            || neighbor.is_fluid()
            || neighbor.is_leaves()
            || (neighbor.is_transparent() && neighbor != voxel);
    }

    if voxel.is_leaves() {
        // Leaves cull against solid opaque blocks (trunks, branches, dirt, stone)
        // but render against air, water, and adjacent leaves for dense volumetric foliage.
        return !neighbor.is_solid_opaque();
    }

    // Solid opaque blocks render against air, transparent fluids, leaves, transparent blocks, occupied cells, or custom mesh blocks.
    // Solid opaque blocks render against air, non-solid blocks, AND all fluids (including opaque fluids
    // like Lava/Tar/Blood) because Smooth Flow lowers fluid surfaces by 0.10m, exposing the upper rim of adjacent walls.
    neighbor.is_empty()
        || !neighbor.is_solid_opaque()
        || neighbor.has_custom_mesh()
        || neighbor.is_transparent()
        || neighbor.is_leaves()
        || neighbor.is_fluid_transparent()
        || neighbor == Voxel::Occupied
}

pub fn greedy_merge_mask(
    mask: &mut [Option<FaceKey>; MASK_SIZE],
    direction: FaceDirection,
    slice: usize,
    opaque_buffers: &mut MeshBuffers,
    transparent_buffers: &mut MeshBuffers,
) {
    let mut populated = [0u16; CHUNK_SIZE];
    for v in 0..CHUNK_SIZE {
        let mut row_bits = 0u16;
        for u in 0..CHUNK_SIZE {
            if mask[mask_index(u, v)].is_some() {
                row_bits |= 1 << u;
            }
        }
        populated[v] = row_bits;
    }

    for v in 0..CHUNK_SIZE {
        while populated[v] != 0 {
            let u = populated[v].trailing_zeros() as usize;

            let index = mask_index(u, v);
            let Some(key) = mask[index] else {
                populated[v] &= !(1 << u);
                continue;
            };

            let (width, height) = if key.is_isolated_voxel {
                (1, 1)
            } else {
                let mut width = 1;

                while u + width < CHUNK_SIZE {
                    let candidate = mask[mask_index(u + width, v)];

                    if candidate.is_some_and(|c| c.matches(key)) {
                        width += 1;
                    } else {
                        break;
                    }
                }

                let mut height = 1;

                'rows: while v + height < CHUNK_SIZE {
                    for du in 0..width {
                        let candidate = mask[mask_index(u + du, v + height)];

                        if !candidate.is_some_and(|c| c.matches(key)) {
                            break 'rows;
                        }
                    }

                    height += 1;
                }

                (width, height)
            };

            let width_mask = if width >= 16 {
                0xFFFFu16
            } else {
                ((1u16 << width) - 1) << u
            };
            let clear_mask = !width_mask;

            for dv in 0..height {
                populated[v + dv] &= clear_mask;
                for du in 0..width {
                    mask[mask_index(u + du, v + dv)] = None;
                }
            }

            let target_buffers = if key.voxel.is_transparent() || key.voxel.is_fluid() {
                &mut *transparent_buffers
            } else {
                &mut *opaque_buffers
            };

            target_buffers.push_quad(direction, key, slice, u, v, width, height);
        }
    }
}

pub fn mask_index(u: usize, v: usize) -> usize {
    u + v * CHUNK_SIZE
}

pub fn mask_to_voxel(direction: FaceDirection, slice: usize, u: usize, v: usize) -> IVec3 {
    match direction {
        FaceDirection::PositiveX | FaceDirection::NegativeX => {
            IVec3::new(slice as i32, v as i32, u as i32)
        }
        FaceDirection::PositiveY | FaceDirection::NegativeY => {
            IVec3::new(u as i32, slice as i32, v as i32)
        }
        FaceDirection::PositiveZ | FaceDirection::NegativeZ => {
            IVec3::new(u as i32, v as i32, slice as i32)
        }
    }
}

pub fn quad_vertices(
    direction: FaceDirection,
    slice: usize,
    u: usize,
    v: usize,
    width: usize,
    height: usize,
) -> [[f32; 3]; 4] {
    let slice = slice as f32;
    let u0 = u as f32;
    let u1 = (u + width) as f32;
    let v0 = v as f32;
    let v1 = (v + height) as f32;

    match direction {
        FaceDirection::PositiveX => {
            let x = slice + 1.0;
            [[x, v0, u0], [x, v1, u0], [x, v1, u1], [x, v0, u1]]
        }
        FaceDirection::NegativeX => {
            let x = slice;
            [[x, v0, u1], [x, v1, u1], [x, v1, u0], [x, v0, u0]]
        }
        FaceDirection::PositiveY => {
            let y = slice + 1.0;
            [[u0, y, v0], [u0, y, v1], [u1, y, v1], [u1, y, v0]]
        }
        FaceDirection::NegativeY => {
            let y = slice;
            [[u0, y, v1], [u0, y, v0], [u1, y, v0], [u1, y, v1]]
        }
        FaceDirection::PositiveZ => {
            let z = slice + 1.0;
            [[u1, v0, z], [u1, v1, z], [u0, v1, z], [u0, v0, z]]
        }
        FaceDirection::NegativeZ => {
            let z = slice;
            [[u0, v0, z], [u0, v1, z], [u1, v1, z], [u1, v0, z]]
        }
    }
}

pub fn face_uv_to_voxel(face: usize, u: usize, v: usize) -> (usize, usize, usize) {
    match face {
        0 => (0, v, u),              // NegativeX: x=0, y=v, z=u
        1 => (CHUNK_SIZE - 1, v, u), // PositiveX: x=15, y=v, z=u
        2 => (u, 0, v),              // NegativeY: x=u, y=0, z=v
        3 => (u, CHUNK_SIZE - 1, v), // PositiveY: x=u, y=15, z=v
        4 => (u, v, 0),              // NegativeZ: x=u, y=v, z=0
        _ => (u, v, CHUNK_SIZE - 1), // PositiveZ: x=u, y=v, z=15
    }
}

/// Evaluates face-to-face visibility through non-solid voxels inside a chunk.
///
/// Returns a 36-bit bitmask where bit `(in_face * 6 + out_face)` is set if sight/air
/// can traverse continuously from `in_face` to `out_face` without being blocked by solid opaque blocks.
pub fn compute_chunk_visibility_mask(chunk: &Chunk) -> u64 {
    if chunk.is_empty() {
        return (1u64 << 36) - 1;
    }

    if chunk.is_fully_solid_opaque() {
        return 0;
    }

    // 4096 bits = 64 u64 words
    let mut visited = [0u64; 64];

    // Mask solid opaque blocks as visited so flood fill cannot enter them
    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let voxel = chunk.get(x, y, z);
                if voxel.is_solid_opaque() && chunk.get_shape(x, y, z).0 == BlockShape::Full {
                    let idx = x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE;
                    visited[idx / 64] |= 1u64 << (idx % 64);
                }
            }
        }
    }

    let mut connectivity: u64 = 0;
    // Chunk volume is 4096 voxels. Each voxel index is visited at most once,
    // so a fixed stack buffer of 4096 u16 avoids all heap allocations in the mesher.
    let mut queue = [0u16; CHUNK_VOLUME];

    for start_face in 0..6 {
        for v in 0..CHUNK_SIZE {
            for u in 0..CHUNK_SIZE {
                let (x, y, z) = face_uv_to_voxel(start_face, u, v);
                let idx = x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE;

                if (visited[idx / 64] & (1u64 << (idx % 64))) != 0 {
                    continue;
                }

                visited[idx / 64] |= 1u64 << (idx % 64);
                let mut head = 0usize;
                let mut tail = 0usize;
                queue[tail] = idx as u16;
                tail += 1;

                let mut touched_faces = 1u8 << start_face;

                while head < tail {
                    let cur = queue[head] as usize;
                    head += 1;

                    let cx = cur % CHUNK_SIZE;
                    let cz = (cur / CHUNK_SIZE) % CHUNK_SIZE;
                    let cy = cur / (CHUNK_SIZE * CHUNK_SIZE);

                    if cx == 0 {
                        touched_faces |= 1 << 0;
                    }
                    if cx == CHUNK_SIZE - 1 {
                        touched_faces |= 1 << 1;
                    }
                    if cy == 0 {
                        touched_faces |= 1 << 2;
                    }
                    if cy == CHUNK_SIZE - 1 {
                        touched_faces |= 1 << 3;
                    }
                    if cz == 0 {
                        touched_faces |= 1 << 4;
                    }
                    if cz == CHUNK_SIZE - 1 {
                        touched_faces |= 1 << 5;
                    }

                    if cx > 0 {
                        let n_idx = cur - 1;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                    if cx + 1 < CHUNK_SIZE {
                        let n_idx = cur + 1;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                    if cz > 0 {
                        let n_idx = cur - CHUNK_SIZE;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                    if cz + 1 < CHUNK_SIZE {
                        let n_idx = cur + CHUNK_SIZE;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                    if cy > 0 {
                        let n_idx = cur - CHUNK_SIZE * CHUNK_SIZE;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                    if cy + 1 < CHUNK_SIZE {
                        let n_idx = cur + CHUNK_SIZE * CHUNK_SIZE;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                }

                for f1 in 0..6 {
                    if (touched_faces & (1 << f1)) != 0 {
                        for f2 in 0..6 {
                            if (touched_faces & (1 << f2)) != 0 {
                                connectivity |= 1u64 << (f1 * 6 + f2);
                            }
                        }
                    }
                }
            }
        }
    }

    connectivity
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voxel_vertex_packed_size_and_roundtrip() {
        assert_eq!(std::mem::size_of::<VoxelVertexPacked>(), 16);

        let vertex =
            VoxelVertexPacked::pack(15, 12, 7, 3, 2, 1.5, 2.75, 42, 1, [0.2, 0.4, 0.8, 1.0]);

        let pos = vertex.unpack_position();
        assert_eq!(pos, [15.0, 12.0, 7.0]);
        assert_eq!(vertex.unpack_normal_idx(), 3);
        assert_eq!(vertex.unpack_ao(), 2);

        let uv = vertex.unpack_uv();
        assert!((uv[0] - 1.5).abs() < 0.005);
        assert!((uv[1] - 2.75).abs() < 0.005);

        assert_eq!(vertex.unpack_texture_layer(), 42);
        assert_eq!(vertex.unpack_flags(), 1);

        let color = vertex.unpack_color();
        assert!((color[0] - 0.2).abs() < 0.01);
        assert!((color[1] - 0.4).abs() < 0.01);
        assert!((color[2] - 0.8).abs() < 0.01);
        assert!((color[3] - 1.0).abs() < 0.01);
    }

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

/// Packs an RGB tint into 21 bits (7 bits per channel). Always non-zero for a valid tint
/// (bit 0 of red is forced when the color is pure black) so 0 can mean "untinted".
pub fn pack_tint7(t: [f32; 4]) -> u32 {
    let r = (t[0] * 127.0).round().clamp(0.0, 127.0) as u32;
    let g = (t[1] * 127.0).round().clamp(0.0, 127.0) as u32;
    let b = (t[2] * 127.0).round().clamp(0.0, 127.0) as u32;
    let packed = (r << 14) | (g << 7) | b;
    if packed == 0 { 1 << 14 } else { packed }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionCategory {
    Grass = 0,
    Sand = 1,
    Rocks = 2,
    Snow = 3,
    Moss = 4,
}

impl TransitionCategory {
    pub const fn base_layer(self) -> usize {
        (self as usize) * 17
    }

    pub fn from_voxel(voxel: Voxel) -> Self {
        if matches!(
            voxel,
            Voxel::SnowBlock
                | Voxel::LoamSnow
                | Voxel::PeatSnow
                | Voxel::SiltSnow
                | Voxel::PathSnowy
                | Voxel::AndesiteSnow
                | Voxel::ArgilliteSnow
                | Voxel::BasaltSnow
                | Voxel::ChalkSnow
                | Voxel::DolomiteSnow
                | Voxel::GraniteSnow
                | Voxel::LimestoneSnow
        ) {
            Self::Snow
        } else if voxel == Voxel::MossForest {
            // Moss mask is strictly for the MossForest block; mossy rocks use Rocks mask!
            Self::Moss
        } else if voxel.is_grass_soil() {
            Self::Grass
        } else if matches!(
            voxel,
            Voxel::SandCommon
                | Voxel::SandDune
                | Voxel::SandRed
                | Voxel::PathSandy
                | Voxel::SandWhite
                | Voxel::GravelAshy
                | Voxel::GravelDirty
                | Voxel::GravelSandy
                | Voxel::GravelSnowy
                | Voxel::ClayBlue
                | Voxel::ClayRed
                | Voxel::ClayWhite
                | Voxel::ClayYellow
                | Voxel::LoamMud
                | Voxel::PeatMud
                | Voxel::SiltMud
                | Voxel::CalicheDirt
                | Voxel::LateriteDirt
                | Voxel::LoamDirt
                | Voxel::PeatDirt
                | Voxel::SiltDirt
                | Voxel::PermafrostDirt
        ) {
            Self::Sand
        } else {
            Self::Rocks
        }
    }
}

/// Returns the (orthogonal [up, right, down, left], diagonal [up_right, up_left, down_right, down_left])
/// coordinate offsets in the 2D plane of the face for a given face direction.
pub fn face_in_plane_offsets(direction: FaceDirection) -> ([IVec3; 4], [IVec3; 4]) {
    match direction {
        FaceDirection::PositiveY => (
            [
                IVec3::new(0, 0, -1), // Up (North, -Z)
                IVec3::new(1, 0, 0),  // Right (East, +X)
                IVec3::new(0, 0, 1),  // Down (South, +Z)
                IVec3::new(-1, 0, 0), // Left (West, -X)
            ],
            [
                IVec3::new(1, 0, -1),  // Up-Right (NE)
                IVec3::new(-1, 0, -1), // Up-Left (NW)
                IVec3::new(1, 0, 1),   // Down-Right (SE)
                IVec3::new(-1, 0, 1),  // Down-Left (SW)
            ],
        ),
        FaceDirection::PositiveX => (
            [
                IVec3::new(0, 1, 0),  // Up (+Y)
                IVec3::new(0, 0, 1),  // Right (+Z)
                IVec3::new(0, -1, 0), // Down (-Y)
                IVec3::new(0, 0, -1), // Left (-Z)
            ],
            [
                IVec3::new(0, 1, 1),   // Up-Right (+Y, +Z)
                IVec3::new(0, 1, -1),  // Up-Left (+Y, -Z)
                IVec3::new(0, -1, 1),  // Down-Right (-Y, +Z)
                IVec3::new(0, -1, -1), // Down-Left (-Y, -Z)
            ],
        ),
        FaceDirection::NegativeX => (
            [
                IVec3::new(0, 1, 0),  // Up (+Y)
                IVec3::new(0, 0, -1), // Right (-Z)
                IVec3::new(0, -1, 0), // Down (-Y)
                IVec3::new(0, 0, 1),  // Left (+Z)
            ],
            [
                IVec3::new(0, 1, -1),  // Up-Right (+Y, -Z)
                IVec3::new(0, 1, 1),   // Up-Left (+Y, +Z)
                IVec3::new(0, -1, -1), // Down-Right (-Y, -Z)
                IVec3::new(0, -1, 1),  // Down-Left (-Y, +Z)
            ],
        ),
        FaceDirection::PositiveZ => (
            [
                IVec3::new(0, 1, 0),  // Up (+Y)
                IVec3::new(-1, 0, 0), // Right (-X)
                IVec3::new(0, -1, 0), // Down (-Y)
                IVec3::new(1, 0, 0),  // Left (+X)
            ],
            [
                IVec3::new(-1, 1, 0),  // Up-Right (+Y, -X)
                IVec3::new(1, 1, 0),   // Up-Left (+Y, +X)
                IVec3::new(-1, -1, 0), // Down-Right (-Y, -X)
                IVec3::new(1, -1, 0),  // Down-Left (-Y, +X)
            ],
        ),
        FaceDirection::NegativeZ => (
            [
                IVec3::new(0, 1, 0),  // Up (+Y)
                IVec3::new(1, 0, 0),  // Right (+X)
                IVec3::new(0, -1, 0), // Down (-Y)
                IVec3::new(-1, 0, 0), // Left (-X)
            ],
            [
                IVec3::new(1, 1, 0),   // Up-Right (+Y, +X)
                IVec3::new(-1, 1, 0),  // Up-Left (+Y, -X)
                IVec3::new(1, -1, 0),  // Down-Right (-Y, +X)
                IVec3::new(-1, -1, 0), // Down-Left (-Y, -X)
            ],
        ),
        FaceDirection::NegativeY => ([IVec3::ZERO; 4], [IVec3::ZERO; 4]),
    }
}

/// Computes an unambiguous priority rank for block transitions:
/// - Snow (9) > Grass Turf (8) > Dirts/Moss (7) > Gravel (6) > SandCommon (5) > Other Sands (4) > Clay (3) > Rocks (2) > Wood (1) > None (0)
/// - For Rocks: Mossy rocks > Cobbled rocks > Raw rocks > Sandstones, with voxel ID tie-breaker so adjacent rocks in caves transition organically.
/// - For Soils: MossForest has sub-priority over ordinary dirt.
#[inline]
pub fn transition_priority_rank(voxel: Voxel) -> u32 {
    let p = voxel.transition_priority() as u32;
    if p == 0 {
        return 0;
    }
    if p == 8 {
        // All grass turf blocks share identical priority so grass never spills onto grass
        return 8 << 24;
    }

    let sub_tier: u32 = if p == 2 {
        if matches!(
            voxel,
            Voxel::MossyAndesite
                | Voxel::MossyArgillite
                | Voxel::MossyBasalt
                | Voxel::MossyChalk
                | Voxel::MossyCobbledAndesite
                | Voxel::MossyCobbledArgillite
                | Voxel::MossyCobbledBasalt
                | Voxel::MossyCobbledChalk
                | Voxel::MossyCobbledDolomite
                | Voxel::MossyCobbledGranite
                | Voxel::MossyCobbledLimestone
                | Voxel::MossyDolomite
                | Voxel::MossyGranite
                | Voxel::MossyLimestone
        ) {
            4
        } else if matches!(
            voxel,
            Voxel::CobbledAndesite
                | Voxel::CobbledArgillite
                | Voxel::CobbledBasalt
                | Voxel::CobbledChalk
                | Voxel::CobbledDolomite
                | Voxel::CobbledGabbro
                | Voxel::CobbledGranite
                | Voxel::CobbledLimestone
                | Voxel::CobbledMagma
                | Voxel::CobbledMantle
                | Voxel::CobbledMarble
                | Voxel::CobbledSandstoneCommon
                | Voxel::CobbledSandstoneDune
                | Voxel::CobbledSandstoneRed
                | Voxel::CobbledSandstoneWhite
                | Voxel::CobbledSlate
                | Voxel::FracturedCaveCalcite
                | Voxel::FracturedCaveKarst
                | Voxel::FracturedCaveObsidian
        ) {
            3
        } else if matches!(
            voxel,
            Voxel::SandstoneCommon
                | Voxel::SandstoneDune
                | Voxel::SandstoneRed
                | Voxel::SandstoneWhite
        ) {
            1
        } else {
            2
        }
    } else if p == 7 && voxel == Voxel::MossForest {
        2
    } else {
        1
    };
    (p << 24) | (sub_tier << 16) | (voxel as u32)
}

/// Computes organic connected textures transition overlay layer, mask index (1..85), and packed tint.
/// Returns (overlay_layer, mask_index, packed_tint), or (0, 0, 0) if no transition applies.
pub fn compute_block_transition(
    world: &impl VoxelAccess,
    world_voxel: IVec3,
    raw_voxel: Voxel,
    direction: FaceDirection,
    textures: &VoxelTextureRegistry,
) -> (u16, u8, u32) {
    if !textures.connected_textures
        || direction == FaceDirection::NegativeY
        || raw_voxel.is_crystal_solid_block()
        || raw_voxel.is_crystal_cluster()
        || (raw_voxel.is_axis_aligned() && world.get_shape(world_voxel).1 != 0)
    {
        return (0, 0, 0);
    }

    // On vertical walls, outcrop blocks with surface turf (grass/snow) act as their underlying block
    // (internal dirt or rock) so grass and snow don't spill down vertical cliff faces.
    let voxel = if direction != FaceDirection::PositiveY && raw_voxel.has_surface_turf() {
        raw_voxel.underlying_block()
    } else {
        raw_voxel
    };

    let my_rank = transition_priority_rank(voxel);
    if my_rank == 0 || voxel.transition_priority() >= 9 {
        return (0, 0, 0);
    }

    let (ortho_offsets, diag_offsets) = face_in_plane_offsets(direction);

    let up_pos = world_voxel + ortho_offsets[0];
    let right_pos = world_voxel + ortho_offsets[1];
    let down_pos = world_voxel + ortho_offsets[2];
    let left_pos = world_voxel + ortho_offsets[3];

    let raw_up_vox = world.get_voxel(up_pos).unwrap_or(Voxel::Air);
    let raw_right_vox = world.get_voxel(right_pos).unwrap_or(Voxel::Air);
    let raw_down_vox = world.get_voxel(down_pos).unwrap_or(Voxel::Air);
    let raw_left_vox = world.get_voxel(left_pos).unwrap_or(Voxel::Air);

    // On vertical walls, neighbors also use their underlying base material if they have surface turf
    let (up_vox, right_vox, down_vox, left_vox) = if direction != FaceDirection::PositiveY {
        (
            if raw_up_vox.has_surface_turf() {
                raw_up_vox.underlying_block()
            } else {
                raw_up_vox
            },
            if raw_right_vox.has_surface_turf() {
                raw_right_vox.underlying_block()
            } else {
                raw_right_vox
            },
            if raw_down_vox.has_surface_turf() {
                raw_down_vox.underlying_block()
            } else {
                raw_down_vox
            },
            if raw_left_vox.has_surface_turf() {
                raw_left_vox.underlying_block()
            } else {
                raw_left_vox
            },
        )
    } else {
        (raw_up_vox, raw_right_vox, raw_down_vox, raw_left_vox)
    };

    let up_r = transition_priority_rank(up_vox);
    let right_r = transition_priority_rank(right_vox);
    let down_r = transition_priority_rank(down_vox);
    let left_r = transition_priority_rank(left_vox);

    let max_p = up_r.max(right_r).max(down_r).max(left_r);

    if max_p > my_rank {
        let mut bitmask = 0u8;
        let mut highest_neighbor = Voxel::Air;
        let mut highest_pos = world_voxel;

        if up_r == max_p {
            bitmask |= 1;
            highest_neighbor = up_vox;
            highest_pos = up_pos;
        }
        if right_r == max_p {
            bitmask |= 2;
            highest_neighbor = right_vox;
            highest_pos = right_pos;
        }
        if down_r == max_p {
            bitmask |= 4;
            highest_neighbor = down_vox;
            highest_pos = down_pos;
        }
        if left_r == max_p {
            bitmask |= 8;
            highest_neighbor = left_vox;
            highest_pos = left_pos;
        }

        // On vertical walls: if the bottom edge has a floor transition (e.g. Sand floor),
        // check whether the left or right neighbor is a different solid block.
        // If so, curve the floor transition up into the corner (Mask 4 for left, Mask 3 for right, Mask 5 for both).
        if direction != FaceDirection::PositiveY && (bitmask & 4) != 0 {
            if left_vox != voxel && left_vox.is_solid_opaque() {
                bitmask |= 8;
            }
            if right_vox != voxel && right_vox.is_solid_opaque() {
                bitmask |= 2;
            }
        }

        let mask_file_id = match bitmask {
            1 => 15,
            2 => 7,
            3 => 10,
            4 => 1,
            5 => 6,
            6 => 3,
            7 => 12,
            8 => 9,
            9 => 11,
            10 => 13,
            11 => 13,
            12 => 4,
            13 => 6,
            14 => 5,
            15 => 8,
            _ => 8,
        };

        // Grass never overlays onto grass
        if raw_voxel.is_grass_soil() && highest_neighbor.is_grass_soil() {
            return (0, 0, 0);
        }

        // Grass never overlays onto grass
        if raw_voxel.is_grass_soil() && highest_neighbor.is_grass_soil() {
            return (0, 0, 0);
        }

        let category = TransitionCategory::from_voxel(highest_neighbor);
        let mask_index = (category.base_layer() + mask_file_id + 1) as u8;

        let (overlay_layer, packed_tint) = match category {
            TransitionCategory::Grass => (
                textures
                    .get_face_texture_info(highest_neighbor, highest_pos, direction)
                    .0,
                if direction == FaceDirection::PositiveY || textures.full_grass {
                    pack_tint7(highest_neighbor.tint_color_at(highest_pos))
                } else {
                    0
                },
            ),
            TransitionCategory::Sand | TransitionCategory::Rocks | TransitionCategory::Moss => (
                textures
                    .get_face_texture_info(highest_neighbor, highest_pos, direction)
                    .0,
                0,
            ),
            TransitionCategory::Snow => (0, 0),
        };

        return (overlay_layer, mask_index, packed_tint);
    }

    let up_right_pos = world_voxel + diag_offsets[0];
    let up_left_pos = world_voxel + diag_offsets[1];
    let down_right_pos = world_voxel + diag_offsets[2];
    let down_left_pos = world_voxel + diag_offsets[3];

    let raw_up_right_vox = world.get_voxel(up_right_pos).unwrap_or(Voxel::Air);
    let raw_up_left_vox = world.get_voxel(up_left_pos).unwrap_or(Voxel::Air);
    let raw_down_right_vox = world.get_voxel(down_right_pos).unwrap_or(Voxel::Air);
    let raw_down_left_vox = world.get_voxel(down_left_pos).unwrap_or(Voxel::Air);

    let (up_right_vox, up_left_vox, down_right_vox, down_left_vox) =
        if direction != FaceDirection::PositiveY {
            (
                if raw_up_right_vox.has_surface_turf() {
                    raw_up_right_vox.underlying_block()
                } else {
                    raw_up_right_vox
                },
                if raw_up_left_vox.has_surface_turf() {
                    raw_up_left_vox.underlying_block()
                } else {
                    raw_up_left_vox
                },
                if raw_down_right_vox.has_surface_turf() {
                    raw_down_right_vox.underlying_block()
                } else {
                    raw_down_right_vox
                },
                if raw_down_left_vox.has_surface_turf() {
                    raw_down_left_vox.underlying_block()
                } else {
                    raw_down_left_vox
                },
            )
        } else {
            (
                raw_up_right_vox,
                raw_up_left_vox,
                raw_down_right_vox,
                raw_down_left_vox,
            )
        };

    let up_right_r = transition_priority_rank(up_right_vox);
    let up_left_r = transition_priority_rank(up_left_vox);
    let down_right_r = transition_priority_rank(down_right_vox);
    let down_left_r = transition_priority_rank(down_left_vox);

    let max_diag = up_right_r.max(up_left_r).max(down_right_r).max(down_left_r);

    if max_diag > my_rank {
        let (mask_file_id, highest_neighbor, highest_pos) = if up_right_r == max_diag {
            (14, up_right_vox, up_right_pos)
        } else if up_left_r == max_diag {
            (16, up_left_vox, up_left_pos)
        } else if down_right_r == max_diag {
            (0, down_right_vox, down_right_pos)
        } else {
            (2, down_left_vox, down_left_pos)
        };

        // Grass never overlays onto grass
        if raw_voxel.is_grass_soil() && highest_neighbor.is_grass_soil() {
            return (0, 0, 0);
        }

        let category = TransitionCategory::from_voxel(highest_neighbor);
        let mask_index = (category.base_layer() + mask_file_id + 1) as u8;

        let (overlay_layer, packed_tint) = match category {
            TransitionCategory::Grass => (
                textures
                    .get_face_texture_info(highest_neighbor, highest_pos, direction)
                    .0,
                if direction == FaceDirection::PositiveY || textures.full_grass {
                    pack_tint7(highest_neighbor.tint_color_at(highest_pos))
                } else {
                    0
                },
            ),
            TransitionCategory::Sand | TransitionCategory::Rocks | TransitionCategory::Moss => (
                textures
                    .get_face_texture_info(highest_neighbor, highest_pos, direction)
                    .0,
                0,
            ),
            TransitionCategory::Snow => (0, 0),
        };

        return (overlay_layer, mask_index, packed_tint);
    }

    (0, 0, 0)
}
