use bevy::prelude::*;

use super::{
    biome::{BiomeType, ClimateGenerator, ClimateSample},
    flora,
    laboratory_map::LaboratoryWorldMap,
    ores,
    strata::StrataGenerator,
    trees,
};
use crate::core::math::lerp;
use crate::core::noise::{Simd4f, fractal_noise_2d as fractal_noise, fractal_noise_2d_x4};
use crate::world::{BlockShape, CHUNK_SIZE, CHUNK_VOLUME, Chunk, Voxel};

pub const LOGICAL_BLOCK_VOXELS: i32 = 1;

pub const SEED_OFFSET_BEACH_NOISE: u32 = 88_411;
pub const SEED_OFFSET_SURFACE_DITHER: u32 = 45_678;
pub const SEED_OFFSET_SNOWLINE_JITTER: u32 = 91_111;
pub const SEED_OFFSET_SNOW_SLOPE: u32 = 82_222;
pub const SEED_OFFSET_OUTCROP_TURF: u32 = 73_333;

/// Deterministic sample of a Yellowstone-style terraced hydrothermal spring / geyser basin.
#[derive(Clone, Copy, Debug)]
pub struct GeothermalSpringSample {
    pub norm_dist: f32,
    pub terrace_offset: f32,
    pub pool_depth: f32,
    pub is_acid: bool,
    pub is_vent_core: bool,
}

/// Smooth large-scale hill/mound field (`0..~18` blocks) that gives `GeothermalBasin` rolling
/// hills, knolls and varied elevation; hot-spring pools inherit the hill height at their center.
pub fn geothermal_hills(world_x: i32, world_z: i32, seed: u32) -> f32 {
    let wx = world_x as f32;
    let wz = world_z as f32;
    let broad = fractal_noise(wx, wz, 0.012, 3, 0.5, seed ^ 0x6E07_4801);
    let knoll = fractal_noise(wx, wz, 0.034, 2, 0.5, seed ^ 0x6E07_4802);
    (broad * 0.5 + 0.5).clamp(0.0, 1.0).powf(1.5) * 18.0 + knoll * 2.0
}

/// Evaluates cellular warped hot-spring terraces using a 3x3 neighborhood so organic pools
/// never clip at cell boundaries.
pub fn sample_geothermal_spring(world_x: i32, world_z: i32, seed: u32) -> GeothermalSpringSample {
    const CELL: i32 = 42;

    let wx = world_x as f32;
    let wz = world_z as f32;
    let warp_x = crate::core::noise::gradient_noise_2d(
        wx * 0.048,
        wz * 0.048,
        seed.wrapping_add(0x6E07_1111),
    ) * 3.4;
    let warp_z = crate::core::noise::gradient_noise_2d(
        wx * 0.048 + 47.0,
        wz * 0.048 + 47.0,
        seed.wrapping_add(0x6E07_2222),
    ) * 3.4;

    let px = wx + warp_x;
    let pz = wz + warp_z;
    let cx0 = (px / CELL as f32).floor() as i32;
    let cz0 = (pz / CELL as f32).floor() as i32;

    let mut best = GeothermalSpringSample {
        norm_dist: 9.0,
        terrace_offset: 0.0,
        pool_depth: 2.0,
        is_acid: false,
        is_vent_core: false,
    };

    for dz in -1..=1 {
        for dx in -1..=1 {
            let cx = cx0 + dx;
            let cz = cz0 + dz;
            let h = crate::core::noise::hash_2d(cx, cz, seed.wrapping_add(0x6E07_B451));
            // ~60% of cells host a flush thermal spring pool
            if (h % 10) >= 6 {
                continue;
            }
            let off_x = 10 + ((h >> 4) % (CELL as u32 - 20)) as i32;
            let off_z = 10 + ((h >> 12) % (CELL as u32 - 20)) as i32;
            let sx = (cx * CELL + off_x) as f32;
            let sz = (cz * CELL + off_z) as f32;
            let radius = 5.6 + (((h >> 20) & 0xFF) as f32 / 255.0) * 4.4;
            let dist = (px - sx).hypot(pz - sz);
            let norm = dist / radius;
            if norm < best.norm_dist {
                let tier = ((h >> 8) % 3) as f32;
                best = GeothermalSpringSample {
                    norm_dist: norm,
                    terrace_offset: tier * 0.30 + geothermal_hills(sx as i32, sz as i32, seed),
                    pool_depth: 1.8 + (((h >> 24) & 0x0F) as f32 / 15.0) * 1.8,
                    is_acid: ((h >> 28) % 5) == 0,
                    is_vent_core: norm < 0.25,
                };
            }
        }
    }

    best
}

/// Evaluates organic swamp basin height offset relative to `sea_level` (`~40%` shallow water
/// channels, `~60%` muddy/grassy vegetated islands).
#[inline]
pub fn sample_swamp_basin_offset(world_x: i32, world_z: i32, seed: u32) -> f32 {
    let wx = world_x as f32;
    let wz = world_z as f32;
    let macro_p = fractal_noise(wx, wz, 0.028, 3, 0.5, seed ^ 0x5A4F_1101);
    let micro_p = crate::core::noise::gradient_noise_2d(
        wx * 0.085,
        wz * 0.085,
        seed ^ 0x5A4F_2202,
    );
    macro_p * 2.6 + micro_p * 0.80 - 0.05
}

/// Evaluates isolated, Mud-rimmed `LiquidSludge` bog pools situated strictly on swamp islands
/// (`sample_swamp_basin_offset >= 1.15` at pool center) so sludge never shares a seam with water.
pub fn sample_swamp_sludge_pool(world_x: i32, world_z: i32, seed: u32) -> f32 {
    const CELL: i32 = 38;
    let wx = world_x as f32;
    let wz = world_z as f32;
    let warp_x = crate::core::noise::gradient_noise_2d(
        wx * 0.06,
        wz * 0.06,
        seed.wrapping_add(0x510D_1111),
    ) * 2.2;
    let warp_z = crate::core::noise::gradient_noise_2d(
        wx * 0.06 + 31.0,
        wz * 0.06 + 31.0,
        seed.wrapping_add(0x510D_2222),
    ) * 2.2;

    let px = wx + warp_x;
    let pz = wz + warp_z;
    let cx0 = (px / CELL as f32).floor() as i32;
    let cz0 = (pz / CELL as f32).floor() as i32;

    let mut best_norm = 9.0f32;
    for dz in -1..=1 {
        for dx in -1..=1 {
            let cx = cx0 + dx;
            let cz = cz0 + dz;
            let h = crate::core::noise::hash_2d(cx, cz, seed.wrapping_add(0x510D_6E01));
            if (h % 10) >= 5 {
                continue;
            }
            let off_x = 8 + ((h >> 4) % (CELL as u32 - 16)) as i32;
            let off_z = 8 + ((h >> 12) % (CELL as u32 - 16)) as i32;
            let sx = cx * CELL + off_x;
            let sz = cz * CELL + off_z;
            if sample_swamp_basin_offset(sx, sz, seed) < 1.15 {
                continue;
            }
            let radius = 3.0 + (((h >> 20) & 0xFF) as f32 / 255.0) * 1.6;
            let norm = (px - sx as f32).hypot(pz - sz as f32) / radius;
            if norm < best_norm {
                best_norm = norm;
            }
        }
    }
    best_norm
}

/// Deterministic sample of a rare `LiquidTar` bog pit inside dark `MistyWoods`.
#[derive(Clone, Copy, Debug)]
pub struct MistyTarPoolSample {
    pub norm_dist: f32,
    pub water_level: i32,
    pub depth: f32,
}

/// Evaluates rare warped `LiquidTar` bog pools in `MistyWoods` (absent outside `MistyWoods`).
pub fn sample_misty_tar_pool(
    world_x: i32,
    world_z: i32,
    sea_level: i32,
    seed: u32,
) -> Option<MistyTarPoolSample> {
    const CELL: i32 = 52;
    let wx = world_x as f32;
    let wz = world_z as f32;
    let warp_x = crate::core::noise::gradient_noise_2d(
        wx * 0.055,
        wz * 0.055,
        seed.wrapping_add(0x7A90_1111),
    ) * 2.4;
    let warp_z = crate::core::noise::gradient_noise_2d(
        wx * 0.055 + 23.0,
        wz * 0.055 + 23.0,
        seed.wrapping_add(0x7A90_2222),
    ) * 2.4;

    let px = wx + warp_x;
    let pz = wz + warp_z;
    let cx0 = (px / CELL as f32).floor() as i32;
    let cz0 = (pz / CELL as f32).floor() as i32;

    let mut best: Option<MistyTarPoolSample> = None;
    for dz in -1..=1 {
        for dx in -1..=1 {
            let cx = cx0 + dx;
            let cz = cz0 + dz;
            let h = crate::core::noise::hash_2d(cx, cz, seed.wrapping_add(0x7A90_B001));
            // ~35% of Misty Woods cells spawn a dark tar pit
            if (h % 20) >= 7 {
                continue;
            }
            let off_x = 9 + ((h >> 4) % (CELL as u32 - 18)) as i32;
            let off_z = 9 + ((h >> 12) % (CELL as u32 - 18)) as i32;
            let sx = (cx * CELL + off_x) as f32;
            let sz = (cz * CELL + off_z) as f32;
            let radius = 3.0 + (((h >> 20) & 0xFF) as f32 / 255.0) * 1.6;
            let norm = (px - sx).hypot(pz - sz) / radius;
            if norm < best.map_or(9.0, |b| b.norm_dist) {
                best = Some(MistyTarPoolSample {
                    norm_dist: norm,
                    water_level: sea_level + 4 + ((h >> 8) % 2) as i32,
                    depth: 1.8 + (((h >> 24) & 0x07) as f32 / 7.0) * 1.1,
                });
            }
        }
    }
    best
}

/// Deterministic sample of a conical Volcanic Caldera (`Lava` crater) or low Lava Pool.
#[derive(Clone, Copy, Debug)]
pub struct VolcanicCalderaSample {
    pub norm_dist: f32,
    pub is_big_caldera: bool,
    pub lava_level: i32,
    pub rim_boost: f32,
    pub depth: f32,
}

/// Evaluates cellular warped Volcanic Calderas and smaller lowland Lava Pools in `VolcanicWastes`.
pub fn sample_volcanic_caldera(
    world_x: i32,
    world_z: i32,
    sea_level: i32,
    seed: u32,
) -> Option<VolcanicCalderaSample> {
    let wx = world_x as f32;
    let wz = world_z as f32;
    let warp_x = crate::core::noise::gradient_noise_2d(
        wx * 0.042,
        wz * 0.042,
        seed.wrapping_add(0x701C_1111),
    ) * 3.8;
    let warp_z = crate::core::noise::gradient_noise_2d(
        wx * 0.042 + 41.0,
        wz * 0.042 + 41.0,
        seed.wrapping_add(0x701C_2222),
    ) * 3.8;
    let px = wx + warp_x;
    let pz = wz + warp_z;

    let mut best: Option<VolcanicCalderaSample> = None;

    // 1. Large Volcanic Caldera Cones (CELL = 132)
    const BIG_CELL: i32 = 132;
    let bx0 = (px / BIG_CELL as f32).floor() as i32;
    let bz0 = (pz / BIG_CELL as f32).floor() as i32;
    for dz in -1..=1 {
        for dx in -1..=1 {
            let cx = bx0 + dx;
            let cz = bz0 + dz;
            let h = crate::core::noise::hash_2d(cx, cz, seed.wrapping_add(0x701C_CA1D));
            if (h % 10) >= 6 {
                continue;
            }
            let off_x = 28 + ((h >> 4) % (BIG_CELL as u32 - 56)) as i32;
            let off_z = 28 + ((h >> 12) % (BIG_CELL as u32 - 56)) as i32;
            let sx = (cx * BIG_CELL + off_x) as f32;
            let sz = (cz * BIG_CELL + off_z) as f32;
            let radius = 10.5 + (((h >> 20) & 0xFF) as f32 / 255.0) * 5.5;
            let norm = (px - sx).hypot(pz - sz) / radius;
            if norm < 2.45 && best.is_none_or(|b| norm < b.norm_dist) {
                let rim_boost = 17.0 + (((h >> 8) & 0x07) as f32);
                best = Some(VolcanicCalderaSample {
                    norm_dist: norm,
                    is_big_caldera: true,
                    lava_level: sea_level + 10 + rim_boost.round() as i32 - 4,
                    rim_boost,
                    depth: 3.2,
                });
            }
        }
    }
    if best.is_some() {
        return best;
    }

    // 2. Small Lowland Lava Pools outside main calderas (CELL = 44)
    const POOL_CELL: i32 = 44;
    let px0 = (px / POOL_CELL as f32).floor() as i32;
    let pz0 = (pz / POOL_CELL as f32).floor() as i32;
    for dz in -1..=1 {
        for dx in -1..=1 {
            let cx = px0 + dx;
            let cz = pz0 + dz;
            let h = crate::core::noise::hash_2d(cx, cz, seed.wrapping_add(0x701C_9001));
            if (h % 10) >= 4 {
                continue;
            }
            let off_x = 10 + ((h >> 4) % (POOL_CELL as u32 - 20)) as i32;
            let off_z = 10 + ((h >> 12) % (POOL_CELL as u32 - 20)) as i32;
            let sx = (cx * POOL_CELL + off_x) as f32;
            let sz = (cz * POOL_CELL + off_z) as f32;
            let radius = 3.6 + (((h >> 20) & 0xFF) as f32 / 255.0) * 2.2;
            let norm = (px - sx).hypot(pz - sz) / radius;
            if norm < 1.45 && best.is_none_or(|b| norm < b.norm_dist) {
                best = Some(VolcanicCalderaSample {
                    norm_dist: norm,
                    is_big_caldera: false,
                    lava_level: sea_level + 5 + ((h >> 8) % 2) as i32,
                    rim_boost: 0.0,
                    depth: 2.1,
                });
            }
        }
    }
    best
}

/// Applies volcanic caldera cone & crater/lava-pool sculpting to `raw_height`.
#[inline]
pub fn apply_volcanic_caldera_height(
    raw_height: f32,
    sea_level: i32,
    caldera: VolcanicCalderaSample,
) -> f32 {
    let sea_f = sea_level as f32;
    if caldera.is_big_caldera {
        let base = sea_f + 10.0;
        let rim_top = base + caldera.rim_boost;
        let lava_f = caldera.lava_level as f32;
        if caldera.norm_dist < 1.0 {
            lava_f - caldera.depth * (1.0 - caldera.norm_dist * caldera.norm_dist * 0.72)
        } else if caldera.norm_dist < 1.25 {
            let t = (caldera.norm_dist - 1.0) / 0.25;
            lerp(lava_f + 1.2, rim_top, t * t * (3.0 - 2.0 * t))
        } else {
            let t = ((caldera.norm_dist - 1.25) / 1.20).clamp(0.0, 1.0);
            let st = t * t * (3.0 - 2.0 * t);
            lerp(rim_top, raw_height.min(base + 8.0), st)
        }
    } else if raw_height < sea_f + 18.0 {
        let lava_f = caldera.lava_level as f32;
        if caldera.norm_dist < 1.0 {
            lava_f - caldera.depth * (1.0 - caldera.norm_dist * caldera.norm_dist * 0.68)
        } else {
            let t = ((caldera.norm_dist - 1.0) / 0.45).clamp(0.0, 1.0);
            lerp(lava_f + 0.75, raw_height.max(lava_f + 0.75), t * t * (3.0 - 2.0 * t))
        }
    } else {
        raw_height
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TerrainColumn {
    pub terrain_height: i32,
    pub water_level: Option<i32>,
    pub biome: BiomeType,
    pub is_beach: bool,
    pub is_cliff: bool,
    pub is_underground_river: bool,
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
            is_underground_river: false,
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

    // Large-scale terrain.
    pub base_height: f32,
    pub macro_amplitude: f32,
    pub macro_frequency: f32,

    // Smaller terrain details.
    pub detail_amplitude: f32,
    pub detail_frequency: f32,
    pub detail_octaves: u32,
    pub persistence: f32,

    // Water, rivers & oceans.
    pub sea_level: i32,
    pub river_frequency: f32,
    pub river_width: f32,
    pub river_depth: f32,
    pub tributary_abundance: f32,
    pub reach_flatness: f32,

    // Organic lakes & ponds
    pub lake_abundance: f32,
    pub lake_size: f32,
    pub lake_depth: f32,

    // Mountain ridges and rolling hills
    pub mountain_ridge_height: f32,
    pub rolling_hills_amplitude: f32,

    // Advanced Phase 6 procedural systems
    pub climate: ClimateGenerator,
    pub strata: StrataGenerator,

    // Phase 12 procedural vegetation
    pub tree_density: f32,

    // Purely procedural radial Laboratory world showcasing all 26 surface biomes
    #[reflect(ignore)]
    pub laboratory_map: Option<std::sync::Arc<LaboratoryWorldMap>>,

    // Generation version tracker to signal runtime remeshing when tweaked in inspector
    pub version: u32,
}

impl Default for TerrainGenerator {
    fn default() -> Self {
        Self {
            seed: 1337,

            // Baseline elevation in voxels
            base_height: 16.0,

            // Broad continental landforms
            macro_amplitude: 4.0,
            macro_frequency: 0.0260,

            // Local terrain relief
            detail_amplitude: 5.4,
            detail_frequency: 0.032,
            detail_octaves: 3,
            persistence: 0.5,

            // Mountain ridges and rolling hills
            mountain_ridge_height: 54.0,
            rolling_hills_amplitude: 10.0,

            // Sea level in voxels
            sea_level: 12,

            river_frequency: 0.0038,
            river_width: 0.055,
            river_depth: 3.5,
            tributary_abundance: 0.35,
            reach_flatness: 1.0,

            lake_abundance: 0.25,
            lake_size: 38.0,
            lake_depth: 5.8,

            climate: ClimateGenerator::default(),
            strata: StrataGenerator::default(),

            // Tree generation disabled for initial terrain validation
            tree_density: 0.0,

            laboratory_map: None,

            version: 0,
        }
    }
}

const SHARED_COLUMN_CACHE_CAP: usize = 1024;

type ColumnGridArc = std::sync::Arc<[TerrainColumn; CHUNK_SIZE * CHUNK_SIZE]>;

struct SharedColumnCache {
    map: std::collections::HashMap<(u64, i32, i32), ColumnGridArc>,
    order: std::collections::VecDeque<(u64, i32, i32)>,
}

impl SharedColumnCache {
    fn new() -> Self {
        Self {
            map: std::collections::HashMap::with_capacity(SHARED_COLUMN_CACHE_CAP),
            order: std::collections::VecDeque::with_capacity(SHARED_COLUMN_CACHE_CAP),
        }
    }

    fn get(&self, key: &(u64, i32, i32)) -> Option<ColumnGridArc> {
        self.map.get(key).cloned()
    }

    fn insert(&mut self, key: (u64, i32, i32), val: ColumnGridArc) {
        if self.map.contains_key(&key) {
            return;
        }
        while self.map.len() >= SHARED_COLUMN_CACHE_CAP {
            if let Some(old_key) = self.order.pop_front() {
                self.map.remove(&old_key);
            } else {
                break;
            }
        }
        self.order.push_back(key);
        self.map.insert(key, val);
    }
}

static SHARED_COLUMN_CACHE: std::sync::OnceLock<std::sync::Mutex<SharedColumnCache>> =
    std::sync::OnceLock::new();

impl TerrainGenerator {
    #[inline]
    fn column_cache_fingerprint(&self) -> u64 {
        let mut h = (self.seed as u64) | ((self.version as u64) << 32);
        h ^= (self.sea_level as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h ^= (self.base_height.to_bits() as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= (self.macro_amplitude.to_bits() as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^= (self.detail_amplitude.to_bits() as u64).rotate_left(17);
        h ^= (self.mountain_ridge_height.to_bits() as u64).rotate_left(31);
        h ^= (self.river_frequency.to_bits() as u64).rotate_left(43);
        h ^= (self.lake_abundance.to_bits() as u64).rotate_left(53);
        if let Some(ref lab) = self.laboratory_map {
            h ^= lab.fingerprint();
        }
        h
    }

    fn get_or_build_chunk_columns(&self, chunk_x: i32, chunk_z: i32) -> ColumnGridArc {
        let key = (self.column_cache_fingerprint(), chunk_x, chunk_z);
        let mutex =
            SHARED_COLUMN_CACHE.get_or_init(|| std::sync::Mutex::new(SharedColumnCache::new()));

        if let Ok(guard) = mutex.lock()
            && let Some(cached) = guard.get(&key)
        {
            return cached;
        }

        let origin_x = chunk_x * CHUNK_SIZE as i32;
        let origin_z = chunk_z * CHUNK_SIZE as i32;
        let mut columns = [TerrainColumn::default(); CHUNK_SIZE * CHUNK_SIZE];

        for z in 0..CHUNK_SIZE {
            for x_start in (0..CHUNK_SIZE).step_by(4) {
                let wx = [
                    origin_x + x_start as i32,
                    origin_x + x_start as i32 + 1,
                    origin_x + x_start as i32 + 2,
                    origin_x + x_start as i32 + 3,
                ];
                let wz = [origin_z + z as i32; 4];
                let cols = self.sample_columns_x4(wx, wz);
                for (lane, col) in cols.into_iter().enumerate() {
                    columns[column_index(x_start + lane, z)] = col;
                }
            }
        }

        let arc: ColumnGridArc = std::sync::Arc::new(columns);
        if let Ok(mut guard) = mutex.lock() {
            guard.insert(key, arc.clone());
        }
        arc
    }

    #[inline]
    pub fn sample_column_cached(&self, world_x: i32, world_z: i32) -> TerrainColumn {
        let cx = world_x.div_euclid(CHUNK_SIZE as i32);
        let cz = world_z.div_euclid(CHUNK_SIZE as i32);
        let lx = world_x.rem_euclid(CHUNK_SIZE as i32) as usize;
        let lz = world_z.rem_euclid(CHUNK_SIZE as i32) as usize;
        let key = (self.column_cache_fingerprint(), cx, cz);
        let mutex =
            SHARED_COLUMN_CACHE.get_or_init(|| std::sync::Mutex::new(SharedColumnCache::new()));
        if let Ok(guard) = mutex.lock()
            && let Some(cached) = guard.get(&key)
        {
            return cached[column_index(lx, lz)];
        }
        self.sample_column(world_x, world_z)
    }

    /// Fast 5-point bounding evaluation (4 corners + center) providing a safe upper-bound
    /// on the maximum solid terrain, water, and tree canopy height anywhere within chunk column (chunk_x, chunk_z).
    /// Fast 5-point bounding evaluation returning `(min_height, max_height)` in a single pass.
    /// Used by chunk streaming to avoid evaluating the same 5 noise points twice per column.
    pub fn estimate_chunk_height_bounds(&self, chunk_x: i32, chunk_z: i32) -> (i32, i32) {
        let chunk_origin_x = chunk_x * CHUNK_SIZE as i32;
        let chunk_origin_z = chunk_z * CHUNK_SIZE as i32;

        let samples = [
            (chunk_origin_x, chunk_origin_z),
            (chunk_origin_x + (CHUNK_SIZE as i32 - 1), chunk_origin_z),
            (chunk_origin_x, chunk_origin_z + (CHUNK_SIZE as i32 - 1)),
            (
                chunk_origin_x + (CHUNK_SIZE as i32 - 1),
                chunk_origin_z + (CHUNK_SIZE as i32 - 1),
            ),
            (
                chunk_origin_x + (CHUNK_SIZE as i32 / 2),
                chunk_origin_z + (CHUNK_SIZE as i32 / 2),
            ),
        ];

        let mut min_h = f32::MAX;
        let mut max_h = f32::MIN;
        for (sx, sz) in samples {
            let (raw_h, _, _) = self.continuous_height_and_biome(sx, sz);
            min_h = min_h.min(raw_h);
            max_h = max_h.max(raw_h);
        }

        let sea_level = self.effective_sea_level() as f32;
        let bound_min = (min_h.min(sea_level) - 16.0).floor() as i32;
        let bound_max = (max_h.max(sea_level) + 24.0).ceil() as i32;
        (bound_min, bound_max)
    }

    /// Used for O(1) early rejection of empty sky chunks.
    pub fn estimate_chunk_max_height(&self, chunk_x: i32, chunk_z: i32) -> i32 {
        self.estimate_chunk_height_bounds(chunk_x, chunk_z).1
    }

    /// Fast 5-point bounding evaluation providing a safe lower-bound
    /// on the minimum solid terrain or seabed height anywhere within chunk column (chunk_x, chunk_z).
    /// Used to ensure visible surface terrain and water chunks stay loaded when player is flying high.
    pub fn estimate_chunk_surface_min_height(&self, chunk_x: i32, chunk_z: i32) -> i32 {
        self.estimate_chunk_height_bounds(chunk_x, chunk_z).0
    }

    pub fn generate_chunk(&self, chunk_coordinate: IVec3) -> Chunk {
        let chunk_origin = chunk_coordinate * CHUNK_SIZE as i32;
        let chunk_min_y = chunk_origin.y;
        let chunk_max_y = chunk_min_y + CHUNK_SIZE as i32 - 1;

        // 1. Bedrock floor fast path: bottom layers below bedrock are 100% solid Dreadstone
        if chunk_max_y <= self.strata.bedrock_min_block_y {
            let mut chunk = Chunk::filled(Voxel::Mantle);
            chunk.set_subterranean(true);
            return chunk;
        }

        // 2. Sky fast path: if chunk is strictly above estimated max terrain height + canopy, return Air in O(1)
        let est_max = self.estimate_chunk_max_height(chunk_coordinate.x, chunk_coordinate.z);
        if chunk_min_y > est_max {
            return Chunk::filled(Voxel::Air);
        }

        let columns = self.get_or_build_chunk_columns(chunk_coordinate.x, chunk_coordinate.z);
        let mut maximum_filled_height = i32::MIN;
        let mut minimum_filled_height = i32::MAX;

        for col in columns.iter() {
            let col_top = col.terrain_height;
            let filled_height = col.water_level.unwrap_or(col_top).max(col_top) + 16;
            maximum_filled_height = maximum_filled_height.max(filled_height);
            minimum_filled_height = minimum_filled_height.min(col_top);
        }

        // Entire chunk is above terrain, water, AND any potential tree canopies
        if chunk_min_y > maximum_filled_height + 16 {
            return Chunk::filled(Voxel::Air);
        }

        let mut voxels = vec![Voxel::Air; CHUNK_VOLUME];
        let mut chunk_shapes: Vec<(usize, BlockShape, u8)> = Vec::new();
        let mut has_solid_voxels = false;
        let mut has_surface_overhang = false;

        if chunk_min_y <= maximum_filled_height {
            has_solid_voxels = true;

            for z in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let column = columns[column_index(x, z)];

                    for y in 0..CHUNK_SIZE {
                        let world_y = chunk_origin.y + y as i32;
                        let world_x = chunk_origin.x + x as i32;
                        let world_z = chunk_origin.z + z as i32;

                        let voxel = self.voxel_at(column, world_x, world_y, world_z);
                        if voxel != Voxel::Air {
                            let idx = x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE;
                            voxels[idx] = voxel;

                            if world_y > column.terrain_height
                                && voxel.is_collidable()
                                && !voxel.is_fluid()
                            {
                                has_surface_overhang = true;
                            }

                            if world_y == column.terrain_height
                                && column.surface_shape != BlockShape::Full
                            {
                                chunk_shapes.push((
                                    idx,
                                    column.surface_shape,
                                    column.shape_orientation,
                                ));
                            }
                        }
                    }
                }
            }

            // Surface Overhang & Basalt Outcrop Shaping: sculpt 3D surface rock mounds/outcrops
            // with stairs and slabs along curves, crests, and overhang undersides.
            if has_surface_overhang {
                let is_solid_world = |voxels_buf: &[Voxel], wx: i32, wy: i32, wz: i32| -> bool {
                    let lx = wx - chunk_origin.x;
                    let ly = wy - chunk_origin.y;
                    let lz = wz - chunk_origin.z;
                    if (0..CHUNK_SIZE as i32).contains(&lx)
                        && (0..CHUNK_SIZE as i32).contains(&ly)
                        && (0..CHUNK_SIZE as i32).contains(&lz)
                    {
                        let v = voxels_buf[lx as usize
                            + lz as usize * CHUNK_SIZE
                            + ly as usize * CHUNK_SIZE * CHUNK_SIZE];
                        v.is_collidable() && !v.is_fluid()
                    } else {
                        let col = if (0..CHUNK_SIZE as i32).contains(&lx)
                            && (0..CHUNK_SIZE as i32).contains(&lz)
                        {
                            columns[column_index(lx as usize, lz as usize)]
                        } else {
                            self.sample_column_cached(wx, wz)
                        };
                        let v = self.voxel_at(col, wx, wy, wz);
                        v.is_collidable() && !v.is_fluid()
                    }
                };

                for z in 0..CHUNK_SIZE {
                    for x in 0..CHUNK_SIZE {
                        let column = columns[column_index(x, z)];
                        let world_x = chunk_origin.x + x as i32;
                        let world_z = chunk_origin.z + z as i32;

                        for y in 0..CHUNK_SIZE {
                            let world_y = chunk_origin.y + y as i32;
                            if world_y <= column.terrain_height {
                                continue;
                            }
                            let idx = x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE;
                            let voxel = voxels[idx];
                            if !voxel.is_collidable()
                                || voxel.is_fluid()
                                || voxel.is_shape_locked()
                                || voxel.is_crystal_solid_block()
                            {
                                continue;
                            }

                            let above_solid =
                                is_solid_world(&voxels, world_x, world_y + 1, world_z);
                            let below_solid =
                                is_solid_world(&voxels, world_x, world_y - 1, world_z);
                            let air_east = !is_solid_world(&voxels, world_x + 1, world_y, world_z);
                            let air_west = !is_solid_world(&voxels, world_x - 1, world_y, world_z);
                            let air_south = !is_solid_world(&voxels, world_x, world_y, world_z + 1);
                            let air_north = !is_solid_world(&voxels, world_x, world_y, world_z - 1);
                            let air_count = (air_east as u8)
                                + (air_west as u8)
                                + (air_south as u8)
                                + (air_north as u8);

                            if air_count == 0 {
                                continue;
                            }

                            let h = (world_x.wrapping_mul(374_761_393)
                                ^ world_y.wrapping_mul(265_443_576)
                                ^ world_z.wrapping_mul(668_265_263)
                                ^ (self.seed as i32))
                                .unsigned_abs()
                                % 100;

                            if !above_solid && below_solid {
                                if air_count == 1 {
                                    let stair_orient = if air_east {
                                        1 // Air at +X, step ascends toward -X
                                    } else if air_west {
                                        0 // Air at -X, step ascends toward +X
                                    } else if air_south {
                                        3 // Air at +Z, step ascends toward -Z
                                    } else {
                                        2 // Air at -Z, step ascends toward +Z
                                    };
                                    if h < 45 {
                                        chunk_shapes.push((idx, BlockShape::Stair, stair_orient));
                                    } else if h < 80 {
                                        chunk_shapes.push((idx, BlockShape::Slab, 0));
                                    }
                                } else if air_count == 2 {
                                    // Outer corner (adjacent air faces, not a thin wall)
                                    let is_opposite =
                                        (air_east && air_west) || (air_north && air_south);
                                    if !is_opposite && h < 75 {
                                        chunk_shapes.push((idx, BlockShape::Slab, 0));
                                    }
                                } else if air_count >= 3 && h < 65 {
                                    chunk_shapes.push((idx, BlockShape::Slab, 0));
                                }
                            } else if above_solid && !below_solid && air_count == 1 && h < 40 {
                                let inv_orient = if air_east {
                                    5
                                } else if air_west {
                                    4
                                } else if air_south {
                                    7
                                } else {
                                    6
                                };
                                if h < 25 {
                                    chunk_shapes.push((idx, BlockShape::Stair, inv_orient));
                                } else {
                                    chunk_shapes.push((idx, BlockShape::Slab, 1));
                                }
                            }
                        }
                    }
                }
            }

            // Subterranean Ores & Crystal Geodes Generation
            ores::populate_chunk_ores(&mut voxels, chunk_origin, self.seed);
        }

        // Phase 20.5: Multi-Chunk Procedural Trees & Arboreal Crops (run BEFORE flora so pebbles,
        // rubble, and wild crops never spawn underneath tree trunks or buttress roots!)
        let wrote_trees = trees::populate_chunk_trees(
            &mut voxels,
            &mut chunk_shapes,
            chunk_origin,
            self.seed,
            |wx, wz| {
                let lx = wx - chunk_origin.x;
                let lz = wz - chunk_origin.z;
                if (0..CHUNK_SIZE as i32).contains(&lx) && (0..CHUNK_SIZE as i32).contains(&lz) {
                    columns[column_index(lx as usize, lz as usize)]
                } else {
                    self.sample_column_cached(wx, wz)
                }
            },
            |wx, wy, wz, col| {
                let g = self.voxel_at(col, wx, wy, wz);
                if g.is_solid_opaque() && !g.is_fluid() && !g.is_empty() {
                    Some(g)
                } else {
                    None
                }
            },
        );
        if wrote_trees {
            has_solid_voxels = true;
        }

        // Surface Cobble/Mossy Rock Clusters & Ground Leaf Bushes (after trees so they never
        // collide with tree trunks, before flora so grass/flowers scatter cleanly around them)
        let wrote_surface_features = trees::populate_chunk_boulders_and_bushes(
            &mut voxels,
            &mut chunk_shapes,
            chunk_origin,
            self.seed,
            |wx, wz| {
                let lx = wx - chunk_origin.x;
                let lz = wz - chunk_origin.z;
                if (0..CHUNK_SIZE as i32).contains(&lx) && (0..CHUNK_SIZE as i32).contains(&lz) {
                    columns[column_index(lx as usize, lz as usize)]
                } else {
                    self.sample_column_cached(wx, wz)
                }
            },
            |wx, wy, wz, col| {
                let g = self.voxel_at(col, wx, wy, wz);
                if g.is_solid_opaque() && !g.is_fluid() && !g.is_empty() {
                    Some(g)
                } else {
                    None
                }
            },
        );
        if wrote_surface_features {
            has_solid_voxels = true;
        }

        // Phase 20 (Blocks 1..4): Surface Scatter, Flora, Wild Crops, Marine & Cave Features
        let shapes_before_flora = chunk_shapes.len();
        flora::populate_chunk_flora(
            &mut voxels,
            &mut chunk_shapes,
            &columns,
            chunk_origin,
            self.seed,
            |wx, wy, wz, col| self.voxel_at(col, wx, wy, wz),
        );
        if !has_solid_voxels && chunk_shapes.len() > shapes_before_flora {
            has_solid_voxels = true;
        }

        if !has_solid_voxels {
            return Chunk::filled(Voxel::Air);
        }

        let mut chunk = Chunk::from_voxels(voxels);
        for (idx, shape, orientation) in chunk_shapes {
            let (lx, ly, lz) = Chunk::index_to_xyz(idx);
            chunk.set_shape(lx, ly, lz, shape, orientation);
        }

        let is_subterranean = chunk_max_y < minimum_filled_height;
        chunk.set_subterranean(is_subterranean);

        chunk
    }

    pub fn effective_sea_level(&self) -> i32 {
        logical_block_top(self.sea_level)
    }

    /// Searches outward in expanding rings from `(start_x, start_z)` to find the nearest safe
    /// dry-land spawn coordinate (never underwater, in an ocean, river, or lake).
    pub fn find_safe_land_spawn(&self, start_x: i32, start_z: i32) -> (i32, i32) {
        let sea_level = self.effective_sea_level();
        let is_good_land = |x: i32, z: i32, allow_high: bool| -> bool {
            let col = self.sample_column(x, z);
            if col.water_level.is_some() || col.is_river || col.is_lake {
                return false;
            }
            if col.terrain_height < sea_level + 1 {
                return false;
            }
            if !allow_high && col.terrain_height > sea_level + 40 {
                return false;
            }
            !matches!(
                col.biome,
                BiomeType::WarmOcean
                    | BiomeType::ColdOcean
                    | BiomeType::CoralReefs
                    | BiomeType::Mudflats
            )
        };

        if is_good_land(start_x, start_z, false) {
            return (start_x, start_z);
        }

        // Expanding circular spiral search up to 2048 blocks for nearest gentle dry land
        for pass in 0..2 {
            let allow_high = pass == 1;
            let mut radius = 16i32;
            while radius <= 2048 {
                let steps = ((radius / 8).clamp(12, 48)) as usize;
                for s in 0..steps {
                    let angle = (s as f32 / steps as f32) * std::f32::consts::TAU;
                    let cx = start_x + (angle.cos() * radius as f32).round() as i32;
                    let cz = start_z + (angle.sin() * radius as f32).round() as i32;
                    if is_good_land(cx, cz, allow_high) {
                        return (cx, cz);
                    }
                }
                radius += if radius < 128 { 16 } else if radius < 512 { 32 } else { 64 };
            }
        }

        (start_x, start_z)
    }

    pub fn continuous_height_and_biome_with_climate(
        &self,
        world_x: i32,
        world_z: i32,
    ) -> (f32, BiomeType, bool, ClimateSample) {
        if let Some(ref lab) = self.laboratory_map {
            return lab.sample_column_data(world_x, world_z, self.seed);
        }

        let logical_x = world_x.div_euclid(LOGICAL_BLOCK_VOXELS);
        let logical_z = world_z.div_euclid(LOGICAL_BLOCK_VOXELS);
        let sample_x = logical_block_sample_position(logical_x);
        let sample_z = logical_block_sample_position(logical_z);

        let mut climate = self.climate.sample_dithered(sample_x, sample_z, self.seed);

        let mut raw_height = self.natural_height_at(world_x as f32, world_z as f32, &climate);
        let sea_level = self.effective_sea_level();
        let is_underground_river = false;

        if let Some((river_water_y, target_bed, dist_norm, _river_factor, is_headwater_pond)) =
            self.sample_procedural_river(sample_x, sample_z, &climate)
        {
            let wy_f = river_water_y as f32;
            if dist_norm < 1.0 {
                // Active river channel or foothill headwater pond interior
                let inner_t = (1.0 - dist_norm).clamp(0.0, 1.0);
                let carve_t = (inner_t * 1.45).min(1.0);
                let smooth_t = carve_t * carve_t * (3.0 - 2.0 * carve_t);
                let carved = lerp(wy_f - 1.2, target_bed, smooth_t);
                raw_height = carved.min(wy_f - 1.2);
                climate.biome = if is_headwater_pond {
                    BiomeType::Mudflats
                } else if river_water_y <= sea_level + 1 && climate.continentalness < 0.06 {
                    BiomeType::Mudflats
                } else {
                    BiomeType::Mudflats
                };
            } else {
                // Wide natural river valley grading (`1.0 <= dist_norm <= 2.8`), eliminating
                // canyon trenches while sealing immediate shoreline (`dist_norm <= 1.30`) >= wy + 1!
                let shore_y = wy_f + 1.15;
                let bank_t = ((dist_norm - 1.0) / 1.8).clamp(0.0, 1.0);
                let smooth_t = bank_t * bank_t * (3.0 - 2.0 * bank_t);
                let graded = lerp(shore_y, raw_height, smooth_t);
                raw_height = if dist_norm <= 1.32 {
                    graded.max(wy_f + 1.05)
                } else {
                    graded
                };
            }
        } else if let Some((oasis_water_y, carve_depth, t_dist)) =
            self.sample_desert_oasis(world_x, world_z, raw_height, &climate)
        {
            let wy_f = oasis_water_y as f32;
            if t_dist < 0.90 {
                let target_bed = wy_f - carve_depth.max(1.5);
                raw_height = target_bed.min(wy_f - 1.3);
            } else if t_dist <= 1.12 {
                raw_height = (wy_f + 1.1).max(lerp(wy_f + 1.1, raw_height, (t_dist - 0.90) / 0.22));
            } else {
                let s_t = ((t_dist - 1.12) / 0.63).clamp(0.0, 1.0);
                let smooth_t = s_t * s_t * (3.0 - 2.0 * s_t);
                raw_height = lerp(wy_f + 1.2, raw_height, smooth_t);
            }
            if t_dist <= 1.45 {
                climate.biome = BiomeType::Desert;
            }
        } else if matches!(
            climate.biome,
            BiomeType::WillowMarsh | BiomeType::MangroveSwamp
        ) {
            let sea_f = sea_level as f32;
            let basin_target = sea_f + sample_swamp_basin_offset(world_x, world_z, self.seed);
            raw_height = lerp(raw_height, basin_target, 0.78);
            let sludge_nd = sample_swamp_sludge_pool(world_x, world_z, self.seed);
            if sludge_nd < 1.0 {
                raw_height = (sea_f - 0.6 - 1.6 * (1.0 - sludge_nd * sludge_nd * 0.65)).min(sea_f - 0.6);
            } else if sludge_nd < 1.38 {
                let t = (sludge_nd - 1.0) / 0.38;
                raw_height = lerp(raw_height.max(sea_f + 1.05), raw_height, t);
            }
        } else if climate.biome == BiomeType::MistyWoods
            && raw_height < sea_level as f32 + 11.5
        {
            if let Some(tp) = sample_misty_tar_pool(world_x, world_z, sea_level, self.seed) {
                let wl_f = tp.water_level as f32;
                if tp.norm_dist < 1.0 {
                    raw_height = wl_f - tp.depth * (1.0 - tp.norm_dist * tp.norm_dist * 0.68);
                } else if tp.norm_dist < 1.55 {
                    let t = (tp.norm_dist - 1.0) / 0.55;
                    raw_height = lerp(wl_f + 0.75, raw_height.max(wl_f + 0.75), t);
                }
            }
        } else if climate.biome == BiomeType::GeothermalBasin
            && raw_height > sea_level as f32 + 1.0
        {
            let sea_f_geo = sea_level as f32;
            raw_height = lerp(
                raw_height,
                sea_f_geo + 4.0 + geothermal_hills(world_x, world_z, self.seed),
                0.85,
            );
            let sp = sample_geothermal_spring(world_x, world_z, self.seed);
            let wl_f = sea_level as f32 + 3.4 + sp.terrace_offset;
            if sp.norm_dist < 1.0 {
                let inner = sp.norm_dist;
                raw_height = wl_f - sp.pool_depth * (1.0 - inner * inner * 0.72);
            } else if sp.norm_dist < 1.28 {
                let t = (sp.norm_dist - 1.0) / 0.28;
                raw_height = lerp(wl_f + 0.65, raw_height.max(wl_f + 0.65), t * t * (3.0 - 2.0 * t));
            }
        } else if climate.biome == BiomeType::VolcanicWastes && raw_height > sea_level as f32 + 1.0
        {
            if let Some(cal) = sample_volcanic_caldera(world_x, world_z, sea_level, self.seed) {
                raw_height = apply_volcanic_caldera_height(raw_height, sea_level, cal);
            }
        } else if let Some((lake_water_y, carve_depth, t_dist)) =
            self.sample_organic_lake(world_x, world_z, raw_height, &climate)
        {
            let wy_f = lake_water_y as f32;
            if t_dist < 0.90 {
                let target_bed = wy_f - carve_depth.max(1.6);
                raw_height = target_bed.min(wy_f - 1.3);
                climate.biome = BiomeType::Mudflats;
            } else if t_dist <= 1.12 {
                raw_height = (wy_f + 1.1).max(lerp(wy_f + 1.1, raw_height, (t_dist - 0.90) / 0.22));
            } else {
                let s_t = ((t_dist - 1.12) / 0.63).clamp(0.0, 1.0);
                let smooth_t = s_t * s_t * (3.0 - 2.0 * s_t);
                raw_height = lerp(wy_f + 1.2, raw_height, smooth_t);
            }
        }

        (raw_height, climate.biome, is_underground_river, climate)
    }

    /// Evaluates procedural stepped rivers, waterfalls, mountain stream narrowing, and foothill
    /// headwater ponds in Sandbox Mode.
    /// Returns `Some((river_water_y, target_bed_y, dist_norm, river_factor, is_headwater_pond))`
    /// where `dist_norm < 1.0` is inside the water channel/pond and `1.0..=2.8` is the graded valley bank.
    pub fn sample_procedural_river(
        &self,
        sample_x: f32,
        sample_z: f32,
        climate: &ClimateSample,
    ) -> Option<(i32, f32, f32, f32, bool)> {
        if climate.continentalness < -0.05 || climate.continentalness > 0.42 || climate.ridges > 0.45
        {
            return None;
        }

        let warp_x = crate::core::noise::gradient_noise_2d(
            sample_x * 0.0016,
            sample_z * 0.0016,
            self.seed.wrapping_add(101_333),
        ) * 32.0;
        let warp_z = crate::core::noise::gradient_noise_2d(
            sample_x * 0.0016 + 137.0,
            sample_z * 0.0016 + 137.0,
            self.seed.wrapping_add(202_555),
        ) * 32.0;

        let river_noise = fractal_noise(
            sample_x + warp_x,
            sample_z + warp_z,
            self.river_frequency,
            3,
            0.50,
            self.seed.wrapping_add(555_123),
        );
        let raw_dist = river_noise.abs();
        let max_valley_width = self.river_width * 2.8;
        if raw_dist >= max_valley_width {
            return None;
        }

        // Estimate centerline offset so both banks share the exact same reach water elevation!
        let (_, _, center_dx, center_dz) = self.organic_river_sample_with_offset(sample_x, sample_z);
        let cx = sample_x + center_dx;
        let cz = sample_z + center_dz;
        let center_climate = self.climate.sample_dithered(cx, cz, self.seed);
        let c_cont = center_climate.continentalness;
        let c_ridges = center_climate.ridges;

        // Strictly terminate before high mountain peaks (`c_cont > 0.355` or `c_ridges > 0.38`)
        if c_cont < -0.04 || c_cont > 0.355 || c_ridges > 0.38 {
            return None;
        }

        // Narrow river width smoothly as it climbs toward mountain foothills (`c_cont 0.18..0.335`),
        // then flare slightly into a rounded mountain-slope headwater pond right at `0.335..0.355`!
        let is_headwater_pond = (0.332..=0.355).contains(&c_cont);
        let width_scale = if is_headwater_pond {
            let pond_u = ((c_cont - 0.332) / 0.023).clamp(0.0, 1.0);
            let pond_arch = (pond_u * std::f32::consts::PI).sin();
            0.35 + 0.50 * pond_arch
        } else if c_cont > 0.18 {
            let t = ((c_cont - 0.18) / 0.155).clamp(0.0, 1.0);
            1.0 - 0.65 * (t * t * (3.0 - 2.0 * t))
        } else {
            1.0
        };

        let eff_width = (self.river_width * width_scale).max(0.014);
        let dist_norm = raw_dist / eff_width;
        if dist_norm > 2.8 {
            return None;
        }

        let sea_level = self.effective_sea_level();
        let sea_f = sea_level as f32;

        // Smooth baseline river elevation climbing naturally with continental terrain
        let raw_river_y = if c_cont <= 0.015 {
            sea_f
        } else {
            let cont_h = self.base_height + Self::continental_elevation(c_cont) - 2.0;
            cont_h.max(sea_f)
        };

        // Quantize into long flat reaches in gentle lowlands/valleys (1-block steps every ~55-90 blocks)
        // and steeper 3-block waterfall terraces on rugged foothill escarpments!
        let river_water_y = if is_headwater_pond {
            let pond_ref_h = self.base_height + Self::continental_elevation(0.342) - 2.0;
            (pond_ref_h.round() as i32).max(sea_level)
        } else if c_ridges > 0.18 || c_cont > 0.25 {
            (((raw_river_y / 3.0).floor() * 3.0) as i32).max(sea_level)
        } else {
            (raw_river_y.floor() as i32).max(sea_level)
        };

        let river_factor = (1.0 - dist_norm).clamp(0.0, 1.0);
        let depth = if is_headwater_pond {
            2.4 + river_factor * 2.2
        } else {
            1.8 + river_factor * (self.river_depth * width_scale.max(0.55))
        };
        let target_bed = river_water_y as f32 - depth;

        Some((
            river_water_y,
            target_bed,
            dist_norm,
            river_factor,
            is_headwater_pond,
        ))
    }

    /// Computes both the target river water surface elevation and carved bed elevation.
    pub fn river_water_and_bed(
        &self,
        centerline_h: f32,
        river_factor: f32,
        _uncarved_h: f32,
        climate: &ClimateSample,
    ) -> (f32, f32) {
        let sea_level_f = self.effective_sea_level() as f32;
        let water_y = if climate.continentalness <= 0.015 {
            sea_level_f
        } else {
            (centerline_h - 2.0).floor().max(sea_level_f)
        };
        let bed_depth = 2.0 + river_factor * self.river_depth;
        let target_bed = water_y - bed_depth;
        (water_y, target_bed)
    }

    /// Computes the stabilized hydraulic reach water elevation for an inland river.
    pub fn river_water_level(&self, raw_height: f32, climate: &ClimateSample) -> f32 {
        let (water_y, _) = self.river_water_and_bed(raw_height, 0.5, raw_height, climate);
        water_y
    }

    pub fn continuous_height_and_biome(
        &self,
        world_x: i32,
        world_z: i32,
    ) -> (f32, BiomeType, bool) {
        let (raw_height, final_biome, is_underground_river, _) =
            self.continuous_height_and_biome_with_climate(world_x, world_z);
        (raw_height, final_biome, is_underground_river)
    }

    /// Evaluates 4 terrain column heights, biomes, and climates simultaneously using 4-wide SIMD noise.
    pub fn continuous_height_and_biome_x4(
        &self,
        world_xs: [i32; 4],
        world_zs: [i32; 4],
    ) -> [(f32, BiomeType, bool, ClimateSample); 4] {
        if let Some(ref lab) = self.laboratory_map {
            return [
                lab.sample_column_data(world_xs[0], world_zs[0], self.seed),
                lab.sample_column_data(world_xs[1], world_zs[1], self.seed),
                lab.sample_column_data(world_xs[2], world_zs[2], self.seed),
                lab.sample_column_data(world_xs[3], world_zs[3], self.seed),
            ];
        }

        let logical_x = [
            world_xs[0].div_euclid(LOGICAL_BLOCK_VOXELS),
            world_xs[1].div_euclid(LOGICAL_BLOCK_VOXELS),
            world_xs[2].div_euclid(LOGICAL_BLOCK_VOXELS),
            world_xs[3].div_euclid(LOGICAL_BLOCK_VOXELS),
        ];
        let logical_z = [
            world_zs[0].div_euclid(LOGICAL_BLOCK_VOXELS),
            world_zs[1].div_euclid(LOGICAL_BLOCK_VOXELS),
            world_zs[2].div_euclid(LOGICAL_BLOCK_VOXELS),
            world_zs[3].div_euclid(LOGICAL_BLOCK_VOXELS),
        ];

        let sample_x = Simd4f([
            logical_block_sample_position(logical_x[0]),
            logical_block_sample_position(logical_x[1]),
            logical_block_sample_position(logical_x[2]),
            logical_block_sample_position(logical_x[3]),
        ]);
        let sample_z = Simd4f([
            logical_block_sample_position(logical_z[0]),
            logical_block_sample_position(logical_z[1]),
            logical_block_sample_position(logical_z[2]),
            logical_block_sample_position(logical_z[3]),
        ]);

        let climates = self
            .climate
            .sample_dithered_x4(sample_x, sample_z, self.seed);
        let sea_level = self.effective_sea_level();

        let wx_f32 = Simd4f([
            world_xs[0] as f32,
            world_xs[1] as f32,
            world_xs[2] as f32,
            world_xs[3] as f32,
        ]);
        let wz_f32 = Simd4f([
            world_zs[0] as f32,
            world_zs[1] as f32,
            world_zs[2] as f32,
            world_zs[3] as f32,
        ]);

        let raw_heights = self.natural_height_at_x4(wx_f32, wz_f32, &climates);
        let mut res = [(0.0f32, BiomeType::default(), false, climates[0]); 4];

        for i in 0..4 {
            let mut raw_height = raw_heights.0[i];
            let mut climate = climates[i];
            let is_underground_river = false;

            if let Some((river_water_y, target_bed, dist_norm, _river_factor, is_headwater_pond)) =
                self.sample_procedural_river(sample_x.0[i], sample_z.0[i], &climate)
            {
                let wy_f = river_water_y as f32;
                if dist_norm < 1.0 {
                    let inner_t = (1.0 - dist_norm).clamp(0.0, 1.0);
                    let carve_t = (inner_t * 1.45).min(1.0);
                    let smooth_t = carve_t * carve_t * (3.0 - 2.0 * carve_t);
                    let carved = lerp(wy_f - 1.2, target_bed, smooth_t);
                    raw_height = carved.min(wy_f - 1.2);
                    climate.biome = if is_headwater_pond {
                        BiomeType::Mudflats
                    } else if river_water_y <= sea_level + 1 && climate.continentalness < 0.06 {
                        BiomeType::Mudflats
                    } else {
                        BiomeType::Mudflats
                    };
                } else {
                    let shore_y = wy_f + 1.15;
                    let bank_t = ((dist_norm - 1.0) / 1.8).clamp(0.0, 1.0);
                    let smooth_t = bank_t * bank_t * (3.0 - 2.0 * bank_t);
                    let graded = lerp(shore_y, raw_height, smooth_t);
                    raw_height = if dist_norm <= 1.32 {
                        graded.max(wy_f + 1.05)
                    } else {
                        graded
                    };
                }
            } else if let Some((oasis_water_y, carve_depth, t_dist)) =
                self.sample_desert_oasis(world_xs[i], world_zs[i], raw_height, &climate)
            {
                let wy_f = oasis_water_y as f32;
                if t_dist < 0.90 {
                    let target_bed = wy_f - carve_depth.max(1.5);
                    raw_height = target_bed.min(wy_f - 1.3);
                } else if t_dist <= 1.12 {
                    raw_height =
                        (wy_f + 1.1).max(lerp(wy_f + 1.1, raw_height, (t_dist - 0.90) / 0.22));
                } else {
                    let s_t = ((t_dist - 1.12) / 0.63).clamp(0.0, 1.0);
                    let smooth_t = s_t * s_t * (3.0 - 2.0 * s_t);
                    raw_height = lerp(wy_f + 1.2, raw_height, smooth_t);
                }
                if t_dist <= 1.45 {
                    climate.biome = BiomeType::Desert;
                }
            } else if matches!(
                climate.biome,
                BiomeType::WillowMarsh | BiomeType::MangroveSwamp
            ) {
                let sea_f = sea_level as f32;
                let basin_target =
                    sea_f + sample_swamp_basin_offset(world_xs[i], world_zs[i], self.seed);
                raw_height = lerp(raw_height, basin_target, 0.78);
                let sludge_nd = sample_swamp_sludge_pool(world_xs[i], world_zs[i], self.seed);
                if sludge_nd < 1.0 {
                    raw_height =
                        (sea_f - 0.6 - 1.6 * (1.0 - sludge_nd * sludge_nd * 0.65)).min(sea_f - 0.6);
                } else if sludge_nd < 1.38 {
                    let t = (sludge_nd - 1.0) / 0.38;
                    raw_height = lerp(raw_height.max(sea_f + 1.05), raw_height, t);
                }
            } else if climate.biome == BiomeType::MistyWoods
                && raw_height < sea_level as f32 + 11.5
            {
                if let Some(tp) =
                    sample_misty_tar_pool(world_xs[i], world_zs[i], sea_level, self.seed)
                {
                    let wl_f = tp.water_level as f32;
                    if tp.norm_dist < 1.0 {
                        raw_height = wl_f - tp.depth * (1.0 - tp.norm_dist * tp.norm_dist * 0.68);
                    } else if tp.norm_dist < 1.55 {
                        let t = (tp.norm_dist - 1.0) / 0.55;
                        raw_height = lerp(wl_f + 0.75, raw_height.max(wl_f + 0.75), t);
                    }
                }
            } else if climate.biome == BiomeType::GeothermalBasin
                && raw_height > sea_level as f32 + 1.0
            {
                let sea_f_geo = sea_level as f32;
                raw_height = lerp(
                    raw_height,
                    sea_f_geo + 4.0 + geothermal_hills(world_xs[i], world_zs[i], self.seed),
                    0.85,
                );
                let sp = sample_geothermal_spring(world_xs[i], world_zs[i], self.seed);
                let wl_f = sea_level as f32 + 3.4 + sp.terrace_offset;
                if sp.norm_dist < 1.0 {
                    let inner = sp.norm_dist;
                    raw_height = wl_f - sp.pool_depth * (1.0 - inner * inner * 0.72);
                } else if sp.norm_dist < 1.28 {
                    let t = (sp.norm_dist - 1.0) / 0.28;
                    raw_height =
                        lerp(wl_f + 0.65, raw_height.max(wl_f + 0.65), t * t * (3.0 - 2.0 * t));
                }
            } else if climate.biome == BiomeType::VolcanicWastes
                && raw_height > sea_level as f32 + 1.0
            {
                if let Some(cal) =
                    sample_volcanic_caldera(world_xs[i], world_zs[i], sea_level, self.seed)
                {
                    raw_height = apply_volcanic_caldera_height(raw_height, sea_level, cal);
                }
            } else if let Some((lake_water_y, carve_depth, t_dist)) =
                self.sample_organic_lake(world_xs[i], world_zs[i], raw_height, &climate)
            {
                let wy_f = lake_water_y as f32;
                if t_dist < 0.90 {
                    let target_bed = wy_f - carve_depth.max(1.6);
                    raw_height = target_bed.min(wy_f - 1.3);
                    climate.biome = BiomeType::Mudflats;
                } else if t_dist <= 1.12 {
                    raw_height =
                        (wy_f + 1.1).max(lerp(wy_f + 1.1, raw_height, (t_dist - 0.90) / 0.22));
                } else {
                    let s_t = ((t_dist - 1.12) / 0.63).clamp(0.0, 1.0);
                    let smooth_t = s_t * s_t * (3.0 - 2.0 * s_t);
                    raw_height = lerp(wy_f + 1.2, raw_height, smooth_t);
                }
            }

            res[i] = (raw_height, climate.biome, is_underground_river, climate);
        }

        res
    }

    pub fn build_terrain_column(
        &self,
        world_x: i32,
        world_z: i32,
        raw_height: f32,
        final_biome: BiomeType,
        is_underground_river: bool,
        climate: ClimateSample,
    ) -> TerrainColumn {
        let sea_level = self.effective_sea_level();
        let terrain_height = raw_height.round() as i32;
        let mut surface_shape = BlockShape::Full;
        let mut shape_orientation = 0u8;

        let (is_river, is_lake, water_level, river_factor, lake_sample) =
            if let Some(ref lab) = self.laboratory_map {
                let (water_level, mut is_river, mut is_lake) =
                    if let Some((lab_water_y, lab_riv, lab_lake)) =
                        lab.sample_water_kind(world_x, world_z, self.seed)
                    {
                        if terrain_height < lab_water_y {
                            (Some(lab_water_y), lab_riv, lab_lake)
                        } else {
                            (None, false, false)
                        }
                    } else if terrain_height < sea_level {
                        (
                            Some(sea_level),
                            final_biome == BiomeType::Mudflats,
                            final_biome == BiomeType::Mudflats,
                        )
                    } else {
                        (None, false, false)
                    };
                let mut river_factor = if is_river { 0.85 } else { 0.0 };
                if water_level.is_none()
                    && let Some((bank_river, bank_lake, bank_f)) =
                        lab.sample_inland_bank(world_x, world_z)
                {
                    if bank_river {
                        is_river = true;
                        river_factor = bank_f;
                    } else if bank_lake {
                        is_lake = true;
                    }
                }
                let lake_sample = if is_lake {
                    water_level.map(|wy| (wy, 5.5, 0.25))
                } else {
                    None
                };
                (is_river, is_lake, water_level, river_factor, lake_sample)
            } else {
                let logical_x = world_x.div_euclid(LOGICAL_BLOCK_VOXELS);
                let logical_z = world_z.div_euclid(LOGICAL_BLOCK_VOXELS);
                let sample_x = logical_block_sample_position(logical_x);
                let sample_z = logical_block_sample_position(logical_z);

                let uncarved_h =
                    self.natural_height_at(world_x as f32, world_z as f32, &climate);
                let river_info = self.sample_procedural_river(sample_x, sample_z, &climate);

                if let Some((river_water_y, _bed, dist_norm, river_factor, is_pond)) = river_info {
                    let is_river = !is_pond && dist_norm <= 1.18 && !is_underground_river;
                    let is_lake = is_pond && dist_norm <= 1.18;
                    let water_level = if dist_norm < 1.0 && terrain_height < river_water_y {
                        Some(river_water_y)
                    } else if terrain_height < sea_level {
                        Some(sea_level)
                    } else {
                        None
                    };
                    let lake_sample = if is_pond && dist_norm < 1.0 {
                        Some((river_water_y, 3.5, dist_norm * 0.85))
                    } else {
                        None
                    };
                    (is_river, is_lake, water_level, river_factor, lake_sample)
                } else {
                    let oasis_sample =
                        self.sample_desert_oasis(world_x, world_z, uncarved_h, &climate);
                    let lake_sample = oasis_sample.or_else(|| {
                        self.sample_organic_lake(world_x, world_z, uncarved_h, &climate)
                    });
                    let is_lake = lake_sample.is_some_and(|(_, _, t_dist)| t_dist <= 1.18);
                    let mut water_level = if let Some((lake_water_y, _, t_dist)) = lake_sample {
                        if t_dist < 0.90 && terrain_height < lake_water_y {
                            Some(lake_water_y)
                        } else if terrain_height < sea_level {
                            Some(sea_level)
                        } else {
                            None
                        }
                    } else if terrain_height < sea_level {
                        Some(sea_level)
                    } else {
                        None
                    };
                    if water_level.is_none() && final_biome == BiomeType::GeothermalBasin {
                        let sp = sample_geothermal_spring(world_x, world_z, self.seed);
                        if sp.norm_dist < 1.0 {
                            let wl = (sea_level as f32 + 3.4 + sp.terrace_offset).round() as i32;
                            if terrain_height < wl {
                                water_level = Some(wl);
                            }
                        }
                    }
                    if water_level.is_none()
                        && final_biome == BiomeType::MistyWoods
                        && let Some(tp) =
                            sample_misty_tar_pool(world_x, world_z, sea_level, self.seed)
                        && tp.norm_dist < 1.0
                        && terrain_height < tp.water_level
                    {
                        water_level = Some(tp.water_level);
                    }
                    if water_level.is_none()
                        && final_biome == BiomeType::VolcanicWastes
                        && let Some(cal) =
                            sample_volcanic_caldera(world_x, world_z, sea_level, self.seed)
                        && cal.norm_dist < 1.0
                        && terrain_height < cal.lava_level
                    {
                        water_level = Some(cal.lava_level);
                    }
                    (false, is_lake, water_level, 0.0, lake_sample)
                }
            };

        // Ensure open ocean/sea bodies always resolve to an authentic ocean biome
        // (instead of reporting the nearest terrestrial surface biome on the HUD/map).
        let is_already_aquatic = matches!(
            final_biome,
            BiomeType::WarmOcean
                | BiomeType::ColdOcean
                | BiomeType::CoralReefs
                | BiomeType::Mudflats
                | BiomeType::VolcanicWastes
                | BiomeType::Glacier
                | BiomeType::WillowMarsh
                | BiomeType::MangroveSwamp
                | BiomeType::GeothermalBasin
        );
        let final_biome =
            if terrain_height < sea_level && !is_river && !is_lake && !is_already_aquatic {
                let ocean_depth = sea_level - terrain_height;
                if ocean_depth >= 18 || climate.temperature < -0.15 {
                    BiomeType::ColdOcean
                } else {
                    let reef_noise = crate::core::noise::gradient_noise_2d(
                        world_x as f32 * 0.012,
                        world_z as f32 * 0.012,
                        self.seed.wrapping_add(0xC07A_1001),
                    );
                    if climate.temperature > 0.05 && ocean_depth <= 14 && reef_noise > 0.22 {
                        BiomeType::CoralReefs
                    } else {
                        BiomeType::WarmOcean
                    }
                }
            } else {
                final_biome
            };

        // Horizontal beach width: coastal transition strip directly bordering water
        let shore_noise = crate::core::noise::gradient_noise_2d(
            world_x as f32 * 0.12,
            world_z as f32 * 0.12,
            self.seed.wrapping_add(SEED_OFFSET_BEACH_NOISE),
        );
        let max_beach_y = sea_level + 5 + (shore_noise * 3.0).round() as i32;

        let is_coastal_continentalness =
            climate.continentalness >= -0.18 && climate.continentalness <= 0.05;
        let is_coastal_zone = matches!(
            final_biome,
            BiomeType::SandyBeach | BiomeType::GravelBeach | BiomeType::CoralReefs
        ) || is_coastal_continentalness;

        let is_beach = !matches!(
            final_biome,
            BiomeType::WillowMarsh
                | BiomeType::MangroveSwamp
                | BiomeType::GeothermalBasin
                | BiomeType::Mudflats
        ) && is_coastal_zone
            && terrain_height >= sea_level - 2
            && terrain_height <= max_beach_y;

        let mut is_cliff = false;

        let is_submerged = water_level.is_some()
            || lake_sample.is_some_and(|(ly, _, td)| td < 0.95 && terrain_height <= ly);

        // Universal smooth transitions across ALL terrain (dry land, beaches, riverbanks,
        // shallow waterlines, and submerged riverbeds/lakebeds/seafloors). Underwater slabs
        // and stairs are automatically waterlogged by the mesher so the water surface flows
        // seamlessly over them without air pockets.
        {
            let get_effective_height = |nx: i32, nz: i32| -> i32 {
                let (h, _, _) = self.continuous_height_and_biome(nx, nz);
                let th = h.round() as i32;
                if !is_submerged && terrain_height > sea_level {
                    let local_wl = self
                        .laboratory_map
                        .as_ref()
                        .and_then(|l| l.sample_water_level(nx, nz, self.seed))
                        .unwrap_or(sea_level);
                    if th < local_wl && terrain_height >= local_wl {
                        return local_wl;
                    }
                }
                th
            };

            let h_east = get_effective_height(world_x + 1, world_z);
            let h_west = get_effective_height(world_x - 1, world_z);
            let h_south = get_effective_height(world_x, world_z + 1);
            let h_north = get_effective_height(world_x, world_z - 1);

            let d_east = h_east - terrain_height;
            let d_west = h_west - terrain_height;
            let d_south = h_south - terrain_height;
            let d_north = h_north - terrain_height;

            let max_delta = d_east
                .abs()
                .max(d_west.abs())
                .max(d_south.abs())
                .max(d_north.abs());

            let is_cliff_biome = matches!(
                final_biome,
                BiomeType::GravelBeach
                    | BiomeType::AlpinePeaks
                    | BiomeType::Glacier
                    | BiomeType::Badlands
                    | BiomeType::HighlandPlateau
            );

            // Slope-Aware Surface Rules apply on dry land above water level
            if !is_submerged && terrain_height > sea_level {
                is_cliff = if is_cliff_biome {
                    max_delta >= 2
                } else {
                    max_delta >= 3
                };
            }

            // Retain solid blocks on sections of higher terrain for blocky cliffs and stepped terraces
            let edge_noise = crate::core::noise::gradient_noise_2d(
                world_x as f32 * 0.08,
                world_z as f32 * 0.08,
                self.seed.wrapping_add(88_991),
            );

            // Balance crisp full-block ledges (~45%) and smooth slab/stair slopes (~55%)
            // consistently across all elevations (forests, beaches, riverbanks, and ocean floors).
            let keep_solid = edge_noise > 0.05;

            if !is_cliff && !keep_solid {
                let lower_count = (if d_west == -1 { 1 } else { 0 })
                    + (if d_east == -1 { 1 } else { 0 })
                    + (if d_north == -1 { 1 } else { 0 })
                    + (if d_south == -1 { 1 } else { 0 });

                if lower_count == 1 {
                    // Surface stairs restored at a natural frequency (~35%), slabs for remainder
                    let stair_hash = ((world_x.wrapping_mul(374_761_393)
                        ^ world_z.wrapping_mul(668_265_263)
                        ^ (self.seed as i32))
                        .abs()
                        % 100) as f32
                        / 100.0;

                    if stair_hash < 0.35 {
                        surface_shape = BlockShape::Stair;
                        // Orient step towards the higher side so it ascends away from the lower neighbor
                        shape_orientation = if d_east == -1 {
                            1 // Drop to East (+X): step is at -X
                        } else if d_west == -1 {
                            0 // Drop to West (-X): step is at +X
                        } else if d_south == -1 {
                            3 // Drop to South (+Z): step is at -Z
                        } else {
                            2 // Drop to North (-Z): step is at +Z
                        };
                    } else {
                        surface_shape = BlockShape::Slab;
                        shape_orientation = 0; // Bottom Slab
                    }
                } else if lower_count == 2 {
                    // Corner drops use clean bottom slabs
                    surface_shape = BlockShape::Slab;
                    shape_orientation = 0; // Bottom Slab
                }
            }
        }

        let is_beach = is_beach && !is_cliff;

        TerrainColumn {
            terrain_height,
            water_level,
            biome: final_biome,
            is_beach,
            is_cliff,
            is_underground_river,
            is_river,
            is_lake,
            river_factor,
            climate,
            surface_shape,
            shape_orientation,
        }
    }

    pub fn sample_column(&self, world_x: i32, world_z: i32) -> TerrainColumn {
        let (raw_height, final_biome, is_underground_river, climate) =
            self.continuous_height_and_biome_with_climate(world_x, world_z);
        self.build_terrain_column(
            world_x,
            world_z,
            raw_height,
            final_biome,
            is_underground_river,
            climate,
        )
    }

    /// Evaluates 4 terrain columns simultaneously using 4-wide SIMD noise.
    pub fn sample_columns_x4(&self, world_xs: [i32; 4], world_zs: [i32; 4]) -> [TerrainColumn; 4] {
        let samples = self.continuous_height_and_biome_x4(world_xs, world_zs);
        let mut cols = [TerrainColumn::default(); 4];
        for i in 0..4 {
            let (raw_height, final_biome, is_underground_river, climate) = samples[i];
            cols[i] = self.build_terrain_column(
                world_xs[i],
                world_zs[i],
                raw_height,
                final_biome,
                is_underground_river,
                climate,
            );
        }
        cols
    }

    /// Evaluates organic, non-circular natural lakes and ponds.
    /// Lakes only form in natural topographic depressions, valley basins, or flat plateaus.
    /// Never generates harsh circular craters on steep hillsides.
    pub fn sample_organic_lake(
        &self,
        world_x: i32,
        world_z: i32,
        natural_height: f32,
        _climate: &ClimateSample,
    ) -> Option<(i32, f32, f32)> {
        if self.lake_abundance <= 0.01 {
            return None;
        }

        let sea_level = self.effective_sea_level();
        let sea_level_f = sea_level as f32;
        if natural_height <= sea_level_f + 2.0 {
            return None; // Already ocean / coastal water
        }

        let cell_size = 180;
        let cx = world_x.div_euclid(cell_size);
        let cz = world_z.div_euclid(cell_size);

        let h = crate::core::noise::hash_2d(cx, cz, self.seed.wrapping_add(444_222));
        let prob_thresh = (self.lake_abundance.clamp(0.0, 1.0) * 100.0) as u32;
        if (h % 100) >= prob_thresh {
            return None;
        }

        let offset_x = 45 + ((h >> 8) % (cell_size as u32 - 90)) as i32;
        let offset_z = 45 + ((h >> 16) % (cell_size as u32 - 90)) as i32;
        let center_x = cx * cell_size + offset_x;
        let center_z = cz * cell_size + offset_z;

        // Check 8 perimeter points around the lake basin: lakes only form in gentle basins
        // or flat plateaus/valleys (never high on mountain peaks or steep hillsides -> zero craters!)
        let c_climate = self
            .climate
            .sample_dithered(center_x as f32, center_z as f32, self.seed);
        if c_climate.continentalness > 0.34 || c_climate.ridges > 0.32 {
            return None;
        }
        let center_h = self.natural_height_at(center_x as f32, center_z as f32, &c_climate);
        if center_h <= sea_level_f + 2.0 || center_h > 64.0 {
            return None;
        }

        let r_check = self.lake_size * 0.95;
        let mut min_rim = center_h;
        let mut max_rim = center_h;
        for (ox, oz) in [
            (r_check, 0.0),
            (-r_check, 0.0),
            (0.0, r_check),
            (0.0, -r_check),
            (r_check * 0.7, r_check * 0.7),
            (-r_check * 0.7, r_check * 0.7),
            (r_check * 0.7, -r_check * 0.7),
            (-r_check * 0.7, -r_check * 0.7),
        ] {
            let rh = self.natural_height_at(center_x as f32 + ox, center_z as f32 + oz, &c_climate);
            min_rim = min_rim.min(rh);
            max_rim = max_rim.max(rh);
        }
        if max_rim - min_rim > 6.5 {
            return None; // Reject steep hillside to guarantee zero crater walls!
        }

        // Domain-warp the lake coordinates with smooth noise to create
        // completely organic, non-circular shorelines with natural bays and coves.
        let wx = world_x as f32;
        let wz = world_z as f32;

        let warp_x = crate::core::noise::gradient_noise_2d(
            wx * 0.025,
            wz * 0.025,
            self.seed.wrapping_add(888_111),
        ) * (self.lake_size * 0.45);

        let warp_z = crate::core::noise::gradient_noise_2d(
            wx * 0.025 + 67.0,
            wz * 0.025 + 67.0,
            self.seed.wrapping_add(888_222),
        ) * (self.lake_size * 0.45);

        let dx = (world_x - center_x) as f32 + warp_x;
        let dz = (world_z - center_z) as f32 + warp_z;
        let dist = (dx * dx + dz * dz).sqrt();

        let shape_noise = crate::core::noise::gradient_noise_2d(
            wx * 0.045,
            wz * 0.045,
            self.seed.wrapping_add(888_333),
        );
        let organic_radius = self.lake_size * (1.0 + shape_noise * 0.35);

        let t_dist = dist / organic_radius;
        if t_dist <= 1.75 {
            let lake_water_y = ((min_rim - 1.0).round() as i32).max(sea_level);
            let carve_depth = if t_dist < 0.90 {
                let inner_t = t_dist / 0.90;
                1.6 + (1.0 - inner_t * inner_t) * (self.lake_depth * 1.65).max(6.8)
            } else {
                0.0
            };
            Some((lake_water_y, carve_depth, t_dist))
        } else {
            None
        }
    }

    /// Evaluates small, water-centered Desert Oasis pockets exclusively inside desert biomes
    /// (`AncientSands`, `DuneSea`, `DesertSpires`). Returns `(water_y, carve_depth, t_dist)`:
    /// - `t_dist < 0.90`: carved oasis water pool
    /// - `0.90..=1.55`: lush palm & grass oasis shoreline ring surrounded by desert sand
    pub fn sample_desert_oasis(
        &self,
        world_x: i32,
        world_z: i32,
        natural_height: f32,
        climate: &ClimateSample,
    ) -> Option<(i32, f32, f32)> {
        if climate.biome != BiomeType::Desert {
            return None;
        }

        let sea_level = self.effective_sea_level();
        if natural_height <= sea_level as f32 + 2.0 {
            return None;
        }

        let cell_size = 140;
        let cx = world_x.div_euclid(cell_size);
        let cz = world_z.div_euclid(cell_size);

        let h = crate::core::noise::hash_2d(cx, cz, self.seed.wrapping_add(0x0A51_5777));
        if (h % 100) >= 60 {
            return None;
        }

        let offset_x = 34 + ((h >> 8) % (cell_size as u32 - 68)) as i32;
        let offset_z = 34 + ((h >> 16) % (cell_size as u32 - 68)) as i32;
        let center_x = cx * cell_size + offset_x;
        let center_z = cz * cell_size + offset_z;

        // Fast bounding-box reject before sampling center climate/slope
        if (world_x - center_x).abs() > 36 || (world_z - center_z).abs() > 36 {
            return None;
        }

        let c_climate = self
            .climate
            .sample_dithered(center_x as f32, center_z as f32, self.seed);
        if c_climate.biome != BiomeType::Desert {
            return None;
        }

        let check_dist = 12.0;
        let center_h = self.natural_height_at(center_x as f32, center_z as f32, &c_climate);
        let h_east =
            self.natural_height_at(center_x as f32 + check_dist, center_z as f32, &c_climate);
        let h_south =
            self.natural_height_at(center_x as f32, center_z as f32 + check_dist, &c_climate);
        if (h_east - center_h).abs() > 3.5 || (h_south - center_h).abs() > 3.5 {
            return None;
        }

        let wx = world_x as f32;
        let wz = world_z as f32;
        let pool_radius = 9.0 + (((h >> 24) & 0xFF) as f32 / 255.0) * 5.0; // 9..14 blocks

        let warp_x = crate::core::noise::gradient_noise_2d(
            wx * 0.04,
            wz * 0.04,
            self.seed.wrapping_add(0x0A51_1111),
        ) * (pool_radius * 0.35);
        let warp_z = crate::core::noise::gradient_noise_2d(
            wx * 0.04 + 41.0,
            wz * 0.04 + 41.0,
            self.seed.wrapping_add(0x0A51_2222),
        ) * (pool_radius * 0.35);

        let dx = (world_x - center_x) as f32 + warp_x;
        let dz = (world_z - center_z) as f32 + warp_z;
        let dist = (dx * dx + dz * dz).sqrt();

        let shape_noise = crate::core::noise::gradient_noise_2d(
            wx * 0.06,
            wz * 0.06,
            self.seed.wrapping_add(0x0A51_3333),
        );
        let organic_radius = pool_radius * (1.0 + shape_noise * 0.28);
        let t_dist = dist / organic_radius;

        if t_dist <= 1.75 {
            let min_h = center_h.min(h_east).min(h_south);
            let oasis_water_y = ((min_h - 1.0).round() as i32).max(sea_level);
            let carve_depth = if t_dist < 0.90 {
                let inner_t = t_dist / 0.90;
                1.5 + (1.0 - inner_t * inner_t) * 2.8
            } else {
                0.0
            };
            Some((oasis_water_y, carve_depth, t_dist))
        } else {
            None
        }
    }

    /// Backwards compatibility alias for sample_organic_lake.
    #[inline]
    pub fn sample_flat_pond(
        &self,
        world_x: i32,
        world_z: i32,
        natural_height: f32,
        climate: &ClimateSample,
    ) -> Option<(i32, f32)> {
        self.sample_organic_lake(world_x, world_z, natural_height, climate)
            .map(|(wy, cd, _)| (wy, cd))
    }

    /// Evaluates organic meandering river channels and mountain tributaries using continuous
    /// domain-warped ridged multi-octave noise.
    /// Never produces polygonal wireframes, straight lines, or circular loops around hills.
    /// Evaluates organic meandering river channels using multi-octave fractal noise.
    pub fn organic_river_sample(&self, world_x: f32, world_z: f32) -> (f32, bool) {
        let warp_x = crate::core::noise::gradient_noise_2d(
            world_x * 0.0016,
            world_z * 0.0016,
            self.seed.wrapping_add(101_333),
        ) * 32.0;
        let warp_z = crate::core::noise::gradient_noise_2d(
            world_x * 0.0016 + 137.0,
            world_z * 0.0016 + 137.0,
            self.seed.wrapping_add(202_555),
        ) * 32.0;

        let wx = world_x + warp_x;
        let wz = world_z + warp_z;

        let river_noise = fractal_noise(
            wx,
            wz,
            self.river_frequency,
            3,
            0.50,
            self.seed.wrapping_add(555_123),
        );
        let dist = river_noise.abs();
        if dist < self.river_width {
            let factor = 1.0 - (dist / self.river_width);
            (factor, true)
        } else {
            (0.0, false)
        }
    }

    pub fn river_sample(&self, world_x: f32, world_z: f32) -> (f32, bool) {
        self.organic_river_sample(world_x, world_z)
    }

    pub fn river_sample_x4(&self, world_x: Simd4f, world_z: Simd4f) -> ([f32; 4], [bool; 4]) {
        let mut depth_factors = [0.0f32; 4];
        let mut is_river = [false; 4];
        for i in 0..4 {
            let (df, ir) = self.organic_river_sample(world_x.0[i], world_z.0[i]);
            depth_factors[i] = df;
            is_river[i] = ir;
        }
        (depth_factors, is_river)
    }

    pub fn organic_river_sample_with_offset(
        &self,
        world_x: f32,
        world_z: f32,
    ) -> (f32, bool, f32, f32) {
        let (factor, is_river) = self.organic_river_sample(world_x, world_z);
        if !is_river || factor <= 0.01 {
            return (factor, false, 0.0, 0.0);
        }

        let eps = 2.0;
        let (f_px, _) = self.organic_river_sample(world_x + eps, world_z);
        let (f_mx, _) = self.organic_river_sample(world_x - eps, world_z);
        let (f_pz, _) = self.organic_river_sample(world_x, world_z + eps);
        let (f_mz, _) = self.organic_river_sample(world_x, world_z - eps);

        let df_dx = (f_px - f_mx) / (2.0 * eps);
        let df_dz = (f_pz - f_mz) / (2.0 * eps);
        let grad_len = (df_dx * df_dx + df_dz * df_dz).sqrt();

        let (center_dx, center_dz) = if grad_len > 1e-6 {
            let dist_to_center = ((1.0 - factor) * self.river_width * 150.0).clamp(-25.0, 25.0);
            (
                (df_dx / grad_len) * dist_to_center,
                (df_dz / grad_len) * dist_to_center,
            )
        } else {
            (0.0, 0.0)
        };

        (factor, is_river, center_dx, center_dz)
    }

    pub fn river_sample_with_offset(&self, world_x: f32, world_z: f32) -> (f32, bool, f32, f32) {
        self.organic_river_sample_with_offset(world_x, world_z)
    }

    pub fn river_sample_with_offset_x4(
        &self,
        world_x: Simd4f,
        world_z: Simd4f,
    ) -> ([f32; 4], [bool; 4], [f32; 4], [f32; 4]) {
        let mut depth_factors = [0.0f32; 4];
        let mut is_river = [false; 4];
        let mut center_dxs = [0.0f32; 4];
        let mut center_dzs = [0.0f32; 4];
        for i in 0..4 {
            let (df, ir, cdx, cdz) =
                self.organic_river_sample_with_offset(world_x.0[i], world_z.0[i]);
            depth_factors[i] = df;
            is_river[i] = ir;
            center_dxs[i] = cdx;
            center_dzs[i] = cdz;
        }
        (depth_factors, is_river, center_dxs, center_dzs)
    }

    #[inline]
    fn is_overhang_rugged(column: TerrainColumn) -> bool {
        column.climate.ridges > 0.20
            || matches!(
                column.biome,
                BiomeType::GravelBeach
                    | BiomeType::AlpinePeaks
                    | BiomeType::Glacier
                    | BiomeType::Badlands
                    | BiomeType::HighlandPlateau
                    | BiomeType::VolcanicWastes
                    | BiomeType::Savanna
            )
    }

    #[inline]
    fn overhang_voxel_material(
        &self,
        world_x: i32,
        world_y: i32,
        world_z: i32,
        column: TerrainColumn,
    ) -> Voxel {
        if matches!(
            column.biome,
            BiomeType::Badlands | BiomeType::Savanna | BiomeType::Desert
        ) {
            crate::generation::strata::canyon_strata_voxel(world_y, world_x, world_z, self.seed)
        } else {
            column.biome.config().cliff_material
        }
    }

    /// Evaluates the effective LOD surface elevation and material for a column, including
    /// 3D surface rock overhangs, boulders, and cliffs generated by `sample_surface_overhang`.
    pub fn lod_surface_height_and_material(
        &self,
        world_x: i32,
        world_z: i32,
        column: TerrainColumn,
    ) -> (i32, Voxel) {
        let base_mat = self.surface_material_at(world_x, column.terrain_height, world_z, column);

        if column.water_level.is_some()
            || column.terrain_height <= self.effective_sea_level() + 2
            || !Self::is_overhang_rugged(column)
        {
            return (column.terrain_height, base_mat);
        }

        // Fast early-out at dy = 1: if 3D overhang density is well below threshold here,
        // higher layers (- dy * 0.075) cannot solidify into a surface boulder/overhang.
        let world_y1 = column.terrain_height + 1;
        let noise_a1 = crate::core::noise::gradient_noise_3d(
            world_x as f32 * 0.05,
            world_y1 as f32 * 0.07,
            world_z as f32 * 0.05,
            self.seed.wrapping_add(88_871),
        );
        let noise_b1 = crate::core::noise::gradient_noise_3d(
            world_x as f32 * 0.09,
            world_y1 as f32 * 0.09,
            world_z as f32 * 0.09,
            self.seed.wrapping_add(99_931),
        );
        let base_density1 = noise_a1 + noise_b1 * 0.35;
        if base_density1 < 0.22 {
            return (column.terrain_height, base_mat);
        }

        for dy in (2..=16).rev() {
            let wy = column.terrain_height + dy;
            if let Some(vox) = self.sample_surface_overhang(world_x, wy, world_z, column, dy) {
                return (wy, vox);
            }
        }

        if base_density1 - 0.075 > 0.32 {
            return (
                world_y1,
                self.overhang_voxel_material(world_x, world_y1, world_z, column),
            );
        }

        (column.terrain_height, base_mat)
    }

    /// Evaluates 3D volumetric density for surface rock arches and overhangs.
    fn sample_surface_overhang(
        &self,
        world_x: i32,
        world_y: i32,
        world_z: i32,
        column: TerrainColumn,
        dy: i32,
    ) -> Option<Voxel> {
        if !Self::is_overhang_rugged(column) || dy > 16 {
            return None;
        }

        let noise_a = crate::core::noise::gradient_noise_3d(
            world_x as f32 * 0.05,
            world_y as f32 * 0.07,
            world_z as f32 * 0.05,
            self.seed.wrapping_add(88_871),
        );
        let noise_b = crate::core::noise::gradient_noise_3d(
            world_x as f32 * 0.09,
            world_y as f32 * 0.09,
            world_z as f32 * 0.09,
            self.seed.wrapping_add(99_931),
        );

        let density = noise_a + noise_b * 0.35 - (dy as f32 * 0.075);
        if density > 0.32 {
            Some(self.overhang_voxel_material(world_x, world_y, world_z, column))
        } else {
            None
        }
    }

    /// Evaluates if an arch opening should hollow out under a mountain cliff surface.
    fn sample_surface_arch_opening(
        &self,
        world_x: i32,
        world_y: i32,
        world_z: i32,
        column: TerrainColumn,
        depth: i32,
    ) -> bool {
        let is_rugged = column.climate.ridges > 0.25
            || matches!(
                column.biome,
                BiomeType::GravelBeach
                    | BiomeType::AlpinePeaks
                    | BiomeType::Glacier
                    | BiomeType::Badlands
                    | BiomeType::HighlandPlateau
            );

        if !is_rugged || !(1..=6).contains(&depth) {
            return false;
        }

        let noise_a = crate::core::noise::gradient_noise_3d(
            world_x as f32 * 0.05,
            world_y as f32 * 0.07,
            world_z as f32 * 0.05,
            self.seed.wrapping_add(88_871),
        );
        let noise_b = crate::core::noise::gradient_noise_3d(
            world_x as f32 * 0.09,
            world_y as f32 * 0.09,
            world_z as f32 * 0.09,
            self.seed.wrapping_add(99_931),
        );

        noise_a > 0.30 && noise_b < -0.15
    }

    /// Returns the clean mother rock for surface outcrops (grass/snow rock outcrops removed).
    pub fn rock_to_outcrop_grass(stone: Voxel) -> Voxel {
        stone
    }

    /// Returns clean snow block for alpine rock snow transitions (snow rock outcrops removed).
    pub fn rock_to_outcrop_snow(_stone: Voxel) -> Voxel {
        Voxel::SnowBlock
    }

    pub fn surface_material_at(
        &self,
        world_x: i32,
        world_y: i32,
        world_z: i32,
        column: TerrainColumn,
    ) -> Voxel {
        let cfg = column.biome.config();
        let dither_noise = crate::core::noise::gradient_noise_2d(
            world_x as f32 * 0.15,
            world_z as f32 * 0.15,
            self.seed.wrapping_add(SEED_OFFSET_SURFACE_DITHER),
        );

        // 1. Geothermal Basin Yellowstone terraced pools & concentric mineral sinters
        if column.biome == BiomeType::GeothermalBasin && !column.is_river {
            let sp = sample_geothermal_spring(world_x, world_z, self.seed);
            let nd = sp.norm_dist + dither_noise * 0.08;
            let is_submerged = column.water_level.is_some_and(|wl| world_y <= wl);
            if is_submerged {
                if sp.is_vent_core && dither_noise > 0.22 {
                    return Voxel::GeothermalVent;
                }
                if sp.is_acid && dither_noise < -0.10 {
                    return Voxel::OreSulfurRaw;
                }
                return if nd < 0.72 {
                    Voxel::WhiteGeyserite
                } else {
                    Voxel::Geyserite
                };
            }
            if nd < 1.18 {
                return Voxel::WhiteGeyserite;
            }
            if nd < 1.50 {
                return Voxel::Geyserite;
            }
            if nd < 1.92 {
                return Voxel::RedGeyserite;
            }
            let crust_n = crate::core::noise::gradient_noise_2d(
                world_x as f32 * 0.075,
                world_z as f32 * 0.075,
                self.seed.wrapping_add(0x6E07_C405),
            ) + dither_noise * 0.20;
            return if crust_n > 0.34 {
                Voxel::Grass
            } else if crust_n > 0.14 {
                Voxel::CalicheDirt
            } else if crust_n > -0.10 {
                Voxel::WhiteGeyserite
            } else if crust_n > -0.35 {
                Voxel::Geyserite
            } else if dither_noise < -0.35 {
                Voxel::Basalt
            } else {
                Voxel::RedGeyserite
            };
        }

        // 1b. Volcanic Wastes: Magma-rimmed calderas/lava pools + lush grassy/dirt foothill patches (no obsidian stripes)
        if column.biome == BiomeType::VolcanicWastes && !column.is_river && !column.is_lake {
            let sea_level = self.effective_sea_level();
            if let Some(cal) = sample_volcanic_caldera(world_x, world_z, sea_level, self.seed) {
                let is_submerged = column.water_level.is_some_and(|wl| world_y <= wl);
                if is_submerged || cal.norm_dist < 1.08 {
                    return if cal.norm_dist < 0.58 || dither_noise > 0.15 {
                        Voxel::Magma
                    } else {
                        Voxel::Basalt
                    };
                }
                if cal.norm_dist < 1.24 {
                    return if dither_noise > 0.25 {
                        Voxel::Obsidian
                    } else if dither_noise > -0.15 {
                        Voxel::CobbledBasalt
                    } else {
                        Voxel::Basalt
                    };
                }
            }
            if !column.is_cliff && world_y < sea_level + 24 {
                let patch_n = crate::core::noise::gradient_noise_2d(
                    world_x as f32 * 0.048,
                    world_z as f32 * 0.048,
                    self.seed.wrapping_add(0x701C_2201),
                ) + dither_noise * 0.22;
                return if patch_n > 0.25 {
                    Voxel::Grass
                } else if patch_n > -0.02 {
                    if dither_noise > 0.0 {
                        Voxel::LoamCoarse
                    } else {
                        Voxel::PeatCoarse
                    }
                } else if patch_n > -0.30 {
                    Voxel::CobbledBasalt
                } else {
                    Voxel::Basalt
                };
            }
            return if dither_noise > 0.25 {
                Voxel::CobbledBasalt
            } else {
                Voxel::Basalt
            };
        }

        // 2. Submerged terrain (underwater) floor materials
        let is_submerged = column.water_level.is_some_and(|wl| world_y <= wl);
        if is_submerged {
            // River Bed Styling (authentic fluvial sediment lining channel floor)
            if column.is_river {
                return if column.climate.temperature < -0.15 {
                    if dither_noise > 0.15 {
                        Voxel::GravelDirty
                    } else if dither_noise > -0.20 {
                        Voxel::ClayBlue
                    } else {
                        Voxel::GravelSandy
                    }
                } else if column.climate.humidity > 0.35 {
                    if dither_noise > 0.10 {
                        Voxel::Mud
                    } else {
                        Voxel::ClayBlue
                    }
                } else if matches!(
                    column.biome,
                    BiomeType::Badlands | BiomeType::Desert | BiomeType::Savanna
                ) {
                    if dither_noise > 0.10 {
                        Voxel::SandRed
                    } else {
                        Voxel::ClayRed
                    }
                } else {
                    if dither_noise > 0.20 {
                        Voxel::SandCommon
                    } else if dither_noise > -0.20 {
                        Voxel::GravelSandy
                    } else {
                        Voxel::ClayBlue
                    }
                };
            }

            // Lake Bed Styling (authentic multi-layered lacustrine sediment)
            if column.is_lake {
                let lake_depth = column.water_level.map(|wl| wl - world_y).unwrap_or(0);
                return if lake_depth >= 3 {
                    if dither_noise > 0.15 {
                        Voxel::ClayBlue
                    } else {
                        Voxel::Mud
                    }
                } else if lake_depth >= 1 {
                    if dither_noise > 0.20 {
                        Voxel::GravelDirty
                    } else if dither_noise > -0.20 {
                        Voxel::GravelSandy
                    } else {
                        Voxel::ClayBlue
                    }
                } else {
                    if dither_noise > 0.15 {
                        Voxel::SandCommon
                    } else if dither_noise > -0.20 {
                        Voxel::GravelSandy
                    } else {
                        Voxel::Mud
                    }
                };
            }

            let seabed_macro = crate::core::noise::gradient_noise_2d(
                world_x as f32 * 0.042,
                world_z as f32 * 0.042,
                self.seed.wrapping_add(0x5EA8_ED01),
            );
            let seabed_pocket = crate::core::noise::gradient_noise_2d(
                world_x as f32 * 0.11,
                world_z as f32 * 0.11,
                self.seed.wrapping_add(0x5EA8_ED02),
            );
            let ocean_depth = column.water_level.map(|wl| wl - world_y).unwrap_or(0);

            return match column.biome {
                BiomeType::WarmOcean => {
                    if seabed_macro > 0.18 {
                        if seabed_pocket > 0.22 {
                            Voxel::SandCommon
                        } else if seabed_pocket < -0.35 {
                            Voxel::GravelSandy
                        } else {
                            Voxel::SeagrassSand
                        }
                    } else if seabed_macro > -0.18 {
                        if seabed_pocket > 0.24 {
                            Voxel::ClayBlue
                        } else if seabed_pocket < -0.25 {
                            Voxel::GravelDirty
                        } else {
                            Voxel::SeagrassSand
                        }
                    } else if ocean_depth >= 8 {
                        Voxel::Mud
                    } else {
                        Voxel::SandCommon
                    }
                }
                BiomeType::ColdOcean => {
                    if seabed_macro > 0.28 {
                        if seabed_pocket > 0.10 {
                            Voxel::GravelSandy
                        } else {
                            Voxel::SandCommon
                        }
                    } else if seabed_macro > -0.05 {
                        if seabed_pocket > 0.25 {
                            Voxel::ClayBlue
                        } else if seabed_pocket < -0.25 {
                            Voxel::Mud
                        } else {
                            Voxel::GravelDirty
                        }
                    } else if seabed_pocket > 0.22 {
                        Voxel::LoamDirt
                    } else if seabed_pocket < -0.20 && ocean_depth >= 8 {
                        Voxel::CobbledAndesite
                    } else {
                        Voxel::Mud
                    }
                }
                BiomeType::CoralReefs => {
                    if seabed_macro > 0.25 {
                        if seabed_pocket > 0.10 {
                            Voxel::SandWhite
                        } else {
                            Voxel::ClayRed
                        }
                    } else if seabed_macro > -0.15 {
                        if seabed_pocket > 0.22 {
                            Voxel::Reefstone
                        } else if seabed_pocket < -0.22 {
                            Voxel::GravelSandy
                        } else {
                            Voxel::SandCommon
                        }
                    } else if seabed_pocket > 0.15 {
                        Voxel::SandDune
                    } else {
                        Voxel::Reefstone
                    }
                }
                BiomeType::VolcanicWastes => Voxel::Basalt,
                BiomeType::WillowMarsh
                | BiomeType::MangroveSwamp
                | BiomeType::MistyWoods
                | BiomeType::Mudflats => {
                    if seabed_pocket > 0.25 {
                        Voxel::ClayBlue
                    } else {
                        Voxel::Mud
                    }
                }
                BiomeType::Glacier => Voxel::FrostIcePacked,
                _ => {
                    if column.climate.temperature < -0.15 {
                        if seabed_macro > 0.15 {
                            Voxel::GravelSandy
                        } else if seabed_pocket > 0.15 {
                            Voxel::ClayBlue
                        } else {
                            Voxel::GravelDirty
                        }
                    } else if seabed_macro > 0.25 {
                        Voxel::SandCommon
                    } else if seabed_macro > -0.10 {
                        if seabed_pocket > 0.20 {
                            Voxel::GravelSandy
                        } else if seabed_pocket < -0.20 {
                            Voxel::ClayBlue
                        } else {
                            Voxel::SandDune
                        }
                    } else if seabed_pocket > 0.15 {
                        Voxel::LoamDirt
                    } else {
                        Voxel::Mud
                    }
                }
            };
        }

        // Riverbank waterline rings (muddy, coarse transition strip bordering the river)
        if column.is_river && column.river_factor > 0.18 {
            return match column.biome.config().subsoil_material {
                Voxel::LateriteDirt => Voxel::LateriteDirt,
                Voxel::PeatDirt => Voxel::Mud,
                _ => {
                    if dither_noise > 0.25 {
                        Voxel::GravelDirty
                    } else if dither_noise > -0.15 {
                        Voxel::Mud
                    } else {
                        Voxel::Mud
                    }
                }
            };
        }

        // Lake Shoreline Levee Rim (organic vegetated and pebble transition strip surrounding lakes)
        if column.is_lake {
            return match column.biome.config().subsoil_material {
                Voxel::LateriteDirt => Voxel::LateriteDirt,
                Voxel::PeatDirt => Voxel::Mud,
                _ => {
                    if dither_noise > 0.35 {
                        Voxel::GravelDirty
                    } else if dither_noise > 0.05 {
                        Voxel::LoamCoarse
                    } else if dither_noise > -0.25 {
                        Voxel::Mud
                    } else {
                        Voxel::LoamDirt
                    }
                }
            };
        }

        // 2. Coastal Shoreline & Beach Surface (predominantly sand with organic scattered gravel patches)
        if column.is_beach {
            let beach_noise = crate::core::noise::gradient_noise_2d(
                world_x as f32 * 0.16,
                world_z as f32 * 0.16,
                self.seed.wrapping_add(SEED_OFFSET_BEACH_NOISE),
            );

            // Dedicated gravel beach biome or extreme subarctic cold coast:
            // ~70% sand with natural gravel pockets (not 99% solid gravel!)
            let is_gravel_specialist = column.biome == BiomeType::GravelBeach
                || (column.climate.temperature < -0.40
                    && !matches!(column.biome, BiomeType::Glacier | BiomeType::ColdOcean));

            if is_gravel_specialist {
                return if beach_noise > 0.35 {
                    if dither_noise > 0.0 {
                        Voxel::GravelSandy
                    } else {
                        Voxel::GravelDirty
                    }
                } else {
                    Voxel::SandCommon
                };
            }

            // Red sand with gravel patches on arid canyon / badlands shores
            if matches!(
                column.biome,
                BiomeType::Badlands | BiomeType::Desert | BiomeType::Savanna
            ) {
                return if beach_noise > 0.48 {
                    Voxel::GravelSandy
                } else {
                    Voxel::SandRed
                };
            }

            // Standard beaches: predominantly sand (~80%) with natural scattered patches of gravel (~20%)
            let has_gravel_patch = beach_noise > 0.48;
            if has_gravel_patch {
                return if dither_noise > 0.0 {
                    Voxel::GravelSandy
                } else {
                    Voxel::GravelDirty
                };
            }

            // Clean beach sand: white coral sand in tropics, golden common sand in temperate zones
            return if column.climate.temperature > 0.40 {
                Voxel::SandWhite
            } else {
                Voxel::SandCommon
            };
        }

        // 3. High alpine elevation snowline: cold/temperate mountains above y >= 75 receive snowcaps
        let is_warm = matches!(
            column.biome,
            BiomeType::Desert
                | BiomeType::Savanna
                | BiomeType::VolcanicWastes
                | BiomeType::GeothermalBasin
                | BiomeType::Badlands
                | BiomeType::Rainforest
                | BiomeType::BambooGrove
                | BiomeType::SandyBeach
                | BiomeType::CoralReefs
                | BiomeType::MangroveSwamp
        );

        if !is_warm && column.climate.temperature < 0.10 {
            let snowline_jitter = crate::core::noise::gradient_noise_2d(
                world_x as f32 * 0.05,
                world_z as f32 * 0.05,
                self.seed.wrapping_add(SEED_OFFSET_SNOWLINE_JITTER),
            ) * 4.0;
            let snowline = 75.0 + snowline_jitter;

            if world_y as f32 >= snowline {
                let slope_noise = crate::core::noise::gradient_noise_2d(
                    world_x as f32 * 0.15,
                    world_z as f32 * 0.15,
                    self.seed.wrapping_add(SEED_OFFSET_SNOW_SLOPE),
                );
                if world_y as f32 >= snowline + 8.0 && slope_noise > 0.35 {
                    return column.biome.config().primary_stone;
                }
                return Voxel::SnowBlock;
            } else if world_y as f32 >= snowline - 10.0 {
                // Organic Alpine Transition Zone: gradual snow patches and snow-dusted rock outcrops
                let trans_t = (world_y as f32 - (snowline - 10.0)) / 10.0;
                let trans_noise = crate::core::noise::gradient_noise_2d(
                    world_x as f32 * 0.18,
                    world_z as f32 * 0.18,
                    self.seed.wrapping_add(SEED_OFFSET_SNOW_SLOPE),
                );
                let snow_threshold = 0.65 - trans_t * 0.50;
                if trans_noise > snow_threshold {
                    if trans_noise > snow_threshold + 0.18 {
                        return Voxel::SnowBlock;
                    } else {
                        return Self::rock_to_outcrop_snow(cfg.primary_stone);
                    }
                }
            }
        }

        // 4. Biome Surface Block Selection with organic dual-surface dithering
        if column.is_cliff {
            if matches!(
                column.biome,
                BiomeType::Badlands | BiomeType::Savanna | BiomeType::Desert
            ) {
                crate::generation::strata::canyon_strata_voxel(world_y, world_x, world_z, self.seed)
            } else {
                cfg.cliff_material
            }
        } else {
            // Mudflats dry ground: damp mud, peat dirt & clay flats (not coastal sand!)
            if column.biome == BiomeType::Mudflats {
                let patch = crate::core::noise::gradient_noise_2d(
                    world_x as f32 * 0.09,
                    world_z as f32 * 0.09,
                    self.seed.wrapping_add(0x4D1F_3311),
                ) + dither_noise * 0.22;
                return if patch > 0.42 {
                    Voxel::ClayBlue
                } else if patch > 0.14 {
                    Voxel::PeatDirt
                } else {
                    Voxel::Mud
                };
            }

            // Swamp islands (`WillowMarsh` & `MangroveSwamp`): mix of damp Grass, Mud, and PeatDirt
            if matches!(
                column.biome,
                BiomeType::WillowMarsh | BiomeType::MangroveSwamp
            ) {
                let sludge_nd = sample_swamp_sludge_pool(world_x, world_z, self.seed);
                if sludge_nd < 1.32 {
                    return Voxel::Mud;
                }
                let patch = crate::core::noise::gradient_noise_2d(
                    world_x as f32 * 0.085,
                    world_z as f32 * 0.085,
                    self.seed.wrapping_add(0x5A4F_5512),
                ) + dither_noise * 0.20;
                if column.biome == BiomeType::MangroveSwamp {
                    return if patch > 0.28 {
                        Voxel::Grass
                    } else if patch > -0.25 {
                        Voxel::Mud
                    } else {
                        Voxel::PeatDirt
                    };
                } else {
                    return if patch > 0.36 {
                        Voxel::Mud
                    } else if patch > 0.08 {
                        Voxel::PeatDirt
                    } else {
                        Voxel::Grass
                    };
                }
            }

            // Natural complementary forest & tundra floor patches:
            // Medium-scale organic patches of Tundra Moss, Mulch, Coarse Dirt, and Dirt
            if matches!(column.biome, BiomeType::Taiga | BiomeType::Tundra) {
                let icy_patch = crate::core::noise::gradient_noise_2d(
                    world_x as f32 * 0.068,
                    world_z as f32 * 0.068,
                    self.seed.wrapping_add(0x1C3F_1111),
                ) + dither_noise * 0.22;
                if icy_patch > 0.54 {
                    return Voxel::PermafrostDirt;
                }

                let moss_patch = crate::core::noise::gradient_noise_2d(
                    world_x as f32 * 0.055,
                    world_z as f32 * 0.055,
                    self.seed.wrapping_add(0x709D_7A01),
                ) + dither_noise * 0.18;
                if moss_patch > 0.12 && column.biome != BiomeType::Tundra {
                    return Voxel::TundraGrass;
                } else if moss_patch > 0.42 && column.biome == BiomeType::Tundra {
                    return Voxel::TundraGrass;
                }

                let coarse_patch = crate::core::noise::gradient_noise_2d(
                    world_x as f32 * 0.072,
                    world_z as f32 * 0.072,
                    self.seed.wrapping_add(0xC0A5_3333),
                ) + dither_noise * 0.20;
                if coarse_patch > 0.48 {
                    if coarse_patch > 0.64 || dither_noise > 0.15 {
                        return Voxel::PermafrostCoarse;
                    } else {
                        return Voxel::PermafrostDirt;
                    }
                }
            } else if matches!(
                column.biome,
                BiomeType::MistyWoods
                    | BiomeType::AutumnForest
                    | BiomeType::SakuraGrove
                    | BiomeType::VerdantWoods
                    | BiomeType::Rainforest
                    | BiomeType::BambooGrove
                    | BiomeType::Grasslands
                    | BiomeType::FlowerMeadow
            ) {
                let (dirt, coarse, mulch) = match column.biome {
                    BiomeType::VerdantWoods | BiomeType::MistyWoods => {
                        (Voxel::PeatDirt, Voxel::PeatCoarse, Voxel::Mulch)
                    }
                    BiomeType::FlowerMeadow => (Voxel::SiltDirt, Voxel::SiltCoarse, Voxel::Mulch),
                    _ => (Voxel::LoamDirt, Voxel::LoamCoarse, Voxel::Mulch),
                };

                let mulch_patch = crate::core::noise::gradient_noise_2d(
                    world_x as f32 * 0.068,
                    world_z as f32 * 0.068,
                    self.seed.wrapping_add(0x401C_1111),
                ) + dither_noise * 0.22;
                if mulch_patch > 0.48 {
                    return mulch;
                }

                let soil_patch = crate::core::noise::gradient_noise_2d(
                    world_x as f32 * 0.072,
                    world_z as f32 * 0.072,
                    self.seed.wrapping_add(0xC0A5_2222),
                ) + dither_noise * 0.20;
                if soil_patch > 0.52 {
                    if soil_patch > 0.66 || dither_noise > 0.15 {
                        return coarse;
                    } else {
                        return dirt;
                    }
                }
            } else if column.biome == BiomeType::Savanna && dither_noise > 0.60 {
                return Voxel::LateriteDirt;
            }

            // Small scattered rock outcrops on flat terrain using organic high-frequency noise
            let outcrop_noise = crate::core::noise::gradient_noise_2d(
                world_x as f32 * 0.16,
                world_z as f32 * 0.16,
                self.seed.wrapping_add(SEED_OFFSET_OUTCROP_TURF),
            );
            if outcrop_noise > 0.68 {
                Self::rock_to_outcrop_grass(cfg.primary_stone)
            } else {
                cfg.surface_material
            }
        }
    }

    pub fn voxel_at(
        &self,
        column: TerrainColumn,
        world_x: i32,
        world_y: i32,
        world_z: i32,
    ) -> Voxel {
        if world_y > column.terrain_height {
            if let Some(water_level) = column.water_level
                && world_y <= water_level
            {
                if column.biome == BiomeType::GeothermalBasin && !column.is_river {
                    let sp = sample_geothermal_spring(world_x, world_z, self.seed);
                    return if sp.is_acid {
                        Voxel::LiquidAcid
                    } else {
                        Voxel::LiquidSpringWater
                    };
                }
                if column.biome == BiomeType::VolcanicWastes
                    && !column.is_river
                    && !column.is_lake
                    && water_level > self.effective_sea_level()
                {
                    return Voxel::LiquidLava;
                }
                if column.biome == BiomeType::MistyWoods
                    && !column.is_river
                    && !column.is_lake
                    && water_level > self.effective_sea_level()
                {
                    return Voxel::LiquidTar;
                }
                if matches!(
                    column.biome,
                    BiomeType::WillowMarsh | BiomeType::MangroveSwamp
                ) && !column.is_river
                    && sample_swamp_sludge_pool(world_x, world_z, self.seed) < 1.0
                {
                    return Voxel::LiquidSludge;
                }
                return Voxel::LiquidWater;
            }

            // Surface rock arches and overhangs strictly generate on dry land above water
            if column.water_level.is_none()
                && column.terrain_height > self.effective_sea_level() + 2
            {
                let dy = world_y - column.terrain_height;
                if dy <= 16
                    && let Some(overhang_voxel) =
                        self.sample_surface_overhang(world_x, world_y, world_z, column, dy)
                    {
                        return overhang_voxel;
                    }
            }

            return Voxel::Air;
        }

        // Absolute bedrock floor: bottom layers of the world are strictly solid Mantle
        if world_y <= self.strata.bedrock_min_block_y {
            return Voxel::Mantle;
        }

        let depth = column.terrain_height - world_y;
        if depth <= 0 {
            return self.surface_material_at(world_x, world_y, world_z, column);
        }

        // 3D Rock Arch Openings (hollow window under mountain cliff)
        if !column.is_river
            && column.water_level.is_none()
            && self.sample_surface_arch_opening(world_x, world_y, world_z, column, depth)
        {
            return Voxel::Air;
        }

        let logical_depth = depth / LOGICAL_BLOCK_VOXELS;
        let biome_cfg = column.biome.config();

        if column.is_beach && logical_depth <= 5 {
            let beach_noise = crate::core::noise::gradient_noise_2d(
                world_x as f32 * 0.16,
                world_z as f32 * 0.16,
                self.seed.wrapping_add(SEED_OFFSET_BEACH_NOISE),
            );

            let is_gravel_specialist = column.biome == BiomeType::GravelBeach
                || (column.climate.temperature < -0.40
                    && !matches!(column.biome, BiomeType::Glacier | BiomeType::ColdOcean));

            if is_gravel_specialist {
                return if beach_noise > 0.40 {
                    Voxel::SandCommon
                } else {
                    Voxel::GravelDirty
                };
            }

            if matches!(
                column.biome,
                BiomeType::Badlands | BiomeType::Desert | BiomeType::Savanna
            ) {
                return if beach_noise > 0.32 {
                    Voxel::GravelSandy
                } else {
                    Voxel::SandRed
                };
            }

            let has_gravel_patch = beach_noise > 0.28;
            if has_gravel_patch {
                return Voxel::GravelDirty;
            }

            return if column.climate.temperature > 0.40 {
                Voxel::SandWhite
            } else {
                Voxel::SandCommon
            };
        }

        if logical_depth <= 2 {
            let surface = self.surface_material_at(world_x, column.terrain_height, world_z, column);
            if matches!(
                surface,
                Voxel::SandCommon
                    | Voxel::SandDune
                    | Voxel::SandRed
                    | Voxel::SandWhite
                    | Voxel::GravelSandy
                    | Voxel::GravelDirty
                    | Voxel::GravelSnowy
                    | Voxel::Mud
                    | Voxel::WhiteGeyserite
                    | Voxel::Geyserite
                    | Voxel::RedGeyserite
                    | Voxel::SnowBlock
                    | Voxel::FrostIce
                    | Voxel::FrostIcePacked
            ) {
                return surface;
            }
        }

        self.strata.solid_voxel_at(
            world_x,
            world_y,
            world_z,
            logical_depth,
            &biome_cfg,
            self.seed,
        )
    }

    pub fn continental_elevation(continentalness: f32) -> f32 {
        const SPLINE_NODES: [(f32, f32); 10] = [
            (-1.00, -48.0), // Deep abyssal ocean trench
            (-0.65, -30.0), // Deep ocean basin
            (-0.35, -20.0), // Open ocean floor
            (-0.15, -12.0), // Outer continental shelf
            (-0.04, -6.0),  // Shallow coastal shelf / beach transition
            (0.10, 5.0),    // Low coastal plains (y = 21)
            (0.22, 16.0),   // Inland rolling plains (y = 32)
            (0.35, 42.0),   // Highlands & foothills (y = 58)
            (0.50, 84.0),   // Rugged mountain chains (y = 100)
            (0.70, 140.0),  // Grand alpine peaks (y = 156)
        ];

        let c = continentalness.clamp(-1.0, 1.0);

        for i in 0..(SPLINE_NODES.len() - 1) {
            let (c0, y0) = SPLINE_NODES[i];
            let (c1, y1) = SPLINE_NODES[i + 1];
            if c <= c1 {
                let t = (c - c0) / (c1 - c0);
                let t_smooth = t * t * (3.0 - 2.0 * t);
                return y0 + (y1 - y0) * t_smooth;
            }
        }

        SPLINE_NODES[SPLINE_NODES.len() - 1].1
    }

    pub fn continental_roughness(continentalness: f32) -> f32 {
        if continentalness < 0.0 {
            0.55
        } else if continentalness < 0.35 {
            let t = continentalness / 0.35;
            let t_smooth = t * t * (3.0 - 2.0 * t);
            0.55 + 0.50 * t_smooth
        } else {
            let t = ((continentalness - 0.35) / 0.50).min(1.0);
            let t_smooth = t * t * (3.0 - 2.0 * t);
            1.05 + 1.75 * t_smooth
        }
    }

    fn natural_height_at(&self, world_x: f32, world_z: f32, climate: &ClimateSample) -> f32 {
        let macro_noise = fractal_noise(
            world_x,
            world_z,
            self.macro_frequency,
            3,
            0.55,
            self.seed.wrapping_add(31_337),
        );

        let rolling_hills = fractal_noise(
            world_x,
            world_z,
            0.012,
            2,
            0.5,
            self.seed.wrapping_add(45_117),
        ) * self.rolling_hills_amplitude;

        let detail_noise = fractal_noise(
            world_x,
            world_z,
            self.detail_frequency,
            self.detail_octaves,
            self.persistence,
            self.seed.wrapping_add(81_731),
        );

        let cont_base = Self::continental_elevation(climate.continentalness);
        let roughness = Self::continental_roughness(climate.continentalness);

        let mountain_factor = ((climate.continentalness - 0.22) / 0.35).clamp(0.0, 1.0);
        let ridge =
            (1.0 - macro_noise.abs()).powi(2) * self.mountain_ridge_height * mountain_factor;

        let steep_variation = ((climate.ridges - 0.10) / 0.45).clamp(0.0, 1.0);
        let abrupt_peak = if steep_variation > 0.0 && mountain_factor > 0.0 {
            let peak_form = (1.0 - (macro_noise * 1.35).abs().min(1.0)).powf(1.6);
            peak_form * 16.0 * steep_variation * mountain_factor
        } else {
            0.0
        };

        let swamp_depression = if climate.continentalness > 0.02
            && climate.continentalness < 0.25
            && climate.humidity > 0.15
        {
            let wetness = ((climate.humidity - 0.15) / 0.20).clamp(0.0, 1.0);
            let inland_factor =
                (1.0 - ((climate.continentalness - 0.12).abs() / 0.12)).clamp(0.0, 1.0);
            wetness * inland_factor * 3.5
        } else {
            0.0
        };

        let base = self.base_height + cont_base - swamp_depression;
        let amplitude = (self.macro_amplitude * macro_noise
            + rolling_hills
            + self.detail_amplitude * detail_noise)
            * roughness
            + ridge
            + abrupt_peak;

        base + amplitude
    }

    fn natural_height_at_x4(
        &self,
        world_x: Simd4f,
        world_z: Simd4f,
        climates: &[ClimateSample; 4],
    ) -> Simd4f {
        let macro_noise = fractal_noise_2d_x4(
            world_x,
            world_z,
            self.macro_frequency,
            3,
            0.55,
            self.seed.wrapping_add(31_337),
        );

        let rolling_hills = fractal_noise_2d_x4(
            world_x,
            world_z,
            0.012,
            2,
            0.5,
            self.seed.wrapping_add(45_117),
        )
        .scale(self.rolling_hills_amplitude);

        let detail_noise = fractal_noise_2d_x4(
            world_x,
            world_z,
            self.detail_frequency,
            self.detail_octaves,
            self.persistence,
            self.seed.wrapping_add(81_731),
        );

        let mut res = [0.0f32; 4];
        for i in 0..4 {
            let m_n = macro_noise.0[i];
            let r_h = rolling_hills.0[i];
            let d_n = detail_noise.0[i];
            let climate = &climates[i];

            let cont_base = Self::continental_elevation(climate.continentalness);
            let roughness = Self::continental_roughness(climate.continentalness);

            let mountain_factor = ((climate.continentalness - 0.22) / 0.35).clamp(0.0, 1.0);
            let ridge = (1.0 - m_n.abs()).powi(2) * self.mountain_ridge_height * mountain_factor;

            let steep_variation = ((climate.ridges - 0.10) / 0.45).clamp(0.0, 1.0);
            let abrupt_peak = if steep_variation > 0.0 && mountain_factor > 0.0 {
                let peak_form = (1.0 - (m_n * 1.35).abs().min(1.0)).powf(1.6);
                peak_form * 16.0 * steep_variation * mountain_factor
            } else {
                0.0
            };

            let swamp_depression = if climate.continentalness > 0.02
                && climate.continentalness < 0.25
                && climate.humidity > 0.15
            {
                let wetness = ((climate.humidity - 0.15) / 0.20).clamp(0.0, 1.0);
                let inland_factor =
                    (1.0 - ((climate.continentalness - 0.12).abs() / 0.12)).clamp(0.0, 1.0);
                wetness * inland_factor * 3.5
            } else {
                0.0
            };

            let base = self.base_height + cont_base - swamp_depression;
            let amplitude = (self.macro_amplitude * m_n + r_h + self.detail_amplitude * d_n)
                * roughness
                + ridge
                + abrupt_peak;

            res[i] = base + amplitude;
        }

        Simd4f(res)
    }

    pub fn terrain_height_at(&self, world_x: f32, world_z: f32, climate: &ClimateSample) -> i32 {
        self.natural_height_at(world_x, world_z, climate).round() as i32
    }
}

pub fn logical_block_sample_position(logical_coordinate: i32) -> f32 {
    logical_coordinate as f32 * LOGICAL_BLOCK_VOXELS as f32 + 0.5
}

pub fn logical_block_bottom(world_y: i32) -> i32 {
    world_y.div_euclid(LOGICAL_BLOCK_VOXELS) * LOGICAL_BLOCK_VOXELS
}

pub fn logical_block_top(world_y: i32) -> i32 {
    logical_block_bottom(world_y) + LOGICAL_BLOCK_VOXELS - 1
}

fn column_index(x: usize, z: usize) -> usize {
    x + z * CHUNK_SIZE
}
