pub mod chunk_fill;
pub mod column;
pub mod micro_biomes;
pub mod surface;

pub use micro_biomes::{
    GeothermalSpringSample, MistyTarPoolSample, VolcanicCalderaSample,
    apply_volcanic_caldera_height, geothermal_hills, sample_geothermal_spring,
    sample_misty_tar_pool, sample_swamp_basin_offset, sample_swamp_sludge_pool,
    sample_volcanic_caldera,
};

use bevy::prelude::*;

use super::{
    biome::{BiomeType, ClimateSample},
    laboratory_map::LaboratoryWorldMap,
    strata::StrataGenerator,
};
use crate::core::math::lerp;
use crate::core::noise::fractal_noise_2d as fractal_noise;
use crate::world::{BlockShape, CHUNK_SIZE, Voxel};

pub const SEED_OFFSET_BEACH_NOISE: u32 = 88_411;
pub const SEED_OFFSET_SURFACE_DITHER: u32 = 45_678;
pub const SEED_OFFSET_SNOWLINE_JITTER: u32 = 91_111;
pub const SEED_OFFSET_SNOW_SLOPE: u32 = 82_222;
pub const SEED_OFFSET_OUTCROP_TURF: u32 = 73_333;

#[derive(Clone, Copy, Debug)]
pub struct TerrainColumn {
    pub terrain_height: i32,
    pub water_level: Option<i32>,
    pub biome: BiomeType,
    pub is_beach: bool,
    pub is_cliff: bool,
    pub is_river: bool,
    pub is_lake: bool,
    pub river_factor: f32,
    pub climate: ClimateSample,
    pub surface_shape: BlockShape,
    pub shape_orientation: u8,
}

impl Default for TerrainColumn {
    fn default() -> Self {
        Self {
            terrain_height: 0,
            water_level: None,
            biome: BiomeType::default(),
            is_beach: false,
            is_cliff: false,
            is_river: false,
            is_lake: false,
            river_factor: 0.0,
            climate: ClimateSample {
                continentalness: 0.0,
                erosion: 0.0,
                ridges: 0.0,
                temperature: 0.0,
                humidity: 0.0,
                depth: 0.0,
                biome: BiomeType::default(),
            },
            surface_shape: BlockShape::Full,
            shape_orientation: 0,
        }
    }
}

#[derive(Resource, Clone, Reflect)]
pub struct TerrainGenerator {
    pub seed: u32,

    // Water sea level baseline in voxels
    pub sea_level: i32,

    // Geological rock strata
    pub strata: StrataGenerator,

    // Single authored radial Laboratory world map showcasing all 26 surface biomes
    #[reflect(ignore)]
    pub laboratory_map: std::sync::Arc<LaboratoryWorldMap>,

    // When true, generates a flat superflat showcase world with every block arranged in a grid
    pub block_lab_mode: bool,

    // Generation version tracker to signal runtime remeshing when tweaked in inspector
    pub version: u32,
}

impl Default for TerrainGenerator {
    fn default() -> Self {
        Self {
            seed: 1337,

            // Sea level in voxels
            sea_level: 12,

            strata: StrataGenerator::default(),

            laboratory_map: std::sync::Arc::new(LaboratoryWorldMap::new()),

            block_lab_mode: false,

            version: 0,
        }
    }
}

pub(super) fn column_index(x: usize, z: usize) -> usize {
    x + z * CHUNK_SIZE
}
