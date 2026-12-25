use crate::world::Voxel;

/// Visual behavior class for screen & portrait liquid effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluidVisualCategory {
    /// Clean, fast-dripping clear liquids (Water, Spring Water).
    ThinClear,
    /// Opaque, smooth, creamy liquid (Milk).
    Creamy,
    /// Thick, sticky, slow-dripping liquids (Blood, Acid, Sludge, Tar, Ooze).
    Viscous,
    /// Glowing molten hazards producing heat shimmer and embers (Lava, Core Magma, Molten).
    Molten,
}

/// Complete camera/HUD visual profile for a fluid voxel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FluidVisualProfile {
    pub category: FluidVisualCategory,
    /// Linear-ish sRGB color tint used for edge vignette, drips, splashes, and portrait light.
    pub tint: [f32; 3],
    /// Maximum peripheral screen coating opacity while submerged `[0.0..1.0]`.
    pub coat_alpha: f32,
    /// Downward screen drip speed (normalized viewport height per second).
    pub drip_speed: f32,
    /// Duration (seconds) that drips keep sliding down the camera after exiting.
    pub wet_duration: f32,
    /// Splash particle count triggered on immersion entry.
    pub splash_count: u8,
    /// Whether diving emits a water-ripple refraction pulse.
    pub triggers_ripple: bool,
}

/// Maps every liquid voxel (plus waterlogged `WaterOccupied`) to a distinct visual profile.
pub fn fluid_visual_profile(fluid: Voxel, biome_water_rgba: [f32; 4]) -> FluidVisualProfile {
    match fluid {
        Voxel::LiquidWater | Voxel::WaterOccupied => FluidVisualProfile {
            category: FluidVisualCategory::ThinClear,
            tint: [
                biome_water_rgba[0].clamp(0.10, 0.90),
                biome_water_rgba[1].clamp(0.20, 0.95),
                biome_water_rgba[2].clamp(0.35, 1.00),
            ],
            coat_alpha: 0.24,
            drip_speed: 0.34,
            wet_duration: 3.0,
            splash_count: 10,
            triggers_ripple: true,
        },
        Voxel::LiquidSpringWater => FluidVisualProfile {
            category: FluidVisualCategory::ThinClear,
            tint: [0.29, 0.76, 0.84],
            coat_alpha: 0.20,
            drip_speed: 0.36,
            wet_duration: 2.8,
            splash_count: 8,
            triggers_ripple: true,
        },
        Voxel::LiquidMilk => FluidVisualProfile {
            category: FluidVisualCategory::Creamy,
            tint: [0.94, 0.92, 0.87],
            coat_alpha: 0.44,
            drip_speed: 0.22,
            wet_duration: 3.6,
            splash_count: 7,
            triggers_ripple: true,
        },
        Voxel::LiquidBlood => FluidVisualProfile {
            category: FluidVisualCategory::Viscous,
            tint: [0.58, 0.06, 0.04],
            coat_alpha: 0.48,
            drip_speed: 0.14,
            wet_duration: 4.5,
            splash_count: 8,
            triggers_ripple: false,
        },
        Voxel::LiquidAcid => FluidVisualProfile {
            category: FluidVisualCategory::Viscous,
            tint: [0.24, 0.86, 0.10],
            coat_alpha: 0.40,
            drip_speed: 0.19,
            wet_duration: 3.8,
            splash_count: 7,
            triggers_ripple: false,
        },
        Voxel::LiquidSludge => FluidVisualProfile {
            category: FluidVisualCategory::Viscous,
            tint: [0.28, 0.20, 0.12],
            coat_alpha: 0.56,
            drip_speed: 0.11,
            wet_duration: 5.0,
            splash_count: 7,
            triggers_ripple: false,
        },
        Voxel::LiquidTar => FluidVisualProfile {
            category: FluidVisualCategory::Viscous,
            tint: [0.08, 0.08, 0.14],
            coat_alpha: 0.66,
            drip_speed: 0.08,
            wet_duration: 5.6,
            splash_count: 6,
            triggers_ripple: false,
        },
        Voxel::LiquidOoze => FluidVisualProfile {
            category: FluidVisualCategory::Viscous,
            tint: [0.34, 0.44, 0.12],
            coat_alpha: 0.46,
            drip_speed: 0.13,
            wet_duration: 4.4,
            splash_count: 8,
            triggers_ripple: false,
        },
        Voxel::LiquidLava => FluidVisualProfile {
            category: FluidVisualCategory::Molten,
            tint: [0.96, 0.44, 0.14],
            coat_alpha: 0.56,
            drip_speed: 0.12,
            wet_duration: 2.6,
            splash_count: 8,
            triggers_ripple: false,
        },
        Voxel::LiquidCoreMagma => FluidVisualProfile {
            category: FluidVisualCategory::Molten,
            tint: [0.98, 0.30, 0.08],
            coat_alpha: 0.62,
            drip_speed: 0.10,
            wet_duration: 2.8,
            splash_count: 9,
            triggers_ripple: false,
        },
        Voxel::LiquidMolten => FluidVisualProfile {
            category: FluidVisualCategory::Molten,
            tint: [0.78, 0.34, 0.12],
            coat_alpha: 0.58,
            drip_speed: 0.11,
            wet_duration: 2.8,
            splash_count: 8,
            triggers_ripple: false,
        },
        _ => FluidVisualProfile {
            category: FluidVisualCategory::ThinClear,
            tint: [0.35, 0.65, 0.92],
            coat_alpha: 0.24,
            drip_speed: 0.34,
            wet_duration: 3.0,
            splash_count: 8,
            triggers_ripple: true,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_liquids_have_distinct_profiles() {
        let biome = [0.32, 0.62, 0.88, 1.0];
        let thin = fluid_visual_profile(Voxel::LiquidWater, biome);
        assert_eq!(thin.category, FluidVisualCategory::ThinClear);
        assert!(thin.triggers_ripple);

        let spring = fluid_visual_profile(Voxel::LiquidSpringWater, biome);
        assert_eq!(spring.category, FluidVisualCategory::ThinClear);

        let milk = fluid_visual_profile(Voxel::LiquidMilk, biome);
        assert_eq!(milk.category, FluidVisualCategory::Creamy);
        assert!(milk.tint[0] > 0.9 && milk.tint[1] > 0.9 && milk.tint[2] > 0.8);

        for v in [
            Voxel::LiquidBlood,
            Voxel::LiquidAcid,
            Voxel::LiquidSludge,
            Voxel::LiquidTar,
            Voxel::LiquidOoze,
        ] {
            let p = fluid_visual_profile(v, biome);
            assert_eq!(p.category, FluidVisualCategory::Viscous);
            assert!(!p.triggers_ripple);
            assert!(p.wet_duration >= 3.5);
        }

        let ooze = fluid_visual_profile(Voxel::LiquidOoze, biome);
        assert_eq!(ooze.category, FluidVisualCategory::Viscous);
        assert!(
            ooze.tint[1] > ooze.tint[0] && ooze.tint[1] > ooze.tint[2],
            "ooze should be mossy green, got {:?}",
            ooze.tint
        );

        for v in [
            Voxel::LiquidLava,
            Voxel::LiquidCoreMagma,
            Voxel::LiquidMolten,
        ] {
            let p = fluid_visual_profile(v, biome);
            assert_eq!(p.category, FluidVisualCategory::Molten);
            assert!(p.tint[0] > 0.70);
        }
    }
}
