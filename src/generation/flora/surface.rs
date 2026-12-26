use super::*;
use crate::{
    generation::{biome::BiomeType, generator::TerrainColumn},
    world::{BlockShape, Voxel},
};

#[derive(Clone, Copy)]
pub(super) enum SurfaceFloraDecision {
    Cactus(i32),
    Bamboo(i32),
    #[allow(dead_code)]
    FlatPad(Voxel),
    Cross {
        bot: Voxel,
        top: Option<Voxel>,
    },
}

pub(super) fn select_surface_flora_column(
    wx: i32,
    wz: i32,
    ground: Voxel,
    col: TerrainColumn,
    seed: u32,
    skip_small_patches: bool,
) -> Option<(SurfaceFloraDecision, u32)> {
    let h = hash2d(wx, wz, seed ^ 0xF107_A123);
    let roll = hash_f32(h);

    if skip_small_patches {
        return match col.biome {
            BiomeType::Desert | BiomeType::Badlands | BiomeType::HighlandPlateau => {
                if ground.is_sandy_soil() && roll < 0.0025 {
                    let height = 1 + ((h >> 8) % 3) as i32;
                    Some((SurfaceFloraDecision::Cactus(height), h))
                } else {
                    None
                }
            }
            BiomeType::BambooGrove => {
                if ground.is_fertile_soil() && roll < 0.085 {
                    let height = 3 + ((h >> 8) % 5) as i32;
                    Some((SurfaceFloraDecision::Bamboo(height), h))
                } else {
                    None
                }
            }
            BiomeType::Rainforest | BiomeType::MangroveSwamp => {
                if ground.is_fertile_soil() {
                    let bamboo_patch = patch_noise(wx, wz, 20.0, seed ^ 0xBA3B_0000);
                    if bamboo_patch > 0.74 && roll < 0.025 {
                        let height = 3 + ((h >> 8) % 4) as i32;
                        Some((SurfaceFloraDecision::Bamboo(height), h))
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => None,
        };
    }

    let grass_patch = patch_noise(wx, wz, 18.0, seed ^ 0x67A5_5111);

    // Tundra Grass Ground (`TundraGrass`):
    // Always prioritize spawning the pre-colored `VegeArcticMoss` and `VegeArcticGrass`!
    if ground == Voxel::TundraGrass {
        if grass_patch > 0.26 && roll < 0.12 {
            let vox = match (h >> 8) % 6 {
                0..=2 => Voxel::VegeTundraWildgrass,
                3 | 4 => Voxel::VegeArcticMossgrass,
                _ => Voxel::VegeTundraBush,
            };
            return Some((
                SurfaceFloraDecision::Cross {
                    bot: vox,
                    top: None,
                },
                h,
            ));
        }
        return None;
    }

    // Coastal beaches & GravelBeach: Dry Wildgrass & sparse Sea Oats on sand, plus hardy grass patches on dirty gravel
    if col.is_beach
        || matches!(
            col.biome,
            BiomeType::SandyBeach | BiomeType::GravelBeach | BiomeType::CoralReefs
        )
    {
        if matches!(ground, Voxel::GravelDirty) && grass_patch > 0.36 && roll < 0.095 {
            let vox = match (h >> 8) % 3 {
                0 => Voxel::VegeWildgrass,
                1 => Voxel::VegeDrygrass,
                _ => Voxel::VegeSandyShrub,
            };
            return Some((
                SurfaceFloraDecision::Cross {
                    bot: vox,
                    top: None,
                },
                h,
            ));
        } else if ground.is_sandy_soil() && grass_patch > 0.60 && roll < 0.015 {
            return Some((
                SurfaceFloraDecision::Cross {
                    bot: Voxel::VegeSeaOatsBody,
                    top: Some(Voxel::VegeSeaOatsTip),
                },
                h,
            ));
        } else if ground.is_sandy_soil() && grass_patch > 0.30 && roll < 0.030 {
            return Some((
                SurfaceFloraDecision::Cross {
                    bot: Voxel::VegeDrygrass,
                    top: None,
                },
                h,
            ));
        }
        return None;
    }

    // Riverbank / Wetland Cattails
    let is_wetland = matches!(
        col.biome,
        BiomeType::WillowMarsh | BiomeType::MangroveSwamp | BiomeType::Mudflats
    );
    let cattail_prob = if is_wetland { 0.026 } else { 0.032 };
    if (col.river_factor > 0.14 || col.is_lake || is_wetland)
        && roll < cattail_prob
        && Voxel::VegeCattailBody.can_be_placed_on_ground(ground)
    {
        return Some((
            SurfaceFloraDecision::Cross {
                bot: Voxel::VegeCattailBody,
                top: Some(Voxel::VegeCattailTip),
            },
            h,
        ));
    }

    match col.biome {
        // --- DESERTS & ARID BADLANDS ---
        BiomeType::Desert | BiomeType::Badlands | BiomeType::HighlandPlateau => {
            if ground.is_sandy_soil() {
                if roll < 0.0025 {
                    let height = 1 + ((h >> 8) % 3) as i32;
                    return Some((SurfaceFloraDecision::Cactus(height), h));
                } else if roll < 0.012 {
                    let vox = match (h >> 12) % 5 {
                        0 => Voxel::VegeDeadBush,
                        1 => Voxel::VegeCactusBarrel,
                        2 => Voxel::VegeCactusPrickly,
                        _ => Voxel::VegeDrygrass,
                    };
                    return Some((
                        SurfaceFloraDecision::Cross {
                            bot: vox,
                            top: None,
                        },
                        h,
                    ));
                }
            }
            None
        }

        // --- SAVANNA & VOLCANIC WASTES ---
        BiomeType::Savanna | BiomeType::VolcanicWastes => {
            if roll < 0.085 && grass_patch > 0.34 {
                let vox = match (h >> 8) % 3 {
                    0 => Voxel::VegeDrygrass,
                    1 => Voxel::VegeSandyShrub,
                    _ => Voxel::VegeDeadBush,
                };
                if vox.can_be_placed_on_ground(ground) {
                    return Some((
                        SurfaceFloraDecision::Cross {
                            bot: vox,
                            top: None,
                        },
                        h,
                    ));
                }
            }
            None
        }

        // --- MISTY WOODS (dark Mirkwood floor: ferns, mossgrass, mushrooms, bracken) ---
        BiomeType::MistyWoods => {
            if ground.is_fertile_soil() && roll < 0.11 {
                let decision = match (h >> 8) % 5 {
                    0 | 1 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeFern,
                        top: None,
                    },
                    2 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeBracken,
                        top: None,
                    },
                    3 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeMossgrass,
                        top: None,
                    },
                    _ => SurfaceFloraDecision::Cross {
                        bot: Voxel::MushroomPorcini,
                        top: None,
                    },
                };
                return Some((decision, h));
            }
            None
        }

        // --- FLOWER MEADOW & GRASSLANDS ---
        BiomeType::FlowerMeadow | BiomeType::Grasslands => {
            if roll < 0.085 && grass_patch > 0.34 && ground.is_fertile_soil() {
                let vox = match (h >> 12) % 4 {
                    0 | 1 => Voxel::VegeWildgrass,
                    2 => Voxel::VegeFern,
                    _ => Voxel::VegeBush,
                };
                return Some((
                    SurfaceFloraDecision::Cross {
                        bot: vox,
                        top: None,
                    },
                    h,
                ));
            }
            None
        }

        // --- SAKURA GROVE ---
        BiomeType::SakuraGrove => {
            if roll < 0.070 && grass_patch > 0.34 && ground.is_fertile_soil() {
                let vox = if (h >> 12).is_multiple_of(3) {
                    Voxel::VegeFern
                } else {
                    Voxel::VegeWildgrass
                };
                return Some((
                    SurfaceFloraDecision::Cross {
                        bot: vox,
                        top: None,
                    },
                    h,
                ));
            }
            None
        }

        // --- BAMBOO GROVE ---
        BiomeType::BambooGrove => {
            if ground.is_fertile_soil() {
                if roll < 0.085 {
                    let height = 3 + ((h >> 8) % 5) as i32;
                    return Some((SurfaceFloraDecision::Bamboo(height), h));
                } else if roll < 0.14 {
                    let vox = if ((h >> 10) & 1) == 0 {
                        Voxel::VegeFern
                    } else {
                        Voxel::VegeBush
                    };
                    return Some((
                        SurfaceFloraDecision::Cross {
                            bot: vox,
                            top: None,
                        },
                        h,
                    ));
                }
            }
            None
        }

        // --- TROPICAL RAINFORESTS ---
        BiomeType::Rainforest => {
            if ground.is_fertile_soil() {
                let bamboo_patch = patch_noise(wx, wz, 20.0, seed ^ 0xBA3B_0000);
                if bamboo_patch > 0.74 && roll < 0.025 {
                    let height = 3 + ((h >> 8) % 4) as i32;
                    return Some((SurfaceFloraDecision::Bamboo(height), h));
                } else if roll < 0.11 {
                    let decision = match (h >> 10) % 5 {
                        0 => SurfaceFloraDecision::Cross {
                            bot: Voxel::VegeJungleFernBody,
                            top: Some(Voxel::VegeJungleFernTip),
                        },
                        1 => SurfaceFloraDecision::Cross {
                            bot: Voxel::VegeFern,
                            top: None,
                        },
                        2 => SurfaceFloraDecision::Cross {
                            bot: Voxel::VegeBush,
                            top: None,
                        },
                        3 => SurfaceFloraDecision::Cross {
                            bot: Voxel::VegeMossgrass,
                            top: None,
                        },
                        _ => SurfaceFloraDecision::Cross {
                            bot: Voxel::VegeBush,
                            top: None,
                        },
                    };
                    return Some((decision, h));
                }
            }
            None
        }

        // --- SWAMPS & FRESHWATER SHORES ---
        BiomeType::WillowMarsh | BiomeType::MangroveSwamp | BiomeType::Mudflats => {
            if ground.is_fertile_soil() && roll < 0.095 {
                let vox = match (h >> 8) % 4 {
                    0 => Voxel::VegeFern,
                    1 | 2 => Voxel::VegeMossgrass,
                    _ => Voxel::MushroomPorcini,
                };
                return Some((
                    SurfaceFloraDecision::Cross {
                        bot: vox,
                        top: None,
                    },
                    h,
                ));
            }
            None
        }

        // --- TUNDRA & TAIGA (Featuring Arctic Moss & Arctic Grass!) ---
        BiomeType::Tundra | BiomeType::Taiga => {
            if ground.is_fertile_soil() && roll < 0.085 {
                let vox = match (h >> 8) % 8 {
                    0 | 1 => Voxel::VegeTundraWildgrass,
                    2 | 3 => Voxel::VegeArcticMossgrass,
                    4 => Voxel::VegeTundraBush,
                    5 => Voxel::VegeBracken,
                    6 => Voxel::MushroomAmanita,
                    _ => Voxel::MushroomPorcini,
                };
                return Some((
                    SurfaceFloraDecision::Cross {
                        bot: vox,
                        top: None,
                    },
                    h,
                ));
            }
            None
        }

        // --- FROZEN / GEOTHERMAL / AQUATIC (barren surface flora) ---
        BiomeType::Glacier
        | BiomeType::GeothermalBasin
        | BiomeType::ColdOcean
        | BiomeType::WarmOcean
        | BiomeType::CoralReefs => None,

        // --- TEMPERATE FORESTS & WOODLANDS (VerdantWoods, AutumnForest, AlpinePeaks) ---
        BiomeType::VerdantWoods | BiomeType::AutumnForest | BiomeType::AlpinePeaks => {
            if !ground.is_fertile_soil() {
                return None;
            }
            if grass_patch > 0.32 && roll < 0.095 {
                let decision = match (h >> 12) % 5 {
                    0 | 1 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeWildgrass,
                        top: None,
                    },
                    2 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeSilvergrassBody,
                        top: Some(Voxel::VegeSilvergrassTip),
                    },
                    3 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeFern,
                        top: None,
                    },
                    _ => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeBush,
                        top: None,
                    },
                };
                return Some((decision, h));
            }
            None
        }

        // Beaches already handled above
        BiomeType::SandyBeach | BiomeType::GravelBeach => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn populate_surface_flora_column(
    voxels: &mut [Voxel],
    chunk_shapes: &mut Vec<(usize, BlockShape, u8)>,
    chunk_min_y: i32,
    lx: usize,
    lz: usize,
    wx: i32,
    wz: i32,
    place_y: i32,
    ground: Voxel,
    col: TerrainColumn,
    seed: u32,
) {
    let Some((decision, h)) = select_surface_flora_column(wx, wz, ground, col, seed, false) else {
        return;
    };

    match decision {
        SurfaceFloraDecision::Cactus(height) => {
            for dy in 0..height {
                set_air_only_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    place_y + dy,
                    lz,
                    Voxel::WildCactus,
                    BlockShape::Cactus,
                    0,
                );
            }
            let _ = h;
        }
        SurfaceFloraDecision::Bamboo(height) => {
            for dy in 0..height {
                set_air_only_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    place_y + dy,
                    lz,
                    Voxel::WildBambooStalk,
                    BlockShape::Bamboo,
                    0,
                );
            }
        }
        SurfaceFloraDecision::FlatPad(vox) => {
            set_air_only_in_chunk(
                voxels,
                chunk_shapes,
                chunk_min_y,
                lx,
                place_y,
                lz,
                vox,
                BlockShape::FlatPad,
                0,
            );
        }
        SurfaceFloraDecision::Cross { bot, top } => {
            set_air_only_in_chunk(
                voxels,
                chunk_shapes,
                chunk_min_y,
                lx,
                place_y,
                lz,
                bot,
                BlockShape::CrossBillboard,
                0,
            );
            if let Some(top_vox) = top {
                set_air_only_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    place_y + 1,
                    lz,
                    top_vox,
                    BlockShape::CrossBillboard,
                    0,
                );
            }
        }
    }
}
