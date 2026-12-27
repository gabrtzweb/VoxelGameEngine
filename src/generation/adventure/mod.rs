pub mod world_def;

pub use world_def::*;

use std::collections::VecDeque;
use std::sync::{Arc, OnceLock};

use crate::core::noise::fractal_noise_2d;
use crate::generation::biome::{BiomeType, ClimateSample};
use crate::generation::generator::micro_biomes::{
    apply_volcanic_caldera_height, geothermal_hills, sample_swamp_basin_offset,
    sample_volcanic_caldera,
};

struct LandmassField {
    width: usize,
    height: usize,
    /// `1` if water pixel is connected to the map outer border (open ocean),
    /// `0` if dry land or inland river/lake channel.
    is_open_ocean: Vec<u8>,
    /// Signed distance field in pixels: `> 0` inland from water, `< 0` into water from land.
    sdf_px: Vec<f32>,
}

static LANDMASS_CACHE: OnceLock<Arc<LandmassField>> = OnceLock::new();

fn build_fallback_landmass(width: usize, height: usize) -> Vec<u8> {
    let mut mask = vec![0u8; width * height];
    for y in 0..height {
        let v = (y as f32 + 0.5) / height as f32;
        for x in 0..width {
            let u = (x as f32 + 0.5) / width as f32;
            let west = ((u - 0.30) / 0.14).powi(2) + ((v - 0.50) / 0.36).powi(2) < 1.0;
            let central = ((u - 0.55) / 0.09).powi(2) + ((v - 0.27) / 0.12).powi(2) < 1.0;
            let east = ((u - 0.78) / 0.12).powi(2) + ((v - 0.58) / 0.30).powi(2) < 1.0;
            let ember = ((u - 0.48) / 0.03).powi(2) + ((v - 0.71) / 0.04).powi(2) < 1.0;
            if west || central || east || ember {
                mask[y * width + x] = 255;
            }
        }
    }
    mask
}

fn load_landmass_field() -> Arc<LandmassField> {
    LANDMASS_CACHE
        .get_or_init(|| {
            let (width, height, mask) = if let Ok(img) = image::open(ADVENTURE_LANDMASS_PATH) {
                let gray = img.to_luma8();
                let (w, h) = gray.dimensions();
                (w as usize, h as usize, gray.into_raw())
            } else {
                let (w, h) = (400usize, 225usize);
                (w, h, build_fallback_landmass(w, h))
            };

            let n = width * height;
            let is_land = |i: usize| mask[i] >= 128;

            // BFS flood fill from image borders through water pixels to distinguish open ocean
            // from inland rivers and lake channels carved inside the continents.
            let mut is_open_ocean = vec![0u8; n];
            let mut queue = VecDeque::new();
            for x in 0..width {
                let top = x;
                let bot = (height - 1) * width + x;
                if !is_land(top) && is_open_ocean[top] == 0 {
                    is_open_ocean[top] = 1;
                    queue.push_back((x, 0));
                }
                if !is_land(bot) && is_open_ocean[bot] == 0 {
                    is_open_ocean[bot] = 1;
                    queue.push_back((x, height - 1));
                }
            }
            for y in 0..height {
                let left = y * width;
                let right = y * width + (width - 1);
                if !is_land(left) && is_open_ocean[left] == 0 {
                    is_open_ocean[left] = 1;
                    queue.push_back((0, y));
                }
                if !is_land(right) && is_open_ocean[right] == 0 {
                    is_open_ocean[right] = 1;
                    queue.push_back((width - 1, y));
                }
            }
            while let Some((x, y)) = queue.pop_front() {
                let neighbors = [
                    (x.wrapping_sub(1), y),
                    (x + 1, y),
                    (x, y.wrapping_sub(1)),
                    (x, y + 1),
                ];
                for (nx, ny) in neighbors {
                    if nx < width && ny < height {
                        let ni = ny * width + nx;
                        if !is_land(ni) && is_open_ocean[ni] == 0 {
                            is_open_ocean[ni] = 1;
                            queue.push_back((nx, ny));
                        }
                    }
                }
            }

            // 2-pass Chamfer signed distance transform (in pixels, clamped to [-64, 64])
            const INF: f32 = 1000.0;
            let mut dist_in = vec![INF; n];
            let mut dist_out = vec![INF; n];
            for i in 0..n {
                if is_land(i) {
                    dist_out[i] = 0.0;
                } else {
                    dist_in[i] = 0.0;
                }
            }
            let chamfer_pass = |d: &mut [f32]| {
                for y in 0..height {
                    for x in 0..width {
                        let i = y * width + x;
                        let mut v = d[i];
                        if x > 0 {
                            v = v.min(d[i - 1] + 1.0);
                        }
                        if y > 0 {
                            v = v.min(d[i - width] + 1.0);
                            if x > 0 {
                                v = v.min(d[i - width - 1] + std::f32::consts::SQRT_2);
                            }
                            if x + 1 < width {
                                v = v.min(d[i - width + 1] + std::f32::consts::SQRT_2);
                            }
                        }
                        d[i] = v;
                    }
                }
                for y in (0..height).rev() {
                    for x in (0..width).rev() {
                        let i = y * width + x;
                        let mut v = d[i];
                        if x + 1 < width {
                            v = v.min(d[i + 1] + 1.0);
                        }
                        if y + 1 < height {
                            v = v.min(d[i + width] + 1.0);
                            if x + 1 < width {
                                v = v.min(d[i + width + 1] + std::f32::consts::SQRT_2);
                            }
                            if x > 0 {
                                v = v.min(d[i + width - 1] + std::f32::consts::SQRT_2);
                            }
                        }
                        d[i] = v;
                    }
                }
            };
            chamfer_pass(&mut dist_in);
            chamfer_pass(&mut dist_out);

            let mut sdf_px = vec![0.0f32; n];
            for i in 0..n {
                let s = if is_land(i) {
                    dist_in[i] - 0.5
                } else {
                    -(dist_out[i] - 0.5)
                };
                sdf_px[i] = s.clamp(-64.0, 64.0);
            }

            Arc::new(LandmassField {
                width,
                height,
                is_open_ocean,
                sdf_px,
            })
        })
        .clone()
}

#[derive(Clone)]
pub struct AdventureWorldMap {
    pub width: f32,
    pub height: f32,
    pub sea_level: i32,
    field: Arc<LandmassField>,
}

impl Default for AdventureWorldMap {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn dist_to_polyline(u: f32, v: f32, pts: &[(f32, f32)]) -> f32 {
    let mut best = f32::MAX;
    for pair in pts.windows(2) {
        let (ax, ay) = pair[0];
        let (bx, by) = pair[1];
        let vx = bx - ax;
        let vy = by - ay;
        let len_sq = vx * vx + vy * vy;
        let t = if len_sq > 1e-8 {
            (((u - ax) * vx + (v - ay) * vy) / len_sq).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let px = ax + vx * t;
        let py = ay + vy * t;
        let d = (u - px).hypot(v - py);
        if d < best {
            best = d;
        }
    }
    best
}

struct AdventureEval {
    raw_height: f32,
    biome: BiomeType,
    region_name: &'static str,
    continent: ContinentId,
    climate: ClimateSample,
    is_water: bool,
    is_river: bool,
    is_lake: bool,
    bank: Option<(bool, bool, f32)>,
}

impl AdventureWorldMap {
    pub fn new() -> Self {
        Self {
            width: ADVENTURE_WIDTH,
            height: ADVENTURE_HEIGHT,
            sea_level: ADVENTURE_SEA_LEVEL,
            field: load_landmass_field(),
        }
    }

    #[inline]
    pub fn half_extents(&self) -> (f32, f32) {
        (self.width * 0.5, self.height * 0.5)
    }

    #[inline]
    pub fn world_dimensions(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    #[inline]
    pub fn fingerprint(&self) -> u64 {
        0xAD7E_4700_0000_0001
            ^ ((self.width as u64) << 16)
            ^ (self.height as u64)
            ^ ((self.sea_level as u64) << 40)
    }

    #[inline]
    fn world_to_uv(&self, wx: i32, wz: i32) -> (f32, f32) {
        (
            (wx as f32 / self.width + 0.5).clamp(0.0, 0.99999),
            (wz as f32 / self.height + 0.5).clamp(0.0, 0.99999),
        )
    }

    fn sample_sdf_warped(&self, u: f32, v: f32, wx: i32, wz: i32, seed: u32) -> f32 {
        let w = self.field.width as f32;
        let h = self.field.height as f32;
        let warp_x =
            fractal_noise_2d(wx as f32, wz as f32, 0.012, 2, 0.5, seed ^ 0xA1B2_C3D4) * 1.4;
        let warp_z =
            fractal_noise_2d(wx as f32, wz as f32, 0.012, 2, 0.5, seed ^ 0x5E6F_7081) * 1.4;
        let fx = (u * w - 0.5 + warp_x).clamp(0.0, w - 1.001);
        let fy = (v * h - 0.5 + warp_z).clamp(0.0, h - 1.001);
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let x1 = (x0 + 1).min(self.field.width - 1);
        let y1 = (y0 + 1).min(self.field.height - 1);
        let s00 = self.field.sdf_px[y0 * self.field.width + x0];
        let s10 = self.field.sdf_px[y0 * self.field.width + x1];
        let s01 = self.field.sdf_px[y1 * self.field.width + x0];
        let s11 = self.field.sdf_px[y1 * self.field.width + x1];
        let s0 = s00 + (s10 - s00) * tx;
        let s1 = s01 + (s11 - s01) * tx;
        s0 + (s1 - s0) * ty
    }

    #[inline]
    fn sample_open_ocean_nearest(&self, u: f32, v: f32) -> bool {
        let px = ((u * self.field.width as f32) as usize).min(self.field.width - 1);
        let py = ((v * self.field.height as f32) as usize).min(self.field.height - 1);
        self.field.is_open_ocean[py * self.field.width + px] != 0
    }

    fn nearest_ocean_zone(&self, u: f32, v: f32) -> &'static OceanZoneDef {
        let mut best = &OCEAN_ZONES[0];
        let mut best_score = f32::MAX;
        for z in OCEAN_ZONES {
            let d = (u - z.uv.0).hypot(v - z.uv.1) / z.radius.max(0.01);
            if d < best_score {
                best_score = d;
                best = z;
            }
        }
        best
    }

    fn evaluate_zones(&self, u: f32, v: f32) -> (&'static BiomeZoneDef, f32, f32, f32, f32) {
        let mut total_w = 0.0f32;
        let mut elev = 0.0f32;
        let mut rough = 0.0f32;
        let mut temp = 0.0f32;
        let mut hum = 0.0f32;
        let mut best = &BIOME_ZONES[0];
        let mut best_w = -1.0f32;

        for z in BIOME_ZONES {
            let dx = u - z.uv.0;
            let dy = v - z.uv.1;
            let r = z.radius.max(0.015);
            let norm_sq = (dx * dx + dy * dy) / (2.0 * r * r);
            let w = (-norm_sq).exp();
            if w > best_w {
                best_w = w;
                best = z;
            }
            if w > 0.001 {
                total_w += w;
                elev += z.elevation_bias * w;
                rough += z.roughness * w;
                temp += z.temp_bias * w;
                hum += z.humidity_bias * w;
            }
        }
        if total_w > 1e-5 {
            elev /= total_w;
            rough /= total_w;
            temp /= total_w;
            hum /= total_w;
        } else {
            elev = best.elevation_bias;
            rough = best.roughness;
            temp = best.temp_bias;
            hum = best.humidity_bias;
        }
        (best, elev, rough, temp, hum)
    }

    fn evaluate(&self, wx: i32, wz: i32, seed: u32) -> AdventureEval {
        let (u, v) = self.world_to_uv(wx, wz);
        let sea_f = self.sea_level as f32;
        let sdf = self.sample_sdf_warped(u, v, wx, wz, seed);
        let open_ocean = self.sample_open_ocean_nearest(u, v);

        // Domain warp zone lookup slightly so biome borders feel organic instead of geometric
        let b_warp_u =
            fractal_noise_2d(wx as f32, wz as f32, 0.0025, 2, 0.5, seed ^ 0x3F12_88AB) * 0.014;
        let b_warp_v =
            fractal_noise_2d(wx as f32, wz as f32, 0.0025, 2, 0.5, seed ^ 0x77C4_12D1) * 0.014;
        let zu = (u + b_warp_u).clamp(0.0, 1.0);
        let zv = (v + b_warp_v).clamp(0.0, 1.0);

        if sdf <= 0.0 {
            let depth_px = -sdf;
            let ocean_zone = self.nearest_ocean_zone(zu, zv);
            let is_inland_water = !open_ocean;
            let (raw_height, biome, region_name, continent, is_river, is_lake) = if is_inland_water
            {
                let is_river = depth_px < 2.2;
                let depth_t = smoothstep(0.0, 4.5, depth_px);
                let h = sea_f - (1.8 + depth_t * 3.8);
                let (dom_z, _, _, _, _) = self.evaluate_zones(zu, zv);
                (
                    h,
                    dom_z.biome,
                    dom_z.name,
                    dom_z.continent,
                    is_river,
                    !is_river,
                )
            } else {
                let shelf = smoothstep(0.0, 10.0, depth_px);
                let floor_n =
                    fractal_noise_2d(wx as f32, wz as f32, 0.008, 2, 0.5, seed ^ 0x19C2_0011);
                let h = sea_f - (1.4 + shelf * 20.6 + floor_n * 2.2);
                (
                    h,
                    ocean_zone.biome,
                    ocean_zone.name,
                    ContinentId::Ocean,
                    false,
                    false,
                )
            };
            let climate = ClimateSample {
                continentalness: (-0.3 - (depth_px / 40.0)).clamp(-1.0, 0.0),
                erosion: 0.4,
                ridges: 0.0,
                temperature: if biome == BiomeType::ColdOcean {
                    -0.7
                } else {
                    0.4
                },
                humidity: 1.0,
                depth: 0.0,
                biome,
            };
            return AdventureEval {
                raw_height,
                biome,
                region_name,
                continent,
                climate,
                is_water: true,
                is_river,
                is_lake,
                bank: None,
            };
        }

        // Dry land evaluation
        let (dom_zone, elev_bias, roughness, temp, hum) = self.evaluate_zones(zu, zv);
        let mut biome = dom_zone.biome;
        let mut region_name = dom_zone.name;
        let continent = dom_zone.continent;

        // Mountain ridges
        let mut ridge_boost = 0.0f32;
        let mut best_ridge_factor = 0.0f32;
        let mut ridge_biome = biome;
        let mut ridge_name = region_name;
        for ridge in MOUNTAIN_RIDGES {
            let d = dist_to_polyline(zu, zv, ridge.points);
            if d < ridge.width * 1.4 {
                let t = (1.0 - d / ridge.width).clamp(0.0, 1.0);
                let shaped = t * t * (3.0 - 2.0 * t);
                let boost = shaped * ridge.peak_height;
                if boost > ridge_boost {
                    ridge_boost = boost;
                    best_ridge_factor = shaped;
                    ridge_biome = ridge.biome;
                    ridge_name = ridge.name;
                }
            }
        }
        if best_ridge_factor > 0.42 {
            biome = ridge_biome;
            region_name = ridge_name;
        }

        let coast_ramp = smoothstep(0.0, 6.0, sdf);
        let hill_macro = fractal_noise_2d(wx as f32, wz as f32, 0.0045, 3, 0.5, seed ^ 0x44AA_55BB);
        let hill_detail = fractal_noise_2d(wx as f32, wz as f32, 0.018, 2, 0.5, seed ^ 0x99CC_11DD);
        let mut raw_height = sea_f
            + 0.6
            + coast_ramp * (elev_bias + ridge_boost)
            + coast_ramp * (hill_macro * 9.5 + hill_detail * 2.5) * roughness;

        // Subtle micro-biome sculpting matching Laboratory feel
        if biome == BiomeType::GeothermalBasin {
            raw_height += geothermal_hills(wx, wz, seed) * coast_ramp;
        } else if matches!(biome, BiomeType::WillowMarsh | BiomeType::MangroveSwamp) {
            raw_height += sample_swamp_basin_offset(wx, wz, seed) * 0.4;
        } else if biome == BiomeType::VolcanicWastes
            && let Some(caldera) = sample_volcanic_caldera(wx, wz, self.sea_level, seed)
        {
            raw_height = apply_volcanic_caldera_height(raw_height, self.sea_level, caldera);
        }

        // Flatten softly inside POI anchor pads so future schematics sit cleanly on level ground
        for poi in POI_ANCHORS {
            let px = (poi.uv.0 - 0.5) * self.width;
            let pz = (poi.uv.1 - 0.5) * self.height;
            let dist = (wx as f32 - px).hypot(wz as f32 - pz);
            let outer = poi.flat_radius_blocks * 1.8;
            if dist < outer {
                let flatten = 1.0 - smoothstep(poi.flat_radius_blocks * 0.6, outer, dist);
                let target_y = sea_f + (elev_bias * 0.7).max(4.0);
                raw_height = raw_height + (target_y - raw_height) * flatten;
            }
        }

        // Coastal beach strips near open sea
        let bank = if sdf < 3.0 {
            let bank_t = 1.0 - (sdf / 3.0).clamp(0.0, 1.0);
            Some((false, false, bank_t))
        } else {
            None
        };
        if sdf < 2.2 && raw_height < sea_f + 3.5 && best_ridge_factor < 0.3 {
            biome = match dom_zone.biome {
                BiomeType::WillowMarsh | BiomeType::MangroveSwamp => BiomeType::Mudflats,
                BiomeType::Tundra | BiomeType::Glacier | BiomeType::Taiga => BiomeType::GravelBeach,
                _ => BiomeType::SandyBeach,
            };
        }

        let climate = ClimateSample {
            continentalness: smoothstep(0.0, 20.0, sdf),
            erosion: 1.0 - roughness,
            ridges: best_ridge_factor,
            temperature: temp,
            humidity: hum,
            depth: 0.0,
            biome,
        };

        AdventureEval {
            raw_height,
            biome,
            region_name,
            continent,
            climate,
            is_water: false,
            is_river: false,
            is_lake: false,
            bank,
        }
    }

    pub fn spawn_world_xz(&self) -> (i32, i32) {
        let base_x = ((ADVENTURE_SPAWN_UV.0 - 0.5) * self.width).round() as i32;
        let base_z = ((ADVENTURE_SPAWN_UV.1 - 0.5) * self.height).round() as i32;
        let (u, v) = self.world_to_uv(base_x, base_z);
        if self.sample_sdf_warped(u, v, base_x, base_z, 1337) > 2.5 {
            return (base_x, base_z);
        }
        // Spiral outward to guarantee a dry coastal landing spot
        for radius in (4..=256).step_by(4) {
            for angle_step in 0..16 {
                let ang = (angle_step as f32) * (std::f32::consts::TAU / 16.0);
                let cx = base_x + (ang.cos() * radius as f32).round() as i32;
                let cz = base_z + (ang.sin() * radius as f32).round() as i32;
                let (cu, cv) = self.world_to_uv(cx, cz);
                if self.sample_sdf_warped(cu, cv, cx, cz, 1337) > 2.5 {
                    return (cx, cz);
                }
            }
        }
        (base_x, base_z)
    }

    pub fn sample_region_and_continent(&self, wx: i32, wz: i32) -> (&'static str, ContinentId) {
        let eval = self.evaluate(wx, wz, 1337);
        (eval.region_name, eval.continent)
    }

    #[inline]
    pub fn sample_biome(&self, wx: i32, wz: i32) -> BiomeType {
        self.evaluate(wx, wz, 1337).biome
    }

    pub fn sample_water_kind(&self, wx: i32, wz: i32, seed: u32) -> Option<(i32, bool, bool)> {
        let eval = self.evaluate(wx, wz, seed);
        if eval.is_water {
            Some((self.sea_level, eval.is_river, eval.is_lake))
        } else {
            None
        }
    }

    #[inline]
    pub fn sample_water_level(&self, wx: i32, wz: i32, seed: u32) -> Option<i32> {
        self.sample_water_kind(wx, wz, seed).map(|(wl, _, _)| wl)
    }

    #[inline]
    pub fn sample_inland_bank(&self, wx: i32, wz: i32) -> Option<(bool, bool, f32)> {
        self.evaluate(wx, wz, 1337).bank
    }

    pub fn sample_column_data(
        &self,
        wx: i32,
        wz: i32,
        seed: u32,
    ) -> (f32, BiomeType, bool, ClimateSample) {
        let eval = self.evaluate(wx, wz, seed);
        (eval.raw_height, eval.biome, eval.is_water, eval.climate)
    }

    pub fn sample_column_all(
        &self,
        wx: i32,
        wz: i32,
        seed: u32,
    ) -> (
        (f32, BiomeType, bool, ClimateSample),
        Option<(i32, bool, bool)>,
        Option<(bool, bool, f32)>,
    ) {
        let eval = self.evaluate(wx, wz, seed);
        let water_kind = if eval.is_water {
            Some((self.sea_level, eval.is_river, eval.is_lake))
        } else {
            None
        };
        (
            (eval.raw_height, eval.biome, eval.is_water, eval.climate),
            water_kind,
            eval.bank,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_adventure_world_loads_and_has_dry_spawn() {
        let map = AdventureWorldMap::new();
        assert!(map.field.width >= 400 && map.field.height >= 225);
        let (sx, sz) = map.spawn_world_xz();
        let (h, _, is_water, _) = map.sample_column_data(sx, sz, 1337);
        assert!(!is_water, "Adventure spawn ({sx}, {sz}) must be dry land");
        assert!(
            h >= map.sea_level as f32,
            "Spawn height {h} must be >= sea level"
        );
    }

    #[test]
    fn test_adventure_world_has_three_continents_and_variety() {
        let map = AdventureWorldMap::new();
        let mut continents = HashSet::new();
        let mut biomes = HashSet::new();
        for gz in 0..36 {
            let wz = ((gz as f32 + 0.5) / 36.0 - 0.5) * map.height;
            for gx in 0..64 {
                let wx = ((gx as f32 + 0.5) / 64.0 - 0.5) * map.width;
                let eval = map.evaluate(wx as i32, wz as i32, 1337);
                continents.insert(eval.continent);
                biomes.insert(eval.biome);
            }
        }
        assert!(continents.contains(&ContinentId::Western));
        assert!(continents.contains(&ContinentId::Central));
        assert!(continents.contains(&ContinentId::Eastern));
        assert!(continents.contains(&ContinentId::Ocean));
        assert!(
            biomes.len() >= 18,
            "Expected rich biome variety, got {}",
            biomes.len()
        );
    }
}
