use bevy::prelude::*;

use super::{
    biome::{BiomeType, ClimateSample},
    flora,
    laboratory_map::LaboratoryWorldMap,
    strata::StrataGenerator,
    trees,
};
use crate::core::math::lerp;
use crate::core::noise::fractal_noise_2d as fractal_noise;
use crate::world::{BlockShape, CHUNK_SIZE, CHUNK_VOLUME, Chunk, Voxel};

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

            version: 0,
        }
    }
}

const COLUMN_CACHE_SHARDS: usize = 16;
const COLUMN_CACHE_SHARD_CAP: usize = 64;

type ColumnGridArc = std::sync::Arc<[TerrainColumn; CHUNK_SIZE * CHUNK_SIZE]>;

struct SharedColumnCache {
    map: bevy::platform::collections::HashMap<(u64, i32, i32), ColumnGridArc>,
    order: std::collections::VecDeque<(u64, i32, i32)>,
}

impl SharedColumnCache {
    fn new() -> Self {
        Self {
            map: bevy::platform::collections::HashMap::with_capacity(COLUMN_CACHE_SHARD_CAP),
            order: std::collections::VecDeque::with_capacity(COLUMN_CACHE_SHARD_CAP),
        }
    }

    fn get(&self, key: &(u64, i32, i32)) -> Option<ColumnGridArc> {
        self.map.get(key).cloned()
    }

    fn insert(&mut self, key: (u64, i32, i32), val: ColumnGridArc) {
        if self.map.contains_key(&key) {
            return;
        }
        while self.map.len() >= COLUMN_CACHE_SHARD_CAP {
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

static SHARED_COLUMN_CACHE: std::sync::OnceLock<
    [std::sync::Mutex<SharedColumnCache>; COLUMN_CACHE_SHARDS],
> = std::sync::OnceLock::new();

#[inline]
fn column_cache_shard(chunk_x: i32, chunk_z: i32) -> &'static std::sync::Mutex<SharedColumnCache> {
    let shards = SHARED_COLUMN_CACHE.get_or_init(|| {
        std::array::from_fn(|_| std::sync::Mutex::new(SharedColumnCache::new()))
    });
    let h = ((chunk_x as u32).wrapping_mul(73_856_093)
        ^ (chunk_z as u32).wrapping_mul(19_349_663)) as usize;
    &shards[h & (COLUMN_CACHE_SHARDS - 1)]
}

impl TerrainGenerator {
    #[inline]
    fn column_cache_fingerprint(&self) -> u64 {
        let mut h = (self.seed as u64) | ((self.version as u64) << 32);
        h ^= (self.sea_level as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h ^= self.laboratory_map.fingerprint();
        h
    }

    fn get_or_build_chunk_columns(&self, chunk_x: i32, chunk_z: i32) -> ColumnGridArc {
        let key = (self.column_cache_fingerprint(), chunk_x, chunk_z);
        let mutex = column_cache_shard(chunk_x, chunk_z);

        if let Ok(guard) = mutex.lock()
            && let Some(cached) = guard.get(&key)
        {
            return cached;
        }

        let origin_x = chunk_x * CHUNK_SIZE as i32;
        let origin_z = chunk_z * CHUNK_SIZE as i32;
        const PAD_DIM: usize = CHUNK_SIZE + 2;
        let mut pad = Vec::with_capacity(PAD_DIM * PAD_DIM);
        for pz in 0..PAD_DIM {
            let wz = origin_z + pz as i32 - 1;
            for px in 0..PAD_DIM {
                let wx = origin_x + px as i32 - 1;
                pad.push(self.laboratory_map.sample_column_all(wx, wz, self.seed));
            }
        }

        let mut columns = [TerrainColumn::default(); CHUNK_SIZE * CHUNK_SIZE];

        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let idx = (z + 1) * PAD_DIM + (x + 1);
                let ((raw_height, final_biome, _, climate), water_kind, bank) = pad[idx];

                let wx = origin_x + x as i32;
                let wz = origin_z + z as i32;
                columns[column_index(x, z)] = self.build_terrain_column_precomputed(
                    wx,
                    wz,
                    raw_height,
                    final_biome,
                    climate,
                    water_kind,
                    bank,
                    [
                        pad[idx + 1],
                        pad[idx - 1],
                        pad[idx + PAD_DIM],
                        pad[idx - PAD_DIM],
                    ],
                );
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
        let mutex = column_cache_shard(cx, cz);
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
                    let world_x = chunk_origin.x + x as i32;
                    let world_z = chunk_origin.z + z as i32;
                    let mut cached_surface: Option<Voxel> = None;

                    for y in 0..CHUNK_SIZE {
                        let world_y = chunk_origin.y + y as i32;

                        let voxel = self.voxel_at_with_surface(
                            column,
                            world_x,
                            world_y,
                            world_z,
                            &mut cached_surface,
                        );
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
        self.sea_level
    }

    pub fn continuous_height_and_biome_with_climate(
        &self,
        world_x: i32,
        world_z: i32,
    ) -> (f32, BiomeType, bool, ClimateSample) {
        self.laboratory_map
            .sample_column_data(world_x, world_z, self.seed)
    }

    pub fn continuous_height_and_biome(
        &self,
        world_x: i32,
        world_z: i32,
    ) -> (f32, BiomeType, bool) {
        let (raw_height, final_biome, flag, _) =
            self.continuous_height_and_biome_with_climate(world_x, world_z);
        (raw_height, final_biome, flag)
    }

    /// Evaluates 4 terrain column heights, biomes, and climates from the authored Laboratory world map.
    pub fn continuous_height_and_biome_x4(
        &self,
        world_xs: [i32; 4],
        world_zs: [i32; 4],
    ) -> [(f32, BiomeType, bool, ClimateSample); 4] {
        let lab = &self.laboratory_map;
        [
            lab.sample_column_data(world_xs[0], world_zs[0], self.seed),
            lab.sample_column_data(world_xs[1], world_zs[1], self.seed),
            lab.sample_column_data(world_xs[2], world_zs[2], self.seed),
            lab.sample_column_data(world_xs[3], world_zs[3], self.seed),
        ]
    }

    pub fn build_terrain_column(
        &self,
        world_x: i32,
        world_z: i32,
        raw_height: f32,
        final_biome: BiomeType,
        climate: ClimateSample,
    ) -> TerrainColumn {
        let lab = &self.laboratory_map;
        let water_kind = lab.sample_water_kind(world_x, world_z, self.seed);
        let bank = lab.sample_inland_bank(world_x, world_z);
        let neighbor_samples = [
            lab.sample_column_all(world_x + 1, world_z, self.seed),
            lab.sample_column_all(world_x - 1, world_z, self.seed),
            lab.sample_column_all(world_x, world_z + 1, self.seed),
            lab.sample_column_all(world_x, world_z - 1, self.seed),
        ];
        self.build_terrain_column_precomputed(
            world_x,
            world_z,
            raw_height,
            final_biome,
            climate,
            water_kind,
            bank,
            neighbor_samples,
        )
    }

    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn build_terrain_column_precomputed(
        &self,
        world_x: i32,
        world_z: i32,
        raw_height: f32,
        final_biome: BiomeType,
        climate: ClimateSample,
        water_kind: Option<(i32, bool, bool)>,
        bank: Option<(bool, bool, f32)>,
        neighbor_samples: [(
            (f32, BiomeType, bool, ClimateSample),
            Option<(i32, bool, bool)>,
            Option<(bool, bool, f32)>,
        ); 4],
    ) -> TerrainColumn {
        let sea_level = self.effective_sea_level();
        let terrain_height = raw_height.round() as i32;
        let mut surface_shape = BlockShape::Full;
        let mut shape_orientation = 0u8;

        let (is_river, is_lake, water_level, river_factor, lake_sample) = {
            let (water_level, mut is_river, mut is_lake) =
                if let Some((lab_water_y, lab_riv, lab_lake)) = water_kind {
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
                && let Some((bank_river, bank_lake, bank_f)) = bank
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
            let resolve_neighbor_h = |sample: (
                (f32, BiomeType, bool, ClimateSample),
                Option<(i32, bool, bool)>,
                Option<(bool, bool, f32)>,
            )| -> i32 {
                let th = sample.0.0.round() as i32;
                if !is_submerged && terrain_height > sea_level {
                    let local_wl = sample.1.map(|(wl, _, _)| wl).unwrap_or(sea_level);
                    if th < local_wl && terrain_height >= local_wl {
                        return local_wl;
                    }
                }
                th
            };

            let h_east = resolve_neighbor_h(neighbor_samples[0]);
            let h_west = resolve_neighbor_h(neighbor_samples[1]);
            let h_south = resolve_neighbor_h(neighbor_samples[2]);
            let h_north = resolve_neighbor_h(neighbor_samples[3]);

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
                        .unsigned_abs()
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
            is_river,
            is_lake,
            river_factor,
            climate,
            surface_shape,
            shape_orientation,
        }
    }

    pub fn sample_column(&self, world_x: i32, world_z: i32) -> TerrainColumn {
        let ((raw_height, final_biome, _, climate), water_kind, bank) =
            self.laboratory_map.sample_column_all(world_x, world_z, self.seed);
        let neighbor_samples = [
            self.laboratory_map.sample_column_all(world_x + 1, world_z, self.seed),
            self.laboratory_map.sample_column_all(world_x - 1, world_z, self.seed),
            self.laboratory_map.sample_column_all(world_x, world_z + 1, self.seed),
            self.laboratory_map.sample_column_all(world_x, world_z - 1, self.seed),
        ];
        self.build_terrain_column_precomputed(
            world_x,
            world_z,
            raw_height,
            final_biome,
            climate,
            water_kind,
            bank,
            neighbor_samples,
        )
    }

    /// Evaluates 4 terrain columns simultaneously using 4-wide SIMD noise.
    pub fn sample_columns_x4(&self, world_xs: [i32; 4], world_zs: [i32; 4]) -> [TerrainColumn; 4] {
        let samples = self.continuous_height_and_biome_x4(world_xs, world_zs);
        let mut cols = [TerrainColumn::default(); 4];
        for i in 0..4 {
            let (raw_height, final_biome, _, climate) = samples[i];
            cols[i] =
                self.build_terrain_column(world_xs[i], world_zs[i], raw_height, final_biome, climate);
        }
        cols
    }

    /// Evaluates organic, non-circular natural lakes and ponds.
    /// Lakes only form in natural topographic depressions, valley basins, or flat plateaus.
    /// Never generates harsh circular craters on steep hillsides.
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
                    return Voxel::SnowBlock;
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
                cfg.primary_stone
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
        let mut scratch = None;
        self.voxel_at_with_surface(column, world_x, world_y, world_z, &mut scratch)
    }

    fn voxel_at_with_surface(
        &self,
        column: TerrainColumn,
        world_x: i32,
        world_y: i32,
        world_z: i32,
        surface_cache: &mut Option<Voxel>,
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
            let mat = *surface_cache.get_or_insert_with(|| {
                self.surface_material_at(world_x, column.terrain_height, world_z, column)
            });
            return if world_y == column.terrain_height {
                mat
            } else {
                self.surface_material_at(world_x, world_y, world_z, column)
            };
        }

        // 3D Rock Arch Openings (hollow window under mountain cliff)
        if !column.is_river
            && column.water_level.is_none()
            && self.sample_surface_arch_opening(world_x, world_y, world_z, column, depth)
        {
            return Voxel::Air;
        }

        let logical_depth = depth;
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
            let surface = *surface_cache.get_or_insert_with(|| {
                self.surface_material_at(world_x, column.terrain_height, world_z, column)
            });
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

}

fn column_index(x: usize, z: usize) -> usize {
    x + z * CHUNK_SIZE
}
