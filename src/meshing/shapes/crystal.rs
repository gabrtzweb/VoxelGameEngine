use bevy::prelude::*;

use super::push_quad_face_uvs;
use crate::meshing::greedy::MeshBuffers;
use crate::world::Voxel;

/// Maps each crystal cluster block to its matching solid gemstone block texture.
pub fn crystal_solid_voxel(cluster: Voxel) -> Voxel {
    match cluster {
        Voxel::CrystalAmethystCluster | Voxel::CrystalAmethystGlinted => {
            Voxel::CrystalAmethystSolid
        }
        Voxel::CrystalAquamarineCluster | Voxel::CrystalAquamarineGlinted => {
            Voxel::CrystalAquamarineSolid
        }
        Voxel::CrystalCitrineCluster | Voxel::CrystalCitrineGlinted => Voxel::CrystalCitrineSolid,
        Voxel::CrystalQuartzCluster | Voxel::CrystalQuartzGlinted => Voxel::CrystalQuartzSolid,
        _ => cluster,
    }
}

pub fn is_glinted_crystal(cluster: Voxel) -> bool {
    matches!(
        cluster,
        Voxel::CrystalAmethystGlinted
            | Voxel::CrystalAquamarineGlinted
            | Voxel::CrystalCitrineGlinted
            | Voxel::CrystalQuartzGlinted
    )
}

/// Returns the ore cluster shape category encoded into `BlockShape::OreCluster` orientation bits `3..5`:
/// - `0` = Metal (chunky squared outcrop)
/// - `1` = Chemical (low angular fractured slabs)
/// - `2` = Gem (stout flat-topped rough-cut gem prism cluster)
pub const fn ore_cluster_category(voxel: Voxel) -> u8 {
    match voxel {
        Voxel::OreCoalCluster | Voxel::OreSulfurCluster | Voxel::OreUraniumCluster => 1,
        Voxel::OreDiamondCluster
        | Voxel::OreEmeraldCluster
        | Voxel::OreJadeCluster
        | Voxel::OreRubyCluster
        | Voxel::OreSapphireCluster
        | Voxel::OreTopazCluster => 2,
        _ => 0,
    }
}

#[inline]
fn hash_voxel(pos: IVec3) -> u32 {
    let mut h = (pos.x as u32).wrapping_mul(0x85EB_CA6B);
    h ^= (pos.y as u32).wrapping_mul(0xC2B2_AE35);
    h ^= (pos.z as u32).wrapping_mul(0x27D4_EB2D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

#[inline]
fn yaw_point_centered(p: Vec3, yaw_steps: u8) -> Vec3 {
    match yaw_steps & 3 {
        1 => Vec3::new(1.0 - p.z, p.y, p.x),
        2 => Vec3::new(1.0 - p.x, p.y, 1.0 - p.z),
        3 => Vec3::new(p.z, p.y, 1.0 - p.x),
        _ => p,
    }
}

#[inline]
fn yaw_normal(n: Vec3, yaw_steps: u8) -> Vec3 {
    match yaw_steps & 3 {
        1 => Vec3::new(-n.z, n.y, n.x),
        2 => Vec3::new(-n.x, n.y, -n.z),
        3 => Vec3::new(n.z, n.y, -n.x),
        _ => n,
    }
}

/// Rotates a local point centered in `[0..1]^3` to match the 6 attachment orientations:
/// `0 = Floor (+Y)`, `1 = Ceiling (-Y)`, `2 = +Z`, `3 = -Z`, `4 = +X`, `5 = -X`.
/// All 6 transforms are proper SO(3) rotations (det = +1), preserving outward winding.
#[inline]
fn orient_point(p: Vec3, orientation: u8) -> Vec3 {
    let c = Vec3::splat(0.5);
    let r = p - c;
    let t = match (orientation & 7) % 6 {
        1 => Vec3::new(r.x, -r.y, -r.z),  // Ceiling (-Y)
        2 => Vec3::new(r.x, -r.z, r.y),   // Attached to -Z wall, pointing +Z
        3 => Vec3::new(-r.x, -r.z, -r.y), // Attached to +Z wall, pointing -Z
        4 => Vec3::new(r.y, r.x, -r.z),   // Attached to -X wall, pointing +X
        5 => Vec3::new(-r.y, -r.x, -r.z), // Attached to +X wall, pointing -X
        _ => r,                           // Floor (+Y)
    };
    c + t
}

#[inline]
fn orient_normal(n: Vec3, orientation: u8) -> Vec3 {
    match (orientation & 7) % 6 {
        1 => Vec3::new(n.x, -n.y, -n.z),
        2 => Vec3::new(n.x, -n.z, n.y),
        3 => Vec3::new(-n.x, -n.z, -n.y),
        4 => Vec3::new(n.y, n.x, -n.z),
        5 => Vec3::new(-n.y, -n.x, -n.z),
        _ => n,
    }
}

#[inline]
fn pixel_rect_uvs(size_u: f32, size_v: f32, u_off: f32, v_off: f32) -> (f32, f32, f32, f32) {
    let su = size_u.clamp(1.0, 15.5);
    let sv = size_v.clamp(1.0, 15.5);
    let max_uo = (16.0 - su).max(0.0);
    let max_vo = (16.0 - sv).max(0.0);
    let u0 = (u_off.rem_euclid(max_uo + 0.001) / 16.0).clamp(0.001, 0.998);
    let v0 = (v_off.rem_euclid(max_vo + 0.001) / 16.0).clamp(0.001, 0.998);
    let u1 = (u0 + su / 16.0).min(0.999);
    let v1 = (v0 + sv / 16.0).min(0.999);
    (u0, v0, u1, v1)
}

/// Strictly-blocky cuboid element defined in 0..16 pixel-grid coordinates.
#[derive(Clone, Copy)]
struct BlockyBox {
    from: [f32; 3],
    to: [f32; 3],
}

const fn b(x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32) -> BlockyBox {
    BlockyBox {
        from: [x0, y0, z0],
        to: [x1, y1, z1],
    }
}

/// Flat-topped square crystal/gem rod anchored at `base_xz` (in pixel coordinates `0..16`),
/// gently tilted outward around its base so the bouquet fans naturally while keeping crisp square tops.
#[derive(Clone, Copy)]
struct SquareRodSpec {
    offset_xz: [f32; 2],
    width_px: f32,
    height_px: f32,
    tilt_deg: f32,
}

#[allow(clippy::too_many_arguments)]
fn push_box_with_xform(
    buffers: &mut MeshBuffers,
    to_world: impl Fn(Vec3) -> [f32; 3],
    n_to_world: impl Fn(Vec3) -> [f32; 3],
    x0: f32,
    y0: f32,
    z0: f32,
    x1: f32,
    y1: f32,
    z1: f32,
    w_px: f32,
    h_px: f32,
    d_px: f32,
    layer: u16,
    frame_count: f32,
    tint: [f32; 4],
    uv_off_px: [f32; 2],
) {
    let uo = uv_off_px[0];
    let vo = uv_off_px[1];

    // North (-Z)
    let (u0, v0, u1, v1) = pixel_rect_uvs(w_px, h_px, uo, vo);
    push_quad_face_uvs(
        buffers,
        [
            to_world(Vec3::new(x0, y0, z0)),
            to_world(Vec3::new(x0, y1, z0)),
            to_world(Vec3::new(x1, y1, z0)),
            to_world(Vec3::new(x1, y0, z0)),
        ],
        n_to_world(Vec3::new(0.0, 0.0, -1.0)),
        layer,
        frame_count,
        tint,
        [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
    );

    // South (+Z)
    let (u0, v0, u1, v1) = pixel_rect_uvs(w_px, h_px, uo + 3.0, vo + 1.0);
    push_quad_face_uvs(
        buffers,
        [
            to_world(Vec3::new(x1, y0, z1)),
            to_world(Vec3::new(x1, y1, z1)),
            to_world(Vec3::new(x0, y1, z1)),
            to_world(Vec3::new(x0, y0, z1)),
        ],
        n_to_world(Vec3::new(0.0, 0.0, 1.0)),
        layer,
        frame_count,
        tint,
        [[u0, v1], [u0, v0], [u1, v0], [u1, v1]],
    );

    // East (+X)
    let (u0, v0, u1, v1) = pixel_rect_uvs(d_px, h_px, uo + 1.0, vo + 2.0);
    push_quad_face_uvs(
        buffers,
        [
            to_world(Vec3::new(x1, y0, z0)),
            to_world(Vec3::new(x1, y1, z0)),
            to_world(Vec3::new(x1, y1, z1)),
            to_world(Vec3::new(x1, y0, z1)),
        ],
        n_to_world(Vec3::new(1.0, 0.0, 0.0)),
        layer,
        frame_count,
        tint,
        [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
    );

    // West (-X)
    let (u0, v0, u1, v1) = pixel_rect_uvs(d_px, h_px, uo + 4.0, vo);
    push_quad_face_uvs(
        buffers,
        [
            to_world(Vec3::new(x0, y0, z1)),
            to_world(Vec3::new(x0, y1, z1)),
            to_world(Vec3::new(x0, y1, z0)),
            to_world(Vec3::new(x0, y0, z0)),
        ],
        n_to_world(Vec3::new(-1.0, 0.0, 0.0)),
        layer,
        frame_count,
        tint,
        [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
    );

    // Up (+Y)
    let (u0, v0, u1, v1) = pixel_rect_uvs(w_px, d_px, uo + 2.0, vo + 3.0);
    push_quad_face_uvs(
        buffers,
        [
            to_world(Vec3::new(x0, y1, z0)),
            to_world(Vec3::new(x0, y1, z1)),
            to_world(Vec3::new(x1, y1, z1)),
            to_world(Vec3::new(x1, y1, z0)),
        ],
        n_to_world(Vec3::new(0.0, 1.0, 0.0)),
        layer,
        frame_count,
        tint,
        [[u0, v0], [u0, v1], [u1, v1], [u1, v0]],
    );

    // Down (-Y)
    let (u0, v0, u1, v1) = pixel_rect_uvs(w_px, d_px, uo, vo + 4.0);
    push_quad_face_uvs(
        buffers,
        [
            to_world(Vec3::new(x0, y0, z1)),
            to_world(Vec3::new(x0, y0, z0)),
            to_world(Vec3::new(x1, y0, z0)),
            to_world(Vec3::new(x1, y0, z1)),
        ],
        n_to_world(Vec3::new(0.0, -1.0, 0.0)),
        layer,
        frame_count,
        tint,
        [[u0, v0], [u0, v1], [u1, v1], [u1, v0]],
    );
}

#[allow(clippy::too_many_arguments)]
fn push_blocky_oriented_box(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    yaw_steps: u8,
    orientation: u8,
    bx: BlockyBox,
    layer: u16,
    frame_count: f32,
    tint: [f32; 4],
    uv_off_px: [f32; 2],
) {
    let w_px = (bx.to[0] - bx.from[0]).max(1.0);
    let h_px = (bx.to[1] - bx.from[1]).max(1.0);
    let d_px = (bx.to[2] - bx.from[2]).max(1.0);
    let to_world = |p: Vec3| -> [f32; 3] {
        let wp = orient_point(yaw_point_centered(p, yaw_steps), orientation);
        [fx + wp.x, fy + wp.y, fz + wp.z]
    };
    let n_to_world =
        |n: Vec3| -> [f32; 3] { orient_normal(yaw_normal(n, yaw_steps), orientation).to_array() };

    push_box_with_xform(
        buffers,
        to_world,
        n_to_world,
        bx.from[0] / 16.0,
        bx.from[1] / 16.0,
        bx.from[2] / 16.0,
        bx.to[0] / 16.0,
        bx.to[1] / 16.0,
        bx.to[2] / 16.0,
        w_px,
        h_px,
        d_px,
        layer,
        frame_count,
        tint,
        uv_off_px,
    );
}

#[allow(clippy::too_many_arguments)]
fn push_tilted_square_rod(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    yaw_steps: u8,
    orientation: u8,
    rod: SquareRodSpec,
    layer: u16,
    frame_count: f32,
    tint: [f32; 4],
    uv_off_px: [f32; 2],
) {
    let hw = (rod.width_px * 0.5) / 16.0;
    let h = rod.height_px / 16.0;
    // Slight embed downward when tilted so the bottom corner never floats above the host block
    let sink = if rod.tilt_deg > 0.5 { -0.04 } else { 0.0 };
    let base = Vec3::new(
        (8.0 + rod.offset_xz[0]) / 16.0,
        0.0,
        (8.0 + rod.offset_xz[1]) / 16.0,
    );
    // Derive outward radial azimuth directly from offset_xz so every tilted rod
    // leans strictly away from the cluster center and never clips back inward.
    // Right-handed Y-up: rotation_z(-tilt) tilts +Y toward +X, and rotation_y(az)
    // maps (+1, 0, 0) to (cos(az), 0, -sin(az)), so az = atan2(-dz, dx).
    let rot = if rod.tilt_deg > 0.01 {
        let az = (-rod.offset_xz[1]).atan2(rod.offset_xz[0]);
        Quat::from_rotation_y(az) * Quat::from_rotation_z(-rod.tilt_deg.to_radians())
    } else {
        Quat::IDENTITY
    };

    let to_world = |p: Vec3| -> [f32; 3] {
        let local = base + rot * p;
        let wp = orient_point(yaw_point_centered(local, yaw_steps), orientation);
        [fx + wp.x, fy + wp.y, fz + wp.z]
    };
    let n_to_world = |n: Vec3| -> [f32; 3] {
        orient_normal(yaw_normal(rot * n, yaw_steps), orientation)
            .normalize_or_zero()
            .to_array()
    };

    push_box_with_xform(
        buffers,
        to_world,
        n_to_world,
        -hw,
        sink,
        -hw,
        hw,
        h,
        hw,
        rod.width_px,
        rod.height_px,
        rod.width_px,
        layer,
        frame_count,
        tint,
        uv_off_px,
    );
}

fn push_rod_list(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    world_voxel: IVec3,
    orientation: u8,
    rods: &[SquareRodSpec],
    layer: u16,
    frame_count: f32,
) {
    let h = hash_voxel(world_voxel);
    let yaw_steps = (h & 3) as u8;
    let opaque_tint = [1.0, 1.0, 1.0, 1.0];
    let eff_frames = frame_count.abs().max(1.0);
    let face = orientation & 7;

    for (idx, &rod) in rods.iter().enumerate() {
        let sh = h.rotate_left((idx as u32) * 7 + 5);
        let uv_off = [((sh >> 4) & 7) as f32 * 2.0, ((sh >> 8) & 7) as f32 * 2.0];
        push_tilted_square_rod(
            buffers,
            fx,
            fy,
            fz,
            yaw_steps,
            face,
            rod,
            layer,
            eff_frames,
            opaque_tint,
            uv_off,
        );
    }
}

fn push_box_list(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    world_voxel: IVec3,
    orientation: u8,
    boxes: &[BlockyBox],
    layer: u16,
    frame_count: f32,
) {
    let h = hash_voxel(world_voxel);
    let yaw_steps = (h & 3) as u8;
    let opaque_tint = [1.0, 1.0, 1.0, 1.0];
    let eff_frames = frame_count.abs().max(1.0);
    let face = orientation & 7;

    for (idx, &bx) in boxes.iter().enumerate() {
        let sh = h.rotate_left((idx as u32) * 7 + 5);
        let uv_off = [((sh >> 4) & 7) as f32 * 2.0, ((sh >> 8) & 7) as f32 * 2.0];
        push_blocky_oriented_box(
            buffers,
            fx,
            fy,
            fz,
            yaw_steps,
            face,
            bx,
            layer,
            eff_frames,
            opaque_tint,
            uv_off,
        );
    }
}

// --- Unified Flat-Topped Square-Rod Crystal Bouquet (shared by all 4 crystal types) ---
// Every outer rod leans strictly radially outward away from the central column (zero clipping).
const CRYSTAL_BOUQUET_RODS: &[SquareRodSpec] = &[
    // Tall straight central square column
    SquareRodSpec {
        offset_xz: [0.0, 0.0],
        width_px: 4.0,
        height_px: 13.0,
        tilt_deg: 0.0,
    },
    // 4 medium outer rods spaced evenly at 0/90/180/270 deg leaning strictly outward
    SquareRodSpec {
        offset_xz: [2.9, 0.0],
        width_px: 3.0,
        height_px: 9.8,
        tilt_deg: 22.0,
    },
    SquareRodSpec {
        offset_xz: [0.0, 2.9],
        width_px: 2.9,
        height_px: 8.8,
        tilt_deg: 22.0,
    },
    SquareRodSpec {
        offset_xz: [-2.9, 0.0],
        width_px: 2.9,
        height_px: 8.2,
        tilt_deg: 22.0,
    },
    SquareRodSpec {
        offset_xz: [0.0, -2.9],
        width_px: 2.7,
        height_px: 7.4,
        tilt_deg: 24.0,
    },
    // 2 short low base buds tucked cleanly into the open diagonal gaps
    SquareRodSpec {
        offset_xz: [2.8, 2.8],
        width_px: 2.2,
        height_px: 4.6,
        tilt_deg: 28.0,
    },
    SquareRodSpec {
        offset_xz: [-2.8, -2.8],
        width_px: 2.1,
        height_px: 4.2,
        tilt_deg: 28.0,
    },
];

/// Renders the unified flat-topped square-rod crystal bouquet attached to any of the 6 block faces.
#[allow(clippy::too_many_arguments)]
pub fn mesh_crystal_cluster_3d(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    world_voxel: IVec3,
    _voxel: Voxel,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
) {
    push_rod_list(
        buffers,
        fx,
        fy,
        fz,
        world_voxel,
        orientation,
        CRYSTAL_BOUQUET_RODS,
        texture_layer,
        frame_count,
    );
}

// --- 3 Standardized Clean Ore Cluster Models (all floor height <= 8.0 px = 0.50 blocks, walkable!) ---

// 0. Metal Ore Outcrop (chunky squared outcrop with overhanging shoulder & small base buttress)
const ORE_METAL_BOXES: &[BlockyBox] = &[
    b(3.0, 0.0, 3.0, 12.0, 6.5, 11.0),
    b(8.0, 2.0, 8.0, 14.0, 8.0, 14.0),
    b(2.0, 0.0, 11.0, 6.0, 3.5, 13.5),
];

// 1. Chemical Ore Slab (low angular fractured mineral ledges, crisp flat-topped silhouette)
const ORE_CHEM_BOXES: &[BlockyBox] = &[
    b(2.0, 0.0, 2.5, 12.5, 3.0, 12.0),
    b(4.0, 3.0, 3.5, 11.0, 5.0, 10.0),
    b(12.5, 0.0, 6.5, 14.5, 4.0, 13.5),
];

// 2. Gem Ore Cluster (4 stout flat-topped rough-cut square gem prisms fanning strictly outward)
const ORE_GEM_RODS: &[SquareRodSpec] = &[
    SquareRodSpec {
        offset_xz: [0.0, 0.0],
        width_px: 4.0,
        height_px: 7.6,
        tilt_deg: 0.0,
    },
    SquareRodSpec {
        offset_xz: [3.6, 0.4],
        width_px: 3.2,
        height_px: 5.8,
        tilt_deg: 20.0,
    },
    SquareRodSpec {
        offset_xz: [-2.1, 3.0],
        width_px: 3.0,
        height_px: 5.0,
        tilt_deg: 22.0,
    },
    SquareRodSpec {
        offset_xz: [-1.8, -3.2],
        width_px: 2.9,
        height_px: 4.4,
        tilt_deg: 24.0,
    },
];

/// Renders one of the 3 standardized clean 3D ore cluster models attached to any of the 6 block faces.
#[allow(clippy::too_many_arguments)]
pub fn mesh_ore_cluster_3d(
    buffers: &mut MeshBuffers,
    fx: f32,
    fy: f32,
    fz: f32,
    world_voxel: IVec3,
    voxel: Voxel,
    orientation: u8,
    texture_layer: u16,
    frame_count: f32,
) {
    match ore_cluster_category(voxel) {
        1 => push_box_list(
            buffers,
            fx,
            fy,
            fz,
            world_voxel,
            orientation,
            ORE_CHEM_BOXES,
            texture_layer,
            frame_count,
        ),
        2 => push_rod_list(
            buffers,
            fx,
            fy,
            fz,
            world_voxel,
            orientation,
            ORE_GEM_RODS,
            texture_layer,
            frame_count,
        ),
        _ => push_box_list(
            buffers,
            fx,
            fy,
            fz,
            world_voxel,
            orientation,
            ORE_METAL_BOXES,
            texture_layer,
            frame_count,
        ),
    }
}
