use super::*;
use crate::{
    generation::{biome::BiomeType, generator::TerrainColumn},
    world::{BlockShape, Voxel},
};

#[derive(Clone, Copy)]
pub(super) enum SurfaceFloraDecision {
    Cactus(i32),
    Bamboo(i32),
    FlatPad(Voxel),
    Cross { bot: Voxel, top: Option<Voxel> },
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

    let flower_patch = patch_noise(wx, wz, 16.0, seed ^ 0xF10E_5555);
    let grass_patch = patch_noise(wx, wz, 18.0, seed ^ 0x67A5_5111);

    // Tundra Grass Ground (`TundraGrass`):
    // Always prioritize spawning the pre-colored `VegeArcticMoss` and `VegeArcticGrass`!
    if ground == Voxel::TundraGrass {
        if grass_patch > 0.26 && roll < 0.12 {
            let vox = match (h >> 8) % 6 {
                0..=2 => Voxel::VegeArcticGrass,
                3 | 4 => Voxel::VegeArcticMoss,
                _ => Voxel::VegeFern,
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
            let vox = match (h >> 8) % 4 {
                0 | 1 => Voxel::VegeWildgrass,
                2 => Voxel::VegeDrygrass,
                _ => Voxel::VegeBluffGrass,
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
                    bot: Voxel::VegeSeaOatsBottom,
                    top: Some(Voxel::VegeSeaOatsTop),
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
        && Voxel::VegeCattailBottom.can_be_placed_on_ground(ground)
    {
        return Some((
            SurfaceFloraDecision::Cross {
                bot: Voxel::VegeCattailBottom,
                top: Some(Voxel::VegeCattailTop),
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
                        1 => Voxel::VegeBarrelCactus,
                        2 => Voxel::VegePricklyPearCactus,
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
                let vox = match (h >> 8) % 5 {
                    0 | 1 => Voxel::VegeDrygrass,
                    2 => Voxel::VegeBluffGrass,
                    3 => Voxel::VegeRedShrub,
                    _ => Voxel::FlowerGlobeMallow,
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
                let decision = match (h >> 8) % 6 {
                    0 | 1 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeFern,
                        top: None,
                    },
                    2 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeTallFernBottom,
                        top: Some(Voxel::VegeTallFernTop),
                    },
                    3 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeBracken,
                        top: None,
                    },
                    4 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeMossgrass,
                        top: None,
                    },
                    _ => SurfaceFloraDecision::Cross {
                        bot: Voxel::FungiPorcini,
                        top: None,
                    },
                };
                return Some((decision, h));
            }
            None
        }

        // --- FLOWER MEADOW & GRASSLANDS ---
        BiomeType::FlowerMeadow | BiomeType::Grasslands => {
            let flower_thresh = if col.biome == BiomeType::FlowerMeadow {
                0.35
            } else {
                0.50
            };
            let flower_prob = if col.biome == BiomeType::FlowerMeadow {
                0.085
            } else {
                0.055
            };
            if flower_patch > flower_thresh && roll < flower_prob {
                let species = (hash2d(wx.div_euclid(8), wz.div_euclid(8), seed ^ 0xB100_0001)
                    + ((h >> 10) % 2))
                    % 12;
                let (bot, top_opt) = match species {
                    0 => (Voxel::FlowerPoppy, None),
                    1 => (Voxel::FlowerDandelion, None),
                    2 => (Voxel::FlowerCornflower, None),
                    3 => (Voxel::FlowerOxeyeDaisy, None),
                    4 => (Voxel::FlowerOrangeTulip, None),
                    5 => (Voxel::FlowerPinkTulip, None),
                    6 => (Voxel::FlowerAllium, None),
                    7 => (Voxel::FlowerLavender, None),
                    8 => (Voxel::FlowerIris, None),
                    9 => (Voxel::FlowerLilacBottom, Some(Voxel::FlowerLilacTop)),
                    10 => (Voxel::FlowerPeonyBottom, Some(Voxel::FlowerPeonyTop)),
                    _ => (Voxel::FlowerRoseBushBottom, Some(Voxel::FlowerRoseBushTop)),
                };
                if bot.can_be_placed_on_ground(ground) {
                    return Some((SurfaceFloraDecision::Cross { bot, top: top_opt }, h));
                }
            } else if roll < 0.085 && grass_patch > 0.34 && ground.is_fertile_soil() {
                let vox = if (h >> 12).is_multiple_of(4) {
                    Voxel::FlowerDandelion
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

        // --- SAKURA GROVE ---
        BiomeType::SakuraGrove => {
            if flower_patch > 0.50 && roll < 0.060 && ground.is_fertile_soil() {
                let vox = if (h >> 8).is_multiple_of(4) {
                    Voxel::FlowerOxeyeDaisy
                } else {
                    Voxel::FlowerPinkTulip
                };
                return Some((
                    SurfaceFloraDecision::Cross {
                        bot: vox,
                        top: None,
                    },
                    h,
                ));
            } else if roll < 0.070 && grass_patch > 0.34 && ground.is_fertile_soil() {
                if (h >> 12).is_multiple_of(3) {
                    return Some((SurfaceFloraDecision::FlatPad(Voxel::FlowerClover), h));
                }
                return Some((
                    SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeWildgrass,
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
                            bot: Voxel::VegeTallJungleFernBottom,
                            top: Some(Voxel::VegeTallJungleFernTop),
                        },
                        1 => SurfaceFloraDecision::Cross {
                            bot: Voxel::VegeFern,
                            top: None,
                        },
                        2 => SurfaceFloraDecision::Cross {
                            bot: Voxel::FlowerHibiscus,
                            top: None,
                        },
                        3 => SurfaceFloraDecision::Cross {
                            bot: Voxel::FlowerOrchid,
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
                let vox = match (h >> 8) % 5 {
                    0 | 1 => Voxel::FlowerBlueOrchid,
                    2 => Voxel::VegeFern,
                    3 => Voxel::VegeMossgrass,
                    _ => Voxel::FungiPorcini,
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
                    0 | 1 => Voxel::VegeArcticGrass,
                    2 | 3 => Voxel::VegeArcticMoss,
                    4 => Voxel::VegeFern,
                    5 => Voxel::VegeBracken,
                    6 => Voxel::FungiAmanita,
                    _ => Voxel::FungiPorcini,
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
            if flower_patch > 0.68 && roll < 0.025 {
                if ((h >> 8) % 8) == 2 {
                    return Some((SurfaceFloraDecision::FlatPad(Voxel::FlowerClover), h));
                }
                let (bot, top_opt) = match (h >> 8) % 8 {
                    0 => (Voxel::FlowerDandelion, None),
                    1 => (Voxel::FlowerPoppy, None),
                    3 => (Voxel::FlowerMarigold, None),
                    4 => (Voxel::FlowerLilyOfTheValley, None),
                    5 => (Voxel::FlowerFoxgloveBottom, Some(Voxel::FlowerFoxgloveTop)),
                    6 => (
                        Voxel::FlowerBlueHydrangeaBottom,
                        Some(Voxel::FlowerBlueHydrangeaTop),
                    ),
                    _ => (
                        Voxel::FlowerSnapdragonBottom,
                        Some(Voxel::FlowerSnapdragonTop),
                    ),
                };
                return Some((SurfaceFloraDecision::Cross { bot, top: top_opt }, h));
            } else if grass_patch > 0.32 && roll < 0.095 {
                let decision = match (h >> 12) % 6 {
                    0 | 1 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeWildgrass,
                        top: None,
                    },
                    2 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeTallWildgrassBottom,
                        top: Some(Voxel::VegeTallWildgrassTop),
                    },
                    3 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeFern,
                        top: None,
                    },
                    4 => SurfaceFloraDecision::Cross {
                        bot: Voxel::VegeTallFernBottom,
                        top: Some(Voxel::VegeTallFernTop),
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
                    Voxel::VegeCactus,
                    BlockShape::Cactus,
                    0,
                );
            }
            if (h >> 13).is_multiple_of(3) {
                set_air_only_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    place_y + height,
                    lz,
                    Voxel::FlowerCactusFlower,
                    BlockShape::CrossBillboard,
                    0,
                );
            }
        }
        SurfaceFloraDecision::Bamboo(height) => {
            for dy in 0..height {
                let vox = if dy + 1 >= height - 1 {
                    Voxel::BambooLeaves
                } else {
                    Voxel::BambooStalk
                };
                set_air_only_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    place_y + dy,
                    lz,
                    vox,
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
