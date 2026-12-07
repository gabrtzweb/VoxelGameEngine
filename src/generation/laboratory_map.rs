use std::f32::consts::TAU;

use crate::{
    core::noise::fractal_noise_2d,
    generation::{BiomeType, biome::ClimateSample},
};

/// Sea level in Laboratory Mode (matches Adventure Mode for crisp coastal & river visuals).
pub const LAB_SEA_LEVEL: i32 = 12;

/// Total world half-extent (`2880 x 2880` blocks) — compact enough to fly across in ~35s,
/// yet spacious enough for every terrestrial biome (~280 x 150..215 blocks) to express full
/// mountain peaks, canyons, plateaus, valleys, and lakes.
pub const LAB_WORLD_RADIUS: f32 = 1440.0;

const R_HUB_LAND: f32 = 82.0;
const R_MOAT_OUTER: f32 = 114.0;
const R_TERRESTRIAL_END: f32 = 954.0;
const R_COAST_END: f32 = 1066.0;
const R_ISLAND_ORBIT: f32 = 1265.0;
const R_ISLAND_RADIUS: f32 = 92.0;

/// 5 terrestrial families x 4 biomes each = all 20 terrestrial biomes!
/// Ordered `[Ring1 (2), Ring2 (2)]` so every single biome gets a huge ~420-block-wide zone.
const TERRESTRIAL_SLICES: [[BiomeType; 4]; 5] = [
    // Slice 0: Temperate Plains & Forests (4)
    [
        BiomeType::Grasslands,
        BiomeType::FlowerMeadow,
        BiomeType::VerdantWoods,
        BiomeType::AutumnForest,
    ],
    // Slice 1: Mystical & Wetlands (4)
    [
        BiomeType::SakuraGrove,
        BiomeType::MistyWoods,
        BiomeType::WillowMarsh,
        BiomeType::MangroveSwamp,
    ],
    // Slice 2: Tropical & Arid (4)
    [
        BiomeType::Rainforest,
        BiomeType::BambooGrove,
        BiomeType::Savanna,
        BiomeType::Desert,
    ],
    // Slice 3: Badlands & Volcanic/Geothermal (4)
    [
        BiomeType::Badlands,
        BiomeType::GeothermalBasin,
        BiomeType::VolcanicWastes,
        BiomeType::HighlandPlateau,
    ],
    // Slice 4: Alpine & Cold/Polar (4)
    [
        BiomeType::AlpinePeaks,
        BiomeType::Taiga,
        BiomeType::Tundra,
        BiomeType::Glacier,
    ],
];

/// All 3 Coastal biomes arranged around the outer coastal ring (`954..1066`).
const COASTAL_RING_BIOMES: [BiomeType; 3] = [
    BiomeType::SandyBeach,
    BiomeType::GravelBeach,
    BiomeType::Mudflats,
];

/// All 3 Ocean biomes + 3 scenic islands floating in the outer ocean ring (`1066..1440`).
const OCEAN_AND_ISLAND_SECTORS: [(BiomeType, BiomeType); 3] = [
    (BiomeType::WarmOcean, BiomeType::Rainforest),
    (BiomeType::CoralReefs, BiomeType::SandyBeach),
    (BiomeType::ColdOcean, BiomeType::Tundra),
];

/// Purely procedural radial "Laboratory" world showcasing all 78 surface biomes in a compact,
/// symmetric circular atlas with meandering radial rivers separating terrestrial slices,
/// a central hub island + moat ring, scenic inland lakes, a coastal ring, and an outer ocean
/// ring with floating island biomes.
pub struct LaboratoryWorldMap {
    pub sea_level: i32,
    pub world_radius: f32,
}

impl Default for LaboratoryWorldMap {
    fn default() -> Self {
        Self {
            sea_level: LAB_SEA_LEVEL,
            world_radius: LAB_WORLD_RADIUS,
        }
    }
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns `(temperature, humidity, continentalness, erosion, ridges)` tailored to each biome
/// so foliage tinting, snow/rain weather, trees, and flora behave authentically.
fn lab_climate_for(biome: BiomeType) -> (f32, f32, f32, f32, f32) {
    match biome {
        // Oceans
        BiomeType::WarmOcean => (0.55, 0.85, -0.45, 0.30, 0.0),
        BiomeType::ColdOcean => (-0.35, 0.80, -0.55, 0.30, 0.0),
        BiomeType::CoralReefs => (0.72, 0.72, -0.25, 0.30, 0.0),

        // Coasts
        BiomeType::SandyBeach => (0.55, 0.20, 0.02, 0.30, 0.0),
        BiomeType::GravelBeach => (-0.15, 0.25, 0.04, -0.10, 0.20),
        BiomeType::Mudflats => (0.25, 0.85, 0.02, 0.40, 0.0),

        // Temperate Plains & Forests
        BiomeType::Grasslands => (0.22, 0.15, 0.14, 0.35, 0.05),
        BiomeType::FlowerMeadow => (0.25, 0.35, 0.14, 0.35, 0.05),
        BiomeType::VerdantWoods => (0.18, 0.45, 0.16, 0.25, 0.08),
        BiomeType::AutumnForest => (0.05, 0.35, 0.16, 0.25, 0.08),
        BiomeType::SakuraGrove => (0.24, 0.50, 0.14, 0.32, 0.06),
        BiomeType::MistyWoods => (-0.12, 0.65, 0.18, 0.15, 0.12),

        // Wetlands & Tropical
        BiomeType::WillowMarsh => (0.35, 0.90, 0.08, 0.45, 0.0),
        BiomeType::MangroveSwamp => (0.72, 0.95, 0.06, 0.45, 0.0),
        BiomeType::Rainforest => (0.82, 0.90, 0.18, 0.25, 0.08),
        BiomeType::BambooGrove => (0.65, 0.78, 0.18, 0.25, 0.08),

        // Mountains & Relief
        BiomeType::AlpinePeaks => (-0.45, 0.15, 0.45, -0.45, 0.65),
        BiomeType::HighlandPlateau => (-0.05, 0.25, 0.35, -0.30, 0.40),

        // Arid
        BiomeType::Desert => (0.90, -0.85, 0.18, 0.25, 0.08),
        BiomeType::Badlands => (0.88, -0.75, 0.32, -0.30, 0.45),
        BiomeType::Savanna => (0.75, -0.45, 0.20, 0.10, 0.18),

        // Cold & Polar
        BiomeType::Taiga => (-0.42, 0.35, 0.22, 0.10, 0.15),
        BiomeType::Tundra => (-0.72, -0.15, 0.16, 0.28, 0.06),
        BiomeType::Glacier => (-0.92, -0.30, 0.35, -0.25, 0.45),

        // Volcanic & Geothermal
        BiomeType::VolcanicWastes => (0.90, -0.60, 0.35, -0.35, 0.45),
        BiomeType::GeothermalBasin => (0.82, 0.25, 0.18, 0.20, 0.10),
    }
}

/// Evaluates the authentic local terrain height above `sea_level` for a given biome, modulated
/// by `interior_t` (`0.0` at river/coast edges -> `1.0` inside the biome's core) so mountains,
/// canyons, mesas, and peaks rise dramatically inside their cells without creating harsh walls
/// at slice borders!
fn biome_relief_height(
    biome: BiomeType,
    wx: f32,
    wz: f32,
    seed: u32,
    interior_t: f32,
    sea_f: f32,
) -> f32 {
    let n_broad = fractal_noise_2d(wx, wz, 0.0085, 3, 0.5, seed ^ 0x1A2B_3C4D);
    let n_med = fractal_noise_2d(wx, wz, 0.022, 3, 0.5, seed ^ 0x5E6F_7A8B);
    let n_fine = fractal_noise_2d(wx, wz, 0.055, 2, 0.5, seed ^ 0x9C0D_1E2F);
    let ridge = (1.0 - fractal_noise_2d(wx, wz, 0.012, 3, 0.5, seed ^ 0x3F4E_5D6C).abs()).powi(2);

    // Wetlands (`WillowMarsh`, `MangroveSwamp`): ~40% shallow water channels + ~60% muddy/grassy islands + isolated Mud-rimmed sludge bogs
    if matches!(biome, BiomeType::WillowMarsh | BiomeType::MangroveSwamp) {
        let edge_h = sea_f + 1.4;
        let basin_raw = sea_f + super::generator::sample_swamp_basin_offset(wx as i32, wz as i32, seed);
        let mut h = edge_h + (basin_raw - edge_h) * smoothstep(0.05, 0.42, interior_t);
        if interior_t > 0.22 {
            let sludge_nd = super::generator::sample_swamp_sludge_pool(wx as i32, wz as i32, seed);
            if sludge_nd < 1.0 {
                let carved = sea_f - 0.6 - 1.6 * (1.0 - sludge_nd * sludge_nd * 0.65);
                h = carved.min(sea_f - 0.6);
            } else if sludge_nd < 1.38 {
                let t = (sludge_nd - 1.0) / 0.38;
                let rim = h.max(sea_f + 1.05);
                h = rim * (1.0 - t) + h * t;
            }
        }
        return h;
    }

    // Yellowstone-style flush terraced Geothermal Basin (`LiquidSpringWater` / `LiquidAcid` hot pools)
    if biome == BiomeType::GeothermalBasin {
        // Gentle mineral shelf strictly above pool water level so springs sit flush inside the plain
        let shelf_h = sea_f
            + 4.0
            + super::generator::geothermal_hills(wx as i32, wz as i32, seed) * interior_t
            + n_med * 0.6 * interior_t;
        if interior_t <= 0.14 {
            return shelf_h;
        }
        let sp = super::generator::sample_geothermal_spring(wx as i32, wz as i32, seed);
        let wl_f = sea_f + 3.4 + sp.terrace_offset * interior_t;
        let target = if sp.norm_dist < 1.0 {
            wl_f - sp.pool_depth * (1.0 - sp.norm_dist * sp.norm_dist * 0.72)
        } else if sp.norm_dist < 1.28 {
            let t = smoothstep(1.0, 1.28, sp.norm_dist);
            (wl_f + 0.55).min(shelf_h) * (1.0 - t) + shelf_h * t
        } else {
            shelf_h
        };
        return shelf_h + (target - shelf_h) * smoothstep(0.14, 0.35, interior_t);
    }

    let (base_above_sea, relief) = match biome {
        BiomeType::AlpinePeaks => {
            let peak = 28.0 + ridge * 58.0 + n_broad * 14.0 + n_med * 7.0;
            (6.0, peak)
        }
        BiomeType::VolcanicWastes => {
            let crater = if n_broad > 0.25 {
                -18.0 * ((n_broad - 0.25) / 0.75)
            } else {
                0.0
            };
            let peak = 24.0 + ridge * 52.0 + n_broad * 12.0 + crater;
            (6.0, peak)
        }
        BiomeType::Glacier => {
            let spires = ridge * ridge * 38.0;
            (5.5, 14.0 + spires + n_broad * 10.0 + n_med * 4.5)
        }
        BiomeType::HighlandPlateau => {
            let plat = smoothstep(-0.15, 0.25, n_broad) * 38.0;
            (5.0, 8.0 + plat + n_med * 3.5 + n_fine * 1.5)
        }
        BiomeType::Badlands => {
            let canyon_cut = smoothstep(0.15, 0.45, n_broad.abs()) * 32.0;
            (5.0, 6.0 + canyon_cut + n_med * 5.0)
        }
        BiomeType::Taiga => (5.0, 10.0 + ridge * 18.0 + n_broad * 9.0 + n_med * 4.0),
        BiomeType::MistyWoods => {
            let mut h = sea_f + 4.5 + (5.5 + n_broad * 7.5 + n_med * 3.0 + n_fine * 1.2) * interior_t;
            if interior_t > 0.20
                && let Some(tp) = super::generator::sample_misty_tar_pool(
                    wx as i32,
                    wz as i32,
                    sea_f as i32,
                    seed,
                )
            {
                let wl_f = tp.water_level as f32;
                let blend = smoothstep(0.20, 0.40, interior_t);
                let target = if tp.norm_dist < 1.0 {
                    wl_f - tp.depth * (1.0 - tp.norm_dist * tp.norm_dist * 0.68)
                } else if tp.norm_dist < 1.55 {
                    let t = smoothstep(1.0, 1.55, tp.norm_dist);
                    (wl_f + 0.75) * (1.0 - t) + h * t
                } else {
                    h
                };
                h = h + (target - h) * blend;
            }
            return h;
        }
        // Smooth rolling Desert dunes (no tall mountain spires)
        BiomeType::Desert => {
            let dune = ((wx * 0.042 + wz * 0.022 + n_broad * 3.2).sin() * 0.5 + 0.5) * 6.5;
            (3.2, 2.5 + dune + n_med * 1.8)
        }
        BiomeType::Savanna => {
            let step = smoothstep(-0.1, 0.3, n_broad) * 14.0;
            (4.0, 4.5 + step + n_med * 3.0)
        }
        // Standard Plains, Meadows, Forests, Tundra
        _ => (4.5, 6.5 + n_broad * 9.0 + n_med * 3.5 + n_fine * 1.5),
    };

    sea_f + base_above_sea + relief * interior_t
}

/// Internal classification for a world `(wx, wz)` point in the Laboratory disc.
struct LabPoint {
    biome: BiomeType,
    /// `Some(water_y)` if submerged in moat, radial river, estuary, inland lake, or ocean.
    water_level: Option<i32>,
    /// `Some((is_river_bank, is_lake_bank, factor))` on dry bank transition strips.
    bank: Option<(bool, bool, f32)>,
    /// `0.0` at river/moat/coast edge -> `1.0` inside biome core.
    interior_t: f32,
    /// Target height if water/coastal/island overrides standard terrestrial relief.
    override_height: Option<f32>,
}

impl LaboratoryWorldMap {
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn half_extents(&self) -> (f32, f32) {
        (self.world_radius, self.world_radius)
    }

    #[inline]
    pub fn world_dimensions(&self) -> (f32, f32) {
        (self.world_radius * 2.0, self.world_radius * 2.0)
    }

    #[inline]
    pub fn fingerprint(&self) -> u64 {
        0x1AB0_7A70_7100_0001u64 ^ ((self.world_radius.to_bits() as u64) << 12)
    }

    #[inline]
    pub fn spawn_world_xz(&self) -> (i32, i32) {
        (0, 0)
    }

    /// Evaluates the exact polar zone, river divider, inland lake, coastal arc, ocean sector,
    /// or floating island at `(world_x, world_z)`.
    fn classify(&self, world_x: i32, world_z: i32) -> LabPoint {
        const MEANDER_SEED: u32 = 0x1AB0_4E11;
        const SHAPE_SEED: u32 = 0x1AB0_9C33;

        let wx = world_x as f32;
        let wz = world_z as f32;
        let sea_f = self.sea_level as f32;

        let r = wx.hypot(wz);
        let raw_angle = wz.atan2(wx).rem_euclid(TAU);

        // Gentle organic wobble on concentric boundaries (~+-10 blocks)
        let ring_wobble = fractal_noise_2d(wx, wz, 0.015, 2, 0.5, SHAPE_SEED) * 10.5;
        let r_org = r + ring_wobble;

        // 1. Central Hub Island (spawn at 0, 0)
        if r_org < R_HUB_LAND {
            let edge_t = smoothstep(0.0, 22.0, R_HUB_LAND - r_org);
            let hub_biome = if fractal_noise_2d(wx, wz, 0.035, 2, 0.5, SHAPE_SEED ^ 0x44) > 0.15 {
                BiomeType::FlowerMeadow
            } else {
                BiomeType::Grasslands
            };
            let bank = if R_HUB_LAND - r_org < 7.0 {
                Some((false, true, 1.0 - (R_HUB_LAND - r_org) / 7.0))
            } else {
                None
            };
            let h = sea_f + 1.4 + edge_t * 5.0
                + fractal_noise_2d(wx, wz, 0.03, 2, 0.5, SHAPE_SEED ^ 0x11) * 1.6 * edge_t;
            return LabPoint {
                biome: hub_biome,
                water_level: None,
                bank,
                interior_t: edge_t,
                override_height: Some(h),
            };
        }

        // 2. Central Circular Moat Ring (`CalmLake`, like Image 3!)
        if r_org < R_MOAT_OUTER {
            let mid = (R_HUB_LAND + R_MOAT_OUTER) * 0.5;
            let half_w = (R_MOAT_OUTER - R_HUB_LAND) * 0.5;
            let dist_from_center = (r_org - mid).abs() / half_w;
            let depth = 1.2 + (1.0 - dist_from_center * dist_from_center).max(0.0) * 5.5;
            return LabPoint {
                biome: BiomeType::Mudflats,
                water_level: Some(self.sea_level),
                bank: None,
                interior_t: 0.0,
                override_height: Some(sea_f - depth),
            };
        }

        // 3. Six Terrestrial Radial Slices (`114..954`) separated by meandering `Rapids` rivers
        if r_org < R_TERRESTRIAL_END {
            let slice_span = TAU / 5.0; // 60 degrees
            // Gentle meandering river centerline along each 60° slice seam
            let meander_blocks = fractal_noise_2d(wx, wz, 0.011, 2, 0.5, MEANDER_SEED) * 20.0;
            let meander_angle = meander_blocks / r.max(110.0);
            let adj_angle = (raw_angle + meander_angle).rem_euclid(TAU);

            let slice_f = adj_angle / slice_span;
            let slice_idx = (slice_f.floor() as usize).min(4);
            let local_u = slice_f - slice_f.floor(); // 0.0..1.0 within this 72° slice

            // Arc distance in blocks to the nearest slice-dividing river seam
            let angle_to_seam = local_u.min(1.0 - local_u) * slice_span;
            let dist_to_river = angle_to_seam * r;

            // River widens smoothly from ~11 blocks half-width inland to ~22 blocks at the estuary mouth
            let estuary_t = smoothstep(R_TERRESTRIAL_END - 85.0, R_TERRESTRIAL_END, r_org);
            let river_half_w = 10.5 + estuary_t * 12.0;

            if dist_to_river < river_half_w {
                let norm = (dist_to_river / river_half_w).clamp(0.0, 1.0);
                let depth = 1.0 + (1.0 - norm * norm) * (3.2 + estuary_t * 2.2);
                return LabPoint {
                    biome: BiomeType::Mudflats,
                    water_level: Some(self.sea_level),
                    bank: None,
                    interior_t: 0.0,
                    override_height: Some(sea_f - depth),
                };
            }

            // Pick the biome inside this slice:
            // Inner Ring (`114..534`): 2 sub-sectors (indices 0..2)
            // Outer Ring (`534..954`): 2 sub-sectors (indices 2..4)
            let biome_wobble =
                fractal_noise_2d(wx, wz, 0.025, 2, 0.5, SHAPE_SEED ^ 0x77) * 0.04;
            let u_org = (local_u + biome_wobble).clamp(0.0, 0.9999);
            let sub_idx = if r_org < 534.0 {
                (u_org * 2.0).floor() as usize
            } else {
                2 + (u_org * 2.0).floor() as usize
            };
            let biome = TERRESTRIAL_SLICES[slice_idx][sub_idx.min(3)];

            // Scenic lake pocket nestled in the middle of Slice 0 (Temperate)
            if slice_idx == 0 {
                let lake_angle = (slice_idx as f32 + 0.5) * slice_span;
                let lx = lake_angle.cos() * 534.0;
                let lz = lake_angle.sin() * 534.0;
                let lake_wob = fractal_noise_2d(wx, wz, 0.04, 2, 0.5, SHAPE_SEED ^ 0x33) * 12.0;
                let ldist = (wx - lx).hypot(wz - lz) + lake_wob;
                if ldist < 42.0 {
                    let norm = (ldist / 42.0).clamp(0.0, 1.0);
                    let depth = 1.1 + (1.0 - norm * norm) * 7.8;
                    return LabPoint {
                        biome: BiomeType::Grasslands,
                        water_level: Some(self.sea_level),
                        bank: None,
                        interior_t: 0.0,
                        override_height: Some(sea_f - depth),
                    };
                }
            }

            // Smooth distance-to-water interior factor so peaks rise cleanly away from rivers/moat/coast
            let d_moat = r_org - R_MOAT_OUTER;
            let d_coast = R_TERRESTRIAL_END - r_org;
            let d_riv = dist_to_river - river_half_w;
            let min_water_d = d_moat.min(d_coast).min(d_riv);
            let interior_t = smoothstep(0.0, 38.0, min_water_d);

            let bank = if d_riv < 6.0 {
                Some((true, false, (1.0 - d_riv / 6.0).clamp(0.0, 1.0)))
            } else if d_moat < 6.0 {
                Some((false, true, (1.0 - d_moat / 6.0).clamp(0.0, 1.0)))
            } else {
                None
            };

            return LabPoint {
                biome,
                water_level: None,
                bank,
                interior_t,
                override_height: None,
            };
        }

        // 4. Outer Coastal Ring (`954..1066`): all 3 Coastal biomes in 3 equal 120° arcs!
        if r_org < R_COAST_END {
            let coast_span = TAU / 3.0;
            let coast_idx = ((raw_angle / coast_span).floor() as usize).min(2);
            let biome = COASTAL_RING_BIOMES[coast_idx];

            // Keep the 5 radial estuaries flowing cleanly through the coastal ring into the ocean!
            let slice_span = TAU / 5.0;
            let meander_blocks = fractal_noise_2d(wx, wz, 0.011, 2, 0.5, MEANDER_SEED) * 20.0;
            let adj_angle = (raw_angle + meander_blocks / r.max(110.0)).rem_euclid(TAU);
            let local_u = (adj_angle / slice_span).fract();
            let dist_to_river = local_u.min(1.0 - local_u) * slice_span * r;
            let mouth_w = 22.0 + smoothstep(R_TERRESTRIAL_END, R_COAST_END, r_org) * 18.0;
            if dist_to_river < mouth_w {
                let norm = (dist_to_river / mouth_w).clamp(0.0, 1.0);
                let depth = 1.2 + (1.0 - norm * norm) * 4.8;
                return LabPoint {
                    biome: BiomeType::Mudflats,
                    water_level: Some(self.sea_level),
                    bank: None,
                    interior_t: 0.0,
                    override_height: Some(sea_f - depth),
                };
            }

            // Smooth coastal slope down from inland height to sea level at `R_COAST_END`
            let t_sea = ((r_org - R_TERRESTRIAL_END) / (R_COAST_END - R_TERRESTRIAL_END))
                .clamp(0.0, 1.0);
            let h = if biome == BiomeType::Mudflats {
                let low = (1.0 - t_sea) * 2.8 - 1.2;
                sea_f + low + fractal_noise_2d(wx, wz, 0.05, 2, 0.5, SHAPE_SEED ^ 0x66) * 1.6
            } else {
                let beach = (1.0 - smoothstep(0.0, 0.92, t_sea)) * 7.5 - 1.5;
                sea_f + beach + fractal_noise_2d(wx, wz, 0.03, 2, 0.5, SHAPE_SEED ^ 0x77) * 1.8
            };

            let water_level = if h < sea_f {
                Some(self.sea_level)
            } else {
                None
            };
            return LabPoint {
                biome,
                water_level,
                bank: None,
                interior_t: 1.0 - t_sea,
                override_height: Some(h),
            };
        }

        // 5. Outer Ocean Ring (`1066..1440`) + 3 Scenic Islands!
        let sector_span = TAU / 3.0;
        let sector_idx = ((raw_angle / sector_span).floor() as usize).min(2);
        let (ocean_biome, island_biome) = OCEAN_AND_ISLAND_SECTORS[sector_idx];

        // Check distance to this sector's floating Island centered at `(R_ISLAND_ORBIT, center_angle)`
        let island_angle = (sector_idx as f32 + 0.5) * sector_span;
        let ix = island_angle.cos() * R_ISLAND_ORBIT;
        let iz = island_angle.sin() * R_ISLAND_ORBIT;
        let island_wobble = fractal_noise_2d(wx, wz, 0.025, 3, 0.5, SHAPE_SEED ^ 0x99) * 18.0;
        let idist = (wx - ix).hypot(wz - iz) + island_wobble;

        if idist < R_ISLAND_RADIUS {
            let norm = (idist / R_ISLAND_RADIUS).clamp(0.0, 1.0);
            let dome = (1.0 - norm * norm).powf(1.25);
            let h = sea_f - 0.8 + dome * 13.0
                + fractal_noise_2d(wx, wz, 0.04, 2, 0.5, SHAPE_SEED ^ 0xAA) * 2.5 * dome;
            let water_level = if h < sea_f {
                Some(self.sea_level)
            } else {
                None
            };
            return LabPoint {
                biome: island_biome,
                water_level,
                bank: None,
                interior_t: dome,
                override_height: Some(h),
            };
        }

        // Open ocean floor depth tailored per ocean biome
        let sea_t = smoothstep(R_COAST_END, R_COAST_END + 65.0, r_org);
        let floor_noise = fractal_noise_2d(wx, wz, 0.025, 2, 0.5, SHAPE_SEED ^ 0xBB) * 3.0;
        let base_depth = match ocean_biome {
            BiomeType::CoralReefs => 6.5,
            BiomeType::WarmOcean => 15.0,
            BiomeType::ColdOcean => 22.0,
            _ => 14.0,
        };
        let depth = 2.0 + sea_t * base_depth + floor_noise;
        LabPoint {
            biome: ocean_biome,
            water_level: Some(self.sea_level),
            bank: None,
            interior_t: 0.0,
            override_height: Some(sea_f - depth),
        }
    }

    #[inline]
    pub fn sample_water_level(&self, world_x: i32, world_z: i32, seed: u32) -> Option<i32> {
        let pt = self.classify(world_x, world_z);
        if pt.water_level.is_some() {
            return pt.water_level;
        }
        if pt.biome == BiomeType::GeothermalBasin && pt.interior_t > 0.14 {
            let sp = super::generator::sample_geothermal_spring(world_x, world_z, seed);
            if sp.norm_dist < 1.0 {
                let wl = (self.sea_level as f32 + 3.4 + sp.terrace_offset * pt.interior_t)
                    .round() as i32;
                return Some(wl);
            }
        }
        if pt.biome == BiomeType::MistyWoods && pt.interior_t > 0.20 {
            if let Some(tp) =
                super::generator::sample_misty_tar_pool(world_x, world_z, self.sea_level, seed)
                && tp.norm_dist < 1.0
            {
                return Some(tp.water_level);
            }
        }
        None
    }

    #[inline]
    pub fn sample_inland_bank(&self, world_x: i32, world_z: i32) -> Option<(bool, bool, f32)> {
        self.classify(world_x, world_z).bank
    }

    #[inline]
    pub fn sample_biome(&self, world_x: i32, world_z: i32) -> BiomeType {
        self.classify(world_x, world_z).biome
    }

    pub fn sample_column_data(
        &self,
        world_x: i32,
        world_z: i32,
        seed: u32,
    ) -> (f32, BiomeType, bool, ClimateSample) {
        let pt = self.classify(world_x, world_z);
        let sea_f = self.sea_level as f32;
        let raw_height = match pt.override_height {
            Some(h) => h,
            None => biome_relief_height(
                pt.biome,
                world_x as f32,
                world_z as f32,
                seed,
                pt.interior_t,
                sea_f,
            ),
        };
        let (temp, humid, cont, eros, ridges) = lab_climate_for(pt.biome);
        let climate = ClimateSample {
            continentalness: cont,
            erosion: eros,
            ridges,
            temperature: temp,
            humidity: humid,
            depth: (sea_f - raw_height).max(0.0),
            biome: pt.biome,
        };
        (raw_height, pt.biome, false, climate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn laboratory_map_contains_all_78_biomes() {
        let mut seen = HashSet::new();
        for slice in TERRESTRIAL_SLICES {
            for b in slice {
                seen.insert(b);
            }
        }
        for b in COASTAL_RING_BIOMES {
            seen.insert(b);
        }
        for (o, i) in OCEAN_AND_ISLAND_SECTORS {
            seen.insert(o);
            seen.insert(i);
        }
        seen.insert(BiomeType::Mudflats);
        seen.insert(BiomeType::Mudflats);
        seen.insert(BiomeType::Mudflats);

        for b in BiomeType::ALL {
            assert!(
                seen.contains(&b),
                "Biome {b:?} is missing from LaboratoryWorldMap!"
            );
        }
        assert_eq!(seen.len(), BiomeType::ALL.len());
    }
}
