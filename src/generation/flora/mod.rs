//! Surface, marine & subterranean flora, wild crops, rubble, pebbles, and LOD flora props.

pub mod geology_crops;
pub mod marine;
pub mod surface;

use bevy::prelude::IVec3;

use crate::{
    generation::{biome::BiomeType, generator::TerrainColumn},
    world::{BlockShape, CHUNK_SIZE, Voxel},
};

use geology_crops::*;
use marine::*;
use surface::*;
#[inline(always)]
pub(super) fn chunk_idx(x: usize, y: usize, z: usize) -> usize {
    x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE
}

/// Fast deterministic 2D integer hash.
#[inline(always)]
pub(super) fn hash2d(x: i32, z: i32, seed: u32) -> u32 {
    let mut h = seed
        .wrapping_add((x as u32).wrapping_mul(0x9E37_79B1))
        .wrapping_add((z as u32).wrapping_mul(0x85EB_CA77));
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    h
}

/// Converts a hash value into a uniform float in `[0.0, 1.0)`.
#[inline(always)]
pub(super) fn hash_f32(h: u32) -> f32 {
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// Smooth 2D value noise in `[0.0, 1.0]` used for organic feature patches (flower meadows,
/// wild crop clusters, seagrass beds, and coral reef mounds).
#[inline]
pub(super) fn patch_noise(x: i32, z: i32, scale: f32, seed: u32) -> f32 {
    let fx = x as f32 / scale;
    let fz = z as f32 / scale;
    let x0 = fx.floor() as i32;
    let z0 = fz.floor() as i32;
    let tx = fx - x0 as f32;
    let tz = fz - z0 as f32;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sz = tz * tz * (3.0 - 2.0 * tz);

    let v00 = hash_f32(hash2d(x0, z0, seed));
    let v10 = hash_f32(hash2d(x0 + 1, z0, seed));
    let v01 = hash_f32(hash2d(x0, z0 + 1, seed));
    let v11 = hash_f32(hash2d(x0 + 1, z0 + 1, seed));

    let a = v00 + (v10 - v00) * sx;
    let b = v01 + (v11 - v01) * sx;
    a + (b - a) * sz
}

#[inline(always)]
pub(super) fn set_voxel_in_chunk(
    voxels: &mut [Voxel],
    chunk_shapes: &mut Vec<(usize, BlockShape, u8)>,
    chunk_origin_y: i32,
    lx: usize,
    world_y: i32,
    lz: usize,
    voxel: Voxel,
    shape: BlockShape,
    orientation: u8,
) {
    let ly = world_y - chunk_origin_y;
    if ly < 0 || ly >= CHUNK_SIZE as i32 {
        return;
    }
    let idx = chunk_idx(lx, ly as usize, lz);
    if !voxels[idx].is_empty() && !voxels[idx].is_water() {
        return;
    }
    voxels[idx] = voxel;
    if shape != BlockShape::Full || orientation != 0 {
        chunk_shapes.push((idx, shape, orientation));
    }
}

#[inline(always)]
pub(super) fn set_air_only_in_chunk(
    voxels: &mut [Voxel],
    chunk_shapes: &mut Vec<(usize, BlockShape, u8)>,
    chunk_origin_y: i32,
    lx: usize,
    world_y: i32,
    lz: usize,
    voxel: Voxel,
    shape: BlockShape,
    orientation: u8,
) {
    let ly = world_y - chunk_origin_y;
    if ly < 0 || ly >= CHUNK_SIZE as i32 {
        return;
    }
    let idx = chunk_idx(lx, ly as usize, lz);
    if !voxels[idx].is_empty() {
        return;
    }
    voxels[idx] = voxel;
    if shape != BlockShape::Full || orientation != 0 {
        chunk_shapes.push((idx, shape, orientation));
    }
}

/// Resolves the canonical host rock family from the surface voxel or biome geology.
pub fn populate_chunk_flora<F>(
    voxels: &mut [Voxel],
    chunk_shapes: &mut Vec<(usize, BlockShape, u8)>,
    columns: &[TerrainColumn; CHUNK_SIZE * CHUNK_SIZE],
    chunk_origin: IVec3,
    seed: u32,
    voxel_at: F,
) where
    F: Fn(i32, i32, i32, TerrainColumn) -> Voxel,
{
    let chunk_min_y = chunk_origin.y;
    let chunk_max_y = chunk_origin.y + CHUNK_SIZE as i32 - 1;

    // 1. Surface & Marine Features (evaluated per-column deterministically for vertical chunk seamlessness)
    for lz in 0..CHUNK_SIZE {
        let wz = chunk_origin.z + lz as i32;
        for lx in 0..CHUNK_SIZE {
            let wx = chunk_origin.x + lx as i32;
            let col = columns[lz * CHUNK_SIZE + lx];
            let surface_y = col.terrain_height;

            // Skip columns whose entire surface/marine/bamboo/cactus span cannot touch this vertical chunk
            let water_top = col.water_level.unwrap_or(surface_y);
            let max_feature_y = surface_y.max(water_top) + 7;
            if chunk_min_y > max_feature_y || chunk_max_y < surface_y - 1 {
                continue;
            }

            let ground = voxel_at(wx, surface_y, wz, col);
            if ground.is_empty() || ground.is_fluid() || !ground.is_solid_opaque() {
                continue;
            }

            // Forest Moss ground patches (`MossForest`) across wooded & lush biomes
            // Evaluated before the `surface_shape != Full` skip so patches flow seamlessly
            // across sculpted terrain slabs and stairs too.
            let mut is_moss_patch = false;
            if !col.is_beach
                && !col.is_cliff
                && col.water_level.is_none_or(|wl| surface_y >= wl)
                && ground.is_grass_soil()
                && matches!(
                    col.biome,
                    BiomeType::VerdantWoods
                        | BiomeType::AutumnForest
                        | BiomeType::MistyWoods
                        | BiomeType::SakuraGrove
                        | BiomeType::Grasslands
                        | BiomeType::FlowerMeadow
                        | BiomeType::WillowMarsh
                        | BiomeType::MangroveSwamp
                        | BiomeType::Rainforest
                        | BiomeType::BambooGrove
                        | BiomeType::Taiga
                )
            {
                let moss_macro = patch_noise(wx, wz, 18.0, seed ^ 0x4055_A11C);
                let moss_detail = patch_noise(wx, wz, 5.5, seed ^ 0x4055_B22D);
                let macro_thresh = if matches!(
                    col.biome,
                    BiomeType::WillowMarsh
                        | BiomeType::MangroveSwamp
                        | BiomeType::MistyWoods
                        | BiomeType::Rainforest
                ) {
                    0.56
                } else {
                    0.70
                };
                if moss_macro > macro_thresh && moss_detail > 0.50 {
                    let surf_ly = surface_y - chunk_min_y;
                    if (0..CHUNK_SIZE as i32).contains(&surf_ly) {
                        let sidx = chunk_idx(lx, surf_ly as usize, lz);
                        if voxels[sidx].is_solid_opaque() {
                            voxels[sidx] = Voxel::MossForest;
                            is_moss_patch = true;
                        }
                    }
                }
            }

            // Never place surface features on sculpted terrain slopes (slabs/stairs)
            if col.surface_shape != BlockShape::Full {
                continue;
            }

            // --- 20.4: MARINE & AQUATIC SCATTER ---
            if let Some(wl) = col.water_level
                && surface_y < wl {
                    let depth = wl - surface_y;
                    populate_marine_column(
                        voxels,
                        chunk_shapes,
                        chunk_min_y,
                        lx,
                        lz,
                        wx,
                        wz,
                        surface_y,
                        wl,
                        depth,
                        ground,
                        col,
                        seed,
                    );
                    continue;
                }

            // --- SURFACE FEATURES (above water) ---
            let h = hash2d(wx, wz, seed ^ 0x4F1B_BCDC);
            let roll = hash_f32(h);
            let orient = ((wx.wrapping_mul(31) ^ wz.wrapping_mul(17)) & 3).unsigned_abs() as u8;
            let place_y = surface_y + 1;

            // Check if the air slot immediately above surface is actually air (skip cave openings)
            let above_ground = voxel_at(wx, place_y, wz, col);
            if !above_ground.is_empty() {
                continue;
            }

            // Skip if trees, buttress roots, or under-canopy Leaf Litter already occupied `place_y`
            // (prevents 2-block-tall flora top halves from spawning floating at `place_y + 1`)
            let place_ly = place_y - chunk_min_y;
            if place_ly >= 0 && place_ly < CHUNK_SIZE as i32 {
                let idx = lx + lz * CHUNK_SIZE + place_ly as usize * CHUNK_SIZE * CHUNK_SIZE;
                if !voxels[idx].is_empty() {
                    continue;
                }
            }

            // --- 20.1: GEOLOGICAL SCATTER (Rubble, Pebbles, Stick Piles) ---
            // Surface Rubble on cliffs, rocky biomes, bare stone, and light scatter across plains
            let rubble_chance = surface_rubble_chance(col, ground);
            if roll < rubble_chance {
                let rubble = matching_rubble_for(ground, col.biome, h);
                set_air_only_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    place_y,
                    lz,
                    rubble,
                    BlockShape::Rubble,
                    orient,
                );
                continue;
            }

            // Loose Pebbles (1..=4 stacked) on beaches, gravel beaches, riverbanks, and sparse plains
            let pebble_chance = surface_pebble_chance(col);
            let h_peb = hash2d(wx, wz, seed ^ 0x1337_BEEF);
            if hash_f32(h_peb) < pebble_chance {
                let stack_idx = if (h_peb >> 8).is_multiple_of(4) {
                    (((h_peb >> 10) % 3) + 1) as u8 // 2..=4 pebbles
                } else {
                    0 // 1 pebble
                };
                let pebble_orient = (orient & 0x03) | (stack_idx << 2);
                let pebble_voxel = matching_pebble_for(ground, col.biome, h_peb);
                set_air_only_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    place_y,
                    lz,
                    pebble_voxel,
                    BlockShape::Pebble,
                    pebble_orient,
                );
                continue;
            }

            // Forest Floor Stick Piles & Leaf Litter patches in woodland biomes
            if is_woodland_biome(col.biome) && ground.is_fertile_soil() {
                let h_stick = hash2d(wx, wz, seed ^ 0x571C_C0DE);
                if hash_f32(h_stick) < 0.0055 {
                    set_air_only_in_chunk(
                        voxels,
                        chunk_shapes,
                        chunk_min_y,
                        lx,
                        place_y,
                        lz,
                        Voxel::StickPile,
                        BlockShape::StickPile,
                        orient,
                    );
                    continue;
                }

                // Clustered Leaf Litter patches on temperate/deciduous woodland floors
                if matches!(
                    col.biome,
                    BiomeType::VerdantWoods
                        | BiomeType::AutumnForest
                        | BiomeType::MistyWoods
                        | BiomeType::Grasslands
                        | BiomeType::FlowerMeadow
                        | BiomeType::WillowMarsh
                        | BiomeType::MangroveSwamp
                        | BiomeType::Rainforest
                        | BiomeType::BambooGrove
                ) {
                    let litter_patch = patch_noise(wx, wz, 14.0, seed ^ 0x1EAF_F00D);
                    if litter_patch > 0.66 {
                        let h_litter = hash2d(wx, wz, seed ^ 0x1EAF_5EED);
                        if hash_f32(h_litter) < 0.09 {
                            let facing = (h_litter & 0x03) as u8;
                            let seg_idx: u8 = if litter_patch > 0.84 {
                                3
                            } else if litter_patch > 0.77 {
                                2
                            } else if litter_patch > 0.71 {
                                1
                            } else {
                                0
                            };
                            set_air_only_in_chunk(
                                voxels,
                                chunk_shapes,
                                chunk_min_y,
                                lx,
                                place_y,
                                lz,
                                Voxel::VegeLeafLitter,
                                BlockShape::FlatPad,
                                facing | (seg_idx << 2),
                            );
                            continue;
                        }
                    }
                }
            }

            // Spawn Moss Carpet & Mossgrass naturally on top of Forest Moss patches
            if is_moss_patch || ground == Voxel::MossForest {
                let h_mg = hash2d(wx, wz, seed ^ 0x4055_67A5);
                let mg_roll = hash_f32(h_mg);
                if mg_roll < 0.16 {
                    set_air_only_in_chunk(
                        voxels,
                        chunk_shapes,
                        chunk_min_y,
                        lx,
                        place_y,
                        lz,
                        Voxel::MossCarpet,
                        BlockShape::Carpet,
                        0,
                    );
                    continue;
                } else if mg_roll < 0.42 {
                    set_air_only_in_chunk(
                        voxels,
                        chunk_shapes,
                        chunk_min_y,
                        lx,
                        place_y,
                        lz,
                        Voxel::VegeMossgrass,
                        BlockShape::CrossBillboard,
                        0,
                    );
                    continue;
                }
            } else if matches!(
                ground,
                Voxel::MossyCobbledAndesite
                    | Voxel::MossyCobbledArgillite
                    | Voxel::MossyCobbledBasalt
                    | Voxel::MossyCobbledFlintstone
                    | Voxel::MossyCobbledGabbro
                    | Voxel::MossyCobbledGranite
                    | Voxel::MossyCobbledLimestone
                    | Voxel::MossyCobbledMarble
            ) {
                let h_mc = hash2d(wx, wz, seed ^ 0x4055_CA49);
                if hash_f32(h_mc) < 0.18 {
                    set_air_only_in_chunk(
                        voxels,
                        chunk_shapes,
                        chunk_min_y,
                        lx,
                        place_y,
                        lz,
                        Voxel::MossCarpet,
                        BlockShape::Carpet,
                        0,
                    );
                    continue;
                }
            }

            // --- 20.3: ANCESTRAL WILD CROPS (clustered rare patches) ---
            // Never spawn dryland wild crops (like pumpkins/wheat) in the middle of beaches or gravel beaches!
            if let Some((bot, top_opt)) = sample_wild_crop_column(wx, wz, ground, col, seed) {
                let shape = bot.default_shape();
                set_air_only_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    place_y,
                    lz,
                    bot,
                    shape,
                    0,
                );
                if let Some(top) = top_opt {
                    set_air_only_in_chunk(
                        voxels,
                        chunk_shapes,
                        chunk_min_y,
                        lx,
                        place_y + 1,
                        lz,
                        top,
                        BlockShape::CrossBillboard,
                        0,
                    );
                }
                continue;
            }

            // --- 20.2: HERBACEOUS FLORA, FLOWERS, CACTI & BAMBOO (light & open density) ---
            populate_surface_flora_column(
                voxels,
                chunk_shapes,
                chunk_min_y,
                lx,
                lz,
                wx,
                wz,
                place_y,
                ground,
                col,
                seed,
            );
        }
    }
}

/// Lightweight surface feature classification for horizon LOD meshes.
#[derive(Clone, Copy, Debug)]
pub enum LodFloraKind {
    RubbleBox(Voxel),
    TallBox {
        voxel: Voxel,
        height: f32,
        half_width: f32,
    },
    CrossPlant {
        bot: Voxel,
        top: Option<Voxel>,
    },
    FlatCarpet(Voxel),
}

/// Evaluates lightweight LOD props (rubble, boulders/crops, cacti, bamboo, bushes, and flowers)
/// for horizon chunks without generating full 3D chunks.
pub fn sample_lod_surface_prop(
    wx: i32,
    wz: i32,
    ground: Voxel,
    col: TerrainColumn,
    seed: u32,
    is_lod1: bool,
) -> Option<LodFloraKind> {
    if col.surface_shape != BlockShape::Full
        || col.water_level.is_some_and(|wl| col.terrain_height < wl)
        || !ground.is_solid_opaque()
        || ground.is_fluid()
        || ground.is_empty()
    {
        return None;
    }

    let h = hash2d(wx, wz, seed ^ 0x4F1B_BCDC);
    let roll = hash_f32(h);

    if roll < surface_rubble_chance(col, ground) {
        return if is_lod1 {
            Some(LodFloraKind::RubbleBox(matching_rubble_for(ground, col.biome, h)))
        } else {
            None
        };
    }

    if is_lod1 {
        let h_peb = hash2d(wx, wz, seed ^ 0x1337_BEEF);
        if hash_f32(h_peb) < surface_pebble_chance(col) {
            return None;
        }
        if is_woodland_biome(col.biome) && ground.is_fertile_soil() {
            let h_stick = hash2d(wx, wz, seed ^ 0x571C_C0DE);
            if hash_f32(h_stick) < 0.0055 {
                return None;
            }
        }
        if let Some((bot, top_opt)) = sample_wild_crop_column(wx, wz, ground, col, seed) {
            if matches!(bot, Voxel::WildPumpkin | Voxel::WildMelon) {
                return Some(LodFloraKind::TallBox {
                    voxel: bot,
                    height: 0.75,
                    half_width: 0.38,
                });
            }
            return Some(LodFloraKind::CrossPlant { bot, top: top_opt });
        }
    }

    let (decision, h_flora) = select_surface_flora_column(wx, wz, ground, col, seed, !is_lod1)?;

    match decision {
        SurfaceFloraDecision::Cactus(height) => Some(LodFloraKind::TallBox {
            voxel: Voxel::VegeCactus,
            height: height as f32,
            half_width: if is_lod1 { 0.38 } else { 0.42 },
        }),
        SurfaceFloraDecision::Bamboo(height) => Some(LodFloraKind::TallBox {
            voxel: Voxel::BambooLeaves,
            height: height as f32,
            half_width: if is_lod1 { 0.35 } else { 0.38 },
        }),
        SurfaceFloraDecision::FlatPad(voxel) => is_lod1.then_some(LodFloraKind::FlatCarpet(voxel)),
        SurfaceFloraDecision::Cross { bot, top } => {
            if !is_lod1 {
                return None;
            }
            // Thin single-block wildgrass tufts by 50% in Lod1 while keeping 100% of bushes, ferns, and flowers
            if top.is_none()
                && matches!(
                    bot,
                    Voxel::VegeWildgrass
                        | Voxel::VegeDrygrass
                        | Voxel::VegeBluffGrass
                        | Voxel::VegeMossgrass
                        | Voxel::VegeArcticGrass
                        | Voxel::VegeArcticMoss
                )
                && ((h_flora >> 15) & 1) != 0
            {
                return None;
            }
            Some(LodFloraKind::CrossPlant { bot, top })
        }
    }
}

