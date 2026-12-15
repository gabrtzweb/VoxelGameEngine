use super::*;
use crate::{
    generation::{biome::BiomeType, generator::TerrainColumn},
    world::Voxel,
};

pub(super) fn rock_family_for(ground: Voxel, biome: BiomeType, h: u32, is_pebble: bool) -> Voxel {
    let ground_rock = match ground {
        Voxel::Andesite | Voxel::CobbledAndesite | Voxel::MossyCobbledAndesite => {
            Some(Voxel::Andesite)
        }
        Voxel::Argillite | Voxel::CobbledArgillite | Voxel::MossyCobbledArgillite => {
            Some(Voxel::Argillite)
        }
        Voxel::Basalt | Voxel::CobbledBasalt | Voxel::MossyCobbledBasalt | Voxel::Obsidian => {
            Some(Voxel::Basalt)
        }
        Voxel::Flintstone | Voxel::CobbledFlintstone | Voxel::MossyCobbledFlintstone => {
            Some(Voxel::Flintstone)
        }
        Voxel::Gabbro | Voxel::CobbledGabbro | Voxel::MossyCobbledGabbro => Some(Voxel::Gabbro),
        Voxel::Granite | Voxel::CobbledGranite | Voxel::MossyCobbledGranite => Some(Voxel::Granite),
        Voxel::Limestone | Voxel::CobbledLimestone | Voxel::MossyCobbledLimestone => {
            Some(Voxel::Limestone)
        }
        Voxel::Marble | Voxel::CobbledMarble | Voxel::MossyCobbledMarble => Some(Voxel::Marble),
        _ => None,
    };
    if let Some(rock) = ground_rock {
        return rock;
    }

    // Keep starter Flintstone pebbles & occasional rubble findable across common biomes
    if is_pebble
        && !matches!(
            biome,
            BiomeType::VolcanicWastes | BiomeType::GeothermalBasin
        )
        && (h >> 14).is_multiple_of(4)
    {
        return Voxel::Flintstone;
    }
    if !is_pebble
        && matches!(
            biome,
            BiomeType::Grasslands
                | BiomeType::FlowerMeadow
                | BiomeType::VerdantWoods
                | BiomeType::Taiga
                | BiomeType::GravelBeach
                | BiomeType::Mudflats
        )
        && (h >> 14).is_multiple_of(10)
    {
        return Voxel::Flintstone;
    }

    match biome {
        BiomeType::GravelBeach | BiomeType::Mudflats => {
            if (h >> 11).is_multiple_of(2) {
                Voxel::Flintstone
            } else {
                Voxel::Andesite
            }
        }
        BiomeType::SandyBeach | BiomeType::CoralReefs | BiomeType::WarmOcean => {
            if (h >> 11).is_multiple_of(5) {
                Voxel::Flintstone
            } else {
                Voxel::Limestone
            }
        }
        BiomeType::ColdOcean | BiomeType::Glacier => {
            if (h >> 12).is_multiple_of(2) {
                Voxel::Gabbro
            } else {
                Voxel::Andesite
            }
        }
        _ => match biome.config().primary_stone {
            r @ (Voxel::Andesite
            | Voxel::Argillite
            | Voxel::Basalt
            | Voxel::Flintstone
            | Voxel::Gabbro
            | Voxel::Granite
            | Voxel::Limestone
            | Voxel::Marble) => r,
            _ => Voxel::Granite,
        },
    }
}

/// Maps a host rock or biome geology to its matching surface rubble variant.
pub(super) fn matching_rubble_for(ground: Voxel, biome: BiomeType, h: u32) -> Voxel {
    match rock_family_for(ground, biome, h, false) {
        Voxel::Andesite => Voxel::AndesiteRubble,
        Voxel::Argillite => Voxel::ArgilliteRubble,
        Voxel::Basalt => Voxel::BasaltRubble,
        Voxel::Flintstone => Voxel::FlintstoneRubble,
        Voxel::Gabbro => Voxel::GabbroRubble,
        Voxel::Granite => Voxel::GraniteRubble,
        Voxel::Limestone => Voxel::LimestoneRubble,
        Voxel::Marble => Voxel::MarbleRubble,
        _ => Voxel::GraniteRubble,
    }
}

/// Maps a host rock or biome geology to its matching loose pebble variant.
pub(super) fn matching_pebble_for(ground: Voxel, biome: BiomeType, h: u32) -> Voxel {
    match rock_family_for(ground, biome, h, true) {
        Voxel::Andesite => Voxel::AndesitePebble,
        Voxel::Argillite => Voxel::ArgillitePebble,
        Voxel::Basalt => Voxel::BasaltPebble,
        Voxel::Flintstone => Voxel::FlintstonePebble,
        Voxel::Gabbro => Voxel::GabbroPebble,
        Voxel::Granite => Voxel::GranitePebble,
        Voxel::Limestone => Voxel::LimestonePebble,
        Voxel::Marble => Voxel::MarblePebble,
        _ => Voxel::FlintstonePebble,
    }
}

/// Selects a biome-authentic wild crop for a cluster patch.
/// Returns `(bottom_voxel, Option<top_voxel>)`.
pub(super) fn select_wild_crop(
    biome: BiomeType,
    is_wet_bank: bool,
    patch_id: u32,
) -> (Voxel, Option<Voxel>) {
    if is_wet_bank {
        return match patch_id % 3 {
            0 => (Voxel::WildSugarCaneBottom, Some(Voxel::WildSugarCaneTop)),
            1 => (Voxel::WildRiceBottom, Some(Voxel::WildRiceTop)),
            _ => (Voxel::WildSugarCaneBottom, Some(Voxel::WildSugarCaneTop)),
        };
    }

    match biome {
        // Cold / Alpine / Taiga / Tundra
        BiomeType::Taiga
        | BiomeType::Glacier
        | BiomeType::Tundra
        | BiomeType::GravelBeach
        | BiomeType::AlpinePeaks
        | BiomeType::HighlandPlateau => match patch_id % 4 {
            0 => (Voxel::WildPotatoes, None),
            1 => (Voxel::WildBeetroots, None),
            2 => (Voxel::WildGarlic, None),
            _ => (Voxel::WildBarleyBottom, Some(Voxel::WildBarleyTop)),
        },
        // Warm / Tropical / Savanna / Oasis
        BiomeType::Rainforest
        | BiomeType::BambooGrove
        | BiomeType::MangroveSwamp
        | BiomeType::WillowMarsh
        | BiomeType::Savanna
        | BiomeType::Desert
        | BiomeType::SandyBeach
        | BiomeType::CoralReefs => match patch_id % 2 {
            0 => (Voxel::WildTomatoes, None),
            _ => (Voxel::WildMelon, None),
        },
        // Temperate Meadows / Forests / Valleys
        _ => match patch_id % 7 {
            0 => (Voxel::WildWheatBottom, Some(Voxel::WildWheatTop)),
            1 => (Voxel::WildBarleyBottom, Some(Voxel::WildBarleyTop)),
            2 => (Voxel::WildCarrots, None),
            3 => (Voxel::WildOnions, None),
            4 => (Voxel::WildCabbages, None),
            5 => (Voxel::WildLettuce, None),
            _ => (Voxel::WildPumpkin, None),
        },
    }
}

/// Returns true for forested or woodland biomes where forest-floor stick piles naturally occur.
pub(super) fn is_woodland_biome(biome: BiomeType) -> bool {
    matches!(
        biome,
        BiomeType::VerdantWoods
            | BiomeType::AutumnForest
            | BiomeType::MistyWoods
            | BiomeType::SakuraGrove
            | BiomeType::Grasslands
            | BiomeType::FlowerMeadow
            | BiomeType::Taiga
            | BiomeType::Rainforest
            | BiomeType::BambooGrove
            | BiomeType::MangroveSwamp
            | BiomeType::WillowMarsh
            | BiomeType::Savanna
    )
}

/// Returns true for rocky, mountain, or canyon biomes with increased surface rubble.
pub(super) fn is_rocky_biome(biome: BiomeType) -> bool {
    matches!(
        biome,
        BiomeType::AlpinePeaks
            | BiomeType::HighlandPlateau
            | BiomeType::Badlands
            | BiomeType::Desert
            | BiomeType::GravelBeach
            | BiomeType::ColdOcean
            | BiomeType::VolcanicWastes
            | BiomeType::GeothermalBasin
    )
}

/// Populates a generated chunk with surface scatter, flora, wild crops, marine flora, and cave flora.
#[inline(always)]
pub(super) fn surface_rubble_chance(col: TerrainColumn, ground: Voxel) -> f32 {
    if col.is_cliff || is_rocky_biome(col.biome) {
        0.024
    } else if !ground.is_fertile_soil() && !ground.is_sandy_soil() {
        0.012
    } else {
        0.0035
    }
}

#[inline(always)]
pub(super) fn surface_pebble_chance(col: TerrainColumn) -> f32 {
    if col.biome == BiomeType::GravelBeach {
        0.028
    } else if col.is_beach || col.river_factor > 0.12 {
        0.014
    } else if is_rocky_biome(col.biome) {
        0.010
    } else {
        0.0035
    }
}

#[inline]
pub(super) fn sample_wild_crop_column(
    wx: i32,
    wz: i32,
    ground: Voxel,
    col: TerrainColumn,
    seed: u32,
) -> Option<(Voxel, Option<Voxel>)> {
    let is_beach_surface =
        col.is_beach || matches!(col.biome, BiomeType::SandyBeach | BiomeType::GravelBeach);
    let crop_patch = patch_noise(wx, wz, 22.0, seed ^ 0xC095_F00D);
    if crop_patch > 0.78 && (!is_beach_surface || col.river_factor > 0.10) {
        let h_crop = hash2d(wx, wz, seed ^ 0x7A31_5512);
        if hash_f32(h_crop) < 0.065 {
            let is_wet_bank = col.river_factor > 0.10
                || col.is_lake
                || matches!(
                    col.biome,
                    BiomeType::WillowMarsh | BiomeType::MangroveSwamp | BiomeType::Mudflats
                );
            // Use coarse patch cell so nearby wild crops belong to the same species
            let species_id = hash2d(wx.div_euclid(24), wz.div_euclid(24), seed ^ 0xAA11_9922);
            let (bot, top_opt) = select_wild_crop(col.biome, is_wet_bank, species_id);
            if bot.can_be_placed_on_ground(ground) {
                return Some((bot, top_opt));
            }
        }
    }
    None
}
