use super::*;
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
                    is_acid: (h >> 28).is_multiple_of(5),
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
    let micro_p = crate::core::noise::gradient_noise_2d(wx * 0.085, wz * 0.085, seed ^ 0x5A4F_2202);
    macro_p * 2.6 + micro_p * 0.80 - 0.05
}

/// Evaluates isolated, Mud-rimmed `LiquidSludge` bog pools situated strictly on swamp islands
/// (`sample_swamp_basin_offset >= 1.15` at pool center) so sludge never shares a seam with water.
pub fn sample_swamp_sludge_pool(world_x: i32, world_z: i32, seed: u32) -> f32 {
    const CELL: i32 = 38;
    let wx = world_x as f32;
    let wz = world_z as f32;
    let warp_x =
        crate::core::noise::gradient_noise_2d(wx * 0.06, wz * 0.06, seed.wrapping_add(0x510D_1111))
            * 2.2;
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
            lerp(
                lava_f + 0.75,
                raw_height.max(lava_f + 0.75),
                t * t * (3.0 - 2.0 * t),
            )
        }
    } else {
        raw_height
    }
}
