use super::*;
use crate::{
    generation::{biome::BiomeType, generator::TerrainColumn},
    world::{BlockShape, Voxel},
};

/// Lightweight proxy descriptor for rendering trees in distant LOD1 / LOD2 chunks.
#[derive(Clone, Copy, Debug)]
pub struct LodTreeDesc {
    pub root_x: i32,
    pub root_y: i32,
    pub root_z: i32,
    pub trunk_height: f32,
    pub canopy_radius: f32,
    pub canopy_height: f32,
    pub log_voxel: Voxel,
    pub leaf_voxel: Option<Voxel>,
    pub is_conifer: bool,
}

/// Samples all procedural trees whose roots fall inside `[min_x..max_x, min_z..max_z]`
/// using the exact same cellular grid and biome rules as LOD0 `populate_chunk_trees`.
pub fn sample_lod_trees_in_region<F, G>(
    min_x: i32,
    min_z: i32,
    max_x: i32,
    max_z: i32,
    seed: u32,
    column_at: F,
    ground_at: G,
) -> Vec<LodTreeDesc>
where
    F: Fn(i32, i32) -> TerrainColumn,
    G: Fn(i32, i32, i32, TerrainColumn) -> Option<Voxel>,
{
    const CELL_SIZE: i32 = 7;

    let min_cell_x = min_x.div_euclid(CELL_SIZE);
    let max_cell_x = max_x.div_euclid(CELL_SIZE);
    let min_cell_z = min_z.div_euclid(CELL_SIZE);
    let max_cell_z = max_z.div_euclid(CELL_SIZE);

    let mut out = Vec::new();
    let prefab_reg = crate::generation::prefabs::get_prefab_registry();

    for cell_z in min_cell_z..=max_cell_z {
        for cell_x in min_cell_x..=max_cell_x {
            let h = hash_tree_cell(cell_x, cell_z, seed ^ 0x77EE_1234);
            let jx = 1 + ((h & 15) as i32 % (CELL_SIZE - 2));
            let jz = 1 + (((h >> 4) & 15) as i32 % (CELL_SIZE - 2));
            let root_x = cell_x * CELL_SIZE + jx;
            let root_z = cell_z * CELL_SIZE + jz;

            if root_x < min_x || root_x > max_x || root_z < min_z || root_z > max_z {
                continue;
            }

            let col = column_at(root_x, root_z);
            let root_y = col.terrain_height;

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

            let (p_cat, p_fam, p_swap) = super::trees::tree_archetype_prefab_key(archetype);
            let (trunk_h, canopy_r, canopy_h, log_v, leaf_v, is_conifer) = if let Some(lod_m) =
                prefab_reg.pick_variant(p_cat, p_fam, h).and_then(|p| p.lod)
            {
                (
                    lod_m.trunk_height,
                    lod_m.canopy_radius,
                    lod_m.canopy_height,
                    p_swap.apply(lod_m.log_voxel),
                    lod_m.leaf_voxel.map(|lv| p_swap.apply(lv)),
                    lod_m.is_conifer,
                )
            } else {
                match archetype {
                    TreeArchetype::Oak => {
                        (6.5, 3.0, 4.0, Voxel::OakWood, Some(Voxel::OakLeaves), false)
                    }
                    TreeArchetype::Birch => (
                        7.5,
                        2.5,
                        4.2,
                        Voxel::BirchWood,
                        Some(Voxel::BirchLeaves),
                        false,
                    ),
                    TreeArchetype::Maple(l) => (7.0, 3.2, 4.0, Voxel::MapleWood, Some(l), false),
                    TreeArchetype::Cherry => (
                        6.5,
                        3.4,
                        3.5,
                        Voxel::CherryWood,
                        Some(Voxel::CherryLeaves),
                        false,
                    ),
                    TreeArchetype::Pine => (
                        11.0,
                        3.0,
                        8.0,
                        Voxel::PineWood,
                        Some(Voxel::PineLeaves),
                        true,
                    ),
                    TreeArchetype::Acacia => (
                        6.5,
                        3.6,
                        2.2,
                        Voxel::AcaciaWood,
                        Some(Voxel::AcaciaLeaves),
                        false,
                    ),
                    TreeArchetype::Palm => (
                        6.5,
                        2.8,
                        2.0,
                        Voxel::PalmWood,
                        Some(Voxel::PalmLeaves),
                        false,
                    ),
                    TreeArchetype::Mahogany => (
                        10.5,
                        3.8,
                        4.5,
                        Voxel::MahoganyWood,
                        Some(Voxel::MahoganyLeaves),
                        false,
                    ),
                    TreeArchetype::Willow => (
                        7.0,
                        3.8,
                        5.0,
                        Voxel::WillowWood,
                        Some(Voxel::WillowLeaves),
                        false,
                    ),
                    TreeArchetype::Mangrove => (
                        7.5 + water_depth as f32,
                        4.0,
                        4.2,
                        Voxel::MangroveWood,
                        Some(Voxel::MangroveLeaves),
                        false,
                    ),
                    TreeArchetype::Yew => (
                        14.5,
                        5.0,
                        6.0,
                        Voxel::YewWood,
                        Some(Voxel::YewLeaves),
                        false,
                    ),
                    TreeArchetype::Charred => (5.0, 0.0, 0.0, Voxel::CharredWood, None, false),
                    TreeArchetype::GiantMushroom(cap) => {
                        if ((h >> 22) % 10) >= 3 {
                            continue;
                        }
                        (6.0, 2.8, 2.4, Voxel::MushroomStem, Some(cap), false)
                    }
                }
            };

            out.push(LodTreeDesc {
                root_x,
                root_y,
                root_z,
                trunk_height: trunk_h,
                canopy_radius: canopy_r,
                canopy_height: canopy_h,
                log_voxel: log_v,
                leaf_voxel: leaf_v,
                is_conifer,
            });
        }
    }

    out
}
