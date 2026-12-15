use std::f32::consts::TAU;

use crate::{
    core::noise::fractal_noise_2d,
    generation::{BiomeType, biome::ClimateSample},
};

/// Sea level in Laboratory Mode (matches Adventure Mode for crisp coastal & river visuals).
pub const LAB_SEA_LEVEL: i32 = 12;

/// Total world half-extent (`5760 x 5760` blocks, 2x spacious) with the same cozy central
/// plains hub island (`R_HUB_LAND = 82`) surrounded by broad smoothly transitioning biomes.
pub const LAB_WORLD_RADIUS: f32 = 2880.0;

const R_HUB_LAND: f32 = 82.0;
const R_MOAT_OUTER: f32 = 118.0;
const R_TERRESTRIAL_MID: f32 = 1048.0;
const R_TERRESTRIAL_END: f32 = 1980.0;
const R_COAST_END: f32 = 2240.0;
const R_ISLAND_ORBIT: f32 = 2560.0;
const R_ISLAND_RADIUS: f32 = 165.0;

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

/// Purely procedural radial "Laboratory" world showcasing all 26 surface biomes in a spacious,
/// smoothly blended circular atlas with gently sloped radial rivers, a central plains hub + moat,
/// inland ponds and brooks, a coastal ring, and an outer ocean ring with islands.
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

/// Uncarved terrestrial elevation anchored near `sea_f + 0.6` at water borders (`interior_t == 0.0`)
/// so every riverbank and moat edge slopes organically instead of dropping in steep dirt cliffs.
fn base_terrestrial_height(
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

    // Wetlands (`WillowMarsh`, `MangroveSwamp`): ~48% shallow water channels + ~52% muddy/grassy islands
    if matches!(biome, BiomeType::WillowMarsh | BiomeType::MangroveSwamp) {
        let edge_h = sea_f + 0.8;
        let basin_raw =
            sea_f + super::generator::sample_swamp_basin_offset(wx as i32, wz as i32, seed);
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

    if biome == BiomeType::GeothermalBasin {
        let hills = super::generator::geothermal_hills(wx as i32, wz as i32, seed);
        return sea_f + 0.7 + (3.3 + hills + n_med * 0.6) * interior_t;
    }

    let (base_above_sea, relief) = match biome {
        BiomeType::AlpinePeaks => {
            let peak = 28.0 + ridge * 58.0 + n_broad * 14.0 + n_med * 7.0;
            (5.5, peak)
        }
        BiomeType::VolcanicWastes => {
            let peak = 11.0 + ridge * 26.0 + n_broad * 9.0 + n_med * 4.0;
            (4.5, peak)
        }
        BiomeType::Glacier => {
            let spires = ridge * ridge * 38.0;
            (5.0, 14.0 + spires + n_broad * 10.0 + n_med * 4.5)
        }
        BiomeType::HighlandPlateau => {
            let plat = smoothstep(-0.15, 0.25, n_broad) * 34.0;
            (4.5, 8.0 + plat + n_med * 3.5 + n_fine * 1.5)
        }
        BiomeType::Badlands => {
            let canyon_cut = smoothstep(0.15, 0.45, n_broad.abs()) * 32.0;
            (4.5, 6.0 + canyon_cut + n_med * 5.0)
        }
        BiomeType::Taiga => (4.5, 9.0 + ridge * 16.0 + n_broad * 8.0 + n_med * 3.5),
        BiomeType::MistyWoods => (4.2, 5.2 + n_broad * 7.2 + n_med * 2.8 + n_fine * 1.1),
        BiomeType::Desert => {
            let dune = ((wx * 0.042 + wz * 0.022 + n_broad * 3.2).sin() * 0.5 + 0.5) * 6.5;
            (3.0, 2.5 + dune + n_med * 1.8)
        }
        BiomeType::Savanna => {
            let step = smoothstep(-0.1, 0.3, n_broad) * 12.0;
            (3.8, 4.2 + step + n_med * 2.8)
        }
        _ => (4.2, 6.0 + n_broad * 8.0 + n_med * 3.2 + n_fine * 1.3),
    };

    sea_f + 0.65 + (base_above_sea - 0.65 + relief) * interior_t
}

/// Evaluates organic elevated ponds/lakes and winding woodland/jungle brooks inside Laboratory terrestrial biomes.
/// Returns `Some((pond_norm_or_dist, brook_norm, water_level, is_brook, pond_or_brook_depth))`.
#[inline]
fn sample_lab_inland_feature_geom(
    biome: BiomeType,
    wx: i32,
    wz: i32,
    seed: u32,
) -> Option<(bool, i32, i32, f32, f32)> {
    let supports_pond = matches!(
        biome,
        BiomeType::Grasslands
            | BiomeType::FlowerMeadow
            | BiomeType::VerdantWoods
            | BiomeType::AutumnForest
            | BiomeType::SakuraGrove
            | BiomeType::MistyWoods
            | BiomeType::Rainforest
            | BiomeType::BambooGrove
            | BiomeType::Savanna
            | BiomeType::Desert
            | BiomeType::Taiga
            | BiomeType::Tundra
            | BiomeType::HighlandPlateau
    );
    let supports_brook = matches!(
        biome,
        BiomeType::Rainforest
            | BiomeType::BambooGrove
            | BiomeType::VerdantWoods
            | BiomeType::AutumnForest
            | BiomeType::SakuraGrove
            | BiomeType::Taiga
    );
    if !supports_pond {
        return None;
    }

    let fx = wx as f32;
    let fz = wz as f32;

    // 1. Check winding brooks first (`Rainforest`, `BambooGrove`, forests, `Taiga`)
    if supports_brook {
        let brook_n = fractal_noise_2d(fx, fz, 0.0058, 2, 0.5, seed ^ 0xB800_1111).abs();
        let norm = brook_n / 0.022;
        if norm < 2.2 {
            return Some((true, wx, wz, norm, 2.0));
        }
    }

    // 2. Cellular elevated ponds & desert oases (`CELL = 118`)
    const POND_CELL: i32 = 118;
    let warp_x = fractal_noise_2d(fx, fz, 0.045, 2, 0.5, seed ^ 0x909D_1111) * 4.2;
    let warp_z = fractal_noise_2d(fx + 37.0, fz + 37.0, 0.045, 2, 0.5, seed ^ 0x909D_2222) * 4.2;
    let px = fx + warp_x;
    let pz = fz + warp_z;
    let cx0 = (px / POND_CELL as f32).floor() as i32;
    let cz0 = (pz / POND_CELL as f32).floor() as i32;

    let prob_cap = if biome == BiomeType::Desert {
        3
    } else if matches!(biome, BiomeType::Rainforest | BiomeType::Savanna) {
        6
    } else {
        5
    };
    let mut best: Option<(i32, i32, f32, f32)> = None;
    for dz in -1..=1 {
        for dx in -1..=1 {
            let cx = cx0 + dx;
            let cz = cz0 + dz;
            let h = crate::core::noise::hash_2d(cx, cz, seed.wrapping_add(0x909D_F001));
            if (h % 10) >= prob_cap {
                continue;
            }
            let off_x = 24 + ((h >> 4) % (POND_CELL as u32 - 48)) as i32;
            let off_z = 24 + ((h >> 12) % (POND_CELL as u32 - 48)) as i32;
            let sx = cx * POND_CELL + off_x;
            let sz = cz * POND_CELL + off_z;
            let radius = 9.0 + (((h >> 20) & 0xFF) as f32 / 255.0) * 9.5;
            let norm = (px - sx as f32).hypot(pz - sz as f32) / radius;
            let depth = 1.9 + (((h >> 24) & 0x0F) as f32 / 15.0) * 1.9;
            if norm < 1.55 && best.is_none_or(|b| norm < b.2) {
                best = Some((sx, sz, norm, depth));
            }
        }
    }
    best.map(|(sx, sz, norm, depth)| (false, sx, sz, norm, depth))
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
        0x1AB0_7A70_7100_0001u64
            ^ ((self.world_radius.to_bits() as u64) << 12)
            ^ ((self.sea_level as u32 as u64) << 44)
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

        // Gentle organic wobble on concentric boundaries (~+-16 blocks)
        let ring_wobble = fractal_noise_2d(wx, wz, 0.012, 2, 0.5, SHAPE_SEED) * 16.0;
        let r_org = r + ring_wobble;

        // 1. Central Hub Island (cozy pure Grasslands plains at spawn 0, 0)
        if r_org < R_HUB_LAND {
            let edge_t = smoothstep(0.0, 26.0, R_HUB_LAND - r_org);
            let bank = if R_HUB_LAND - r_org < 7.0 {
                Some((false, true, 1.0 - (R_HUB_LAND - r_org) / 7.0))
            } else {
                None
            };
            let h = sea_f
                + 0.6
                + edge_t * 3.2
                + fractal_noise_2d(wx, wz, 0.03, 2, 0.5, SHAPE_SEED ^ 0x11) * 1.2 * edge_t;
            return LabPoint {
                biome: BiomeType::Grasslands,
                water_level: None,
                bank,
                interior_t: edge_t,
                override_height: Some(h),
            };
        }

        // 2. Central Circular Moat Ring (`CalmLake` with gentle sloped shores)
        if r_org < R_MOAT_OUTER {
            let mid = (R_HUB_LAND + R_MOAT_OUTER) * 0.5;
            let half_w = (R_MOAT_OUTER - R_HUB_LAND) * 0.5;
            let dist_from_center = (r_org - mid).abs() / half_w;
            let depth = 0.25 + (1.0 - dist_from_center * dist_from_center).max(0.0) * 5.8;
            return LabPoint {
                biome: BiomeType::Mudflats,
                water_level: Some(self.sea_level),
                bank: None,
                interior_t: 0.0,
                override_height: Some(sea_f - depth),
            };
        }

        // 3. Five Terrestrial Radial Slices (`118..1980`) separated by gentle meandering rivers
        if r_org < R_TERRESTRIAL_END {
            let slice_span = TAU / 5.0; // 72 degrees
            // Gentle meandering river centerline along each slice seam
            let meander_blocks = fractal_noise_2d(wx, wz, 0.0085, 2, 0.5, MEANDER_SEED) * 28.0;
            let meander_angle = meander_blocks / r.max(115.0);
            let adj_angle = (raw_angle + meander_angle).rem_euclid(TAU);

            let slice_f = adj_angle / slice_span;
            let slice_idx = (slice_f.floor() as usize).min(4);
            let local_u = slice_f - slice_f.floor();

            // Arc distance in blocks to the nearest slice-dividing river seam
            let angle_to_seam = local_u.min(1.0 - local_u) * slice_span;
            let dist_to_river = angle_to_seam * r;

            // River widens smoothly from ~13 blocks half-width inland to ~28 blocks at the estuary mouth
            let estuary_t = smoothstep(R_TERRESTRIAL_END - 140.0, R_TERRESTRIAL_END, r_org);
            let river_half_w = 13.0 + estuary_t * 15.0;

            if dist_to_river < river_half_w {
                let norm = (dist_to_river / river_half_w).clamp(0.0, 1.0);
                let depth = 0.20 + (1.0 - norm * norm) * (4.0 + estuary_t * 2.5);
                return LabPoint {
                    biome: BiomeType::Mudflats,
                    water_level: Some(self.sea_level),
                    bank: None,
                    interior_t: 0.0,
                    override_height: Some(sea_f - depth),
                };
            }

            // Pick the biome inside this slice with organic curved boundaries:
            let biome_wobble = fractal_noise_2d(wx, wz, 0.014, 2, 0.5, SHAPE_SEED ^ 0x77) * 0.07;
            let ring_mid_warp = R_TERRESTRIAL_MID
                + fractal_noise_2d(wx, wz, 0.012, 2, 0.5, SHAPE_SEED ^ 0x51) * 42.0;
            let u_org = (local_u + biome_wobble).clamp(0.0, 0.9999);
            let sub_idx = if r_org < ring_mid_warp {
                (u_org * 2.0).floor() as usize
            } else {
                2 + (u_org * 2.0).floor() as usize
            };
            let biome = TERRESTRIAL_SLICES[slice_idx][sub_idx.min(3)];

            // Generous gradual shoreline slope so hills never drop into shear dirt river walls
            let d_moat = r_org - R_MOAT_OUTER;
            let d_coast = R_TERRESTRIAL_END - r_org;
            let d_riv = dist_to_river - river_half_w;
            let min_water_d = d_moat.min(d_coast).min(d_riv);
            let interior_t = smoothstep(0.0, 56.0, min_water_d);

            let bank = if d_riv < 8.0 {
                Some((true, false, (1.0 - d_riv / 8.0).clamp(0.0, 1.0)))
            } else if d_moat < 7.0 {
                Some((false, true, (1.0 - d_moat / 7.0).clamp(0.0, 1.0)))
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

        // 4. Outer Coastal Ring (`1980..2240`): all 3 Coastal biomes in 3 equal 120° arcs!
        if r_org < R_COAST_END {
            let coast_span = TAU / 3.0;
            let coast_idx = ((raw_angle / coast_span).floor() as usize).min(2);
            let biome = COASTAL_RING_BIOMES[coast_idx];

            // Keep the 5 radial estuaries flowing cleanly through the coastal ring into the ocean!
            let slice_span = TAU / 5.0;
            let meander_blocks = fractal_noise_2d(wx, wz, 0.0085, 2, 0.5, MEANDER_SEED) * 28.0;
            let adj_angle = (raw_angle + meander_blocks / r.max(115.0)).rem_euclid(TAU);
            let local_u = (adj_angle / slice_span).fract();
            let dist_to_river = local_u.min(1.0 - local_u) * slice_span * r;
            let mouth_w = 28.0 + smoothstep(R_TERRESTRIAL_END, R_COAST_END, r_org) * 20.0;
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
            let t_sea =
                ((r_org - R_TERRESTRIAL_END) / (R_COAST_END - R_TERRESTRIAL_END)).clamp(0.0, 1.0);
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
            let h = sea_f - 0.8
                + dome * 13.0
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

    /// Computes the blended terrestrial surface elevation before carving local ponds, brooks, or calderas.
    fn blended_terrestrial_height(&self, pt: &LabPoint, wx: i32, wz: i32, seed: u32) -> f32 {
        let sea_f = self.sea_level as f32;
        if pt.override_height.is_some() {
            return pt.override_height.unwrap_or(sea_f);
        }
        let c_h =
            base_terrestrial_height(pt.biome, wx as f32, wz as f32, seed, pt.interior_t, sea_f);
        // Fast path inside biome core when 4 neighbors share the same biome
        const CHK: i32 = 30;
        let p_e = self.classify(wx + CHK, wz);
        let p_w = self.classify(wx - CHK, wz);
        let p_s = self.classify(wx, wz + CHK);
        let p_n = self.classify(wx, wz - CHK);
        if p_e.override_height.is_none()
            && p_w.override_height.is_none()
            && p_s.override_height.is_none()
            && p_n.override_height.is_none()
            && p_e.biome == pt.biome
            && p_w.biome == pt.biome
            && p_s.biome == pt.biome
            && p_n.biome == pt.biome
        {
            return c_h;
        }
        let sample_point = |sx: i32, sz: i32| -> f32 {
            let sp = self.classify(sx, sz);
            match sp.override_height {
                Some(h) => h,
                None => base_terrestrial_height(
                    sp.biome,
                    sx as f32,
                    sz as f32,
                    seed,
                    sp.interior_t,
                    sea_f,
                ),
            }
        };
        const R1: i32 = 16;
        const R2: i32 = 24;
        c_h * 0.24
            + (sample_point(wx + R1, wz)
                + sample_point(wx - R1, wz)
                + sample_point(wx, wz + R1)
                + sample_point(wx, wz - R1))
                * 0.11
            + (sample_point(wx + R2, wz + R2)
                + sample_point(wx - R2, wz + R2)
                + sample_point(wx + R2, wz - R2)
                + sample_point(wx - R2, wz - R2))
                * 0.08
    }

    /// Evaluates water surface & flags `(water_level, is_river, is_lake)` in the Laboratory world.
    pub fn sample_water_kind(
        &self,
        world_x: i32,
        world_z: i32,
        seed: u32,
    ) -> Option<(i32, bool, bool)> {
        let pt = self.classify(world_x, world_z);
        self.water_kind_from_pt(&pt, world_x, world_z, seed)
    }

    fn water_kind_from_pt(
        &self,
        pt: &LabPoint,
        world_x: i32,
        world_z: i32,
        seed: u32,
    ) -> Option<(i32, bool, bool)> {
        if let Some(wl) = pt.water_level {
            let is_riv = pt.biome == BiomeType::Mudflats;
            return Some((wl, is_riv, !is_riv && wl == self.sea_level));
        }
        if pt.biome == BiomeType::GeothermalBasin && pt.interior_t > 0.14 {
            let sp = super::generator::sample_geothermal_spring(world_x, world_z, seed);
            if sp.norm_dist < 1.0 {
                let wl = (self.sea_level as f32 + 3.4 + sp.terrace_offset * pt.interior_t).round()
                    as i32;
                return Some((wl, false, false));
            }
        }
        if pt.biome == BiomeType::MistyWoods
            && pt.interior_t > 0.20
            && let Some(tp) =
                super::generator::sample_misty_tar_pool(world_x, world_z, self.sea_level, seed)
            && tp.norm_dist < 1.0
        {
            return Some((tp.water_level, false, false));
        }
        if pt.biome == BiomeType::VolcanicWastes
            && pt.interior_t > 0.20
            && let Some(cal) =
                super::generator::sample_volcanic_caldera(world_x, world_z, self.sea_level, seed)
            && cal.norm_dist < 1.0
        {
            return Some((cal.lava_level, false, false));
        }
        if pt.interior_t > 0.34
            && let Some((is_brook, cx, cz, norm, _)) =
                sample_lab_inland_feature_geom(pt.biome, world_x, world_z, seed)
        {
            let sea_f = self.sea_level as f32;
            if is_brook && norm < 1.0 {
                let broad = fractal_noise_2d(
                    world_x as f32,
                    world_z as f32,
                    0.0018,
                    2,
                    0.5,
                    seed ^ 0xB800_2222,
                );
                let wl = (self.sea_level as f32 + 3.5 + ((broad * 0.5 + 0.5) * 4.5).floor()) as i32;
                return Some((wl, true, false));
            } else if !is_brook && norm < 1.0 {
                let cp = self.classify(cx, cz);
                if cp.override_height.is_none() && cp.biome == pt.biome && cp.interior_t > 0.30 {
                    let ch = self.blended_terrestrial_height(&cp, cx, cz, seed);
                    let wl = (ch - 0.8).floor().max(sea_f + 2.0) as i32;
                    return Some((wl, false, true));
                }
            }
        }
        None
    }

    #[inline]
    pub fn sample_water_level(&self, world_x: i32, world_z: i32, seed: u32) -> Option<i32> {
        self.sample_water_kind(world_x, world_z, seed)
            .map(|(wl, _, _)| wl)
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
        self.column_data_from_pt(&pt, world_x, world_z, seed)
    }

    /// Evaluates `classify()` once and returns column data, water kind, and inland bank together.
    pub fn sample_column_all(
        &self,
        world_x: i32,
        world_z: i32,
        seed: u32,
    ) -> (
        (f32, BiomeType, bool, ClimateSample),
        Option<(i32, bool, bool)>,
        Option<(bool, bool, f32)>,
    ) {
        let pt = self.classify(world_x, world_z);
        let col_data = self.column_data_from_pt(&pt, world_x, world_z, seed);
        let water_kind = self.water_kind_from_pt(&pt, world_x, world_z, seed);
        (col_data, water_kind, pt.bank)
    }

    fn column_data_from_pt(
        &self,
        pt: &LabPoint,
        world_x: i32,
        world_z: i32,
        seed: u32,
    ) -> (f32, BiomeType, bool, ClimateSample) {
        let sea_f = self.sea_level as f32;
        let raw_height = if let Some(h) = pt.override_height {
            h
        } else {
            let mut h = self.blended_terrestrial_height(pt, world_x, world_z, seed);
            if pt.biome == BiomeType::GeothermalBasin && pt.interior_t > 0.14 {
                let sp = super::generator::sample_geothermal_spring(world_x, world_z, seed);
                let wl_f = sea_f + 3.4 + sp.terrace_offset * pt.interior_t;
                let shelf_h = h.max(wl_f + 0.5);
                let target = if sp.norm_dist < 1.0 {
                    wl_f - sp.pool_depth * (1.0 - sp.norm_dist * sp.norm_dist * 0.72)
                } else if sp.norm_dist < 1.28 {
                    let t = smoothstep(1.0, 1.28, sp.norm_dist);
                    (wl_f + 0.55) * (1.0 - t) + shelf_h * t
                } else {
                    shelf_h
                };
                h = h + (target - h) * smoothstep(0.14, 0.35, pt.interior_t);
            } else if pt.biome == BiomeType::MistyWoods && pt.interior_t > 0.20 {
                if let Some(tp) =
                    super::generator::sample_misty_tar_pool(world_x, world_z, self.sea_level, seed)
                {
                    let wl_f = tp.water_level as f32;
                    let blend = smoothstep(0.20, 0.40, pt.interior_t);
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
            } else if pt.biome == BiomeType::VolcanicWastes && pt.interior_t > 0.20 {
                if let Some(cal) = super::generator::sample_volcanic_caldera(
                    world_x,
                    world_z,
                    self.sea_level,
                    seed,
                ) {
                    let target =
                        super::generator::apply_volcanic_caldera_height(h, self.sea_level, cal);
                    h = h + (target - h) * smoothstep(0.20, 0.45, pt.interior_t);
                }
            } else if pt.interior_t > 0.34
                && let Some((is_brook, cx, cz, norm, depth)) =
                    sample_lab_inland_feature_geom(pt.biome, world_x, world_z, seed)
            {
                let blend = smoothstep(0.34, 0.52, pt.interior_t);
                if is_brook {
                    let broad = fractal_noise_2d(
                        world_x as f32,
                        world_z as f32,
                        0.0018,
                        2,
                        0.5,
                        seed ^ 0xB800_2222,
                    );
                    let wl_f = (self.sea_level as f32 + 3.5 + ((broad * 0.5 + 0.5) * 4.5).floor())
                        .max(sea_f + 2.0);
                    let target = if norm < 1.0 {
                        wl_f - depth * (1.0 - norm * norm * 0.65)
                    } else {
                        let t = smoothstep(1.0, 2.2, norm);
                        (wl_f + 0.75) * (1.0 - t) + h * t
                    };
                    h = h + (target - h) * blend;
                } else {
                    let cp = self.classify(cx, cz);
                    if cp.override_height.is_none() && cp.biome == pt.biome && cp.interior_t > 0.30
                    {
                        let ch = self.blended_terrestrial_height(&cp, cx, cz, seed);
                        let wl_f = (ch - 0.8).floor().max(sea_f + 2.0);
                        let target = if norm < 1.0 {
                            wl_f - depth * (1.0 - norm * norm * 0.72)
                        } else {
                            let t = smoothstep(1.0, 1.55, norm);
                            (wl_f + 0.75) * (1.0 - t) + h * t
                        };
                        h = h + (target - h) * blend;
                    }
                }
            }
            h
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
    fn laboratory_map_contains_all_26_biomes() {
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

        for b in BiomeType::ALL {
            assert!(
                seen.contains(&b),
                "Biome {b:?} is missing from LaboratoryWorldMap!"
            );
        }
        assert_eq!(seen.len(), BiomeType::ALL.len());
    }
}
