use bevy::prelude::IVec3;

use super::*;
use crate::{
    generation::{biome::BiomeType, generator::TerrainColumn},
    world::{BlockShape, CHUNK_SIZE, Voxel},
};

/// Maps a biome's primary host rock to its `(cobble, mossy_cobble)` surface boulder pair.
pub(super) fn rock_to_cobble_pair(primary_stone: Voxel) -> (Voxel, Voxel) {
    match primary_stone {
        Voxel::Andesite => (Voxel::CobbledAndesite, Voxel::CobbledAndesite),
        Voxel::Argillite => (Voxel::CobbledArgillite, Voxel::CobbledArgillite),
        Voxel::Basalt => (Voxel::CobbledBasalt, Voxel::CobbledBasalt),
        Voxel::Granite => (Voxel::CobbledGranite, Voxel::CobbledGranite),
        Voxel::Karst => (Voxel::CobbledKarst, Voxel::CobbledKarst),
        Voxel::Limestone => (Voxel::CobbledLimestone, Voxel::CobbledLimestone),
        Voxel::Gabbro => (Voxel::CobbledGabbro, Voxel::CobbledGabbro),
        Voxel::Marble => (Voxel::CobbledMarble, Voxel::CobbledMarble),
        _ => (Voxel::CobbledAndesite, Voxel::CobbledAndesite),
    }
}

/// Selects a biome-appropriate `(log, leaves)` pair and spawn probability for ground leaf bushes.
pub(super) fn select_bush_for_column(col: TerrainColumn, h: u32) -> Option<(f32, Voxel, Voxel)> {
    if col.is_beach || col.is_cliff || col.is_river {
        return None;
    }

    let (chance, log, leaves) = match col.biome {
        BiomeType::VerdantWoods => {
            let (l, lf) = match (h >> 8) % 4 {
                0 | 1 => (Voxel::OakLog, Voxel::OakLeaves),
                2 => (Voxel::BirchLog, Voxel::BirchLeaves),
                _ => (Voxel::PineLog, Voxel::PineLeaves),
            };
            (0.22, l, lf)
        }
        BiomeType::AutumnForest => {
            let (l, lf) = match (h >> 8) % 3 {
                0 => (Voxel::OakLog, Voxel::OakLeaves),
                1 => (Voxel::BirchLog, Voxel::BirchLeaves),
                _ => (Voxel::MapleLog, Voxel::MapleLeavesOrange),
            };
            (0.24, l, lf)
        }
        BiomeType::MistyWoods => (0.44, Voxel::YewLog, Voxel::YewLeaves),
        BiomeType::Grasslands | BiomeType::FlowerMeadow | BiomeType::SakuraGrove => {
            let (l, lf) = match (h >> 8) % 3 {
                0 => (Voxel::BirchLog, Voxel::BirchLeaves),
                1 => (Voxel::OakLog, Voxel::OakLeaves),
                _ => (Voxel::CherryLog, Voxel::CherryLeaves),
            };
            (0.18, l, lf)
        }
        BiomeType::Rainforest => {
            let (l, lf) = if ((h >> 8) & 1) == 0 {
                (Voxel::MahoganyLog, Voxel::MahoganyLeaves)
            } else {
                (Voxel::OakLog, Voxel::OakLeaves)
            };
            (0.50, l, lf)
        }
        BiomeType::BambooGrove => {
            let (l, lf) = if ((h >> 8) & 1) == 0 {
                (Voxel::MahoganyLog, Voxel::MahoganyLeaves)
            } else {
                (Voxel::OakLog, Voxel::OakLeaves)
            };
            (0.26, l, lf)
        }
        BiomeType::MangroveSwamp => (0.22, Voxel::MangroveLog, Voxel::MangroveLeaves),
        BiomeType::Taiga | BiomeType::Tundra => {
            let (l, lf) = if (h >> 8).is_multiple_of(3) {
                (Voxel::BirchLog, Voxel::BirchLeaves)
            } else {
                (Voxel::PineLog, Voxel::PineLeaves)
            };
            (0.20, l, lf)
        }
        BiomeType::WillowMarsh | BiomeType::Mudflats => {
            (0.20, Voxel::WillowLog, Voxel::WillowLeaves)
        }
        BiomeType::Savanna => (0.12, Voxel::AcaciaLog, Voxel::AcaciaLeaves),
        BiomeType::AlpinePeaks | BiomeType::HighlandPlateau => {
            (0.12, Voxel::PineLog, Voxel::PineLeaves)
        }
        BiomeType::VolcanicWastes => (0.14, Voxel::MahoganyLog, Voxel::MahoganyLeaves),
        _ => return None,
    };

    Some((chance, log, leaves))
}

/// Selects spawn probability and mossiness ratio for surface cobble / mossy cobble rock clusters.
pub(super) fn boulder_chance_for_biome(col: TerrainColumn) -> Option<(f32, f32)> {
    if col.is_beach || col.is_cliff || col.is_river {
        return None;
    }
    match col.biome {
        BiomeType::VerdantWoods
        | BiomeType::AutumnForest
        | BiomeType::Taiga
        | BiomeType::MistyWoods => Some((0.18, 0.52)),
        BiomeType::Grasslands
        | BiomeType::FlowerMeadow
        | BiomeType::SakuraGrove
        | BiomeType::Tundra
        | BiomeType::GravelBeach => Some((0.14, 0.42)),
        BiomeType::Rainforest
        | BiomeType::BambooGrove
        | BiomeType::MangroveSwamp
        | BiomeType::WillowMarsh => Some((0.16, 0.65)),
        BiomeType::Savanna
        | BiomeType::VolcanicWastes
        | BiomeType::AlpinePeaks
        | BiomeType::HighlandPlateau
        | BiomeType::ColdOcean => Some((0.14, 0.25)),
        _ => None,
    }
}

/// Populates multi-chunk surface cobble/mossy cobble rock clusters and ground leaf bushes
/// seamlessly across chunk boundaries. Runs after trees and before flora.
pub fn populate_chunk_boulders_and_bushes<F, G>(
    voxels: &mut [Voxel],
    chunk_shapes: &mut Vec<(usize, BlockShape, u8)>,
    chunk_origin: IVec3,
    seed: u32,
    column_at: F,
    ground_at: G,
) -> bool
where
    F: Fn(i32, i32) -> TerrainColumn,
    G: Fn(i32, i32, i32, TerrainColumn) -> Option<Voxel>,
{
    let chunk_min_y = chunk_origin.y;
    let chunk_max_y = chunk_origin.y + CHUNK_SIZE as i32 - 1;

    let prefab_reg = crate::generation::prefabs::get_prefab_registry();
    let mut writer = ChunkWriter {
        voxels,
        chunk_shapes,
        origin: chunk_origin,
        wrote_any: false,
    };

    // --- 1. Surface Cobble & Mossy Cobble Rock Clusters ---
    {
        const BOULDER_CELL: i32 = 10;
        const BOULDER_RADIUS: i32 = 2;

        let min_cx = (chunk_origin.x - BOULDER_RADIUS).div_euclid(BOULDER_CELL);
        let max_cx =
            (chunk_origin.x + CHUNK_SIZE as i32 - 1 + BOULDER_RADIUS).div_euclid(BOULDER_CELL);
        let min_cz = (chunk_origin.z - BOULDER_RADIUS).div_euclid(BOULDER_CELL);
        let max_cz =
            (chunk_origin.z + CHUNK_SIZE as i32 - 1 + BOULDER_RADIUS).div_euclid(BOULDER_CELL);

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                let h = hash_tree_cell(cx, cz, seed ^ 0xB01D_E211);
                let jx = 2 + ((h & 15) as i32 % (BOULDER_CELL - 4));
                let jz = 2 + (((h >> 4) & 15) as i32 % (BOULDER_CELL - 4));
                let rx = cx * BOULDER_CELL + jx;
                let rz = cz * BOULDER_CELL + jz;

                let col = column_at(rx, rz);
                let ry = col.terrain_height;

                if chunk_min_y > ry + 4 || chunk_max_y < ry - 1 {
                    continue;
                }
                if col.surface_shape != BlockShape::Full
                    || col.water_level.is_some_and(|wl| ry <= wl)
                {
                    continue;
                }
                let Some((chance, moss_prob)) = boulder_chance_for_biome(col) else {
                    continue;
                };
                if hash_f32(hash_tree_cell(cx, cz, seed ^ 0xB01D_9933)) >= chance {
                    continue;
                }
                let Some(ground) = ground_at(rx, ry, rz, col) else {
                    continue;
                };
                // ~24% of surface boulders are mineral Flint stone boulders
                let is_mineral_boulder = ((h >> 18) % 25) < 6;
                if !is_mineral_boulder && !ground.is_fertile_soil() && !ground.is_grass_soil() {
                    continue;
                }

                // Prefer prefab boulders (with biome host-stone palette swap) when available
                let boulder_stone = if is_mineral_boulder {
                    Voxel::Karst
                } else {
                    col.biome.config().primary_stone
                };
                if let Some(prefab) = prefab_reg.pick_variant("boulder", "generic", h) {
                    let swap = crate::generation::prefabs::PaletteSwap::for_rock(boulder_stone);
                    let rot_steps = ((h >> 14) & 3) as u8;
                    if crate::generation::prefabs::stamp_prefab_into_chunk(
                        writer.voxels,
                        writer.chunk_shapes,
                        writer.origin,
                        prefab,
                        IVec3::new(rx, ry + 1, rz),
                        rot_steps,
                        &swap,
                        |wx, wz| column_at(wx, wz).terrain_height,
                    ) {
                        writer.wrote_any = true;
                    }
                    continue;
                }

                let (cobble, mossy) = rock_to_cobble_pair(col.biome.config().primary_stone);
                let pick_mat = |dx: i32, dy: i32, dz: i32| -> Voxel {
                    if is_mineral_boulder {
                        return Voxel::Karst;
                    }
                    let mh = hash_tree_cell(rx + dx * 7 + dy * 13, rz + dz * 11, h ^ 0x44A1);
                    if hash_f32(mh) < moss_prob {
                        mossy
                    } else {
                        cobble
                    }
                };

                // Center core at ry + 1
                writer.set_leaf(rx, ry + 1, rz, pick_mat(0, 1, 0));

                // Top cap at ry + 2: 55% full block, 45% bottom slab
                let top_h = hash_f32(hash_tree_cell(rx, rz, h ^ 0x7102));
                if top_h < 0.55 {
                    writer.set_leaf(rx, ry + 2, rz, pick_mat(0, 2, 0));
                    if is_mineral_boulder {
                        let ph = hash_tree_cell(rx, rz, h ^ 0x9EB1);
                        if hash_f32(ph) < 0.65 {
                            let stack_idx = if (ph >> 8).is_multiple_of(3) {
                                (((ph >> 10) % 3) + 1) as u8
                            } else {
                                0
                            };
                            let orient = (((ph >> 12) & 3) as u8) | (stack_idx << 2);
                            writer.set_shaped(
                                rx,
                                ry + 3,
                                rz,
                                Voxel::KarstPebble,
                                BlockShape::Pebble,
                                orient,
                            );
                        }
                    } else if moss_prob >= 0.35
                        && hash_f32(hash_tree_cell(rx, rz, h ^ 0x4055)) < 0.42
                    {
                        writer.set_shaped(rx, ry + 3, rz, Voxel::MossCarpet, BlockShape::Carpet, 0);
                    }
                } else {
                    writer.set_leaf_shaped(rx, ry + 2, rz, pick_mat(0, 2, 0), BlockShape::Slab, 0);
                }

                // Surrounding side stones (2..=4 cardinal + optional diagonal) with slope footing
                let dirs: [(i32, i32, u8); 4] = [
                    (1, 0, 1),  // +X: stair ascends toward -X (center)
                    (-1, 0, 0), // -X: stair ascends toward +X (center)
                    (0, 1, 3),  // +Z: stair ascends toward -Z (center)
                    (0, -1, 2), // -Z: stair ascends toward +Z (center)
                ];

                let mut placed_sides = 0;
                for (i, &(dx, dz, stair_orient)) in dirs.iter().enumerate() {
                    let sh = hash_tree_cell(rx + dx * 5, rz + dz * 9, h ^ (0x1234 + i as u32));
                    let roll = hash_f32(sh);
                    if roll > 0.68 && placed_sides >= 2 {
                        continue;
                    }
                    let ncol = column_at(rx + dx, rz + dz);
                    let dy_diff = ncol.terrain_height - ry;
                    if !(-1..=1).contains(&dy_diff) || ncol.water_level.is_some() {
                        continue;
                    }
                    // Anchor into 1-block slope dip so side stone never floats
                    if dy_diff == -1 {
                        writer.set_leaf(rx + dx, ry, rz + dz, pick_mat(dx, 0, dz));
                    }
                    let mat = pick_mat(dx, 1, dz);
                    let shape_roll = hash_f32(sh.rotate_right(9));
                    if shape_roll < 0.50 {
                        writer.set_leaf(rx + dx, ry + 1, rz + dz, mat);
                        if is_mineral_boulder && hash_f32(sh.rotate_right(17)) < 0.38 {
                            let stack_idx = if (sh >> 12).is_multiple_of(3) {
                                (((sh >> 16) % 3) + 1) as u8
                            } else {
                                0
                            };
                            let orient = (((sh >> 14) & 3) as u8) | (stack_idx << 2);
                            writer.set_shaped(
                                rx + dx,
                                ry + 2,
                                rz + dz,
                                Voxel::KarstPebble,
                                BlockShape::Pebble,
                                orient,
                            );
                        }
                    } else if shape_roll < 0.80 {
                        writer.set_leaf_shaped(rx + dx, ry + 1, rz + dz, mat, BlockShape::Slab, 0);
                    } else {
                        writer.set_leaf_shaped(
                            rx + dx,
                            ry + 1,
                            rz + dz,
                            mat,
                            BlockShape::Stair,
                            stair_orient,
                        );
                    }
                    placed_sides += 1;
                }

                // Occasional diagonal shoulder stone (creates wider 2x2 mossy/mineral clusters)
                if ((h >> 12) & 3) == 0 {
                    let diag_idx = ((h >> 14) & 3) as usize;
                    let (dx, dz) = [(1, 1), (1, -1), (-1, 1), (-1, -1)][diag_idx];
                    let ncol = column_at(rx + dx, rz + dz);
                    let dy_diff = ncol.terrain_height - ry;
                    if (-1..=1).contains(&dy_diff) && ncol.water_level.is_none() {
                        if dy_diff == -1 {
                            writer.set_leaf(rx + dx, ry, rz + dz, pick_mat(dx, 0, dz));
                        }
                        writer.set_leaf_shaped(
                            rx + dx,
                            ry + 1,
                            rz + dz,
                            pick_mat(dx, 1, dz),
                            BlockShape::Slab,
                            0,
                        );
                    }
                }

                // Scatter matching Flint pebbles around Flint stone boulders
                if is_mineral_boulder {
                    for pdz in -3..=3 {
                        for pdx in -3..=3 {
                            let d2 = pdx * pdx + pdz * pdz;
                            if !(2..=9).contains(&d2) {
                                continue;
                            }
                            let ph = hash_tree_cell(rx + pdx * 11, rz + pdz * 7, h ^ 0x9EB5);
                            if hash_f32(ph) < 0.24 {
                                let pcol = column_at(rx + pdx, rz + pdz);
                                if pcol.surface_shape == BlockShape::Full
                                    && pcol.water_level.is_none_or(|wl| pcol.terrain_height >= wl)
                                {
                                    let stack_idx = if (ph >> 8).is_multiple_of(3) {
                                        (((ph >> 12) % 3) + 1) as u8
                                    } else {
                                        0
                                    };
                                    let orient = (((ph >> 10) & 3) as u8) | (stack_idx << 2);
                                    writer.set_shaped(
                                        rx + pdx,
                                        pcol.terrain_height + 1,
                                        rz + pdz,
                                        Voxel::KarstPebble,
                                        BlockShape::Pebble,
                                        orient,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // --- 2. Ground Leaf Bushes (1 Center Log + Surrounding Leaf Blocks) ---
    {
        const BUSH_CELL: i32 = 9;
        const BUSH_RADIUS: i32 = 2;

        let min_cx = (chunk_origin.x - BUSH_RADIUS).div_euclid(BUSH_CELL);
        let max_cx = (chunk_origin.x + CHUNK_SIZE as i32 - 1 + BUSH_RADIUS).div_euclid(BUSH_CELL);
        let min_cz = (chunk_origin.z - BUSH_RADIUS).div_euclid(BUSH_CELL);
        let max_cz = (chunk_origin.z + CHUNK_SIZE as i32 - 1 + BUSH_RADIUS).div_euclid(BUSH_CELL);

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                let h = hash_tree_cell(cx, cz, seed ^ 0xB05B_7721);
                let jx = 2 + ((h & 15) as i32 % (BUSH_CELL - 4));
                let jz = 2 + (((h >> 4) & 15) as i32 % (BUSH_CELL - 4));
                let rx = cx * BUSH_CELL + jx;
                let rz = cz * BUSH_CELL + jz;

                let col = column_at(rx, rz);
                let ry = col.terrain_height;

                if chunk_min_y > ry + 4 || chunk_max_y < ry - 1 {
                    continue;
                }
                if col.surface_shape != BlockShape::Full
                    || col.water_level.is_some_and(|wl| ry <= wl)
                {
                    continue;
                }
                let Some((chance, log, leaves)) = select_bush_for_column(col, h) else {
                    continue;
                };
                if hash_f32(hash_tree_cell(cx, cz, seed ^ 0xB05B_AA55)) >= chance {
                    continue;
                }
                let Some(ground) = ground_at(rx, ry, rz, col) else {
                    continue;
                };
                if !ground.is_grass_soil() && !ground.is_fertile_soil() {
                    continue;
                }

                // Prefer prefab bushes (with biome wood/branch/leaves palette swap) when available
                if let Some(prefab) = prefab_reg.pick_variant("bush", "generic", h) {
                    let bark = bark_for_log(log);
                    let branch = branch_for_log(log);
                    let swap =
                        crate::generation::prefabs::PaletteSwap::for_wood(log, bark, branch, leaves);
                    let rot_steps = ((h >> 14) & 3) as u8;
                    if crate::generation::prefabs::stamp_prefab_into_chunk(
                        writer.voxels,
                        writer.chunk_shapes,
                        writer.origin,
                        prefab,
                        IVec3::new(rx, ry + 1, rz),
                        rot_steps,
                        &swap,
                        |wx, wz| column_at(wx, wz).terrain_height,
                    ) {
                        writer.wrote_any = true;
                    }
                    continue;
                }

                // Center single log block (only placed into empty air so trees/boulders stay intact)
                writer.set_leaf(rx, ry + 1, rz, log);
                // Sculpted top leaf crown (55% lower slab, 45% full block)
                if (h >> 8).is_multiple_of(2) {
                    writer.set_leaf_shaped(rx, ry + 2, rz, leaves, BlockShape::Slab, 0);
                } else {
                    writer.set_leaf(rx, ry + 2, rz, leaves);
                }

                // 4 cardinal sculpted shoulders wrapping center log using inward Stairs, bottom Slabs & Full leaves
                for (i, &(dx, dz, stair_orient)) in [(1, 0, 1u8), (-1, 0, 0), (0, 1, 3), (0, -1, 2)]
                    .iter()
                    .enumerate()
                {
                    let ncol = column_at(rx + dx, rz + dz);
                    let dy_diff = ncol.terrain_height - ry;
                    if !(-1..=1).contains(&dy_diff) || ncol.water_level.is_some() {
                        continue;
                    }
                    let sh = hash_tree_cell(rx + dx * 11, rz + dz * 7, h ^ (0x3300 + i as u32));
                    let (shape, orient) = match sh % 10 {
                        0..=4 => (BlockShape::Stair, stair_orient),
                        5..=7 => (BlockShape::Slab, 0),
                        _ => (BlockShape::Full, 0),
                    };
                    if dy_diff == -1 {
                        writer.set_leaf(rx + dx, ry, rz + dz, leaves);
                    }
                    writer.set_leaf_shaped(rx + dx, ry + 1, rz + dz, leaves, shape, orient);
                }

                // Optional 1-2 sculpted diagonal corner leaf toes (low slabs / full blocks)
                if ((h >> 12) % 10) < 5 {
                    for (i, &(dx, dz)) in [(1, 1), (1, -1), (-1, 1), (-1, -1)].iter().enumerate() {
                        let ch = hash_tree_cell(rx + dx * 3, rz + dz * 5, h ^ (0x5500 + i as u32));
                        if hash_f32(ch) < 0.40 {
                            let ncol = column_at(rx + dx, rz + dz);
                            let dy_diff = ncol.terrain_height - ry;
                            if (0..=1).contains(&dy_diff) && ncol.water_level.is_none() {
                                let (shape, orient) = if (ch >> 4).is_multiple_of(4) {
                                    (BlockShape::Full, 0)
                                } else {
                                    (BlockShape::Slab, 0)
                                };
                                writer.set_leaf_shaped(
                                    rx + dx,
                                    ry + 1,
                                    rz + dz,
                                    leaves,
                                    shape,
                                    orient,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    // --- 3. Underwater Coralstone Boulder Clusters & Floor Patches ---
    {
        const CORAL_BOULDER_CELL: i32 = 11;
        const CORAL_BOULDER_RADIUS: i32 = 3;

        let min_cx = (chunk_origin.x - CORAL_BOULDER_RADIUS).div_euclid(CORAL_BOULDER_CELL);
        let max_cx = (chunk_origin.x + CHUNK_SIZE as i32 - 1 + CORAL_BOULDER_RADIUS)
            .div_euclid(CORAL_BOULDER_CELL);
        let min_cz = (chunk_origin.z - CORAL_BOULDER_RADIUS).div_euclid(CORAL_BOULDER_CELL);
        let max_cz = (chunk_origin.z + CHUNK_SIZE as i32 - 1 + CORAL_BOULDER_RADIUS)
            .div_euclid(CORAL_BOULDER_CELL);

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                let h = hash_tree_cell(cx, cz, seed ^ 0xC057_B01D);
                let jx = 2 + ((h & 15) as i32 % (CORAL_BOULDER_CELL - 4));
                let jz = 2 + (((h >> 4) & 15) as i32 % (CORAL_BOULDER_CELL - 4));
                let rx = cx * CORAL_BOULDER_CELL + jx;
                let rz = cz * CORAL_BOULDER_CELL + jz;

                let col = column_at(rx, rz);
                let ry = col.terrain_height;

                if chunk_min_y > ry + 4 || chunk_max_y < ry - 2 {
                    continue;
                }
                let Some(wl) = col.water_level else {
                    continue;
                };
                if col.is_river
                    || col.is_lake
                    || !matches!(
                        col.biome,
                        BiomeType::CoralReefs
                            | BiomeType::WarmOcean
                            | BiomeType::ColdOcean
                            | BiomeType::SandyBeach
                            | BiomeType::GravelBeach
                    )
                {
                    continue;
                }
                let depth = wl - ry;
                if !(3..=22).contains(&depth) {
                    continue;
                }
                let is_coral_zone =
                    matches!(col.biome, BiomeType::CoralReefs | BiomeType::WarmOcean)
                        || col.climate.temperature > -0.15;
                if !is_coral_zone {
                    continue;
                }

                let chance = if col.biome == BiomeType::CoralReefs {
                    0.46
                } else if col.biome == BiomeType::WarmOcean {
                    0.26
                } else {
                    0.16
                };
                if hash_f32(hash_tree_cell(cx, cz, seed ^ 0xC057_99A1)) >= chance {
                    continue;
                }

                // Organic Coralstone floor patch beneath the boulder cluster
                for pdz in -2..=2 {
                    for pdx in -2..=2 {
                        let d2 = pdx * pdx + pdz * pdz;
                        if d2 > 5 {
                            continue;
                        }
                        let ph = hash_tree_cell(rx + pdx * 7, rz + pdz * 11, h ^ 0x3319);
                        if d2 <= 2 || hash_f32(ph) < 0.62 {
                            let pcol = column_at(rx + pdx, rz + pdz);
                            if (pcol.terrain_height - ry).abs() <= 1 {
                                writer.replace_ground(
                                    rx + pdx,
                                    pcol.terrain_height,
                                    rz + pdz,
                                    Voxel::Coralstone,
                                );
                            }
                        }
                    }
                }

                // Stepped 2..=3 block tall Coralstone core
                let core_h = if depth >= 5 && ((h >> 8) & 1) == 0 {
                    3
                } else {
                    2
                };
                for dy in 1..core_h {
                    writer.set_rock(rx, ry + dy, rz, Voxel::Coralstone);
                }
                if ((h >> 9) & 3) == 0 {
                    writer.set_rock_shaped(
                        rx,
                        ry + core_h,
                        rz,
                        Voxel::Coralstone,
                        BlockShape::Slab,
                        0,
                    );
                } else {
                    writer.set_rock(rx, ry + core_h, rz, Voxel::Coralstone);
                }

                // Cardinal shoulder blocks with slope anchoring
                let dirs: [(i32, i32, u8); 4] = [(1, 0, 1), (-1, 0, 0), (0, 1, 3), (0, -1, 2)];
                let mut placed_sides = 0;
                for (i, &(dx, dz, stair_orient)) in dirs.iter().enumerate() {
                    let sh = hash_tree_cell(rx + dx * 5, rz + dz * 9, h ^ (0x2100 + i as u32));
                    if hash_f32(sh) > 0.72 && placed_sides >= 2 {
                        continue;
                    }
                    let ncol = column_at(rx + dx, rz + dz);
                    let dy_diff = ncol.terrain_height - ry;
                    if !(-1..=1).contains(&dy_diff) {
                        continue;
                    }
                    if dy_diff == -1 {
                        writer.set_rock(rx + dx, ry, rz + dz, Voxel::Coralstone);
                    }
                    let shape_roll = hash_f32(sh.rotate_right(9));
                    if shape_roll < 0.62 {
                        writer.set_rock(rx + dx, ry + 1, rz + dz, Voxel::Coralstone);
                        if core_h >= 3 && shape_roll < 0.24 {
                            writer.set_rock(rx + dx, ry + 2, rz + dz, Voxel::Coralstone);
                        }
                    } else if shape_roll < 0.84 {
                        writer.set_rock_shaped(
                            rx + dx,
                            ry + 1,
                            rz + dz,
                            Voxel::Coralstone,
                            BlockShape::Slab,
                            0,
                        );
                    } else {
                        writer.set_rock_shaped(
                            rx + dx,
                            ry + 1,
                            rz + dz,
                            Voxel::Coralstone,
                            BlockShape::Stair,
                            stair_orient,
                        );
                    }
                    placed_sides += 1;
                }

                // Optional diagonal coralstone shoulder
                if ((h >> 12) & 1) == 0 {
                    let diag_idx = ((h >> 13) & 3) as usize;
                    let (dx, dz) = [(1, 1), (1, -1), (-1, 1), (-1, -1)][diag_idx];
                    let ncol = column_at(rx + dx, rz + dz);
                    let dy_diff = ncol.terrain_height - ry;
                    if (-1..=1).contains(&dy_diff) {
                        if dy_diff == -1 {
                            writer.set_rock(rx + dx, ry, rz + dz, Voxel::Coralstone);
                        }
                        writer.set_rock(rx + dx, ry + 1, rz + dz, Voxel::Coralstone);
                    }
                }
            }
        }
    }

    // --- 4. Coastal & Shallow-Water Reefstone Boulders (much more common in water than on dry sand) ---
    {
        const COAST_BOULDER_CELL: i32 = 10;
        const COAST_BOULDER_RADIUS: i32 = 3;

        let min_cx = (chunk_origin.x - COAST_BOULDER_RADIUS).div_euclid(COAST_BOULDER_CELL);
        let max_cx = (chunk_origin.x + CHUNK_SIZE as i32 - 1 + COAST_BOULDER_RADIUS)
            .div_euclid(COAST_BOULDER_CELL);
        let min_cz = (chunk_origin.z - COAST_BOULDER_RADIUS).div_euclid(COAST_BOULDER_CELL);
        let max_cz = (chunk_origin.z + CHUNK_SIZE as i32 - 1 + COAST_BOULDER_RADIUS)
            .div_euclid(COAST_BOULDER_CELL);

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                let h = hash_tree_cell(cx, cz, seed ^ 0x5EEF_B01D);
                let jx = 2 + ((h & 15) as i32 % (COAST_BOULDER_CELL - 4));
                let jz = 2 + (((h >> 4) & 15) as i32 % (COAST_BOULDER_CELL - 4));
                let rx = cx * COAST_BOULDER_CELL + jx;
                let rz = cz * COAST_BOULDER_CELL + jz;

                let col = column_at(rx, rz);
                let ry = col.terrain_height;

                if chunk_min_y > ry + 4 || chunk_max_y < ry - 2 {
                    continue;
                }
                if col.is_river
                    || col.is_lake
                    || !matches!(
                        col.biome,
                        BiomeType::CoralReefs
                            | BiomeType::WarmOcean
                            | BiomeType::ColdOcean
                            | BiomeType::SandyBeach
                            | BiomeType::GravelBeach
                    )
                {
                    continue;
                }

                let is_dry_beach = (col.is_beach
                    || matches!(
                        col.biome,
                        BiomeType::SandyBeach | BiomeType::GravelBeach | BiomeType::CoralReefs
                    ))
                    && col.water_level.is_none_or(|wl| ry >= wl)
                    && col.surface_shape == BlockShape::Full;
                let is_coastal_water = col.water_level.is_some_and(|wl| ry < wl && (wl - ry) <= 8);

                if !is_dry_beach && !is_coastal_water {
                    continue;
                }

                // Significantly rarer on dry beaches, abundant in coastal & shallow-to-submerged waters
                let chance = if is_dry_beach { 0.075 } else { 0.50 };
                if hash_f32(hash_tree_cell(cx, cz, seed ^ 0x5EEF_4419)) >= chance {
                    continue;
                }

                // For water boulders, verify proximity to coastline so deep open ocean stays clean
                if is_coastal_water {
                    let near_land = [
                        (14, 0),
                        (-14, 0),
                        (0, 14),
                        (0, -14),
                        (22, 0),
                        (-22, 0),
                        (0, 22),
                        (0, -22),
                    ]
                    .iter()
                    .any(|&(dx, dz)| {
                        let p = column_at(rx + dx, rz + dz);
                        p.water_level.is_none_or(|pwl| p.terrain_height >= pwl)
                    });
                    if !near_land {
                        continue;
                    }
                }

                // Anchor base solidly into seabed/sand so nothing ever floats
                writer.replace_ground(rx, ry, rz, Voxel::Reefstone);
                writer.set_rock(rx, ry + 1, rz, Voxel::Reefstone);

                // Sculpted top cap favoring slabs & stairs
                if !(h >> 8).is_multiple_of(3) {
                    let cap_roll = (h >> 10) % 10;
                    if cap_roll < 5 {
                        writer.set_rock_shaped(
                            rx,
                            ry + 2,
                            rz,
                            Voxel::Reefstone,
                            BlockShape::Slab,
                            0,
                        );
                    } else if cap_roll < 8 {
                        writer.set_rock_shaped(
                            rx,
                            ry + 2,
                            rz,
                            Voxel::Reefstone,
                            BlockShape::Stair,
                            ((h >> 14) & 3) as u8,
                        );
                    } else {
                        writer.set_rock(rx, ry + 2, rz, Voxel::Reefstone);
                    }
                }

                let dirs: [(i32, i32, u8); 4] = [(1, 0, 1), (-1, 0, 0), (0, 1, 3), (0, -1, 2)];
                for (i, &(dx, dz, stair_orient)) in dirs.iter().enumerate() {
                    let sh = hash_tree_cell(rx + dx * 5, rz + dz * 7, h ^ (0x3400 + i as u32));
                    if hash_f32(sh) > 0.68 {
                        continue;
                    }
                    let ncol = column_at(rx + dx, rz + dz);
                    let dy_diff = ncol.terrain_height - ry;
                    if !(-1..=0).contains(&dy_diff) || ncol.surface_shape != BlockShape::Full {
                        continue;
                    }
                    // Anchor all the way down to terrain_height
                    for fy in ncol.terrain_height..=ry {
                        writer.replace_ground(rx + dx, fy, rz + dz, Voxel::Reefstone);
                        writer.set_rock(rx + dx, fy, rz + dz, Voxel::Reefstone);
                    }
                    let shape_roll = hash_f32(sh.rotate_right(7));
                    if shape_roll < 0.42 {
                        writer.set_rock_shaped(
                            rx + dx,
                            ry + 1,
                            rz + dz,
                            Voxel::Reefstone,
                            BlockShape::Stair,
                            stair_orient,
                        );
                    } else if shape_roll < 0.78 {
                        writer.set_rock_shaped(
                            rx + dx,
                            ry + 1,
                            rz + dz,
                            Voxel::Reefstone,
                            BlockShape::Slab,
                            0,
                        );
                    } else {
                        writer.set_rock(rx + dx, ry + 1, rz + dz, Voxel::Reefstone);
                    }
                }

                // Scatter dark matching rubble around dry surface Reefstone boulders
                if is_dry_beach {
                    for rdz in -3..=3 {
                        for rdx in -3..=3 {
                            let d2 = rdx * rdx + rdz * rdz;
                            if !(2..=9).contains(&d2) {
                                continue;
                            }
                            let rh = hash_tree_cell(rx + rdx * 9, rz + rdz * 13, h ^ 0xD4B1);
                            if hash_f32(rh) < 0.24 {
                                let rcol = column_at(rx + rdx, rz + rdz);
                                if rcol.surface_shape == BlockShape::Full
                                    && rcol.water_level.is_none_or(|wl| rcol.terrain_height >= wl)
                                {
                                    let rubble = if (rh >> 8).is_multiple_of(3) {
                                        Voxel::BasaltRubble
                                    } else {
                                        Voxel::GabbroRubble
                                    };
                                    writer.set_shaped(
                                        rx + rdx,
                                        rcol.terrain_height + 1,
                                        rz + rdz,
                                        rubble,
                                        BlockShape::Rubble,
                                        ((rh >> 12) & 3) as u8,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // --- 5. Coastal Reefstone Sea Stacks & Jagged Spires (in coastal water, sculpted with stairs/slabs) ---
    {
        const SEA_STACK_CELL: i32 = 19;
        const SEA_STACK_RADIUS: i32 = 6;

        let min_cx = (chunk_origin.x - SEA_STACK_RADIUS).div_euclid(SEA_STACK_CELL);
        let max_cx =
            (chunk_origin.x + CHUNK_SIZE as i32 - 1 + SEA_STACK_RADIUS).div_euclid(SEA_STACK_CELL);
        let min_cz = (chunk_origin.z - SEA_STACK_RADIUS).div_euclid(SEA_STACK_CELL);
        let max_cz =
            (chunk_origin.z + CHUNK_SIZE as i32 - 1 + SEA_STACK_RADIUS).div_euclid(SEA_STACK_CELL);

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                let h = hash_tree_cell(cx, cz, seed ^ 0x57AC_4EEF);
                let jx = 4 + ((h & 31) as i32 % (SEA_STACK_CELL - 8));
                let jz = 4 + (((h >> 5) & 31) as i32 % (SEA_STACK_CELL - 8));
                let rx = cx * SEA_STACK_CELL + jx;
                let rz = cz * SEA_STACK_CELL + jz;

                let col = column_at(rx, rz);
                let ry = col.terrain_height;

                if chunk_min_y > ry + 16 || chunk_max_y < ry - 3 {
                    continue;
                }
                if col.is_river
                    || col.is_lake
                    || !matches!(
                        col.biome,
                        BiomeType::CoralReefs
                            | BiomeType::WarmOcean
                            | BiomeType::ColdOcean
                            | BiomeType::SandyBeach
                            | BiomeType::GravelBeach
                    )
                {
                    continue;
                }

                // Spawn strictly in coastal water (1..=10 blocks deep) so dry beaches stay clean
                let Some(water_level) = col.water_level else {
                    continue;
                };
                let water_depth = water_level - ry;
                if !(1..=10).contains(&water_depth) {
                    continue;
                }

                let macro_patch = crate::core::noise::gradient_noise_2d(
                    rx as f32 * 0.018,
                    rz as f32 * 0.018,
                    seed.wrapping_add(0x57AC_0099),
                );
                if macro_patch < -0.18 {
                    continue;
                }
                if hash_f32(hash_tree_cell(cx, cz, seed ^ 0x57AC_BB21)) >= 0.62 {
                    continue;
                }

                // Verify shoreline proximity (dry land nearby)
                let near_land = [
                    (14, 0),
                    (-14, 0),
                    (0, 14),
                    (0, -14),
                    (24, 0),
                    (-24, 0),
                    (0, 24),
                    (0, -24),
                ]
                .iter()
                .any(|&(dx, dz)| {
                    let p = column_at(rx + dx, rz + dz);
                    p.water_level.is_none_or(|pwl| p.terrain_height >= pwl)
                });
                if !near_land {
                    continue;
                }

                let angle = hash_f32(h.rotate_right(11)) * std::f32::consts::TAU;
                let lean_mag = 0.12 + hash_f32(h.rotate_right(17)) * 0.18;
                let lean_x = angle.cos() * lean_mag;
                let lean_z = angle.sin() * lean_mag;

                let above_water = 4 + ((h >> 10) % 6) as i32;
                let main_height = (water_depth + above_water).clamp(5, 14);
                let main_radius = 1.85 + hash_f32(h.rotate_right(13)) * 1.1;

                if let Some(prefab) = prefab_reg.pick_variant("marine", "reef_spire", h) {
                    let rot_steps = ((h >> 14) & 3) as u8;
                    if crate::generation::prefabs::stamp_prefab_into_chunk(
                        writer.voxels,
                        writer.chunk_shapes,
                        writer.origin,
                        prefab,
                        IVec3::new(rx, ry + 1, rz),
                        rot_steps,
                        &crate::generation::prefabs::PaletteSwap::none(),
                        |wx, wz| column_at(wx, wz).terrain_height,
                    ) {
                        writer.wrote_any = true;
                    }
                    continue;
                }

                stamp_reefstone_spire(
                    &mut writer,
                    rx,
                    ry,
                    rz,
                    main_height,
                    main_radius,
                    lean_x,
                    lean_z,
                    angle,
                    h,
                    &column_at,
                );

                // 70% chance of 1..=2 smaller satellite spikes in the water nearby
                if ((h >> 14) % 100) < 70 {
                    let sat_count = if ((h >> 16) & 1) == 0 { 2 } else { 1 };
                    for s in 0..sat_count {
                        let sh = hash_tree_cell(rx + s * 17, rz - s * 13, h ^ 0x9911);
                        let sat_angle = angle
                            + std::f32::consts::FRAC_PI_2
                            + (s as f32) * 2.4
                            + hash_f32(sh) * 0.8;
                        let sat_dist = 3.2 + hash_f32(sh.rotate_right(7)) * 2.4;
                        let sx = rx + (sat_angle.cos() * sat_dist).round() as i32;
                        let sz = rz + (sat_angle.sin() * sat_dist).round() as i32;
                        let scol = column_at(sx, sz);
                        let sry = scol.terrain_height;
                        if scol.water_level.is_some_and(|wl| sry < wl) && (sry - ry).abs() <= 4 {
                            let sat_h =
                                (3 + ((sh >> 8) % 5) as i32 + (water_level - sry).max(0) / 2)
                                    .clamp(3, 8);
                            let sat_r = 1.15 + hash_f32(sh.rotate_right(15)) * 0.65;
                            stamp_reefstone_spire(
                                &mut writer,
                                sx,
                                sry,
                                sz,
                                sat_h,
                                sat_r,
                                lean_x * 1.1,
                                lean_z * 1.1,
                                angle,
                                sh,
                                &column_at,
                            );
                        }
                    }
                }
            }
        }
    }

    // --- 5b. Termite / Ant Hill Mounds (Rainforest, Savanna, BambooGrove) ---
    {
        const ANTHILL_CELL: i32 = 24;
        const ANTHILL_RADIUS: i32 = 3;

        let min_cx = (chunk_origin.x - ANTHILL_RADIUS).div_euclid(ANTHILL_CELL);
        let max_cx =
            (chunk_origin.x + CHUNK_SIZE as i32 - 1 + ANTHILL_RADIUS).div_euclid(ANTHILL_CELL);
        let min_cz = (chunk_origin.z - ANTHILL_RADIUS).div_euclid(ANTHILL_CELL);
        let max_cz =
            (chunk_origin.z + CHUNK_SIZE as i32 - 1 + ANTHILL_RADIUS).div_euclid(ANTHILL_CELL);

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                let h = hash_tree_cell(cx, cz, seed ^ 0xA971_1105);
                let chance = match column_at(
                    cx * ANTHILL_CELL + ANTHILL_CELL / 2,
                    cz * ANTHILL_CELL + ANTHILL_CELL / 2,
                )
                .biome
                {
                    BiomeType::Savanna => 0.50,
                    BiomeType::Rainforest | BiomeType::BambooGrove => 0.24,
                    _ => 0.0,
                };
                if chance <= 0.0 || hash_f32(h) >= chance {
                    continue;
                }
                let jx = 4 + ((h & 31) as i32 % (ANTHILL_CELL - 8));
                let jz = 4 + (((h >> 5) & 31) as i32 % (ANTHILL_CELL - 8));
                let rx = cx * ANTHILL_CELL + jx;
                let rz = cz * ANTHILL_CELL + jz;
                let col = column_at(rx, rz);
                let ry = col.terrain_height;

                if chunk_min_y > ry + 4 || chunk_max_y < ry - 2 {
                    continue;
                }
                if !matches!(
                    col.biome,
                    BiomeType::Savanna | BiomeType::Rainforest | BiomeType::BambooGrove
                ) || col.is_beach
                    || col.is_cliff
                    || col.is_river
                    || col.surface_shape != BlockShape::Full
                    || col.water_level.is_some_and(|wl| ry <= wl)
                {
                    continue;
                }
                let Some(ground) = ground_at(rx, ry, rz, col) else {
                    continue;
                };
                if !ground.is_grass_soil() && !ground.is_fertile_soil() && !ground.is_sandy_soil() {
                    continue;
                }

                // Organic boulder-style stepped AntHill mound topped with AntHillOpen vents
                let mound_r = 1.6 + hash_f32(h.rotate_right(9)) * 0.85;
                let mound_h = 2 + ((h >> 12) % 2) as i32;
                let ir = mound_r.ceil() as i32;
                for dz in -ir..=ir {
                    for dx in -ir..=ir {
                        let d = ((dx * dx + dz * dz) as f32).sqrt();
                        if d > mound_r + 0.25 {
                            continue;
                        }
                        let wx = rx + dx;
                        let wz = rz + dz;
                        let scol = column_at(wx, wz);
                        if (scol.terrain_height - ry).abs() > 2
                            || scol.water_level.is_some_and(|wl| scol.terrain_height <= wl)
                        {
                            continue;
                        }
                        let jitter = hash_f32(hash_tree_cell(wx, wz, h ^ 0x17A9)) * 0.35;
                        let frac = ((mound_r - d + jitter) / mound_r).clamp(0.0, 1.0);
                        let col_top = ry + (frac * mound_h as f32).round() as i32;
                        writer.replace_ground(wx, scol.terrain_height, wz, Voxel::AntHill);
                        for y in (scol.terrain_height + 1)..=col_top {
                            let is_top = y == col_top;
                            let vox = if is_top
                                && ((dx == 0 && dz == 0) || (h >> 18).is_multiple_of(5))
                            {
                                Voxel::AntHillOpen
                            } else {
                                Voxel::AntHill
                            };
                            writer.set_rock_shaped(wx, y, wz, vox, BlockShape::Full, 0);
                        }
                    }
                }
            }
        }
    }

    // --- 5c. Misty Woods Gabbro Monolith Pillars & Obsidian Spike Outcrops ---
    {
        const MONO_CELL: i32 = 24;
        const MONO_RADIUS: i32 = 3;

        let min_cx = (chunk_origin.x - MONO_RADIUS).div_euclid(MONO_CELL);
        let max_cx = (chunk_origin.x + CHUNK_SIZE as i32 - 1 + MONO_RADIUS).div_euclid(MONO_CELL);
        let min_cz = (chunk_origin.z - MONO_RADIUS).div_euclid(MONO_CELL);
        let max_cz = (chunk_origin.z + CHUNK_SIZE as i32 - 1 + MONO_RADIUS).div_euclid(MONO_CELL);

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                let h = hash_tree_cell(cx, cz, seed ^ 0x0B51_D1A9);
                if hash_f32(h) >= 0.34 {
                    continue;
                }
                let jx = 4 + ((h & 31) as i32 % (MONO_CELL - 8));
                let jz = 4 + (((h >> 5) & 31) as i32 % (MONO_CELL - 8));
                let rx = cx * MONO_CELL + jx;
                let rz = cz * MONO_CELL + jz;
                let col = column_at(rx, rz);
                let ry = col.terrain_height;

                if chunk_min_y > ry + 6 || chunk_max_y < ry - 2 {
                    continue;
                }
                if col.biome != BiomeType::MistyWoods
                    || col.is_beach
                    || col.is_cliff
                    || col.is_river
                    || col.surface_shape != BlockShape::Full
                    || col.water_level.is_some_and(|wl| ry <= wl)
                {
                    continue;
                }

                // Alternate between ruined Gabbro/MossyCobbledGabbro pillar clusters & Obsidian spike vents
                if ((h >> 12) % 5) < 2 {
                    let main_h = 3 + ((h >> 14) % 3) as i32;
                    for dy in 1..=main_h {
                        let stone = if (h >> (18 + dy)).is_multiple_of(3) {
                            Voxel::CobbledGabbro
                        } else {
                            Voxel::Gabbro
                        };
                        writer.set_rock_shaped(rx, ry + dy, rz, stone, BlockShape::Full, 0);
                    }
                    // Neighboring broken basalt/gabbro buttresses + MossCarpet top
                    for (i, &(dx, dz, orient)) in [(-1, 0, 0u8), (1, 0, 1), (0, -1, 2), (0, 1, 3)]
                        .iter()
                        .enumerate()
                    {
                        if (h >> (21 + i)).is_multiple_of(2) {
                            let sx = rx + dx;
                            let sz = rz + dz;
                            let scol = column_at(sx, sz);
                            if (scol.terrain_height - ry).abs() <= 1
                                && scol.water_level.is_none_or(|wl| scol.terrain_height > wl)
                            {
                                let sy = scol.terrain_height + 1;
                                let rock = Voxel::CobbledGabbro;
                                writer.set_rock_shaped(sx, sy, sz, rock, BlockShape::Stair, orient);
                            }
                        }
                    }
                } else {
                    // Obsidian bedrock nodule + protruding jagged ObsidianSpike crystal cluster
                    for dz in -1i32..=1 {
                        for dx in -1i32..=1 {
                            if dx.abs() + dz.abs() > 1 && !(dx == 1 && dz == 1) {
                                continue;
                            }
                            let wx = rx + dx;
                            let wz = rz + dz;
                            let scol = column_at(wx, wz);
                            if (scol.terrain_height - ry).abs() > 1
                                || scol.water_level.is_some_and(|wl| scol.terrain_height <= wl)
                            {
                                continue;
                            }
                            let base_y = scol.terrain_height;
                            writer.replace_ground(wx, base_y, wz, Voxel::Obsidian);
                            let is_center = dx == 0 && dz == 0;
                            let col_roll = hash_tree_cell(wx * 3, wz * 7, h ^ 0x0B5D);
                            let (ped_h, spike_h) = if is_center {
                                (1 + ((h >> 14) % 2) as i32, 3 + ((h >> 16) % 2) as i32)
                            } else if (col_roll % 10) < 6 {
                                (
                                    ((col_roll >> 4) & 1) as i32,
                                    1 + ((col_roll >> 6) % 3) as i32,
                                )
                            } else {
                                (0, 0)
                            };
                            if spike_h > 0 {
                                for y in 1..=ped_h {
                                    writer.set_rock_shaped(
                                        wx,
                                        base_y + y,
                                        wz,
                                        Voxel::Obsidian,
                                        BlockShape::Full,
                                        0,
                                    );
                                }
                                for s in 1..=spike_h {
                                    writer.set_rock_shaped(
                                        wx,
                                        base_y + ped_h + s,
                                        wz,
                                        Voxel::Obsidian,
                                        BlockShape::Column,
                                        0,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // --- 6. Fallen Forest Logs (1x1, Medium Slab-Flanked & Rare Giant 2x2), Stumps & Top Mushrooms ---
    {
        const FALLEN_CELL: i32 = 16;
        const FALLEN_RADIUS: i32 = 6;

        let min_cx = (chunk_origin.x - FALLEN_RADIUS).div_euclid(FALLEN_CELL);
        let max_cx =
            (chunk_origin.x + CHUNK_SIZE as i32 - 1 + FALLEN_RADIUS).div_euclid(FALLEN_CELL);
        let min_cz = (chunk_origin.z - FALLEN_RADIUS).div_euclid(FALLEN_CELL);
        let max_cz =
            (chunk_origin.z + CHUNK_SIZE as i32 - 1 + FALLEN_RADIUS).div_euclid(FALLEN_CELL);

        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                let h = hash_tree_cell(cx, cz, seed ^ 0xFA11_E910);
                let jx = 3 + ((h & 15) as i32 % (FALLEN_CELL - 6));
                let jz = 3 + (((h >> 4) & 15) as i32 % (FALLEN_CELL - 6));
                let rx = cx * FALLEN_CELL + jx;
                let rz = cz * FALLEN_CELL + jz;

                let col = column_at(rx, rz);
                let ry = col.terrain_height;

                if chunk_min_y > ry + 4 || chunk_max_y < ry - 1 {
                    continue;
                }
                if col.is_beach
                    || col.is_cliff
                    || col.is_river
                    || col.surface_shape != BlockShape::Full
                    || col.water_level.is_some_and(|wl| ry <= wl)
                {
                    continue;
                }

                let Some((chance, log)) = select_fallen_log_for_biome(col.biome, h) else {
                    continue;
                };
                if hash_f32(hash_tree_cell(cx, cz, seed ^ 0xFA11_7723)) >= chance {
                    continue;
                }
                let Some(ground) = ground_at(rx, ry, rz, col) else {
                    continue;
                };
                if !ground.is_grass_soil() && !ground.is_fertile_soil() {
                    continue;
                }

                if let Some(prefab) = prefab_reg.pick_variant("fallen_log", "generic", h) {
                    let bark = bark_for_log(log);
                    let branch = branch_for_log(log);
                    let swap = crate::generation::prefabs::PaletteSwap::for_wood(
                        log,
                        bark,
                        branch,
                        Voxel::OakLeaves,
                    );
                    let rot_steps = ((h >> 14) & 3) as u8;
                    if crate::generation::prefabs::stamp_prefab_into_chunk(
                        writer.voxels,
                        writer.chunk_shapes,
                        writer.origin,
                        prefab,
                        IVec3::new(rx, ry + 1, rz),
                        rot_steps,
                        &swap,
                        |wx, wz| column_at(wx, wz).terrain_height,
                    ) {
                        writer.wrote_any = true;
                    }
                    continue;
                }

                let bark = bark_for_log(log);
                let along_x = ((h >> 8) & 1) == 0;
                let (dx, dz, px, pz, axis_orient): (i32, i32, i32, i32, u8) = if along_x {
                    (1, 0, 0, 1, 1)
                } else {
                    (0, 1, 1, 0, 2)
                };
                let size_roll = (h >> 19) % 10;
                let allow_giant = matches!(
                    col.biome,
                    BiomeType::Rainforest
                        | BiomeType::MistyWoods
                        | BiomeType::VerdantWoods
                        | BiomeType::Taiga
                );
                let log_size = if allow_giant && size_roll == 9 {
                    2 // Rare 2x2 Giant Fallen Log
                } else {
                    0 // Classic 1x1 Fallen Log
                };
                let log_len = if log_size == 2 {
                    4 + ((h >> 9) % 2) as i32
                } else {
                    3 + ((h >> 9) % 3) as i32
                };

                // Verify flat, dry, full-block ground under every segment so the fallen log never floats
                let mut valid_span = true;
                for i in 0..log_len {
                    let check_w = if log_size == 2 { 1 } else { 0 };
                    for s in 0..=check_w {
                        let sx = rx + dx * i + px * s;
                        let sz = rz + dz * i + pz * s;
                        let scol = column_at(sx, sz);
                        if scol.terrain_height != ry
                            || scol.surface_shape != BlockShape::Full
                            || scol.water_level.is_some_and(|wl| scol.terrain_height <= wl)
                        {
                            valid_span = false;
                            break;
                        }
                    }
                    if !valid_span {
                        break;
                    }
                }
                if !valid_span {
                    continue;
                }

                // Optional upright stump separated by 1 air gap (~50% chance)
                if ((h >> 11) & 1) == 0 {
                    let stx = rx - dx * 2;
                    let stz = rz - dz * 2;
                    let stcol = column_at(stx, stz);
                    if stcol.terrain_height == ry
                        && stcol.surface_shape == BlockShape::Full
                        && stcol.water_level.is_none_or(|wl| stcol.terrain_height > wl)
                    {
                        writer.set_leaf(stx, ry + 1, stz, log);
                        if log_size == 2 {
                            writer.set_leaf(stx + px, ry + 1, stz + pz, log);
                        }
                    }
                }

                if log_size == 2 {
                    // Giant 2x2 Fallen Log (2 blocks wide x 2 blocks tall)
                    for i in 0..log_len {
                        let bx = rx + dx * i;
                        let bz = rz + dz * i;
                        writer.set_leaf_shaped(bx, ry + 1, bz, bark, BlockShape::Full, axis_orient);
                        writer.set_leaf_shaped(
                            bx + px,
                            ry + 1,
                            bz + pz,
                            bark,
                            BlockShape::Full,
                            axis_orient,
                        );
                        writer.set_leaf_shaped(bx, ry + 2, bz, log, BlockShape::Full, axis_orient);
                        writer.set_leaf_shaped(
                            bx + px,
                            ry + 2,
                            bz + pz,
                            log,
                            BlockShape::Full,
                            axis_orient,
                        );

                        let mh = hash_tree_cell(bx * 7, bz * 11, h ^ 0x3058);
                        let mroll = hash_f32(mh);
                        let top_off = ((mh >> 5) & 1) as i32;
                        if mroll < 0.28 {
                            let mushroom = if (mh >> 8).is_multiple_of(2) {
                                Voxel::MushroomAmanita
                            } else {
                                Voxel::MushroomPorcini
                            };
                            writer.set_shaped(
                                bx + px * top_off,
                                ry + 3,
                                bz + pz * top_off,
                                mushroom,
                                BlockShape::Mushroom,
                                0,
                            );
                        } else if mroll < 0.65 {
                            writer.set_shaped(
                                bx + px * top_off,
                                ry + 3,
                                bz + pz * top_off,
                                Voxel::MossCarpet,
                                BlockShape::Carpet,
                                0,
                            );
                        }
                    }
                } else {
                    // Classic 1x1 Fallen Log
                    for i in 0..log_len {
                        let sx = rx + dx * i;
                        let sz = rz + dz * i;
                        writer.set_leaf_shaped(sx, ry + 1, sz, log, BlockShape::Full, axis_orient);

                        // Mushrooms or Moss Carpet sprouting along log tops
                        let top_y = ry + 2;
                        let mh = hash_tree_cell(sx * 7, sz * 11, h ^ 0x3058);
                        let mroll = hash_f32(mh);
                        if mroll < 0.24 {
                            let mushroom = if (mh >> 8).is_multiple_of(2) {
                                Voxel::MushroomAmanita
                            } else {
                                Voxel::MushroomPorcini
                            };
                            writer.set_shaped(sx, top_y, sz, mushroom, BlockShape::Mushroom, 0);
                        } else if mroll < 0.54 {
                            writer.set_shaped(
                                sx,
                                top_y,
                                sz,
                                Voxel::MossCarpet,
                                BlockShape::Carpet,
                                0,
                            );
                        }

                        // Occasional Forest Moss patch right next to the fallen log
                        if (mh >> 12).is_multiple_of(3) {
                            let side_sign = if ((mh >> 14) & 1) == 0 { 1 } else { -1 };
                            let mx = sx + px * side_sign;
                            let mz = sz + pz * side_sign;
                            let mcol = column_at(mx, mz);
                            if (mcol.terrain_height - ry).abs() <= 1 {
                                writer.replace_ground(
                                    mx,
                                    mcol.terrain_height,
                                    mz,
                                    Voxel::Moss,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    writer.wrote_any
}

/// Selects fallen log chance and biome-appropriate log species for forested biomes.
pub(super) fn select_fallen_log_for_biome(biome: BiomeType, h: u32) -> Option<(f32, Voxel)> {
    let (chance, log) = match biome {
        BiomeType::VerdantWoods | BiomeType::AutumnForest => {
            let l = match (h >> 14) % 4 {
                0 => Voxel::OakLog,
                1 => Voxel::BirchLog,
                2 => Voxel::PineLog,
                _ => Voxel::MapleLog,
            };
            (0.30, l)
        }
        BiomeType::MistyWoods => (0.36, Voxel::YewLog),
        BiomeType::Taiga => (0.28, Voxel::PineLog),
        BiomeType::Grasslands | BiomeType::FlowerMeadow => {
            let l = if ((h >> 14) & 1) == 0 {
                Voxel::OakLog
            } else {
                Voxel::BirchLog
            };
            (0.22, l)
        }
        BiomeType::SakuraGrove => (0.24, Voxel::CherryLog),
        BiomeType::Rainforest | BiomeType::BambooGrove => (0.32, Voxel::MahoganyLog),
        BiomeType::MangroveSwamp => (0.30, Voxel::MangroveLog),
        BiomeType::WillowMarsh | BiomeType::Mudflats => (0.34, Voxel::WillowLog),
        _ => return None,
    };
    Some((chance, log))
}

/// Stamps a column-solid, tapered, leaning Reefstone sea stack sculpted with stairs and slabs.
/// Every column runs continuously down into the seabed so zero voxels can ever float.
#[allow(clippy::too_many_arguments)]
pub(super) fn stamp_reefstone_spire<F>(
    w: &mut ChunkWriter,
    rx: i32,
    ry: i32,
    rz: i32,
    height: i32,
    base_radius: f32,
    lean_x: f32,
    lean_z: f32,
    fin_angle: f32,
    h: u32,
    column_at: &F,
) where
    F: Fn(i32, i32) -> TerrainColumn,
{
    let cos_a = fin_angle.cos();
    let sin_a = fin_angle.sin();
    let reach =
        (base_radius * 1.45 + height as f32 * (lean_x.abs().max(lean_z.abs()))).ceil() as i32 + 1;

    for dz in -reach..=reach {
        for dx in -reach..=reach {
            let wx = rx + dx;
            let wz = rz + dz;
            let col_jitter = (hash_f32(hash_tree_cell(wx * 3, wz * 5, h ^ 0x77AA)) - 0.5) * 0.28;

            // Find the highest continuous layer `top_dy` this column reaches inside the tapered spire
            let mut top_dy: i32 = -1;
            let mut top_ellip: f32 = 2.0;
            for dy in 0..=height {
                let t = (dy as f32) / (height.max(1) as f32);
                let radius = (base_radius * (1.0 - t).powf(0.80)).max(0.45);
                let cx = rx as f32 + lean_x * (dy as f32);
                let cz = rz as f32 + lean_z * (dy as f32);
                let dxf = wx as f32 - cx;
                let dzf = wz as f32 - cz;

                let along = dxf * cos_a + dzf * sin_a;
                let across = -dxf * sin_a + dzf * cos_a;
                let ellip = (along / (radius * 1.30)).powi(2) + (across / (radius * 0.78)).powi(2);

                if ellip <= 1.0 + col_jitter {
                    top_dy = dy;
                    top_ellip = ellip;
                }
            }

            if top_dy < 0 {
                continue;
            }

            let col = column_at(wx, wz);
            let col_base_y = (col.terrain_height - 1).min(ry - 1);
            let col_top_y = ry + top_dy;

            // Fill solid Reefstone from below the seabed up to col_top_y - 1 (zero floating blocks!)
            for wy in col_base_y..col_top_y {
                if wy <= col.terrain_height {
                    w.replace_ground(wx, wy, wz, Voxel::Reefstone);
                }
                w.set_rock(wx, wy, wz, Voxel::Reefstone);
            }

            // Sculpt the top block of this column with a Slab or inward-facing Stair for jagged sea-stack flanks
            let cx_top = rx as f32 + lean_x * (top_dy as f32);
            let cz_top = rz as f32 + lean_z * (top_dy as f32);
            let to_cx = cx_top - wx as f32;
            let to_cz = cz_top - wz as f32;
            let stair_orient: u8 = if to_cx.abs() >= to_cz.abs() {
                if to_cx >= 0.0 { 0 } else { 1 }
            } else if to_cz >= 0.0 {
                2
            } else {
                3
            };

            if top_dy < height && top_ellip > 0.58 {
                if top_ellip > 0.82 {
                    w.set_rock_shaped(wx, col_top_y, wz, Voxel::Reefstone, BlockShape::Slab, 0);
                } else {
                    w.set_rock_shaped(
                        wx,
                        col_top_y,
                        wz,
                        Voxel::Reefstone,
                        BlockShape::Stair,
                        stair_orient,
                    );
                }
            } else {
                w.set_rock(wx, col_top_y, wz, Voxel::Reefstone);
            }
        }
    }

    // Guarantee a sharp pinnacle tip at the exact top of the lean axis
    let tip_x = (rx as f32 + lean_x * height as f32).round() as i32;
    let tip_z = (rz as f32 + lean_z * height as f32).round() as i32;
    let tip_col = column_at(tip_x, tip_z);
    for wy in (tip_col.terrain_height - 1)..=(ry + height) {
        if wy <= tip_col.terrain_height {
            w.replace_ground(tip_x, wy, tip_z, Voxel::Reefstone);
        }
        w.set_rock(tip_x, wy, tip_z, Voxel::Reefstone);
    }
    if ((h >> 19) & 1) == 0 {
        w.set_rock_shaped(
            tip_x,
            ry + height + 1,
            tip_z,
            Voxel::Reefstone,
            BlockShape::Slab,
            0,
        );
    }
}
