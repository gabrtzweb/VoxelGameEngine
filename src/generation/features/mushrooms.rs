use super::*;
use crate::{
    generation::generator::TerrainColumn,
    world::{BlockShape, Voxel},
};

/// Stamps a forest mushroom: ~70% compact small/medium mushrooms (often with `Column` stems)
/// and ~30% rare true Giant Mushrooms with hollow recessed `MushroomInside` gill cavities.
pub(super) fn stamp_giant_mushroom(
    w: &mut ChunkWriter,
    rx: i32,
    ry: i32,
    rz: i32,
    cap: Voxel,
    h: u32,
) {
    let is_giant = ((h >> 22) % 10) < 3; // 30% rare giant, 70% small/medium

    if !is_giant {
        // Small sculpted mushroom matching the plus-shaped silhouette:
        // 1..=2 block stem (Column or Full), 5-block plus-shaped cap base,
        // 4 cardinal Slab(0) + 1 Full center crown.
        let stem_h = 1 + ((h >> 16) & 1) as i32; // 1..=2 blocks
        let stem_shape = if ((h >> 17) % 5) < 3 {
            BlockShape::Column
        } else {
            BlockShape::Full
        };

        for dy in 0..stem_h {
            w.set_log_shaped(rx, ry + dy, rz, Voxel::MushroomStem, stem_shape, 0);
        }

        let cap_y = ry + stem_h;

        // Plus-shaped cap base (5 blocks)
        w.set_leaf(rx, cap_y, rz, cap);
        w.set_leaf(rx + 1, cap_y, rz, cap);
        w.set_leaf(rx - 1, cap_y, rz, cap);
        w.set_leaf(rx, cap_y, rz + 1, cap);
        w.set_leaf(rx, cap_y, rz - 1, cap);

        // Upper crown
        w.set_leaf(rx, cap_y + 1, rz, cap);

        // Cardinal slabs
        for &(dx, dz) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
            w.set_leaf_shaped(rx + dx, cap_y + 1, rz + dz, cap, BlockShape::Slab, 0);
        }

        return;
    }

    // Rare Giant Mushroom (5..=8 blocks tall) with recessed hollow underside & `MushroomInside` ceiling
    let height = 5 + ((h >> 16) % 4) as i32;
    let is_wide_umbrella = cap == Voxel::MushroomPorciniCap;

    let mut tx = rx;
    let mut tz = rz;
    let bends = height >= 6 && ((h >> 9) & 1) == 0;
    let (lean_x, lean_z) = match (h >> 10) % 4 {
        0 => (1, 0),
        1 => (-1, 0),
        2 => (0, 1),
        _ => (0, -1),
    };
    let (up_st, inv_st) = curve_stair_orientations(lean_x, lean_z);

    for dy in 0..height {
        if bends && dy == 2 {
            w.set_log_shaped(
                tx,
                ry + dy,
                tz,
                Voxel::MushroomStem,
                BlockShape::Stair,
                up_st,
            );
            tx += lean_x;
            tz += lean_z;
            w.set_log_shaped(
                tx,
                ry + dy,
                tz,
                Voxel::MushroomStem,
                BlockShape::Stair,
                inv_st,
            );
        } else {
            w.set_log(tx, ry + dy, tz, Voxel::MushroomStem);
        }
    }

    if is_wide_umbrella {
        // Wide umbrella cap with recessed hollow underside: drooping outer lip at `cap_y`,
        // `MushroomInside` gill ceiling tucked up at `cap_y + 1`, and sculpted `cap` dome on top
        let cap_y = ry + height - 1;
        let radius = 3i32;

        // Outer drooping skirt lip at `cap_y` (interior stays OPEN/hollow!)
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let d2 = dx * dx + dz * dz;
                if (6..=10).contains(&d2) {
                    w.set_leaf_shaped(tx + dx, cap_y, tz + dz, cap, BlockShape::Slab, 1);
                }
            }
        }

        // Recessed `MushroomInside` gill ceiling + outer `cap` rim at `cap_y + 1`
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let d2 = dx * dx + dz * dz;
                if d2 > 10 {
                    continue;
                }
                if d2 <= 5 {
                    w.set_leaf(tx + dx, cap_y + 1, tz + dz, Voxel::MushroomInside);
                } else {
                    let inward_orient: u8 = if dx.abs() >= dz.abs() {
                        if dx < 0 { 0 } else { 1 }
                    } else if dz < 0 {
                        2
                    } else {
                        3
                    };
                    w.set_leaf_shaped(
                        tx + dx,
                        cap_y + 1,
                        tz + dz,
                        cap,
                        BlockShape::Stair,
                        inward_orient,
                    );
                }
            }
        }

        // Upper cap crust at `cap_y + 2`
        for dz in -2..=2 {
            for dx in -2..=2 {
                let d2 = dx * dx + dz * dz;
                if d2 > 5 {
                    continue;
                }
                if d2 <= 2 {
                    w.set_leaf(tx + dx, cap_y + 2, tz + dz, cap);
                } else {
                    w.set_leaf_shaped(tx + dx, cap_y + 2, tz + dz, cap, BlockShape::Slab, 0);
                }
            }
        }
    } else {
        // Classic domed bell cap with OPEN hollow lower skirt & recessed `MushroomInside` ceiling
        let cap_base_y = ry + height - 2;
        let radius = 2i32;

        // Lower skirt (`cap_base_y`): ONLY the outer `cap` ring — interior stays OPEN air!
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let adx = dx.abs();
                let adz = dz.abs();
                if adx == radius && adz == radius {
                    continue;
                }
                if adx == radius || adz == radius {
                    w.set_leaf(tx + dx, cap_base_y, tz + dz, cap);
                }
            }
        }

        // Recessed upper interior (`cap_base_y + 1`): outer `cap` wall + `MushroomInside` gill ceiling
        let mid_y = cap_base_y + 1;
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let adx = dx.abs();
                let adz = dz.abs();
                if adx == radius && adz == radius {
                    continue;
                }
                if adx == radius || adz == radius {
                    w.set_leaf(tx + dx, mid_y, tz + dz, cap);
                } else {
                    w.set_leaf(tx + dx, mid_y, tz + dz, Voxel::MushroomInside);
                }
            }
        }

        // Top dome (`cap_base_y + 2`): full center 3x3 + beveled outer stairs
        let top_y = cap_base_y + 2;
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let d2 = dx * dx + dz * dz;
                if d2 > 5 {
                    continue;
                }
                if d2 <= 2 {
                    w.set_leaf(tx + dx, top_y, tz + dz, cap);
                } else {
                    let inward_orient: u8 = if dx.abs() >= dz.abs() {
                        if dx < 0 { 0 } else { 1 }
                    } else if dz < 0 {
                        2
                    } else {
                        3
                    };
                    w.set_leaf_shaped(
                        tx + dx,
                        top_y,
                        tz + dz,
                        cap,
                        BlockShape::Stair,
                        inward_orient,
                    );
                }
            }
        }
        w.set_leaf_shaped(tx, top_y + 1, tz, cap, BlockShape::Slab, 0);
    }
}

/// Scatters matching small mushrooms and a touch of Forest Moss around a Giant Mushroom base.
pub(super) fn stamp_under_giant_mushroom<F, G>(
    w: &mut ChunkWriter,
    root_x: i32,
    root_z: i32,
    cap_voxel: Voxel,
    seed: u32,
    column_at: &F,
    ground_at: &G,
) where
    F: Fn(i32, i32) -> TerrainColumn,
    G: Fn(i32, i32, i32, TerrainColumn) -> Option<Voxel>,
{
    let small_shroom = match cap_voxel {
        Voxel::MushroomAmanitaCap => Voxel::MushroomAmanita,
        _ => Voxel::MushroomPorcini,
    };

    for dz in -2..=2 {
        for dx in -2..=2 {
            let d2 = dx * dx + dz * dz;
            if d2 == 0 || d2 > 5 {
                continue;
            }
            let wx = root_x + dx;
            let wz = root_z + dz;
            let mh = hash_tree_cell(wx, wz, seed ^ 0x3058_61A7);
            let col = column_at(wx, wz);
            if col.water_level.is_some_and(|wl| col.terrain_height <= wl) {
                continue;
            }
            if hash_f32(mh) < 0.45 {
                w.replace_ground(wx, col.terrain_height, wz, Voxel::Moss);
            }
            if col.surface_shape == BlockShape::Full
                && hash_f32(mh.rotate_right(9)) < 0.22
                && ground_at(wx, col.terrain_height, wz, col).is_some()
            {
                w.set_shaped(
                    wx,
                    col.terrain_height + 1,
                    wz,
                    small_shroom,
                    BlockShape::Mushroom,
                    0,
                );
            }
        }
    }
}
