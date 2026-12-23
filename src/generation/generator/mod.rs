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
    adventure::AdventureWorldMap,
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

    // When Some, generates the curated 3-continent Adventure World instead of Laboratory
    #[reflect(ignore)]
    pub adventure_map: Option<std::sync::Arc<AdventureWorldMap>>,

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

            adventure_map: None,

            block_lab_mode: false,

            version: 0,
        }
    }
}

pub(super) fn column_index(x: usize, z: usize) -> usize {
    x + z * CHUNK_SIZE
}

impl TerrainGenerator {
    #[inline]
    pub fn is_adventure_mode(&self) -> bool {
        !self.block_lab_mode && self.adventure_map.is_some()
    }

    #[inline]
    pub fn active_half_extents(&self) -> (f32, f32) {
        if let Some(ref adv) = self.adventure_map
            && !self.block_lab_mode
        {
            adv.half_extents()
        } else {
            self.laboratory_map.half_extents()
        }
    }

    #[inline]
    pub fn active_world_dimensions(&self) -> (f32, f32) {
        if let Some(ref adv) = self.adventure_map
            && !self.block_lab_mode
        {
            adv.world_dimensions()
        } else {
            self.laboratory_map.world_dimensions()
        }
    }

    #[inline]
    pub fn active_fingerprint(&self) -> u64 {
        if self.block_lab_mode {
            self.laboratory_map.fingerprint() ^ 0xB10C_41AB_0000_0001
        } else if let Some(ref adv) = self.adventure_map {
            adv.fingerprint()
        } else {
            self.laboratory_map.fingerprint()
        }
    }

    pub fn active_spawn_world_xz(&self) -> (i32, i32) {
        if let Some(ref adv) = self.adventure_map
            && !self.block_lab_mode
        {
            adv.spawn_world_xz()
        } else {
            self.laboratory_map.spawn_world_xz()
        }
    }

    #[inline]
    pub fn active_sample_biome(&self, wx: i32, wz: i32) -> BiomeType {
        if self.block_lab_mode {
            BiomeType::Grasslands
        } else if let Some(ref adv) = self.adventure_map {
            adv.sample_biome(wx, wz)
        } else {
            self.laboratory_map.sample_biome(wx, wz)
        }
    }

    pub fn active_sample_column_data(
        &self,
        wx: i32,
        wz: i32,
    ) -> (f32, BiomeType, bool, ClimateSample) {
        if let Some(ref adv) = self.adventure_map
            && !self.block_lab_mode
        {
            adv.sample_column_data(wx, wz, self.seed)
        } else {
            self.laboratory_map.sample_column_data(wx, wz, self.seed)
        }
    }

    pub fn active_sample_column_all(
        &self,
        wx: i32,
        wz: i32,
    ) -> (
        (f32, BiomeType, bool, ClimateSample),
        Option<(i32, bool, bool)>,
        Option<(bool, bool, f32)>,
    ) {
        if let Some(ref adv) = self.adventure_map
            && !self.block_lab_mode
        {
            adv.sample_column_all(wx, wz, self.seed)
        } else {
            self.laboratory_map.sample_column_all(wx, wz, self.seed)
        }
    }

    pub fn active_sample_water_kind(&self, wx: i32, wz: i32) -> Option<(i32, bool, bool)> {
        if let Some(ref adv) = self.adventure_map
            && !self.block_lab_mode
        {
            adv.sample_water_kind(wx, wz, self.seed)
        } else {
            self.laboratory_map.sample_water_kind(wx, wz, self.seed)
        }
    }

    pub fn active_sample_inland_bank(&self, wx: i32, wz: i32) -> Option<(bool, bool, f32)> {
        if let Some(ref adv) = self.adventure_map
            && !self.block_lab_mode
        {
            adv.sample_inland_bank(wx, wz)
        } else {
            self.laboratory_map.sample_inland_bank(wx, wz)
        }
    }

    pub fn active_region_label(&self, wx: i32, wz: i32) -> Option<(&'static str, &'static str)> {
        if !self.block_lab_mode
            && let Some(ref adv) = self.adventure_map
        {
            let (region, continent) = adv.sample_region_and_continent(wx, wz);
            Some((continent.name(), region))
        } else {
            None
        }
    }
}
