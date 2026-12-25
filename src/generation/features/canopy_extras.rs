use super::*;
use crate::{
    generation::generator::TerrainColumn,
    world::{BlockShape, CHUNK_SIZE, Voxel},
};

/// Scatters green Wildgrass (and occasional Drygrass) on beach sand right around Palm tree bases.
pub(super) fn stamp_under_palm_beach_grass<F, G>(
    w: &mut ChunkWriter,
    root_x: i32,
    root_z: i32,
    seed: u32,
    column_at: &F,
    ground_at: &G,
) where
    F: Fn(i32, i32) -> TerrainColumn,
    G: Fn(i32, i32, i32, TerrainColumn) -> Option<Voxel>,
{
    for dz in -3..=3 {
        for dx in -3..=3 {
            let d2 = dx * dx + dz * dz;
            if d2 == 0 || d2 > 10 {
                continue;
            }
            let wx = root_x + dx;
            let wz = root_z + dz;
            let gh = hash_tree_cell(wx, wz, seed ^ 0x9A13_67A5);
            let prob = if d2 <= 2 {
                0.42
            } else if d2 <= 5 {
                0.24
            } else {
                0.12
            };
            if hash_f32(gh) >= prob {
                continue;
            }
            let col = column_at(wx, wz);
            if col.surface_shape != BlockShape::Full
                || col.water_level.is_some_and(|wl| col.terrain_height <= wl)
            {
                continue;
            }
            let Some(ground) = ground_at(wx, col.terrain_height, wz, col) else {
                continue;
            };
            if !ground.is_sandy_soil() && !ground.is_fertile_soil() {
                continue;
            }
            let grass = if (gh >> 8).is_multiple_of(4) {
                Voxel::VegeDrygrass
            } else {
                Voxel::VegeWildgrass
            };
            w.set_shaped(
                wx,
                col.terrain_height + 1,
                wz,
                grass,
                BlockShape::CrossBillboard,
                0,
            );
        }
    }
}

/// Scatters natural Leaf Litter (1..=4 quadrants, random facing) beneath deciduous canopies.
pub(super) fn stamp_under_canopy_leaf_litter<F, G>(
    w: &mut ChunkWriter,
    root_x: i32,
    root_z: i32,
    seed: u32,
    column_at: &F,
    ground_at: &G,
) where
    F: Fn(i32, i32) -> TerrainColumn,
    G: Fn(i32, i32, i32, TerrainColumn) -> Option<Voxel>,
{
    for dz in -3..=3 {
        for dx in -3..=3 {
            let d2 = dx * dx + dz * dz;
            if d2 == 0 || d2 > 10 {
                continue;
            }
            let wx = root_x + dx;
            let wz = root_z + dz;
            let lh = hash_tree_cell(wx, wz, seed ^ 0x1EAF_1177);
            let prob = if d2 <= 4 { 0.16 } else { 0.08 };
            if hash_f32(lh) >= prob {
                continue;
            }
            let lcol = column_at(wx, wz);
            if lcol.is_cliff
                || lcol.is_river
                || lcol.surface_shape != BlockShape::Full
                || lcol.water_level.is_some_and(|wl| lcol.terrain_height <= wl)
            {
                continue;
            }
            let Some(ground) = ground_at(wx, lcol.terrain_height, wz, lcol) else {
                continue;
            };
            if !ground.is_fertile_soil() {
                continue;
            }
            let facing = (lh & 0x03) as u8;
            let seg_idx = if d2 <= 2 {
                1 + (((lh >> 2) % 3) as u8) // 2..=4 quadrants right under trunk
            } else {
                ((lh >> 2) % 3) as u8 // 1..=3 quadrants near canopy edge
            };
            let orient = facing | (seg_idx << 2);
            w.set_leaf_shaped(
                wx,
                lcol.terrain_height + 1,
                wz,
                Voxel::VegeLeafLitter,
                BlockShape::FlatPad,
                orient,
            );
        }
    }
}

/// Places rare Bird Nests resting atop outer canopy branches and Bee Nests hanging below foliage.
pub(super) fn maybe_stamp_tree_nests(
    w: &mut ChunkWriter,
    rx: i32,
    canopy_y: i32,
    rz: i32,
    allow_bee: bool,
    h: u32,
) {
    // ~11% chance for a BirdNest resting on top of an exposed leaf/log surface
    if (h ^ 0xB18D).is_multiple_of(9) {
        for attempt in 0..4 {
            let ah = hash_tree_cell(rx + attempt * 5, rz - attempt * 3, h ^ 0xB18D);
            let dx = if (ah & 1) == 0 { 2 } else { -2 };
            let dz = if ((ah >> 1) & 1) == 0 { 1 } else { -1 };
            let nx = rx + dx;
            let nz = rz + dz;
            let lx = nx - w.origin.x;
            let lz = nz - w.origin.z;
            if !(0..CHUNK_SIZE as i32).contains(&lx) || !(0..CHUNK_SIZE as i32).contains(&lz) {
                continue;
            }
            for dy in (0..=3).rev() {
                let ny = canopy_y + dy;
                let ly = ny - w.origin.y;
                if !(1..CHUNK_SIZE as i32).contains(&ly) {
                    continue;
                }
                let idx = chunk_idx(lx as usize, ly as usize, lz as usize);
                let below = chunk_idx(lx as usize, (ly - 1) as usize, lz as usize);
                if w.voxels[idx].is_empty() && !w.voxels[below].is_empty() {
                    w.set_shaped(nx, ny, nz, Voxel::BirdNest, BlockShape::Nest, 0);
                    return;
                }
            }
        }
    }

    // ~16% chance for a BeeNest hanging underneath foliage next to the trunk (any tree species)
    if allow_bee && (hash_tree_cell(rx, rz, h ^ 0xBEE5) % 100) < 16 {
        const COLS: [(i32, i32); 8] = [
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
            (2, 0),
            (-2, 0),
            (0, 2),
            (0, -2),
        ];
        let start = (h.rotate_right(9) % 8) as usize;
        for attempt in 0..4usize {
            let (dx, dz) = COLS[(start + attempt * 3) % 8];
            let nx = rx + dx;
            let nz = rz + dz;
            let lx = nx - w.origin.x;
            let lz = nz - w.origin.z;
            if !(0..CHUNK_SIZE as i32).contains(&lx) || !(0..CHUNK_SIZE as i32).contains(&lz) {
                continue;
            }
            // Scan upward for the lowest empty cell directly beneath a leaf/log voxel
            for dy in -6..=3 {
                let ny = canopy_y + dy;
                let ly = ny - w.origin.y;
                if !(1..(CHUNK_SIZE as i32 - 1)).contains(&ly) {
                    continue;
                }
                let idx = chunk_idx(lx as usize, ly as usize, lz as usize);
                let above = chunk_idx(lx as usize, (ly + 1) as usize, lz as usize);
                let below = chunk_idx(lx as usize, (ly - 1) as usize, lz as usize);
                if w.voxels[idx].is_empty()
                    && !w.voxels[above].is_empty()
                    && w.voxels[below].is_empty()
                {
                    w.set_leaf(nx, ny, nz, Voxel::BeeNest);
                    return;
                }
            }
        }
    }
}

/// Hangs vertical vine/moss curtains (`CrossBillboard` ceiling-anchored) under forest & swamp canopies.
#[allow(clippy::too_many_arguments)]
pub(super) fn stamp_hanging_vines(
    w: &mut ChunkWriter,
    cx: i32,
    top_y: i32,
    cz: i32,
    radius: i32,
    vine: Voxel,
    density_mod: u32,
    max_drop: i32,
    h: u32,
) {
    let body_v = match vine {
        Voxel::VegeHangingVinesTip => Voxel::VegeHangingVinesBody,
        Voxel::VegeMossHangingTip => Voxel::VegeMossHangingBody,
        Voxel::VegeArcticMossHangingTip => Voxel::VegeArcticMossHangingBody,
        other => other,
    };
    let r2_max = radius * radius;
    let r2_min = (radius - 2).max(1) * (radius - 2).max(1);
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            let d2 = dx * dx + dz * dz;
            if d2 < r2_min || d2 > r2_max {
                continue;
            }
            let vh = hash_tree_cell(cx + dx * 7, cz + dz * 11, h ^ 0x51A3);
            if !vh.is_multiple_of(density_mod) {
                continue;
            }
            let drop = 2 + ((vh >> 6) % max_drop.max(1) as u32) as i32;
            for dd in 0..drop {
                let v = if dd + 1 < drop { body_v } else { vine };
                w.set_leaf_shaped(
                    cx + dx,
                    top_y - dd,
                    cz + dz,
                    v,
                    BlockShape::CrossBillboard,
                    0,
                );
            }
        }
    }
}
