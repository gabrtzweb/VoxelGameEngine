use bevy::prelude::*;

use crate::world::Voxel;

/// 26 streamlined world biomes covering oceans, coasts, temperate, wetlands,
/// tropical, arid, alpine, polar, volcanic, and geothermal ecosystems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect, Default)]
pub enum BiomeType {
    // Oceans
    WarmOcean,
    ColdOcean,
    CoralReefs,

    // Coasts
    SandyBeach,
    GravelBeach,
    Mudflats,

    // Temperate Plains & Forests
    #[default]
    Grasslands,
    FlowerMeadow,
    VerdantWoods,
    AutumnForest,
    SakuraGrove,
    MistyWoods,

    // Wetlands & Tropical
    WillowMarsh,
    MangroveSwamp,
    Rainforest,
    BambooGrove,

    // Arid
    Desert,
    Savanna,
    Badlands,

    // Mountains
    AlpinePeaks,
    HighlandPlateau,

    // Cold & Polar
    Taiga,
    Tundra,
    Glacier,

    // Volcanic & Geothermal
    VolcanicWastes,
    GeothermalBasin,
}

impl BiomeType {
    pub const ALL: [BiomeType; 26] = [
        Self::WarmOcean,
        Self::ColdOcean,
        Self::CoralReefs,
        Self::SandyBeach,
        Self::GravelBeach,
        Self::Mudflats,
        Self::Grasslands,
        Self::FlowerMeadow,
        Self::VerdantWoods,
        Self::AutumnForest,
        Self::SakuraGrove,
        Self::MistyWoods,
        Self::WillowMarsh,
        Self::MangroveSwamp,
        Self::Rainforest,
        Self::BambooGrove,
        Self::Desert,
        Self::Savanna,
        Self::Badlands,
        Self::AlpinePeaks,
        Self::HighlandPlateau,
        Self::Taiga,
        Self::Tundra,
        Self::Glacier,
        Self::VolcanicWastes,
        Self::GeothermalBasin,
    ];

    #[inline(always)]
    pub const fn is_ocean(self) -> bool {
        matches!(self, Self::WarmOcean | Self::ColdOcean | Self::CoralReefs)
    }

    pub const fn legend_rgb(self) -> [u8; 3] {
        match self {
            Self::WarmOcean => [45, 165, 200],
            Self::ColdOcean => [25, 85, 145],
            Self::CoralReefs => [40, 205, 195],
            Self::SandyBeach => [238, 218, 154],
            Self::GravelBeach => [155, 152, 146],
            Self::Mudflats => [112, 94, 76],
            Self::Grasslands => [130, 192, 82],
            Self::FlowerMeadow => [158, 212, 98],
            Self::VerdantWoods => [64, 142, 62],
            Self::AutumnForest => [196, 118, 48],
            Self::SakuraGrove => [228, 152, 184],
            Self::MistyWoods => [58, 96, 86],
            Self::WillowMarsh => [84, 118, 72],
            Self::MangroveSwamp => [62, 102, 58],
            Self::Rainforest => [32, 138, 48],
            Self::BambooGrove => [118, 178, 56],
            Self::Desert => [236, 206, 128],
            Self::Savanna => [184, 172, 82],
            Self::Badlands => [192, 98, 62],
            Self::AlpinePeaks => [152, 158, 168],
            Self::HighlandPlateau => [124, 146, 112],
            Self::Taiga => [56, 108, 78],
            Self::Tundra => [162, 142, 118],
            Self::Glacier => [206, 232, 248],
            Self::VolcanicWastes => [78, 46, 44],
            Self::GeothermalBasin => [204, 176, 84],
        }
    }

    pub const fn from_rgb(rgb: [u8; 3]) -> Option<Self> {
        match rgb {
            [45, 165, 200] => Some(Self::WarmOcean),
            [25, 85, 145] => Some(Self::ColdOcean),
            [40, 205, 195] => Some(Self::CoralReefs),
            [238, 218, 154] => Some(Self::SandyBeach),
            [155, 152, 146] => Some(Self::GravelBeach),
            [112, 94, 76] => Some(Self::Mudflats),
            [130, 192, 82] => Some(Self::Grasslands),
            [158, 212, 98] => Some(Self::FlowerMeadow),
            [64, 142, 62] => Some(Self::VerdantWoods),
            [196, 118, 48] => Some(Self::AutumnForest),
            [228, 152, 184] => Some(Self::SakuraGrove),
            [58, 96, 86] => Some(Self::MistyWoods),
            [84, 118, 72] => Some(Self::WillowMarsh),
            [62, 102, 58] => Some(Self::MangroveSwamp),
            [32, 138, 48] => Some(Self::Rainforest),
            [118, 178, 56] => Some(Self::BambooGrove),
            [236, 206, 128] => Some(Self::Desert),
            [184, 172, 82] => Some(Self::Savanna),
            [192, 98, 62] => Some(Self::Badlands),
            [152, 158, 168] => Some(Self::AlpinePeaks),
            [124, 146, 112] => Some(Self::HighlandPlateau),
            [56, 108, 78] => Some(Self::Taiga),
            [162, 142, 118] => Some(Self::Tundra),
            [206, 232, 248] => Some(Self::Glacier),
            [78, 46, 44] => Some(Self::VolcanicWastes),
            [204, 176, 84] => Some(Self::GeothermalBasin),
            _ => None,
        }
    }

    pub fn category_key(self) -> &'static str {
        match self {
            Self::WarmOcean => "journal.biome_cat.oceans",
            Self::ColdOcean => "journal.biome_cat.oceans",
            Self::CoralReefs => "journal.biome_cat.oceans",
            Self::SandyBeach => "journal.biome_cat.coasts",
            Self::GravelBeach => "journal.biome_cat.coasts",
            Self::Mudflats => "journal.biome_cat.coasts",
            Self::Grasslands => "journal.biome_cat.temperate",
            Self::FlowerMeadow => "journal.biome_cat.temperate",
            Self::VerdantWoods => "journal.biome_cat.temperate",
            Self::AutumnForest => "journal.biome_cat.temperate",
            Self::SakuraGrove => "journal.biome_cat.temperate",
            Self::MistyWoods => "journal.biome_cat.temperate",
            Self::WillowMarsh => "journal.biome_cat.wetlands",
            Self::MangroveSwamp => "journal.biome_cat.wetlands",
            Self::Rainforest => "journal.biome_cat.tropical",
            Self::BambooGrove => "journal.biome_cat.tropical",
            Self::Desert => "journal.biome_cat.arid",
            Self::Savanna => "journal.biome_cat.arid",
            Self::Badlands => "journal.biome_cat.arid",
            Self::AlpinePeaks => "journal.biome_cat.mountains",
            Self::HighlandPlateau => "journal.biome_cat.mountains",
            Self::Taiga => "journal.biome_cat.cold",
            Self::Tundra => "journal.biome_cat.cold",
            Self::Glacier => "journal.biome_cat.cold",
            Self::VolcanicWastes => "journal.biome_cat.volcanic",
            Self::GeothermalBasin => "journal.biome_cat.volcanic",
        }
    }

    pub fn icon_asset_path(self) -> &'static str {
        match self {
            Self::WarmOcean => "textures/interfaces/icons/biomes/biome_warm_ocean.png",
            Self::ColdOcean => "textures/interfaces/icons/biomes/biome_cold_ocean.png",
            Self::CoralReefs => "textures/interfaces/icons/biomes/biome_coral_reefs.png",
            Self::SandyBeach => "textures/interfaces/icons/biomes/biome_sandy_beach.png",
            Self::GravelBeach => "textures/interfaces/icons/biomes/biome_gravel_beach.png",
            Self::Mudflats => "textures/interfaces/icons/biomes/biome_mudflats.png",
            Self::Grasslands => "textures/interfaces/icons/biomes/biome_grasslands.png",
            Self::FlowerMeadow => "textures/interfaces/icons/biomes/biome_flower_meadow.png",
            Self::VerdantWoods => "textures/interfaces/icons/biomes/biome_verdant_woods.png",
            Self::AutumnForest => "textures/interfaces/icons/biomes/biome_autumn_forest.png",
            Self::SakuraGrove => "textures/interfaces/icons/biomes/biome_sakura_grove.png",
            Self::MistyWoods => "textures/interfaces/icons/biomes/biome_misty_woods.png",
            Self::WillowMarsh => "textures/interfaces/icons/biomes/biome_willow_marsh.png",
            Self::MangroveSwamp => "textures/interfaces/icons/biomes/biome_mangrove_swamp.png",
            Self::Rainforest => "textures/interfaces/icons/biomes/biome_rainforest.png",
            Self::BambooGrove => "textures/interfaces/icons/biomes/biome_bamboo_grove.png",
            Self::Desert => "textures/interfaces/icons/biomes/biome_desert.png",
            Self::Savanna => "textures/interfaces/icons/biomes/biome_savanna.png",
            Self::Badlands => "textures/interfaces/icons/biomes/biome_badlands.png",
            Self::AlpinePeaks => "textures/interfaces/icons/biomes/biome_alpine_peaks.png",
            Self::HighlandPlateau => "textures/interfaces/icons/biomes/biome_highland_plateau.png",
            Self::Taiga => "textures/interfaces/icons/biomes/biome_taiga.png",
            Self::Tundra => "textures/interfaces/icons/biomes/biome_tundra.png",
            Self::Glacier => "textures/interfaces/icons/biomes/biome_glacier.png",
            Self::VolcanicWastes => "textures/interfaces/icons/biomes/biome_volcanic_wastes.png",
            Self::GeothermalBasin => "textures/interfaces/icons/biomes/biome_geothermal_basin.png",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::WarmOcean => "Warm Ocean",
            Self::ColdOcean => "Cold Ocean",
            Self::CoralReefs => "Coral Reefs",
            Self::SandyBeach => "Sandy Beach",
            Self::GravelBeach => "Gravel Beach",
            Self::Mudflats => "Mudflats",
            Self::Grasslands => "Grasslands",
            Self::FlowerMeadow => "Flower Meadow",
            Self::VerdantWoods => "Verdant Woods",
            Self::AutumnForest => "Autumn Forest",
            Self::SakuraGrove => "Sakura Grove",
            Self::MistyWoods => "Misty Woods",
            Self::WillowMarsh => "Willow Marsh",
            Self::MangroveSwamp => "Mangrove Swamp",
            Self::Rainforest => "Rainforest",
            Self::BambooGrove => "Bamboo Grove",
            Self::Desert => "Desert",
            Self::Savanna => "Savanna",
            Self::Badlands => "Badlands",
            Self::AlpinePeaks => "Alpine Peaks",
            Self::HighlandPlateau => "Highland Plateau",
            Self::Taiga => "Taiga",
            Self::Tundra => "Tundra",
            Self::Glacier => "Glacier",
            Self::VolcanicWastes => "Volcanic Wastes",
            Self::GeothermalBasin => "Geothermal Basin",
        }
    }

    pub fn translation_key(self) -> &'static str {
        match self {
            Self::WarmOcean => "biome.warm_ocean",
            Self::ColdOcean => "biome.cold_ocean",
            Self::CoralReefs => "biome.coral_reefs",
            Self::SandyBeach => "biome.sandy_beach",
            Self::GravelBeach => "biome.gravel_beach",
            Self::Mudflats => "biome.mudflats",
            Self::Grasslands => "biome.grasslands",
            Self::FlowerMeadow => "biome.flower_meadow",
            Self::VerdantWoods => "biome.verdant_woods",
            Self::AutumnForest => "biome.autumn_forest",
            Self::SakuraGrove => "biome.sakura_grove",
            Self::MistyWoods => "biome.misty_woods",
            Self::WillowMarsh => "biome.willow_marsh",
            Self::MangroveSwamp => "biome.mangrove_swamp",
            Self::Rainforest => "biome.rainforest",
            Self::BambooGrove => "biome.bamboo_grove",
            Self::Desert => "biome.desert",
            Self::Savanna => "biome.savanna",
            Self::Badlands => "biome.badlands",
            Self::AlpinePeaks => "biome.alpine_peaks",
            Self::HighlandPlateau => "biome.highland_plateau",
            Self::Taiga => "biome.taiga",
            Self::Tundra => "biome.tundra",
            Self::Glacier => "biome.glacier",
            Self::VolcanicWastes => "biome.volcanic_wastes",
            Self::GeothermalBasin => "biome.geothermal_basin",
        }
    }

    pub fn config(self) -> BiomeConfig {
        let name = self.name();
        match self {
            Self::WarmOcean => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::SandCommon,
                subsoil_material: Voxel::SandCommon,
                subsoil_depth: 3,
                base_height_offset: -18.0,
                amplitude_multiplier: 0.45,
                primary_stone: Voxel::Limestone,
                cliff_material: Voxel::Limestone,
            },
            Self::ColdOcean => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::GravelSandy,
                subsoil_material: Voxel::GravelDirty,
                subsoil_depth: 3,
                base_height_offset: -24.0,
                amplitude_multiplier: 0.55,
                primary_stone: Voxel::Andesite,
                cliff_material: Voxel::Gabbro,
            },
            Self::CoralReefs => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::SandWhite,
                subsoil_material: Voxel::Coralstone,
                subsoil_depth: 3,
                base_height_offset: -10.0,
                amplitude_multiplier: 0.35,
                primary_stone: Voxel::Limestone,
                cliff_material: Voxel::Coralstone,
            },
            Self::SandyBeach => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::SandCommon,
                subsoil_material: Voxel::SandCommon,
                subsoil_depth: 4,
                base_height_offset: 1.5,
                amplitude_multiplier: 0.28,
                primary_stone: Voxel::Limestone,
                cliff_material: Voxel::Argillite,
            },
            Self::GravelBeach => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::GravelSandy,
                subsoil_material: Voxel::GravelDirty,
                subsoil_depth: 3,
                base_height_offset: 2.0,
                amplitude_multiplier: 0.35,
                primary_stone: Voxel::Andesite,
                cliff_material: Voxel::CobbledAndesite,
            },
            Self::Mudflats => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Mud,
                subsoil_material: Voxel::SiltDirt,
                subsoil_depth: 4,
                base_height_offset: 0.8,
                amplitude_multiplier: 0.22,
                primary_stone: Voxel::Limestone,
                cliff_material: Voxel::Mud,
            },
            Self::Grasslands => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::LoamDirt,
                subsoil_depth: 4,
                base_height_offset: 8.0,
                amplitude_multiplier: 0.45,
                primary_stone: Voxel::Limestone,
                cliff_material: Voxel::LoamDirt,
            },
            Self::FlowerMeadow => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::LoamDirt,
                subsoil_depth: 4,
                base_height_offset: 10.0,
                amplitude_multiplier: 0.50,
                primary_stone: Voxel::Limestone,
                cliff_material: Voxel::LoamDirt,
            },
            Self::VerdantWoods => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::LoamDirt,
                subsoil_depth: 4,
                base_height_offset: 12.0,
                amplitude_multiplier: 0.65,
                primary_stone: Voxel::Granite,
                cliff_material: Voxel::CobbledGranite,
            },
            Self::AutumnForest => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::LoamDirt,
                subsoil_depth: 4,
                base_height_offset: 13.0,
                amplitude_multiplier: 0.70,
                primary_stone: Voxel::Granite,
                cliff_material: Voxel::LoamCoarse,
            },
            Self::SakuraGrove => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::LoamDirt,
                subsoil_depth: 4,
                base_height_offset: 12.0,
                amplitude_multiplier: 0.55,
                primary_stone: Voxel::Marble,
                cliff_material: Voxel::Limestone,
            },
            Self::MistyWoods => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::PeatDirt,
                subsoil_depth: 5,
                base_height_offset: 14.0,
                amplitude_multiplier: 0.85,
                primary_stone: Voxel::Gabbro,
                cliff_material: Voxel::CobbledGabbro,
            },
            Self::WillowMarsh => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::PeatDirt,
                subsoil_depth: 4,
                base_height_offset: 2.5,
                amplitude_multiplier: 0.30,
                primary_stone: Voxel::Argillite,
                cliff_material: Voxel::Mud,
            },
            Self::MangroveSwamp => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Mud,
                subsoil_material: Voxel::PeatDirt,
                subsoil_depth: 4,
                base_height_offset: 1.5,
                amplitude_multiplier: 0.25,
                primary_stone: Voxel::Argillite,
                cliff_material: Voxel::Mud,
            },
            Self::Rainforest => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::LateriteDirt,
                subsoil_depth: 4,
                base_height_offset: 14.0,
                amplitude_multiplier: 0.90,
                primary_stone: Voxel::Basalt,
                cliff_material: Voxel::CobbledBasalt,
            },
            Self::BambooGrove => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::LoamDirt,
                subsoil_depth: 4,
                base_height_offset: 13.0,
                amplitude_multiplier: 0.75,
                primary_stone: Voxel::Granite,
                cliff_material: Voxel::LoamDirt,
            },
            Self::Desert => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::SandDune,
                subsoil_material: Voxel::SandCommon,
                subsoil_depth: 5,
                base_height_offset: 10.0,
                amplitude_multiplier: 0.65,
                primary_stone: Voxel::Argillite,
                cliff_material: Voxel::Argillite,
            },
            Self::Savanna => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::CalicheDirt,
                subsoil_depth: 4,
                base_height_offset: 11.0,
                amplitude_multiplier: 0.55,
                primary_stone: Voxel::Limestone,
                cliff_material: Voxel::CalicheCoarse,
            },
            Self::Badlands => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::SandRed,
                subsoil_material: Voxel::LateriteDirt,
                subsoil_depth: 5,
                base_height_offset: 18.0,
                amplitude_multiplier: 1.25,
                primary_stone: Voxel::Argillite,
                cliff_material: Voxel::Terracotta,
            },
            Self::AlpinePeaks => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Snow,
                subsoil_material: Voxel::Andesite,
                subsoil_depth: 3,
                base_height_offset: 42.0,
                amplitude_multiplier: 2.35,
                primary_stone: Voxel::Andesite,
                cliff_material: Voxel::Andesite,
            },
            Self::HighlandPlateau => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::LoamCoarse,
                subsoil_depth: 3,
                base_height_offset: 28.0,
                amplitude_multiplier: 1.45,
                primary_stone: Voxel::Granite,
                cliff_material: Voxel::Granite,
            },
            Self::Taiga => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Grass,
                subsoil_material: Voxel::SiltDirt,
                subsoil_depth: 4,
                base_height_offset: 16.0,
                amplitude_multiplier: 0.85,
                primary_stone: Voxel::Andesite,
                cliff_material: Voxel::CobbledAndesite,
            },
            Self::Tundra => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::TundraGrass,
                subsoil_material: Voxel::PermafrostDirt,
                subsoil_depth: 4,
                base_height_offset: 10.0,
                amplitude_multiplier: 0.50,
                primary_stone: Voxel::Andesite,
                cliff_material: Voxel::PermafrostCoarse,
            },
            Self::Glacier => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Snow,
                subsoil_material: Voxel::FrostIcePacked,
                subsoil_depth: 5,
                base_height_offset: 16.0,
                amplitude_multiplier: 1.15,
                primary_stone: Voxel::FrostBlueIce,
                cliff_material: Voxel::FrostIcePacked,
            },
            Self::VolcanicWastes => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::Basalt,
                subsoil_material: Voxel::Basalt,
                subsoil_depth: 4,
                base_height_offset: 22.0,
                amplitude_multiplier: 1.65,
                primary_stone: Voxel::Basalt,
                cliff_material: Voxel::Basalt,
            },
            Self::GeothermalBasin => BiomeConfig {
                biome_type: self,
                name,
                surface_material: Voxel::GeyseriteYellow,
                subsoil_material: Voxel::GeyseriteWhite,
                subsoil_depth: 4,
                base_height_offset: 11.0,
                amplitude_multiplier: 0.55,
                primary_stone: Voxel::Basalt,
                cliff_material: Voxel::GeyseriteRed,
            },
        }
    }

    pub fn grass_color(self) -> [f32; 4] {
        match self {
            Self::Grasslands | Self::SandyBeach | Self::WarmOcean | Self::CoralReefs => {
                [0.48, 0.84, 0.24, 1.0]
            }
            Self::FlowerMeadow => [0.46, 0.88, 0.28, 1.0],
            Self::SakuraGrove => [0.54, 0.86, 0.34, 1.0],
            Self::VerdantWoods => [0.38, 0.76, 0.24, 1.0],
            Self::AutumnForest => [0.68, 0.66, 0.24, 1.0],
            Self::MistyWoods => [0.24, 0.46, 0.30, 1.0],
            Self::WillowMarsh | Self::Mudflats => [0.36, 0.58, 0.26, 1.0],
            Self::MangroveSwamp => [0.34, 0.56, 0.24, 1.0],
            Self::Rainforest => [0.22, 0.84, 0.20, 1.0],
            Self::BambooGrove => [0.44, 0.84, 0.22, 1.0],
            Self::Desert | Self::Savanna => [0.74, 0.72, 0.28, 1.0],
            Self::Badlands => [0.66, 0.56, 0.26, 1.0],
            Self::HighlandPlateau => [0.42, 0.72, 0.30, 1.0],
            Self::AlpinePeaks | Self::GravelBeach | Self::ColdOcean => [0.44, 0.64, 0.36, 1.0],
            Self::Taiga => [0.36, 0.64, 0.34, 1.0],
            Self::Tundra | Self::Glacier => [0.46, 0.58, 0.42, 1.0],
            Self::VolcanicWastes => [0.40, 0.44, 0.30, 1.0],
            Self::GeothermalBasin => [0.62, 0.68, 0.28, 1.0],
        }
    }

    pub fn water_color(self) -> [f32; 4] {
        match self {
            Self::CoralReefs => [0.10, 0.86, 0.84, 1.0],
            Self::WarmOcean | Self::SandyBeach => [0.14, 0.74, 0.84, 1.0],
            Self::ColdOcean | Self::Glacier | Self::Tundra => [0.16, 0.38, 0.68, 1.0],
            Self::WillowMarsh | Self::MangroveSwamp | Self::Mudflats => [0.13, 0.25, 0.12, 1.0],
            Self::Rainforest | Self::BambooGrove => [0.16, 0.64, 0.68, 1.0],
            Self::GeothermalBasin => [0.18, 0.84, 0.78, 1.0],
            Self::VolcanicWastes => [0.28, 0.30, 0.34, 1.0],
            Self::MistyWoods => [0.22, 0.44, 0.52, 1.0],
            _ => [0.20, 0.54, 0.78, 1.0],
        }
    }

    pub fn foliage_color(self, voxel: Voxel) -> [f32; 4] {
        match voxel {
            Voxel::PineLeaves => [0.30, 0.72, 0.44, 1.0],
            Voxel::MahoganyLeaves => [0.16, 0.90, 0.24, 1.0],
            Voxel::AcaciaLeaves => [0.64, 0.76, 0.28, 1.0],
            Voxel::YewLeaves => [0.16, 0.38, 0.22, 1.0],
            Voxel::AquaAlgae => match self {
                Self::Glacier | Self::AlpinePeaks | Self::Tundra => [0.77, 0.69, 0.38, 1.0],
                Self::ColdOcean | Self::Taiga => [0.66, 0.71, 0.35, 1.0],
                Self::CoralReefs | Self::WarmOcean | Self::Rainforest => [0.40, 0.68, 0.27, 1.0],
                _ => [0.49, 0.70, 0.31, 1.0],
            },
            _ => match self {
                Self::AutumnForest => [0.80, 0.54, 0.18, 1.0],
                Self::MistyWoods => [0.18, 0.40, 0.24, 1.0],
                Self::Rainforest | Self::BambooGrove => [0.18, 0.82, 0.22, 1.0],
                Self::WillowMarsh | Self::MangroveSwamp => [0.32, 0.58, 0.24, 1.0],
                Self::Savanna | Self::Desert | Self::Badlands => [0.68, 0.72, 0.26, 1.0],
                Self::Taiga | Self::Tundra | Self::Glacier | Self::AlpinePeaks => {
                    [0.32, 0.62, 0.38, 1.0]
                }
                _ => [0.36, 0.76, 0.24, 1.0],
            },
        }
    }

    pub fn voxel_tint(self, voxel: Voxel) -> [f32; 4] {
        if voxel.is_water() {
            self.water_color()
        } else if voxel.is_grass_soil() || voxel.is_tinted_flora() {
            self.grass_color()
        } else if voxel.is_tinted() {
            self.foliage_color(voxel)
        } else {
            [1.0, 1.0, 1.0, 1.0]
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Reflect)]
pub struct BiomeConfig {
    pub biome_type: BiomeType,
    pub name: &'static str,
    pub surface_material: Voxel,
    pub subsoil_material: Voxel,
    pub subsoil_depth: i32,
    pub base_height_offset: f32,
    pub amplitude_multiplier: f32,
    pub primary_stone: Voxel,
    pub cliff_material: Voxel,
}

/// A 6-dimensional climate sample storing multi-noise worldgen parameters.
#[derive(Debug, Clone, Copy, PartialEq, Reflect)]
pub struct ClimateSample {
    pub continentalness: f32,
    pub erosion: f32,
    pub ridges: f32,
    pub temperature: f32,
    pub humidity: f32,
    pub depth: f32,
    pub biome: BiomeType,
}

#[derive(Clone, Copy)]
struct TintCacheEntry {
    key_x: i32,
    key_z: i32,
    generation: u64,
    valid: bool,
    grass: [f32; 4],
    water: [f32; 4],
    foliage: [f32; 4],
}

impl Default for TintCacheEntry {
    fn default() -> Self {
        Self {
            key_x: i32::MIN,
            key_z: i32::MIN,
            generation: 0,
            valid: false,
            grass: [1.0; 4],
            water: [1.0; 4],
            foliage: [1.0; 4],
        }
    }
}

static ACTIVE_ADVENTURE_TINT_MAP: std::sync::RwLock<
    Option<std::sync::Arc<crate::generation::AdventureWorldMap>>,
> = std::sync::RwLock::new(None);
static FORCED_BIOME_TINT: std::sync::RwLock<Option<BiomeType>> = std::sync::RwLock::new(None);
static ACTIVE_TINT_MAP_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub fn set_active_adventure_tint_map(
    map: Option<std::sync::Arc<crate::generation::AdventureWorldMap>>,
) {
    if let Ok(mut guard) = ACTIVE_ADVENTURE_TINT_MAP.write() {
        *guard = map;
    }
    ACTIVE_TINT_MAP_GEN.fetch_add(1, std::sync::atomic::Ordering::Release);
}

pub fn set_forced_biome_tint(biome: Option<BiomeType>) {
    if let Ok(mut guard) = FORCED_BIOME_TINT.write() {
        *guard = biome;
    }
    ACTIVE_TINT_MAP_GEN.fetch_add(1, std::sync::atomic::Ordering::Release);
}

const TINT_CACHE_SIZE: usize = 4096;

std::thread_local! {
    static BLENDED_TINT_CACHE: std::cell::RefCell<Box<[TintCacheEntry]>> = std::cell::RefCell::new(
        vec![TintCacheEntry::default(); TINT_CACHE_SIZE].into_boxed_slice()
    );
}

#[inline]
fn compute_blended_tints_cell(cx: f32, cz: f32) -> ([f32; 4], [f32; 4], [f32; 4]) {
    const R_INNER: f32 = 5.0;
    const R_DIAG: f32 = 3.5355;
    const R_OUTER: f32 = 10.0;
    const QUANTIZE_STEPS: f32 = 64.0;

    let mut grass = [0.0f32; 4];
    let mut water = [0.0f32; 4];
    let mut foliage = [0.0f32; 4];

    let mut accum = |biome: BiomeType, w: f32| {
        let g = biome.grass_color();
        let wa = biome.water_color();
        let f = biome.foliage_color(Voxel::OakLeaves);
        for c in 0..4 {
            grass[c] += g[c] * w;
            water[c] += wa[c] * w;
            foliage[c] += f[c] * w;
        }
    };

    if let Some(forced) = FORCED_BIOME_TINT.read().ok().and_then(|g| *g) {
        return (
            forced.grass_color(),
            forced.water_color(),
            forced.foliage_color(Voxel::OakLeaves),
        );
    }

    let adv_map = ACTIVE_ADVENTURE_TINT_MAP
        .read()
        .ok()
        .and_then(|g| g.clone());
    let lab = crate::generation::LaboratoryWorldMap::default();
    let sample = |px: f32, pz: f32| -> BiomeType {
        let wx = px.round() as i32;
        let wz = pz.round() as i32;
        if let Some(ref adv) = adv_map {
            adv.sample_biome(wx, wz)
        } else {
            lab.sample_biome(wx, wz)
        }
    };
    accum(sample(cx, cz), 0.152);
    for (px, pz) in [
        (cx + R_INNER, cz),
        (cx - R_INNER, cz),
        (cx, cz + R_INNER),
        (cx, cz - R_INNER),
    ] {
        accum(sample(px, pz), 0.092);
    }
    for (px, pz) in [
        (cx + R_DIAG, cz + R_DIAG),
        (cx - R_DIAG, cz + R_DIAG),
        (cx + R_DIAG, cz - R_DIAG),
        (cx - R_DIAG, cz - R_DIAG),
    ] {
        accum(sample(px, pz), 0.092);
    }
    for (px, pz) in [
        (cx + R_OUTER, cz),
        (cx - R_OUTER, cz),
        (cx, cz + R_OUTER),
        (cx, cz - R_OUTER),
    ] {
        accum(sample(px, pz), 0.028);
    }

    let quantize = |arr: [f32; 4]| -> [f32; 4] {
        [
            (arr[0] * QUANTIZE_STEPS).round() / QUANTIZE_STEPS,
            (arr[1] * QUANTIZE_STEPS).round() / QUANTIZE_STEPS,
            (arr[2] * QUANTIZE_STEPS).round() / QUANTIZE_STEPS,
            (arr[3] * QUANTIZE_STEPS).round() / QUANTIZE_STEPS,
        ]
    };

    (quantize(grass), quantize(water), quantize(foliage))
}

/// Smoothly blends biome colors across biome transitions using a 13-point circular Gaussian kernel
/// quantized into 64 discrete steps, accelerated by a thread-local 2x2m spatial SIMD cache.
pub fn sample_blended_biome_color(voxel: Voxel, world_x: f32, world_z: f32) -> [f32; 4] {
    if !voxel.is_tinted() {
        return [1.0, 1.0, 1.0, 1.0];
    }

    // Early-out for biome-invariant foliage palettes (Conifers, Mahogany, Acacia)
    match voxel {
        Voxel::PineLeaves => {
            return [0.30, 0.72, 0.44, 1.0];
        }
        Voxel::MahoganyLeaves => return [0.16, 0.90, 0.24, 1.0],
        Voxel::AcaciaLeaves => return [0.64, 0.76, 0.28, 1.0],
        Voxel::YewLeaves => return [0.16, 0.38, 0.22, 1.0],
        Voxel::AquaDwarfLilyPad => return [0.49, 0.62, 0.32, 1.0],
        _ => {}
    }

    let key_x = (world_x.floor() as i32) >> 1;
    let key_z = (world_z.floor() as i32) >> 1;
    let slot_idx = (((key_x as u32).wrapping_mul(73_856_093)
        ^ (key_z as u32).wrapping_mul(19_349_663)) as usize)
        & (TINT_CACHE_SIZE - 1);

    let current_gen = ACTIVE_TINT_MAP_GEN.load(std::sync::atomic::Ordering::Acquire);
    let (grass, water, foliage) = BLENDED_TINT_CACHE.with(|cell| {
        let mut cache = cell.borrow_mut();
        let entry = &mut cache[slot_idx];
        if entry.valid
            && entry.generation == current_gen
            && entry.key_x == key_x
            && entry.key_z == key_z
        {
            (entry.grass, entry.water, entry.foliage)
        } else {
            let cx = (key_x * 2 + 1) as f32;
            let cz = (key_z * 2 + 1) as f32;
            let (g, w, f) = compute_blended_tints_cell(cx, cz);
            *entry = TintCacheEntry {
                key_x,
                key_z,
                generation: current_gen,
                valid: true,
                grass: g,
                water: w,
                foliage: f,
            };
            (g, w, f)
        }
    });

    if voxel == Voxel::VegeLeafLitter {
        // Dry foliage tint: warm golden-brown / russet / olive-ochre modulated by biome foliage
        let r = (0.58 + foliage[0] * 0.24).clamp(0.45, 0.86);
        let g = (0.40 + foliage[1] * 0.20).clamp(0.32, 0.68);
        let b = (0.20 + foliage[2] * 0.14).clamp(0.16, 0.42);
        [r, g, b, 1.0]
    } else if voxel == Voxel::AquaAlgae {
        // Subtle green-olive algae tint modulated by biome water/temperature tone
        let r = (0.42 + foliage[0] * 0.28 + water[0] * 0.08).clamp(0.35, 0.78);
        let g = (0.58 + foliage[1] * 0.22).clamp(0.55, 0.78);
        let b = (0.24 + water[2] * 0.12).clamp(0.24, 0.44);
        [r, g, b, 1.0]
    } else if voxel.is_grass_soil() || voxel.is_tinted_flora() {
        grass
    } else if matches!(voxel, Voxel::LiquidWater | Voxel::WaterOccupied) {
        water
    } else if voxel.is_leaves() {
        foliage
    } else {
        [1.0, 1.0, 1.0, 1.0]
    }
}
