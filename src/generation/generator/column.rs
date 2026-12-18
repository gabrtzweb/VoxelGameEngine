use super::*;
pub(super) const COLUMN_CACHE_SHARDS: usize = 16;
pub(super) const COLUMN_CACHE_SHARD_CAP: usize = 64;

type ColumnGridArc = std::sync::Arc<[TerrainColumn; CHUNK_SIZE * CHUNK_SIZE]>;

pub(super) struct SharedColumnCache {
    map: bevy::platform::collections::HashMap<(u64, i32, i32), ColumnGridArc>,
    order: std::collections::VecDeque<(u64, i32, i32)>,
}

impl SharedColumnCache {
    pub(super) fn new() -> Self {
        Self {
            map: bevy::platform::collections::HashMap::with_capacity(COLUMN_CACHE_SHARD_CAP),
            order: std::collections::VecDeque::with_capacity(COLUMN_CACHE_SHARD_CAP),
        }
    }

    pub(super) fn get(&self, key: &(u64, i32, i32)) -> Option<ColumnGridArc> {
        self.map.get(key).cloned()
    }

    pub(super) fn insert(&mut self, key: (u64, i32, i32), val: ColumnGridArc) {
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
pub(super) fn column_cache_shard(
    chunk_x: i32,
    chunk_z: i32,
) -> &'static std::sync::Mutex<SharedColumnCache> {
    let shards = SHARED_COLUMN_CACHE
        .get_or_init(|| std::array::from_fn(|_| std::sync::Mutex::new(SharedColumnCache::new())));
    let h = ((chunk_x as u32).wrapping_mul(73_856_093) ^ (chunk_z as u32).wrapping_mul(19_349_663))
        as usize;
    &shards[h & (COLUMN_CACHE_SHARDS - 1)]
}

impl TerrainGenerator {
    fn column_cache_fingerprint(&self) -> u64 {
        let mut h = (self.seed as u64) | ((self.version as u64) << 32);
        h ^= (self.sea_level as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h ^= self.laboratory_map.fingerprint();
        if self.block_lab_mode {
            h ^= 0xB10C_41AB_0000_0001;
        }
        h
    }

    pub(super) fn get_or_build_chunk_columns(&self, chunk_x: i32, chunk_z: i32) -> ColumnGridArc {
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
        if self.block_lab_mode {
            return (0, 16);
        }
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

    pub fn effective_sea_level(&self) -> i32 {
        self.sea_level
    }

    pub fn continuous_height_and_biome_with_climate(
        &self,
        world_x: i32,
        world_z: i32,
    ) -> (f32, BiomeType, bool, ClimateSample) {
        if self.block_lab_mode {
            return (13.0, BiomeType::Grasslands, false, TerrainColumn::default().climate);
        }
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
        if self.block_lab_mode {
            let flat = (13.0, BiomeType::Grasslands, false, TerrainColumn::default().climate);
            return [flat; 4];
        }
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
            )|
             -> i32 {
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
        if self.block_lab_mode {
            return TerrainColumn {
                terrain_height: 13,
                ..Default::default()
            };
        }
        let ((raw_height, final_biome, _, climate), water_kind, bank) = self
            .laboratory_map
            .sample_column_all(world_x, world_z, self.seed);
        let neighbor_samples = [
            self.laboratory_map
                .sample_column_all(world_x + 1, world_z, self.seed),
            self.laboratory_map
                .sample_column_all(world_x - 1, world_z, self.seed),
            self.laboratory_map
                .sample_column_all(world_x, world_z + 1, self.seed),
            self.laboratory_map
                .sample_column_all(world_x, world_z - 1, self.seed),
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
            cols[i] = self.build_terrain_column(
                world_xs[i],
                world_zs[i],
                raw_height,
                final_biome,
                climate,
            );
        }
        cols
    }
}
