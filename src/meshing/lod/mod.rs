pub mod terrain;

pub use terrain::build_lod_mesh;

use bevy::prelude::*;

use super::{
    greedy::{FaceDirection, MeshBuffers},
    textures::VoxelTextureRegistry,
};
use crate::world::{CHUNK_SIZE, Voxel};

/// Level-of-Detail tier for terrain rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Reflect)]
pub enum ChunkLod {
    /// Full 1m³ greedy-meshed voxels with custom shapes, caves, and full physics.
    Lod0,
    /// Near horizon 1m×1m block resolution (16×16 cells per 16×16m column) with 2D greedy merging.
    Lod1,
    /// Mid-distance 2m×2m cuboid block grid (16×16 cells per 32×32m 2×2 super-chunk).
    Lod2,
    /// Far-distance 4m×4m cuboid block grid (16×16 cells per 64×64m 4×4 super-chunk).
    Lod3,
}

impl ChunkLod {
    /// Horizontal sampling stride in meters (voxels).
    #[inline]
    pub fn stride(self) -> i32 {
        match self {
            Self::Lod0 | Self::Lod1 => 1,
            Self::Lod2 => 2,
            Self::Lod3 => 4,
        }
    }

    /// Extent of the LOD mesh along X and Z in chunk columns (1 for Lod0/Lod1, 2 for Lod2, 4 for Lod3).
    #[inline]
    pub fn chunk_extent(self) -> i32 {
        match self {
            Self::Lod0 | Self::Lod1 => 1,
            Self::Lod2 => 2,
            Self::Lod3 => 4,
        }
    }

    /// Size of the LOD mesh in meters (voxels) along X and Z.
    #[inline]
    pub fn world_size(self) -> f32 {
        (self.chunk_extent() * CHUNK_SIZE as i32) as f32
    }
}

/// Pushes an arbitrary quad with explicit UVs into `MeshBuffers`.
pub(super) fn push_lod_textured_quad(
    buffers: &mut MeshBuffers,
    verts: [[f32; 3]; 4],
    normal: [f32; 3],
    uvs: [[f32; 2]; 4],
    layer: f32,
    color: [f32; 4],
) {
    let base = buffers.positions.len() as u32;
    buffers.positions.extend_from_slice(&verts);
    buffers.normals.extend_from_slice(&[normal; 4]);
    buffers.colors.extend_from_slice(&[color; 4]);
    buffers.uv_bs.extend_from_slice(&[[layer, 0.0]; 4]);
    buffers.uvs.extend_from_slice(&uvs);
    buffers
        .indices
        .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// Helper to push an axis-aligned rectangular quad into `MeshBuffers`.
pub(super) fn push_lod_quad(
    buffers: &mut MeshBuffers,
    direction: FaceDirection,
    p0: [f32; 3],
    p1: [f32; 3],
    p2: [f32; 3],
    p3: [f32; 3],
    u_span: f32,
    v_span: f32,
    layer: f32,
    color: [f32; 4],
) {
    let uvs = match direction {
        FaceDirection::PositiveY | FaceDirection::NegativeY => {
            [[0.0, 0.0], [0.0, v_span], [u_span, v_span], [u_span, 0.0]]
        }
        _ => [[0.0, v_span], [0.0, 0.0], [u_span, 0.0], [u_span, v_span]],
    };
    push_lod_textured_quad(
        buffers,
        [p0, p1, p2, p3],
        direction.normal_f32(),
        uvs,
        layer,
        color,
    );
}

/// Computes substrate-aware foliage tint matching LOD0 (`tint[3] = 6.0` for rigid alpha-cutout flora).
#[inline]
pub(super) fn lod_flora_tint(voxel: Voxel, ground: Voxel, world_pos: IVec3) -> [f32; 4] {
    let mut tint = voxel.tint_color_at(world_pos);
    if voxel.is_tinted_flora() {
        if ground.is_sandy_soil() {
            let dry_olive = [0.74, 0.78, 0.44];
            let t = 0.45;
            tint[0] = tint[0] * (1.0 - t) + dry_olive[0] * t;
            tint[1] = tint[1] * (1.0 - t) + dry_olive[1] * t;
            tint[2] = tint[2] * (1.0 - t) + dry_olive[2] * t;
        } else if !ground.is_grass_soil() && ground.is_fertile_soil() {
            let earthy_green = [0.56, 0.76, 0.40];
            let t = 0.18;
            tint[0] = tint[0] * (1.0 - t) + earthy_green[0] * t;
            tint[1] = tint[1] * (1.0 - t) + earthy_green[1] * t;
            tint[2] = tint[2] * (1.0 - t) + earthy_green[2] * t;
        }
    }
    tint[3] = 6.0;
    tint
}

/// Emits 2 intersecting double-sided diagonal alpha-cutout quads for LOD1 plants/bushes/flowers.
pub(super) fn push_lod_cross_billboard(
    buffers: &mut MeshBuffers,
    cx: f32,
    base_y: f32,
    cz: f32,
    height: f32,
    layer: f32,
    color: [f32; 4],
) {
    let fx = cx - 0.5;
    let fz = cz - 0.5;
    let tip_y = base_y + height - 0.002;
    let eps = 0.005;
    let uv_fwd = [
        [eps, 1.0 - eps],
        [eps, eps],
        [1.0 - eps, eps],
        [1.0 - eps, 1.0 - eps],
    ];
    let uv_rev = [
        [1.0 - eps, 1.0 - eps],
        [1.0 - eps, eps],
        [eps, eps],
        [eps, 1.0 - eps],
    ];
    let n_up = [0.0, 1.0, 0.0];

    let a00 = [fx, base_y, fz];
    let a01 = [fx, tip_y, fz];
    let a11 = [fx + 1.0, tip_y, fz + 1.0];
    let a10 = [fx + 1.0, base_y, fz + 1.0];
    push_lod_textured_quad(buffers, [a00, a01, a11, a10], n_up, uv_fwd, layer, color);
    push_lod_textured_quad(buffers, [a10, a11, a01, a00], n_up, uv_rev, layer, color);

    let b00 = [fx, base_y, fz + 1.0];
    let b01 = [fx, tip_y, fz + 1.0];
    let b11 = [fx + 1.0, tip_y, fz];
    let b10 = [fx + 1.0, base_y, fz];
    push_lod_textured_quad(buffers, [b00, b01, b11, b10], n_up, uv_fwd, layer, color);
    push_lod_textured_quad(buffers, [b10, b11, b01, b00], n_up, uv_rev, layer, color);
}

/// Emits a lightweight top-facing alpha-cutout carpet quad (e.g., fallen cherry petals).
pub(super) fn push_lod_flat_carpet(
    buffers: &mut MeshBuffers,
    x0: f32,
    y: f32,
    z0: f32,
    layer: f32,
    color: [f32; 4],
) {
    let py = y + 0.04;
    let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    push_lod_textured_quad(
        buffers,
        [
            [x0, py, z0 + 1.0],
            [x0 + 1.0, py, z0 + 1.0],
            [x0 + 1.0, py, z0],
            [x0, py, z0],
        ],
        [0.0, 1.0, 0.0],
        uvs,
        layer,
        color,
    );
}

/// Pushes a vertical side wall between `bot_y` and `top_y` with block textures.
pub(super) fn push_lod_wall(
    buffers: &mut MeshBuffers,
    direction: FaceDirection,
    p_bot_left: [f32; 3],
    p_top_left: [f32; 3],
    p_top_right: [f32; 3],
    p_bot_right: [f32; 3],
    u_span: f32,
    top_y: f32,
    bot_y: f32,
    surface_voxel: Voxel,
    textures: &VoxelTextureRegistry,
    world_pos: IVec3,
) {
    let height = top_y - bot_y;
    if height <= 0.0 {
        return;
    }

    let top_side_layer = textures
        .get_face_texture_info(surface_voxel, world_pos, direction)
        .0 as f32;

    let is_soil =
        surface_voxel.is_grass_soil() || matches!(surface_voxel, Voxel::Snow | Voxel::SeagrassSand);

    let top_side_color = if surface_voxel == Voxel::Grass {
        let mut c = surface_voxel.tint_color_at(world_pos);
        c[3] = 1.35;
        c
    } else if surface_voxel.is_leaves() {
        let mut c = surface_voxel.tint_color_at(world_pos);
        c[3] = 2.0;
        c
    } else if surface_voxel.is_tinted() {
        let mut c = surface_voxel.tint_color_at(world_pos);
        c[3] = 1.0;
        c
    } else {
        [1.0, 1.0, 1.0, 1.0]
    };

    if height <= 1.0 || !is_soil {
        push_lod_quad(
            buffers,
            direction,
            p_bot_left,
            p_top_left,
            p_top_right,
            p_bot_right,
            u_span,
            height,
            top_side_layer,
            top_side_color,
        );
    } else {
        // Top 1 block: surface voxel side (e.g. grass side)
        let mid_y = top_y - 1.0;
        let mut p_mid_left = p_top_left;
        p_mid_left[1] = mid_y;
        let mut p_mid_right = p_top_right;
        p_mid_right[1] = mid_y;

        push_lod_quad(
            buffers,
            direction,
            p_mid_left,
            p_top_left,
            p_top_right,
            p_mid_right,
            u_span,
            1.0,
            top_side_layer,
            top_side_color,
        );

        // Subsurface remaining drop: stone strata
        // Samples realistic geological stone strata based on depth
        let sub_voxel = if world_pos.y > 60 {
            Voxel::Limestone
        } else if world_pos.y > 20 {
            Voxel::Andesite
        } else if world_pos.y > -20 {
            Voxel::Limestone
        } else {
            Voxel::Gabbro
        };

        let sub_layer = textures
            .get_face_texture_info(sub_voxel, world_pos - IVec3::Y, direction)
            .0 as f32;

        push_lod_quad(
            buffers,
            direction,
            p_bot_left,
            p_mid_left,
            p_mid_right,
            p_bot_right,
            u_span,
            mid_y - bot_y,
            sub_layer,
            [1.0, 1.0, 1.0, 1.0],
        );
    }
}

/// Pushes a 4-face or 5-face axis-aligned box into `MeshBuffers` for distant LOD tree proxies.
#[allow(clippy::too_many_arguments)]
pub(super) fn push_lod_box(
    buffers: &mut MeshBuffers,
    x0: f32,
    y0: f32,
    z0: f32,
    x1: f32,
    y1: f32,
    z1: f32,
    layer: f32,
    color: [f32; 4],
    include_top: bool,
) {
    let w = (x1 - x0).max(0.5);
    let h = (y1 - y0).max(0.5);
    let d = (z1 - z0).max(0.5);

    if include_top {
        // Top (+Y)
        push_lod_quad(
            buffers,
            FaceDirection::PositiveY,
            [x0, y1, z0],
            [x0, y1, z1],
            [x1, y1, z1],
            [x1, y1, z0],
            w,
            d,
            layer,
            color,
        );
    }
    // North (-Z)
    push_lod_quad(
        buffers,
        FaceDirection::NegativeZ,
        [x0, y0, z0],
        [x0, y1, z0],
        [x1, y1, z0],
        [x1, y0, z0],
        w,
        h,
        layer,
        color,
    );
    // South (+Z)
    push_lod_quad(
        buffers,
        FaceDirection::PositiveZ,
        [x1, y0, z1],
        [x1, y1, z1],
        [x0, y1, z1],
        [x0, y0, z1],
        w,
        h,
        layer,
        color,
    );
    // West (-X)
    push_lod_quad(
        buffers,
        FaceDirection::NegativeX,
        [x0, y0, z1],
        [x0, y1, z1],
        [x0, y1, z0],
        [x0, y0, z0],
        d,
        h,
        layer,
        color,
    );
    // East (+X)
    push_lod_quad(
        buffers,
        FaceDirection::PositiveX,
        [x1, y0, z0],
        [x1, y1, z0],
        [x1, y1, z1],
        [x1, y0, z1],
        d,
        h,
        layer,
        color,
    );
}
