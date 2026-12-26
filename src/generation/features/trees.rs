use bevy::prelude::IVec3;

use super::{canopy_extras::*, mushrooms::*, *};
use crate::{
    generation::{biome::BiomeType, generator::TerrainColumn},
    world::{BlockShape, CHUNK_SIZE, Voxel},
};

/// Stamps natural all-bark buttress roots around the base of a mature trunk using Stairs & Slabs.
pub(super) fn stamp_buttress_roots(
    w: &mut ChunkWriter,
    rx: i32,
    ry: i32,
    rz: i32,
    bark: Voxel,
    h: u32,
) {
    const ROOTS: [(i32, i32, u8); 4] = [(-1, 0, 0), (1, 0, 1), (0, -1, 2), (0, 1, 3)];
    for (i, &(dx, dz, orient)) in ROOTS.iter().enumerate() {
        let r = (h >> (6 + i * 2)) & 3;
        if r == 0 || r == 1 {
            w.set_log_shaped(rx + dx, ry, rz + dz, bark, BlockShape::Stair, orient);
        } else if r == 2 {
            w.set_log_shaped(rx + dx, ry, rz + dz, bark, BlockShape::Slab, 0);
        }
    }
}

/// Stamps a horizontal centered-column branch extending `len` blocks along `(dx, dz)` using all-bark wood.
/// Orientation 5 = Centered Horizontal (East-West / X), 6 = Centered Horizontal (North-South / Z).
pub(super) fn stamp_horizontal_branch(
    w: &mut ChunkWriter,
    sx: i32,
    sy: i32,
    sz: i32,
    dx: i32,
    dz: i32,
    len: i32,
    bark: Voxel,
) {
    let orient = if dx != 0 { 5 } else { 6 };
    for step in 1..=len {
        w.set_log_shaped(
            sx + dx * step,
            sy,
            sz + dz * step,
            bark,
            BlockShape::Column,
            orient,
        );
    }
}

/// Stamps an organic, non-blocky ellipsoidal leaf cloud with deterministic edge feathering.
pub(super) fn stamp_leaf_cloud(
    w: &mut ChunkWriter,
    cx: i32,
    cy: i32,
    cz: i32,
    rx_f: f32,
    ry_f: f32,
    rz_f: f32,
    leaves: Voxel,
    h: u32,
) {
    let min_x = -(rx_f.ceil() as i32);
    let max_x = rx_f.ceil() as i32;
    let min_y = -(ry_f.ceil() as i32);
    let max_y = ry_f.ceil() as i32;
    let min_z = -(rz_f.ceil() as i32);
    let max_z = rz_f.ceil() as i32;

    for dy in min_y..=max_y {
        let ny = dy as f32 / ry_f;
        for dz in min_z..=max_z {
            let nz = dz as f32 / rz_f;
            for dx in min_x..=max_x {
                let nx = dx as f32 / rx_f;
                let dist_sq = nx * nx + ny * ny + nz * nz;
                if dist_sq > 1.05 {
                    continue;
                }
                if dist_sq > 0.72 {
                    let cell_h = hash_tree_cell(cx + dx * 3 + dy * 7, cz + dz * 5 - dy * 11, h);
                    let keep_prob = 1.0 - (dist_sq - 0.72) / 0.36;
                    if hash_f32(cell_h) > keep_prob {
                        continue;
                    }
                }
                // Keep the dense interior 100% Full blocks for greedy meshing, and sculpt
                // the outer silhouette primarily with inward-facing Stairs (+ subtle Slab tips).
                if dist_sq > 0.56 {
                    let cell_h = hash_tree_cell(cx + dx * 3 + dy * 7, cz + dz * 5 - dy * 11, h);
                    let inward_orient: u8 = if dx.abs() >= dz.abs() {
                        if dx < 0 { 0 } else { 1 }
                    } else if dz < 0 {
                        2
                    } else {
                        3
                    };
                    if dy > 0 && ny > 0.25 {
                        if (dx == 0 && dz == 0 && dist_sq > 0.74) || dist_sq > 0.95 {
                            w.set_leaf_shaped(
                                cx + dx,
                                cy + dy,
                                cz + dz,
                                leaves,
                                BlockShape::Slab,
                                0,
                            );
                        } else if !(cell_h >> 6).is_multiple_of(5) {
                            w.set_leaf_shaped(
                                cx + dx,
                                cy + dy,
                                cz + dz,
                                leaves,
                                BlockShape::Stair,
                                inward_orient,
                            );
                        } else {
                            w.set_leaf(cx + dx, cy + dy, cz + dz, leaves);
                        }
                        continue;
                    } else if dy < 0 && ny < -0.22 {
                        if (dx == 0 && dz == 0 && dist_sq > 0.74) || dist_sq > 0.95 {
                            w.set_leaf_shaped(
                                cx + dx,
                                cy + dy,
                                cz + dz,
                                leaves,
                                BlockShape::Slab,
                                1,
                            );
                        } else if !(cell_h >> 6).is_multiple_of(5) {
                            w.set_leaf_shaped(
                                cx + dx,
                                cy + dy,
                                cz + dz,
                                leaves,
                                BlockShape::Stair,
                                inward_orient + 4,
                            );
                        } else {
                            w.set_leaf(cx + dx, cy + dy, cz + dz, leaves);
                        }
                        continue;
                    } else if dist_sq > 0.76 && !(cell_h >> 8).is_multiple_of(3) {
                        let stair_orient = if ny >= 0.0 {
                            inward_orient
                        } else {
                            inward_orient + 4
                        };
                        w.set_leaf_shaped(
                            cx + dx,
                            cy + dy,
                            cz + dz,
                            leaves,
                            BlockShape::Stair,
                            stair_orient,
                        );
                        continue;
                    }
                }
                w.set_leaf(cx + dx, cy + dy, cz + dz, leaves);
            }
        }
    }
}

/// Populates procedural multi-chunk trees and arboreal crops (cocoa pods & hanging coconuts)
/// into the given chunk. Returns `true` if any tree voxel was written inside this chunk.
pub fn populate_chunk_trees<F, G>(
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
    const CELL_SIZE: i32 = 7;
    const MAX_CANOPY_RADIUS: i32 = 11;
    let prefab_reg = crate::generation::prefabs::get_prefab_registry();

    let min_cell_x = (chunk_origin.x - MAX_CANOPY_RADIUS).div_euclid(CELL_SIZE);
    let max_cell_x =
        (chunk_origin.x + CHUNK_SIZE as i32 - 1 + MAX_CANOPY_RADIUS).div_euclid(CELL_SIZE);
    let min_cell_z = (chunk_origin.z - MAX_CANOPY_RADIUS).div_euclid(CELL_SIZE);
    let max_cell_z =
        (chunk_origin.z + CHUNK_SIZE as i32 - 1 + MAX_CANOPY_RADIUS).div_euclid(CELL_SIZE);

    let chunk_min_y = chunk_origin.y;
    let chunk_max_y = chunk_origin.y + CHUNK_SIZE as i32 - 1;

    let mut writer = ChunkWriter {
        voxels,
        chunk_shapes,
        origin: chunk_origin,
        wrote_any: false,
    };

    // Vertical culling with generous clearance for tall 2x2 Yews & Pines (and 2-block root depth)
    for cell_z in min_cell_z..=max_cell_z {
        for cell_x in min_cell_x..=max_cell_x {
            let h = hash_tree_cell(cell_x, cell_z, seed ^ 0x77EE_1234);
            let jx = 1 + ((h & 15) as i32 % (CELL_SIZE - 2));
            let jz = 1 + (((h >> 4) & 15) as i32 % (CELL_SIZE - 2));
            let root_x = cell_x * CELL_SIZE + jx;
            let root_z = cell_z * CELL_SIZE + jz;

            let col = column_at(root_x, root_z);
            let root_y = col.terrain_height;

            if chunk_min_y > root_y + 28 || chunk_max_y < root_y - 3 {
                continue;
            }

            let in_swamp_water = matches!(
                col.biome,
                BiomeType::WillowMarsh | BiomeType::MangroveSwamp | BiomeType::Mudflats
            );
            let max_water_depth = if col.biome == BiomeType::Mudflats {
                1
            } else {
                3
            };
            let water_depth = col.water_level.map(|wl| (wl - root_y).max(0)).unwrap_or(0);
            let blocked_by_water = match col.water_level {
                Some(wl) if root_y <= wl => !(in_swamp_water && water_depth <= max_water_depth),
                _ => false,
            };

            if col.is_cliff
                || col.is_river
                || col.surface_shape != BlockShape::Full
                || blocked_by_water
            {
                continue;
            }

            // Reject hollow cave entrances & non-solid ground so trees never float
            let Some(ground) = ground_at(root_x, root_y, root_z, col) else {
                continue;
            };

            let Some((chance, archetype)) = select_tree_for_column(col, ground, h) else {
                continue;
            };

            if hash_f32(hash_tree_cell(cell_x, cell_z, seed ^ 0x99AB_CDEF)) >= chance {
                continue;
            }
            // Keep central spawn plains island open & uncluttered (~1/3 tree density)
            if root_x * root_x + root_z * root_z < 90 * 90
                && col.biome == BiomeType::Grasslands
                && !(h >> 22).is_multiple_of(3)
            {
                continue;
            }

            let root_bark = archetype_bark(archetype);
            stamp_anchored_root_collar(&mut writer, root_x, root_y, root_z, root_bark, ground, h);

            let (p_cat, p_fam, p_swap) = tree_archetype_prefab_key(archetype);
            let stamped_prefab = if let Some(prefab) = prefab_reg.pick_variant(p_cat, p_fam, h) {
                let rot_steps = match prefab.rotation {
                    crate::generation::prefabs::PrefabRotation::None => 0,
                    _ => ((h >> 14) & 3) as u8,
                };
                if crate::generation::prefabs::stamp_prefab_into_chunk(
                    writer.voxels,
                    writer.chunk_shapes,
                    writer.origin,
                    prefab,
                    IVec3::new(root_x, root_y + 1, root_z),
                    rot_steps,
                    &p_swap,
                    |wx, wz| column_at(wx, wz).terrain_height,
                ) {
                    writer.wrote_any = true;
                }
                true
            } else {
                false
            };

            if !stamped_prefab {
                stamp_tree(
                    &mut writer,
                    root_x,
                    root_y + 1,
                    root_z,
                    archetype,
                    water_depth,
                    h,
                );
            }

            if matches!(
                archetype,
                TreeArchetype::Oak
                    | TreeArchetype::Birch
                    | TreeArchetype::Maple(_)
                    | TreeArchetype::Willow
                    | TreeArchetype::Mahogany
                    | TreeArchetype::Yew
            ) {
                stamp_under_canopy_leaf_litter(
                    &mut writer,
                    root_x,
                    root_z,
                    seed,
                    &column_at,
                    &ground_at,
                );
            } else if matches!(archetype, TreeArchetype::Palm) {
                stamp_under_palm_beach_grass(
                    &mut writer,
                    root_x,
                    root_z,
                    seed,
                    &column_at,
                    &ground_at,
                );
            } else if let TreeArchetype::GiantMushroom(cap_voxel) = archetype {
                stamp_under_giant_mushroom(
                    &mut writer,
                    root_x,
                    root_z,
                    cap_voxel,
                    seed,
                    &column_at,
                    &ground_at,
                );
            }
        }
    }

    writer.wrote_any
}

/// Stamps a medium-thickness trunk with a flared cross (`+` / X) root base:
/// cardinal full-bark root blocks (1..=2 tall) + outer stair/slab root toes transitioning
/// through inward-facing stairs into the 4 hugging vertical slabs around the trunk core.
#[allow(clippy::too_many_arguments)]
pub(super) fn stamp_medium_slab_trunk(
    w: &mut ChunkWriter,
    rx: i32,
    ry: i32,
    rz: i32,
    height: i32,
    log: Voxel,
    bark: Voxel,
    h: u32,
) {
    // Anchor cardinal and outer root toe foundations so slopes never leave floating pieces
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        w.replace_ground(rx + dx, ry - 1, rz + dz, bark);
        w.replace_ground(rx + dx * 2, ry - 1, rz + dz * 2, bark);
    }
    for dy in 0..height {
        w.set_log(rx, ry + dy, rz, log);
    }

    // Orientations hugging center trunk:
    // (+1, 0) -> Slab 4 (west half x: 0.0..0.5), inward Stair 1
    // (-1, 0) -> Slab 5 (east half x: 0.5..1.0), inward Stair 0
    // (0, +1) -> Slab 2 (north half z: 0.0..0.5), inward Stair 3
    // (0, -1) -> Slab 3 (south half z: 0.5..1.0), inward Stair 2
    let slab_base_h = (height - 2).max(4);
    for (i, &(dx, dz, slab_orient, stair_orient)) in [
        (1, 0, 4u8, 1u8),
        (-1, 0, 5u8, 0u8),
        (0, 1, 2u8, 3u8),
        (0, -1, 3u8, 2u8),
    ]
    .iter()
    .enumerate()
    {
        let side_h = (slab_base_h + ((h >> (20 + i)) & 1) as i32).min(height);
        // Full bark root collar (1 or 2 blocks tall per cardinal arm) + stair taper
        let collar_h = if ((h >> (10 + i)) & 1) == 0 && height >= 8 {
            2
        } else {
            1
        };
        for dy in 0..collar_h.min(side_h) {
            w.set_log(rx + dx, ry + dy, rz + dz, bark);
        }
        let stair_y = collar_h;
        if stair_y < side_h {
            w.set_log_shaped(
                rx + dx,
                ry + stair_y,
                rz + dz,
                bark,
                BlockShape::Stair,
                stair_orient,
            );
        }
        for dy in (stair_y + 1)..side_h {
            w.set_log_shaped(
                rx + dx,
                ry + dy,
                rz + dz,
                bark,
                BlockShape::Slab,
                slab_orient,
            );
        }

        // Flared outer root toe at distance 2 (low bottom slab or inward-facing stair)
        let toe_roll = (h >> (14 + i * 2)) & 3;
        if toe_roll < 3 {
            let (toe_shape, toe_orient) = if toe_roll == 0 {
                (BlockShape::Stair, stair_orient)
            } else {
                (BlockShape::Slab, 0)
            };
            w.set_log_shaped(rx + dx * 2, ry, rz + dz * 2, bark, toe_shape, toe_orient);
        }
    }
}

/// Stamps mid-trunk horizontal boughs + secondary foliage layers partway up tall trees.
pub(super) fn stamp_mid_trunk_boughs(
    w: &mut ChunkWriter,
    rx: i32,
    mid_y: i32,
    rz: i32,
    log: Voxel,
    leaves: Voxel,
    bx: i32,
    bz: i32,
    h: u32,
) {
    stamp_horizontal_branch(w, rx, mid_y, rz, bx, 0, 2, log);
    stamp_leaf_cloud(
        w,
        rx + bx * 2,
        mid_y + 1,
        rz,
        2.5,
        1.6,
        2.5,
        leaves,
        h ^ 0x3A3,
    );
    if ((h >> 17) & 1) == 0 {
        stamp_horizontal_branch(w, rx, mid_y - 1, rz, 0, -bz, 2, log);
        stamp_leaf_cloud(w, rx, mid_y, rz - bz * 2, 2.4, 1.5, 2.4, leaves, h ^ 0x7B7);
    }
}

/// Stamps a massive Minecraft-style 2x2 solid trunk anchored into the subsoil with flared buttress roots.
#[allow(clippy::too_many_arguments)]
pub(super) fn stamp_giant_2x2_trunk(
    w: &mut ChunkWriter,
    rx: i32,
    ry: i32,
    rz: i32,
    height: i32,
    log: Voxel,
    bark: Voxel,
    h: u32,
) {
    for &(ox, oz) in &[(0, 0), (1, 0), (0, 1), (1, 1)] {
        for d in 1..=2 {
            w.replace_ground(rx + ox, ry - d, rz + oz, bark);
        }
        for dy in 0..height {
            w.set_log(rx + ox, ry + dy, rz + oz, log);
        }
    }

    // Perimeter buttress roots & basal knee slabs around the 2x2 trunk
    const PERIMETER: [(i32, i32, u8); 8] = [
        (-1, 0, 0),
        (-1, 1, 0),
        (2, 0, 1),
        (2, 1, 1),
        (0, -1, 2),
        (1, -1, 2),
        (0, 2, 3),
        (1, 2, 3),
    ];
    for (i, &(dx, dz, stair_orient)) in PERIMETER.iter().enumerate() {
        let r = (h >> ((i * 3) % 28)) & 3;
        if r == 0 || r == 1 {
            w.replace_ground(rx + dx, ry - 1, rz + dz, bark);
            w.set_log_shaped(rx + dx, ry, rz + dz, bark, BlockShape::Stair, stair_orient);
        } else if r == 2 {
            w.replace_ground(rx + dx, ry - 1, rz + dz, bark);
            w.set_log_shaped(rx + dx, ry, rz + dz, bark, BlockShape::Slab, 0);
        }
    }
}

pub(super) fn tree_archetype_prefab_key(
    archetype: TreeArchetype,
) -> (
    &'static str,
    &'static str,
    crate::generation::prefabs::PaletteSwap,
) {
    use crate::generation::prefabs::PaletteSwap;
    match archetype {
        TreeArchetype::Oak => ("tree", "oak", PaletteSwap::none()),
        TreeArchetype::Birch => ("tree", "birch", PaletteSwap::none()),
        TreeArchetype::Maple(leaves) => ("tree", "maple", PaletteSwap::for_maple(leaves)),
        TreeArchetype::Cherry => ("tree", "cherry", PaletteSwap::none()),
        TreeArchetype::Pine => ("tree", "pine", PaletteSwap::none()),
        TreeArchetype::Acacia => ("tree", "acacia", PaletteSwap::none()),
        TreeArchetype::Palm => ("tree", "palm", PaletteSwap::none()),
        TreeArchetype::Mahogany => ("tree", "mahogany", PaletteSwap::none()),
        TreeArchetype::Willow => ("tree", "willow", PaletteSwap::none()),
        TreeArchetype::Mangrove => ("tree", "mangrove", PaletteSwap::none()),
        TreeArchetype::Yew => ("tree", "yew", PaletteSwap::none()),
        TreeArchetype::Charred => ("tree", "charred", PaletteSwap::none()),
        TreeArchetype::GiantMushroom(cap) => {
            let fam = match cap {
                Voxel::MushroomAmanitaCap => "amanita",
                Voxel::MushroomPorciniCap => "porcini",
                Voxel::MushroomIndigoCap => "indigo",
                _ => "field",
            };
            ("mushroom", fam, PaletteSwap::none())
        }
    }
}

pub(super) fn stamp_tree(
    w: &mut ChunkWriter,
    rx: i32,
    ry: i32,
    rz: i32,
    archetype: TreeArchetype,
    water_depth: i32,
    h: u32,
) {
    // 0..=9 size selector so forests mix slender columns, 1x1, medium vertical-slab, and 2x2 giants
    let size_roll = (h >> 26) % 10;

    match archetype {
        TreeArchetype::Oak => {
            if size_roll < 2 {
                // Slender young Oak (Column trunk)
                let height = 6 + ((h >> 16) % 2) as i32;
                for dy in 0..height {
                    w.set_log_shaped(rx, ry + dy, rz, Voxel::OakLog, BlockShape::Column, 0);
                }
                let bx = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
                stamp_horizontal_branch(w, rx, ry + height - 2, rz, bx, 0, 1, Voxel::OakLog);
                stamp_leaf_cloud(w, rx, ry + height, rz, 2.5, 2.2, 2.5, Voxel::OakLeaves, h);
                stamp_leaf_cloud(
                    w,
                    rx + bx,
                    ry + height - 1,
                    rz,
                    2.0,
                    1.6,
                    2.2,
                    Voxel::OakLeaves,
                    h ^ 0x123,
                );
            } else if size_roll < 6 {
                // Standard 1x1 Oak
                let height = 7 + ((h >> 16) % 3) as i32;
                stamp_buttress_roots(w, rx, ry, rz, Voxel::OakWood, h);
                for dy in 0..height {
                    w.set_log(rx, ry + dy, rz, Voxel::OakLog);
                }
                let bx = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
                let bz = if ((h >> 11) & 1) == 0 { 1 } else { -1 };
                stamp_horizontal_branch(w, rx, ry + height - 2, rz, bx, 0, 2, Voxel::OakLog);
                stamp_horizontal_branch(w, rx, ry + height - 3, rz, 0, bz, 2, Voxel::OakLog);
                stamp_leaf_cloud(
                    w,
                    rx,
                    ry + height + 1,
                    rz,
                    3.2,
                    2.3,
                    3.2,
                    Voxel::OakLeaves,
                    h,
                );
                stamp_leaf_cloud(
                    w,
                    rx + bx * 2,
                    ry + height - 1,
                    rz,
                    2.6,
                    1.8,
                    2.5,
                    Voxel::OakLeaves,
                    h ^ 0x331,
                );
                stamp_leaf_cloud(
                    w,
                    rx,
                    ry + height - 2,
                    rz + bz * 2,
                    2.5,
                    1.8,
                    2.6,
                    Voxel::OakLeaves,
                    h ^ 0x779,
                );
            } else if size_roll < 8 {
                // Medium Vertical-Slab Oak
                let height = 9 + ((h >> 16) % 3) as i32;
                stamp_medium_slab_trunk(w, rx, ry, rz, height, Voxel::OakLog, Voxel::OakWood, h);
                let bx = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
                let bz = if ((h >> 11) & 1) == 0 { 1 } else { -1 };
                stamp_horizontal_branch(w, rx, ry + height - 2, rz, bx, 0, 3, Voxel::OakLog);
                stamp_horizontal_branch(w, rx, ry + height - 3, rz, 0, bz, 3, Voxel::OakLog);
                stamp_leaf_cloud(
                    w,
                    rx,
                    ry + height + 1,
                    rz,
                    3.9,
                    2.6,
                    3.9,
                    Voxel::OakLeaves,
                    h,
                );
                stamp_leaf_cloud(
                    w,
                    rx + bx * 2,
                    ry + height - 1,
                    rz + bz,
                    3.0,
                    2.0,
                    3.0,
                    Voxel::OakLeaves,
                    h ^ 0x441,
                );
                stamp_leaf_cloud(
                    w,
                    rx - bx,
                    ry + height - 2,
                    rz + bz * 2,
                    2.8,
                    2.0,
                    2.8,
                    Voxel::OakLeaves,
                    h ^ 0x883,
                );
            } else {
                // Ancient Giant 2x2 Oak
                let height = 11 + ((h >> 16) % 4) as i32;
                stamp_giant_2x2_trunk(w, rx, ry, rz, height, Voxel::OakLog, Voxel::OakWood, h);
                let bx = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
                let bz = if ((h >> 11) & 1) == 0 { 1 } else { -1 };
                stamp_horizontal_branch(w, rx + 1, ry + height - 2, rz, 1, 0, 3, Voxel::OakLog);
                stamp_horizontal_branch(w, rx, ry + height - 3, rz + 1, -1, 0, 3, Voxel::OakLog);
                stamp_horizontal_branch(w, rx, ry + height - 2, rz + 1, 0, 1, 3, Voxel::OakLog);
                stamp_horizontal_branch(w, rx + 1, ry + height - 3, rz, 0, -1, 3, Voxel::OakLog);
                stamp_leaf_cloud(
                    w,
                    rx,
                    ry + height + 1,
                    rz,
                    4.8,
                    3.0,
                    4.8,
                    Voxel::OakLeaves,
                    h,
                );
                stamp_leaf_cloud(
                    w,
                    rx + bx * 3,
                    ry + height - 1,
                    rz + bz,
                    3.3,
                    2.2,
                    3.3,
                    Voxel::OakLeaves,
                    h ^ 0x51A,
                );
                stamp_leaf_cloud(
                    w,
                    rx - bx,
                    ry + height - 1,
                    rz - bz * 3,
                    3.2,
                    2.2,
                    3.2,
                    Voxel::OakLeaves,
                    h ^ 0x92B,
                );
                stamp_mid_trunk_boughs(
                    w,
                    rx,
                    ry + height / 2 + 1,
                    rz,
                    Voxel::OakLog,
                    Voxel::OakLeaves,
                    bx,
                    bz,
                    h,
                );
                maybe_stamp_tree_nests(w, rx, ry + height - 1, rz, true, h);
            }
        }
        TreeArchetype::Birch => {
            // Only Slender Column and Standard 1x1 Birch trees (no wide slab/2x2 trunks)
            let height = 7 + ((h >> 16) % 4) as i32;
            if size_roll < 3 {
                for dy in 0..height {
                    w.set_log_shaped(rx, ry + dy, rz, Voxel::BirchLog, BlockShape::Column, 0);
                }
            } else {
                for dy in 0..height {
                    w.set_log(rx, ry + dy, rz, Voxel::BirchLog);
                }
            }
            let bz = if ((h >> 11) & 1) == 0 { 1 } else { -1 };
            stamp_horizontal_branch(w, rx, ry + height - 2, rz, 0, bz, 1, Voxel::BirchLog);
            let cr = 2.6;
            stamp_leaf_cloud(
                w,
                rx,
                ry + height - 1,
                rz,
                cr,
                2.4,
                cr,
                Voxel::BirchLeaves,
                h,
            );
            stamp_leaf_cloud(
                w,
                rx,
                ry + height + 1,
                rz,
                cr * 0.72,
                1.9,
                cr * 0.72,
                Voxel::BirchLeaves,
                h ^ 0x412,
            );
            maybe_stamp_tree_nests(w, rx, ry + height - 1, rz, true, h);
        }
        TreeArchetype::Maple(leaves) => {
            let height = if size_roll >= 8 {
                9 + ((h >> 16) % 3) as i32
            } else {
                7 + ((h >> 16) % 3) as i32
            };
            if size_roll < 3 {
                for dy in 0..height {
                    w.set_log_shaped(rx, ry + dy, rz, Voxel::MapleLog, BlockShape::Column, 0);
                }
            } else if size_roll < 8 {
                stamp_buttress_roots(w, rx, ry, rz, Voxel::MapleWood, h);
                for dy in 0..height {
                    w.set_log(rx, ry + dy, rz, Voxel::MapleLog);
                }
            } else {
                stamp_medium_slab_trunk(
                    w,
                    rx,
                    ry,
                    rz,
                    height,
                    Voxel::MapleLog,
                    Voxel::MapleWood,
                    h,
                );
            }
            let dx = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
            let dz = if ((h >> 11) & 1) == 0 { 1 } else { -1 };
            stamp_horizontal_branch(w, rx, ry + height - 2, rz, dx, 0, 2, Voxel::MapleLog);
            stamp_horizontal_branch(w, rx, ry + height - 3, rz, 0, -dz, 2, Voxel::MapleLog);
            let cr = if size_roll >= 8 { 3.6 } else { 3.0 };
            stamp_leaf_cloud(w, rx, ry + height + 1, rz, cr, 2.3, cr, leaves, h);
            stamp_leaf_cloud(
                w,
                rx + dx * 2,
                ry + height - 1,
                rz + dz,
                2.5,
                1.7,
                2.5,
                leaves,
                h ^ 0x222,
            );
            stamp_leaf_cloud(
                w,
                rx - dx,
                ry + height - 1,
                rz - dz * 2,
                2.4,
                1.7,
                2.4,
                leaves,
                h ^ 0x555,
            );
            maybe_stamp_tree_nests(w, rx, ry + height - 1, rz, true, h);
        }
        TreeArchetype::Cherry => {
            let height = 6 + ((h >> 16) % 3) as i32;
            let lean_x = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
            let lean_z = if ((h >> 11) & 1) == 0 { 1 } else { -1 };
            if size_roll >= 3 {
                stamp_buttress_roots(w, rx, ry, rz, Voxel::CherryWood, h);
            }
            let (up_st, inv_st) = curve_stair_orientations(lean_x, 0);
            let mut tx = rx;
            for dy in 0..height {
                if dy == 3 {
                    // Slender facing-stair curve using all-bark CherryWood
                    w.set_log_shaped(tx, ry + dy, rz, Voxel::CherryWood, BlockShape::Stair, up_st);
                    tx += lean_x;
                    w.set_log_shaped(
                        tx,
                        ry + dy,
                        rz,
                        Voxel::CherryWood,
                        BlockShape::Stair,
                        inv_st,
                    );
                } else {
                    w.set_log(tx, ry + dy, rz, Voxel::CherryLog);
                }
            }
            // Horizontal spreading cherry boughs
            stamp_horizontal_branch(w, tx, ry + height - 1, rz, -lean_x, 0, 2, Voxel::CherryLog);
            stamp_horizontal_branch(w, tx, ry + height - 2, rz, 0, lean_z, 2, Voxel::CherryLog);
            stamp_leaf_cloud(
                w,
                tx + lean_x,
                ry + height + 1,
                rz,
                3.4,
                1.9,
                3.2,
                Voxel::CherryLeaves,
                h,
            );
            stamp_leaf_cloud(
                w,
                tx - lean_x * 2,
                ry + height,
                rz + lean_z * 2,
                2.8,
                1.7,
                2.8,
                Voxel::CherryLeaves,
                h ^ 0x919,
            );
            maybe_stamp_tree_nests(w, tx, ry + height - 1, rz, true, h);
        }
        TreeArchetype::Pine => {
            if size_roll < 2 {
                // Slender alpine conifer (Column)
                let height = 9 + ((h >> 16) % 4) as i32;
                stamp_conifer(
                    w,
                    rx,
                    ry,
                    rz,
                    height,
                    3,
                    BlockShape::Column,
                    Voxel::PineLog,
                    Voxel::PineLeaves,
                    h,
                );
            } else if size_roll < 6 {
                // Standard 1x1 Pine
                let height = 11 + ((h >> 16) % 4) as i32;
                stamp_buttress_roots(w, rx, ry, rz, Voxel::PineWood, h);
                stamp_conifer(
                    w,
                    rx,
                    ry,
                    rz,
                    height,
                    3,
                    BlockShape::Full,
                    Voxel::PineLog,
                    Voxel::PineLeaves,
                    h,
                );
            } else if size_roll < 8 {
                // Medium Vertical-Slab Pine (tall conifer)
                let height = 14 + ((h >> 16) % 4) as i32;
                stamp_conifer(
                    w,
                    rx,
                    ry,
                    rz,
                    height,
                    4,
                    BlockShape::Full,
                    Voxel::PineLog,
                    Voxel::PineLeaves,
                    h,
                );
                stamp_medium_slab_trunk(
                    w,
                    rx,
                    ry,
                    rz,
                    height - 2,
                    Voxel::PineLog,
                    Voxel::PineWood,
                    h,
                );
            } else {
                // Giant 2x2 Towering Pine
                let height = 17 + ((h >> 16) % 5) as i32;
                stamp_giant_2x2_trunk(w, rx, ry, rz, height, Voxel::PineLog, Voxel::PineWood, h);
                let canopy_start = 5;
                let canopy_h = (height - canopy_start).max(1);
                let max_r = 5.2f32;
                for dy in canopy_start..=height + 2 {
                    let progress = (dy - canopy_start) as f32 / canopy_h as f32;
                    let wave = match (dy - canopy_start) % 3 {
                        0 => 1.0,
                        1 => 0.78,
                        _ => 0.56,
                    };
                    let r = ((1.08 - progress * 0.85) * max_r * wave).max(1.1);
                    let r_i = r.ceil() as i32;
                    let r2 = r * r;
                    for dz in -r_i..=r_i {
                        for dx in -r_i..=r_i {
                            let d2 = ((dx as f32 - 0.5).powi(2)) + ((dz as f32 - 0.5).powi(2));
                            if d2 > r2 + 0.35 {
                                continue;
                            }
                            if d2 > r2 * 0.65 {
                                w.set_leaf_shaped(
                                    rx + dx,
                                    ry + dy,
                                    rz + dz,
                                    Voxel::PineLeaves,
                                    BlockShape::Slab,
                                    if (dy - canopy_start) % 3 == 0 { 1 } else { 0 },
                                );
                            } else {
                                w.set_leaf(rx + dx, ry + dy, rz + dz, Voxel::PineLeaves);
                            }
                        }
                    }
                }
                w.set_leaf(rx, ry + height + 3, rz, Voxel::PineLeaves);
                w.set_leaf(rx + 1, ry + height + 3, rz + 1, Voxel::PineLeaves);
            }
        }
        TreeArchetype::Acacia => {
            let height = 6 + ((h >> 16) % 3) as i32;
            let (lean_x, lean_z) = match (h >> 10) % 4 {
                0 => (1, 0),
                1 => (-1, 0),
                2 => (0, 1),
                _ => (0, -1),
            };
            let (up_st, inv_st) = curve_stair_orientations(lean_x, lean_z);
            let mut tx = rx;
            let mut tz = rz;
            for dy in 0..height {
                if dy == 2 || dy == 4 {
                    // Slender stair-to-stair bend using all-bark AcaciaWood
                    w.set_log_shaped(tx, ry + dy, tz, Voxel::AcaciaWood, BlockShape::Stair, up_st);
                    tx += lean_x;
                    tz += lean_z;
                    w.set_log_shaped(
                        tx,
                        ry + dy,
                        tz,
                        Voxel::AcaciaWood,
                        BlockShape::Stair,
                        inv_st,
                    );
                } else {
                    w.set_log(tx, ry + dy, tz, Voxel::AcaciaLog);
                }
            }
            let cy = ry + height;
            stamp_acacia_umbrella(w, tx, cy, tz, 3.6, Voxel::AcaciaLeaves, h);
            // Horizontal fork branch attached directly to the upper bent trunk `(tx, tz)`
            stamp_horizontal_branch(
                w,
                tx,
                ry + height - 1,
                tz,
                -lean_x,
                -lean_z,
                2,
                Voxel::AcaciaLog,
            );
            stamp_acacia_umbrella(
                w,
                tx - lean_x * 2,
                cy,
                tz - lean_z * 2,
                2.4,
                Voxel::AcaciaLeaves,
                h ^ 0x333,
            );
        }
        TreeArchetype::Palm => {
            let (lean_x, lean_z) = match (h >> 10) % 4 {
                0 => (1, 0),
                1 => (-1, 0),
                2 => (0, 1),
                _ => (0, -1),
            };
            let (up_st, inv_st) = curve_stair_orientations(lean_x, lean_z);
            let mut tx = rx;
            let mut tz = rz;

            // 4 varied palm trunk styles:
            // 0 = Straight shorter slender Column palm (5..=6 blocks),
            // 1 = Gentle 1-bend, 2 = Classic 2-bend, 3 = Dramatic sweeping 3-bend coastal palm
            let palm_style = (h >> 13) % 4;
            let height = if palm_style == 0 {
                5 + ((h >> 16) % 2) as i32
            } else {
                7 + ((h >> 16) % 4) as i32
            };
            for dy in 0..height {
                let bend_step = match palm_style {
                    0 => false,
                    1 => dy == (height / 2),
                    2 => dy == 2 || dy == 5,
                    _ => dy == 1 || dy == 3 || dy == 5,
                };
                if bend_step {
                    w.set_log_shaped(tx, ry + dy, tz, Voxel::PalmWood, BlockShape::Stair, up_st);
                    tx += lean_x;
                    tz += lean_z;
                    w.set_log_shaped(tx, ry + dy, tz, Voxel::PalmWood, BlockShape::Stair, inv_st);
                } else if palm_style == 0 {
                    w.set_log_shaped(tx, ry + dy, tz, Voxel::PalmLog, BlockShape::Column, 0);
                } else {
                    w.set_log(tx, ry + dy, tz, Voxel::PalmLog);
                }
            }

            let top_y = ry + height;
            // Slightly fuller rounded palm crown
            w.set_leaf(tx, top_y, tz, Voxel::PalmLeaves);
            w.set_leaf(tx, top_y + 1, tz, Voxel::PalmLeaves);

            // 4 graceful arching cardinal fronds: stacked upright/inverted Stairs + bottom tip Slab
            const DIRS: [(i32, i32, u8, u8); 4] = [
                (1, 0, 1, 4),  // +X: inward upright -X (1), outward inverted +X (4)
                (-1, 0, 0, 5), // -X: inward upright +X (0), outward inverted -X (5)
                (0, 1, 3, 6),  // +Z: inward upright -Z (3), outward inverted +Z (6)
                (0, -1, 2, 7), // -Z: inward upright +Z (2), outward inverted -Z (7)
            ];
            for (i, &(dx, dz, inward_orient, inv_outward_orient)) in DIRS.iter().enumerate() {
                w.set_leaf(tx + dx, top_y, tz + dz, Voxel::PalmLeaves);
                w.set_leaf_shaped(
                    tx + dx,
                    top_y + 1,
                    tz + dz,
                    Voxel::PalmLeaves,
                    BlockShape::Slab,
                    0,
                );
                w.set_leaf(tx + dx * 2, top_y, tz + dz * 2, Voxel::PalmLeaves);
                w.set_leaf_shaped(
                    tx + dx * 2,
                    top_y + 1,
                    tz + dz * 2,
                    Voxel::PalmLeaves,
                    BlockShape::Slab,
                    0,
                );
                w.set_leaf_shaped(
                    tx + dx * 3,
                    top_y,
                    tz + dz * 3,
                    Voxel::PalmLeaves,
                    BlockShape::Stair,
                    inward_orient,
                );
                w.set_leaf_shaped(
                    tx + dx * 3,
                    top_y - 1,
                    tz + dz * 3,
                    Voxel::PalmLeaves,
                    BlockShape::Stair,
                    inv_outward_orient,
                );
                w.set_leaf_shaped(
                    tx + dx * 4,
                    top_y - 1,
                    tz + dz * 4,
                    Voxel::PalmLeaves,
                    BlockShape::Stair,
                    inward_orient,
                );
                w.set_leaf_shaped(
                    tx + dx * 4,
                    top_y - 2,
                    tz + dz * 4,
                    Voxel::PalmLeaves,
                    BlockShape::Slab,
                    1,
                );

                // Hanging Coconuts underneath the inner palm fronds
                let coco_roll = (h >> (18 + i * 2)) & 3;
                if coco_roll == 0 || (i == 0 && ((h >> 26) & 1) == 0) {
                    let stage_vox = if ((h >> (22 + i)) & 1) == 0 {
                        Voxel::CropCoconutStage2
                    } else {
                        Voxel::CropCoconutStage1
                    };
                    w.set_shaped(
                        tx + dx,
                        top_y - 1,
                        tz + dz,
                        stage_vox,
                        BlockShape::HangingFruit,
                        0,
                    );
                }
            }
            // 4 diagonal fronds (no stairs)
            for (dx, dz) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                w.set_leaf(tx + dx, top_y, tz + dz, Voxel::PalmLeaves);
                w.set_leaf(tx + dx * 2, top_y - 1, tz + dz * 2, Voxel::PalmLeaves);
                w.set_leaf_shaped(
                    tx + dx * 3,
                    top_y - 2,
                    tz + dz * 3,
                    Voxel::PalmLeaves,
                    BlockShape::Slab,
                    1,
                );
            }
        }
        TreeArchetype::Mahogany => {
            let bx = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
            let bz = if ((h >> 11) & 1) == 0 { 1 } else { -1 };
            let height = if size_roll >= 7 {
                // Giant 2x2 emergent rainforest Mahogany
                let th = 14 + ((h >> 16) % 5) as i32;
                stamp_giant_2x2_trunk(
                    w,
                    rx,
                    ry,
                    rz,
                    th,
                    Voxel::MahoganyLog,
                    Voxel::MahoganyWood,
                    h,
                );
                stamp_horizontal_branch(w, rx + 1, ry + th - 2, rz, 1, 0, 3, Voxel::MahoganyLog);
                stamp_horizontal_branch(w, rx, ry + th - 3, rz + 1, -1, 0, 3, Voxel::MahoganyLog);
                stamp_horizontal_branch(w, rx, ry + th - 2, rz + 1, 0, 1, 3, Voxel::MahoganyLog);
                stamp_leaf_cloud(
                    w,
                    rx,
                    ry + th + 1,
                    rz,
                    5.0,
                    2.8,
                    5.0,
                    Voxel::MahoganyLeaves,
                    h,
                );
                stamp_leaf_cloud(
                    w,
                    rx + bx * 3,
                    ry + th - 1,
                    rz + bz,
                    3.4,
                    2.1,
                    3.4,
                    Voxel::MahoganyLeaves,
                    h ^ 0x101,
                );
                stamp_leaf_cloud(
                    w,
                    rx - bx,
                    ry + th - 1,
                    rz - bz * 3,
                    3.3,
                    2.0,
                    3.3,
                    Voxel::MahoganyLeaves,
                    h ^ 0x202,
                );
                stamp_mid_trunk_boughs(
                    w,
                    rx,
                    ry + th / 2 + 1,
                    rz,
                    Voxel::MahoganyLog,
                    Voxel::MahoganyLeaves,
                    bx,
                    bz,
                    h,
                );
                stamp_hanging_vines(
                    w,
                    rx,
                    ry + th - 1,
                    rz,
                    4,
                    Voxel::VegeHangingVinesTip,
                    7,
                    4,
                    h,
                );
                maybe_stamp_tree_nests(w, rx, ry + th - 1, rz, true, h);
                th
            } else if size_roll >= 3 {
                // Medium Vertical-Slab Mahogany
                let th = 11 + ((h >> 16) % 4) as i32;
                stamp_medium_slab_trunk(
                    w,
                    rx,
                    ry,
                    rz,
                    th,
                    Voxel::MahoganyLog,
                    Voxel::MahoganyWood,
                    h,
                );
                stamp_horizontal_branch(w, rx, ry + th - 2, rz, bx, 0, 2, Voxel::MahoganyLog);
                stamp_horizontal_branch(w, rx, ry + th - 3, rz, 0, bz, 2, Voxel::MahoganyLog);
                stamp_mid_trunk_boughs(
                    w,
                    rx,
                    ry + th / 2,
                    rz,
                    Voxel::MahoganyLog,
                    Voxel::MahoganyLeaves,
                    bx,
                    bz,
                    h,
                );
                stamp_leaf_cloud(
                    w,
                    rx,
                    ry + th + 1,
                    rz,
                    4.2,
                    2.4,
                    4.2,
                    Voxel::MahoganyLeaves,
                    h,
                );
                stamp_leaf_cloud(
                    w,
                    rx + bx * 2,
                    ry + th - 1,
                    rz,
                    3.0,
                    1.9,
                    3.0,
                    Voxel::MahoganyLeaves,
                    h ^ 0x101,
                );
                stamp_hanging_vines(
                    w,
                    rx,
                    ry + th - 1,
                    rz,
                    3,
                    Voxel::VegeHangingVinesTip,
                    8,
                    3,
                    h,
                );
                maybe_stamp_tree_nests(w, rx, ry + th - 1, rz, true, h);
                th
            } else {
                // Standard 1x1 Mahogany
                let th = 9 + ((h >> 16) % 4) as i32;
                stamp_buttress_roots(w, rx, ry, rz, Voxel::MahoganyWood, h);
                for dy in 0..th {
                    w.set_log(rx, ry + dy, rz, Voxel::MahoganyLog);
                }
                stamp_horizontal_branch(w, rx, ry + th - 2, rz, bx, 0, 2, Voxel::MahoganyLog);
                stamp_horizontal_branch(w, rx, ry + th - 3, rz, 0, bz, 2, Voxel::MahoganyLog);
                stamp_leaf_cloud(
                    w,
                    rx,
                    ry + th + 1,
                    rz,
                    3.8,
                    2.2,
                    3.8,
                    Voxel::MahoganyLeaves,
                    h,
                );
                stamp_leaf_cloud(
                    w,
                    rx + bx * 2,
                    ry + th - 1,
                    rz,
                    2.8,
                    1.8,
                    2.8,
                    Voxel::MahoganyLeaves,
                    h ^ 0x101,
                );
                stamp_leaf_cloud(
                    w,
                    rx,
                    ry + th - 1,
                    rz + bz * 2,
                    2.8,
                    1.8,
                    2.8,
                    Voxel::MahoganyLeaves,
                    h ^ 0x202,
                );
                th
            };

            // Lateral Cocoa Pods attached directly to the Mahogany trunk
            const SIDES: [(i32, i32, u8); 4] = [(0, 1, 0), (-1, 0, 1), (0, -1, 2), (1, 0, 3)];
            for (i, &(dx, dz, orient)) in SIDES.iter().enumerate() {
                if (h >> (18 + i * 2)).is_multiple_of(3) {
                    let pod_y = ry + 3 + ((h >> (12 + i)) % (height - 5).max(1) as u32) as i32;
                    let stage_vox = match (h >> (24 + i)) % 3 {
                        0 => Voxel::CropCocoaStage1,
                        _ => Voxel::CropCocoaStage2,
                    };
                    w.set_shaped(
                        rx + dx,
                        pod_y,
                        rz + dz,
                        stage_vox,
                        BlockShape::CocoaPod,
                        orient,
                    );
                }
            }
        }
        TreeArchetype::Willow => {
            let height = 7 + water_depth + ((h >> 16) % 3) as i32;
            if size_roll >= 6 {
                stamp_medium_slab_trunk(
                    w,
                    rx,
                    ry,
                    rz,
                    height,
                    Voxel::WillowLog,
                    Voxel::WillowWood,
                    h,
                );
            } else {
                stamp_buttress_roots(w, rx, ry, rz, Voxel::WillowWood, h);
                for dy in 0..height {
                    w.set_log(rx, ry + dy, rz, Voxel::WillowLog);
                }
            }
            let bx = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
            let bz = if ((h >> 11) & 1) == 0 { 1 } else { -1 };
            stamp_horizontal_branch(w, rx, ry + height - 2, rz, bx, 0, 2, Voxel::WillowLog);
            stamp_horizontal_branch(w, rx, ry + height - 2, rz, 0, bz, 2, Voxel::WillowLog);
            let cy = ry + height;
            stamp_leaf_cloud(w, rx, cy + 1, rz, 3.8, 2.3, 3.8, Voxel::WillowLeaves, h);
            for dz in -4..=4 {
                for dx in -4..=4 {
                    let d2 = dx * dx + dz * dz;
                    if (9..=16).contains(&d2) && ((dx * 7 + dz * 13 + h as i32) & 1) == 0 {
                        let drop = 2 + ((dx.abs() + dz.abs() + h as i32) % 3);
                        for dd in 0..drop {
                            w.set_leaf(rx + dx, cy - dd, rz + dz, Voxel::WillowLeaves);
                        }
                    }
                }
            }
            stamp_hanging_vines(w, rx, cy - 1, rz, 3, Voxel::VegeHangingVinesTip, 9, 3, h);
            maybe_stamp_tree_nests(w, rx, cy - 1, rz, false, h);
        }
        TreeArchetype::Mangrove => {
            // Authentic sprawling Mangrove stilt-root cage descending through water into swamp mud
            let cage_h = 2 + water_depth + ((h >> 15) & 1) as i32;
            let trunk_h = 6 + ((h >> 16) % 4) as i32;
            let top_y = ry + cage_h + trunk_h;

            // Cardinal arched prop roots (`MangroveRoots`) + outer vertical legs plunging into floor
            for &(dx, dz, orient) in &[(-1i32, 0i32, 0u8), (1, 0, 1), (0, -1, 2), (0, 1, 3)] {
                let outer_r = if ((h >> (8 + dx.abs() + dz.abs() * 2)) & 1) == 0 {
                    2
                } else {
                    1
                };
                // Plunge root leg 2 blocks below ry so it anchors deep in underwater mud
                for root_y in (ry - 2)..(ry + cage_h) {
                    w.set_log(
                        rx + dx * outer_r,
                        root_y,
                        rz + dz * outer_r,
                        Voxel::MangroveRoots,
                    );
                }
                if outer_r == 2 {
                    w.set_log(rx + dx, ry + cage_h - 1, rz + dz, Voxel::MangroveRoots);
                }
                w.set_log_shaped(
                    rx + dx,
                    ry + cage_h,
                    rz + dz,
                    Voxel::MangroveWood,
                    BlockShape::Stair,
                    orient,
                );
            }
            // Diagonal tangled stilt roots for extra swamp fullness
            for (i, &(dx, dz)) in [(1, 1), (-1, 1), (1, -1), (-1, -1)].iter().enumerate() {
                if (h >> (12 + i * 2)).is_multiple_of(2) {
                    let leg_top = ry + (cage_h - 1).max(1);
                    for root_y in (ry - 1)..=leg_top {
                        w.set_log(rx + dx, root_y, rz + dz, Voxel::MangroveRoots);
                    }
                }
            }

            let trunk_start = ry + cage_h;
            if size_roll >= 6 {
                stamp_medium_slab_trunk(
                    w,
                    rx,
                    trunk_start,
                    rz,
                    trunk_h,
                    Voxel::MangroveLog,
                    Voxel::MangroveWood,
                    h,
                );
            } else {
                for y in trunk_start..top_y {
                    w.set_log(rx, y, rz, Voxel::MangroveLog);
                }
            }

            let bx = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
            let bz = if ((h >> 11) & 1) == 0 { 1 } else { -1 };
            stamp_horizontal_branch(w, rx, top_y - 2, rz, bx, 0, 2, Voxel::MangroveLog);
            stamp_horizontal_branch(w, rx, top_y - 3, rz, 0, bz, 2, Voxel::MangroveLog);
            stamp_leaf_cloud(
                w,
                rx,
                top_y + 1,
                rz,
                4.0,
                2.3,
                4.0,
                Voxel::MangroveLeaves,
                h,
            );
            stamp_leaf_cloud(
                w,
                rx + bx * 2,
                top_y,
                rz + bz,
                2.8,
                1.8,
                2.8,
                Voxel::MangroveLeaves,
                h ^ 0x3A1,
            );
            stamp_hanging_vines(w, rx, top_y - 1, rz, 3, Voxel::VegeHangingVinesTip, 7, 3, h);
        }
        TreeArchetype::Yew => {
            // Mirkwood-style towering, ancient dark Yew trees with broad interlocking canopies
            let is_giant = size_roll >= 5; // 50% Giant 2x2, 50% Medium Vertical-Slab
            let height = if is_giant {
                13 + ((h >> 16) % 5) as i32
            } else {
                11 + ((h >> 16) % 4) as i32
            };
            if is_giant {
                stamp_giant_2x2_trunk(w, rx, ry, rz, height, Voxel::YewLog, Voxel::YewWood, h);
            } else {
                stamp_medium_slab_trunk(w, rx, ry, rz, height, Voxel::YewLog, Voxel::YewWood, h);
            }

            let bx = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
            let bz = if ((h >> 11) & 1) == 0 { 1 } else { -1 };
            stamp_horizontal_branch(w, rx, ry + height - 3, rz, bx, 0, 3, Voxel::YewLog);
            stamp_horizontal_branch(w, rx, ry + height - 3, rz, -bx, 0, 2, Voxel::YewLog);
            stamp_horizontal_branch(w, rx, ry + height - 4, rz, 0, bz, 3, Voxel::YewLog);
            stamp_horizontal_branch(w, rx, ry + height - 4, rz, 0, -bz, 2, Voxel::YewLog);

            // Broad shaded overarching Yew canopy roof
            let cr = if is_giant { 5.4 } else { 4.6 };
            stamp_leaf_cloud(w, rx, ry + height, rz, cr, 2.8, cr, Voxel::YewLeaves, h);
            stamp_leaf_cloud(
                w,
                rx + bx * 3,
                ry + height - 1,
                rz + bz * 2,
                3.6,
                2.2,
                3.6,
                Voxel::YewLeaves,
                h ^ 0x1337,
            );
            stamp_leaf_cloud(
                w,
                rx - bx * 2,
                ry + height - 1,
                rz - bz * 3,
                3.6,
                2.2,
                3.6,
                Voxel::YewLeaves,
                h ^ 0x4242,
            );
            stamp_leaf_cloud(
                w,
                rx,
                ry + height + 2,
                rz,
                3.4,
                1.8,
                3.4,
                Voxel::YewLeaves,
                h ^ 0x7777,
            );
            // Dangling Mirkwood moss & vines beneath canopy edges
            stamp_hanging_vines(
                w,
                rx,
                ry + height - 2,
                rz,
                4,
                Voxel::VegeMossHangingTip,
                7,
                4,
                h,
            );
            stamp_hanging_vines(
                w,
                rx,
                ry + height - 2,
                rz,
                5,
                Voxel::VegeHangingVinesTip,
                10,
                3,
                h ^ 0x99,
            );
            if is_giant {
                stamp_mid_trunk_boughs(
                    w,
                    rx,
                    ry + height / 2 + 1,
                    rz,
                    Voxel::YewLog,
                    Voxel::YewLeaves,
                    bx,
                    bz,
                    h,
                );
            }
            maybe_stamp_tree_nests(w, rx, ry + height - 2, rz, false, h);
        }
        TreeArchetype::Charred => {
            let height = 4 + ((h >> 16) % 4) as i32;
            let trunk_shape = if size_roll < 4 {
                BlockShape::Column
            } else {
                BlockShape::Full
            };
            for dy in 0..height {
                w.set_log_shaped(rx, ry + dy, rz, Voxel::CharredLog, trunk_shape, 0);
            }
            if height >= 5 {
                let bx = if ((h >> 10) & 1) == 0 { 1 } else { -1 };
                stamp_horizontal_branch(w, rx, ry + height - 2, rz, bx, 0, 1, Voxel::CharredLog);
            }
        }
        TreeArchetype::GiantMushroom(cap_voxel) => {
            stamp_giant_mushroom(w, rx, ry, rz, cap_voxel, h);
        }
    }
}

pub(super) fn stamp_acacia_umbrella(
    w: &mut ChunkWriter,
    cx: i32,
    cy: i32,
    cz: i32,
    radius: f32,
    leaves: Voxel,
    h: u32,
) {
    let r_i = radius.ceil() as i32;
    let r2 = radius * radius;
    for dz in -r_i..=r_i {
        for dx in -r_i..=r_i {
            let d2 = (dx * dx + dz * dz) as f32;
            let inward_orient: u8 = if dx.abs() >= dz.abs() {
                if dx < 0 { 0 } else { 1 }
            } else if dz < 0 {
                2
            } else {
                3
            };
            if d2 <= r2 {
                if d2 > r2 * 0.64 {
                    let ch = hash_tree_cell(cx + dx * 5, cz + dz * 7, h);
                    if d2 > r2 * 0.72 && (ch & 3) == 0 {
                        continue;
                    }
                    if d2 > r2 * 0.88 {
                        w.set_leaf_shaped(cx + dx, cy, cz + dz, leaves, BlockShape::Slab, 1);
                    } else {
                        w.set_leaf_shaped(
                            cx + dx,
                            cy,
                            cz + dz,
                            leaves,
                            BlockShape::Stair,
                            inward_orient + 4,
                        );
                    }
                } else {
                    w.set_leaf(cx + dx, cy, cz + dz, leaves);
                }
            }
            if d2 <= r2 * 0.48 {
                if d2 > r2 * 0.18 {
                    if d2 > r2 * 0.40 {
                        w.set_leaf_shaped(cx + dx, cy + 1, cz + dz, leaves, BlockShape::Slab, 0);
                    } else {
                        w.set_leaf_shaped(
                            cx + dx,
                            cy + 1,
                            cz + dz,
                            leaves,
                            BlockShape::Stair,
                            inward_orient,
                        );
                    }
                } else {
                    w.set_leaf(cx + dx, cy + 1, cz + dz, leaves);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn stamp_conifer(
    w: &mut ChunkWriter,
    rx: i32,
    ry: i32,
    rz: i32,
    height: i32,
    canopy_start: i32,
    trunk_shape: BlockShape,
    log: Voxel,
    leaves: Voxel,
    h: u32,
) {
    for dy in 0..height {
        w.set_log_shaped(rx, ry + dy, rz, log, trunk_shape, 0);
    }
    w.set_leaf(rx, ry + height, rz, leaves);
    w.set_leaf(rx, ry + height + 1, rz, leaves);
    w.set_leaf_shaped(rx, ry + height + 2, rz, leaves, BlockShape::Slab, 0);
    for &(dx, dz, orient) in &[(1, 0, 1u8), (-1, 0, 0), (0, 1, 3), (0, -1, 2)] {
        w.set_leaf_shaped(
            rx + dx,
            ry + height,
            rz + dz,
            leaves,
            BlockShape::Stair,
            orient,
        );
    }

    let canopy_h = (height - canopy_start).max(1);
    let max_r = if height >= 14 { 4.0f32 } else { 3.0f32 };

    for dy in canopy_start..height {
        let progress = (dy - canopy_start) as f32 / canopy_h as f32;
        let wave_phase = (dy - canopy_start) % 3;
        let tier_wave = if wave_phase == 0 {
            1.0
        } else if wave_phase == 1 {
            0.78
        } else {
            0.55
        };
        let r = ((1.0 - progress * 0.85) * max_r * tier_wave).max(1.0);
        let r_i = r.ceil() as i32;
        let r2 = r * r;

        for dz in -r_i..=r_i {
            for dx in -r_i..=r_i {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let d2 = (dx * dx + dz * dz) as f32;
                if d2 > r2 + 0.35 {
                    continue;
                }
                if d2 > r2 * 0.50 {
                    let ch = hash_tree_cell(rx + dx * 3 + dy * 7, rz + dz * 5, h);
                    if d2 > r2 * 0.72 && (ch & 3) == 0 {
                        continue;
                    }
                    let inward_orient: u8 = if dx.abs() >= dz.abs() {
                        if dx < 0 { 0 } else { 1 }
                    } else if dz < 0 {
                        2
                    } else {
                        3
                    };
                    if d2 > r2 * 0.92 {
                        let slab_orient = if wave_phase == 0 { 1 } else { 0 };
                        w.set_leaf_shaped(
                            rx + dx,
                            ry + dy,
                            rz + dz,
                            leaves,
                            BlockShape::Slab,
                            slab_orient,
                        );
                    } else {
                        let stair_orient = if wave_phase == 0 && d2 > r2 * 0.78 {
                            inward_orient + 4
                        } else {
                            inward_orient
                        };
                        w.set_leaf_shaped(
                            rx + dx,
                            ry + dy,
                            rz + dz,
                            leaves,
                            BlockShape::Stair,
                            stair_orient,
                        );
                    }
                    continue;
                }
                w.set_leaf(rx + dx, ry + dy, rz + dz, leaves);
            }
        }
    }
}
