pub mod setup;
pub mod simulation;

pub use setup::setup_world_particles;
pub(crate) use setup::smooth_in_out_alpha;
use setup::{spawn_bubble_at, spawn_steam_at};
pub use simulation::update_world_particles;

use bevy::prelude::*;

use crate::world::Voxel;

pub(super) const MAX_WORLD_PARTICLES: usize = 1280;
pub(super) const ATLAS_W: usize = 128;
pub(super) const ATLAS_H: usize = 256;
pub(super) const ATLAS_CELL: usize = 16;

pub(super) const SPRITE_BUBBLE_START: usize = 0;
pub(super) const SPRITE_BUBBLE_POP_START: usize = 3;
pub(super) const SPRITE_DUST_START: usize = 6;
pub(super) const SPRITE_FIREFLY_START: usize = 12;
pub(super) const SPRITE_POLLEN_START: usize = 15;
pub(super) const SPRITE_SMOKE_START: usize = 18;
pub(super) const SPRITE_SPLASH_START: usize = 24;
pub(super) const SPRITE_DUST_CLOUD_START: usize = 27;
pub(super) const SPRITE_SMOKE_SMALL_START: usize = 33;
pub(super) const SPRITE_STEAM_START: usize = 39;
pub(super) const SPRITE_RAIN_DROP_START: usize = 42;
pub(super) const SPRITE_EMBER_START: usize = 45;
pub(super) const SPRITE_UW_DUST_START: usize = 48;
pub(super) const SPRITE_BUTTERFLY_START: usize = 51; // 3 variants x 3 flap frames = 9 cells (51..60)
pub(super) const SPRITE_BONEMEAL_START: usize = 60; // 4 Bone Meal sparkle/leaf cells (60..64)
pub(super) const SPRITE_COTTON_START: usize = 64; // 3 Cottongrass drifting wisp cells (64..67)
pub(super) const TOTAL_WORLD_SPRITES: usize = 67;

pub(super) const WORLD_PARTICLE_FILES: [&str; 51] = [
    // 0..3: Bubble (colored, 8x8)
    "assets/textures/particles/water_bubble.png",
    "assets/textures/particles/water_bubble1.png",
    "assets/textures/particles/water_bubble2.png",
    // 3..6: Bubble pop animation (colored, 16x16)
    "assets/textures/particles/water_bubble_pop.png",
    "assets/textures/particles/water_bubble_pop1.png",
    "assets/textures/particles/water_bubble_pop2.png",
    // 6..12: Footstep & landing dust gust animation (grayscale, 8x8)
    "assets/textures/particles/dust_gust.png",
    "assets/textures/particles/dust_gust1.png",
    "assets/textures/particles/dust_gust2.png",
    "assets/textures/particles/dust_gust3.png",
    "assets/textures/particles/dust_gust4.png",
    "assets/textures/particles/dust_gust5.png",
    // 12..15: Firefly glow (blinking emissive tint, 8x8)
    "assets/textures/particles/ambience_firefly.png",
    "assets/textures/particles/ambience_firefly1.png",
    "assets/textures/particles/ambience_firefly2.png",
    // 15..18: Ambient pollen specks (colored, 8x8)
    "assets/textures/particles/ambience_pollen.png",
    "assets/textures/particles/ambience_pollen1.png",
    "assets/textures/particles/ambience_pollen2.png",
    // 18..24: Campfire large smoke puffs (grayscale, 16x16)
    "assets/textures/particles/smoke_large.png",
    "assets/textures/particles/smoke_large1.png",
    "assets/textures/particles/smoke_large2.png",
    "assets/textures/particles/smoke_large3.png",
    "assets/textures/particles/smoke_large4.png",
    "assets/textures/particles/smoke_large5.png",
    // 24..27: Water entry & wading splash droplets (colored, 8x8)
    "assets/textures/particles/water_splash.png",
    "assets/textures/particles/water_splash1.png",
    "assets/textures/particles/water_splash2.png",
    // 27..33: Footstep & landing dust cloud animation (grayscale, 16x16)
    "assets/textures/particles/dust_cloud.png",
    "assets/textures/particles/dust_cloud1.png",
    "assets/textures/particles/dust_cloud2.png",
    "assets/textures/particles/dust_cloud3.png",
    "assets/textures/particles/dust_cloud4.png",
    "assets/textures/particles/dust_cloud5.png",
    // 33..39: Campfire small smoke wisps (grayscale, 8x8)
    "assets/textures/particles/smoke_small.png",
    "assets/textures/particles/smoke_small1.png",
    "assets/textures/particles/smoke_small2.png",
    "assets/textures/particles/smoke_small3.png",
    "assets/textures/particles/smoke_small4.png",
    "assets/textures/particles/smoke_small5.png",
    // 39..42: Underwater hydrothermal / magma steam wisps (8x8)
    "assets/textures/particles/smoke_steam.png",
    "assets/textures/particles/smoke_steam1.png",
    "assets/textures/particles/smoke_steam2.png",
    // 42..45: Rain drop ground splashes (colored, 8x8)
    "assets/textures/particles/rain_drop.png",
    "assets/textures/particles/rain_drop1.png",
    "assets/textures/particles/rain_drop2.png",
    // 45..48: Glowing campfire & lava embers (8x8)
    "assets/textures/particles/ambience_ember.png",
    "assets/textures/particles/ambience_ember1.png",
    "assets/textures/particles/ambience_ember2.png",
    // 48..51: Underwater plankton / silt dust motes (8x8)
    "assets/textures/particles/underwater_dust.png",
    "assets/textures/particles/underwater_dust1.png",
    "assets/textures/particles/underwater_dust2.png",
];

pub(super) const BUTTERFLY_STRIP_FILES: [&str; 3] = [
    "assets/textures/particles/ambience_butterfly.png",
    "assets/textures/particles/ambience_butterfly1.png",
    "assets/textures/particles/ambience_butterfly2.png",
];

pub(super) const BONEMEAL_PARTICLE_FILES: [&str; 4] = [
    "assets/textures/particles/bonemeal_sparkle0.png",
    "assets/textures/particles/bonemeal_sparkle1.png",
    "assets/textures/particles/bonemeal_sparkle2.png",
    "assets/textures/particles/bonemeal_sparkle3.png",
];

pub(super) const COTTON_PARTICLE_FILES: [&str; 3] = [
    "assets/textures/particles/ambience_cotton.png",
    "assets/textures/particles/ambience_cotton1.png",
    "assets/textures/particles/ambience_cotton2.png",
];

/// Palette style for Bone Meal fertilization particle bursts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoneMealParticleStyle {
    Flora,
    BigGrowth,
    Aquatic,
}

/// Event-like burst requests pushed by gameplay/audio systems and drained each frame.
#[derive(Clone, Copy, Debug)]
pub enum WorldParticleBurst {
    FootstepDust {
        position: Vec3,
        count: u8,
        color: [f32; 3],
        spread: f32,
    },
    Splash {
        position: Vec3,
        intensity: f32,
        water_tint: [f32; 3],
    },
    Splash3D {
        position: Vec3,
        width: f32,
        speed: f32,
        fluid: Voxel,
        water_tint: [f32; 3],
    },
    BoneMeal {
        position: Vec3,
        radius: f32,
        style: BoneMealParticleStyle,
    },
}

/// Queue of one-shot world particle bursts emitted by player footsteps, landings, and water splashes.
#[derive(Resource, Default)]
pub struct WorldParticleBurstQueue {
    pub bursts: Vec<WorldParticleBurst>,
}

impl WorldParticleBurstQueue {
    #[inline]
    pub fn push_dust(&mut self, position: Vec3, count: u8, color: [f32; 3], spread: f32) {
        self.bursts.push(WorldParticleBurst::FootstepDust {
            position,
            count,
            color,
            spread,
        });
    }

    #[inline]
    pub fn push_splash(&mut self, position: Vec3, intensity: f32, water_tint: [f32; 3]) {
        self.bursts.push(WorldParticleBurst::Splash {
            position,
            intensity,
            water_tint,
        });
    }

    #[inline]
    pub fn push_splash_3d(
        &mut self,
        position: Vec3,
        width: f32,
        speed: f32,
        fluid: Voxel,
        water_tint: [f32; 3],
    ) {
        self.bursts.push(WorldParticleBurst::Splash3D {
            position,
            width,
            speed,
            fluid,
            water_tint,
        });
    }

    #[inline]
    pub fn push_bone_meal(&mut self, position: Vec3, radius: f32, style: BoneMealParticleStyle) {
        self.bursts.push(WorldParticleBurst::BoneMeal {
            position,
            radius,
            style,
        });
    }
}

pub fn observe_footstep_vfx(
    trigger: On<crate::audio::FootstepVfxEvent>,
    mut bursts: ResMut<WorldParticleBurstQueue>,
) {
    match *trigger.event() {
        crate::audio::FootstepVfxEvent::Dust {
            position,
            count,
            color,
            spread,
        } => bursts.push_dust(position, count, color, spread),
        crate::audio::FootstepVfxEvent::Splash {
            position,
            intensity,
            water_tint,
        } => bursts.push_splash(position, intensity, water_tint),
        crate::audio::FootstepVfxEvent::Splash3D {
            position,
            width,
            speed,
            fluid,
            water_tint,
        } => bursts.push_splash_3d(position, width, speed, fluid, water_tint),
    }
}

#[derive(Component)]
pub struct WorldParticleBatchMesh;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum WorldParticleKind {
    Bubble,
    BubblePop,
    FootstepDust,
    Firefly,
    Pollen,
    CampfireSmoke,
    WaterSplash,
    RainDrop,
    Butterfly,
    Ember,
    UnderwaterDust,
    BoneMeal,
    Cotton,
}

#[derive(Clone, Copy)]
pub(super) struct WorldParticle {
    pub(super) kind: WorldParticleKind,
    pub(super) position: Vec3,
    pub(super) velocity: Vec3,
    pub(super) size: f32,
    pub(super) grow_rate: f32,
    pub(super) rotation: f32,
    pub(super) spin: f32,
    pub(super) color: [f32; 3],
    pub(super) base_alpha: f32,
    pub(super) phase: f32,
    pub(super) freq: f32,
    pub(super) base_sprite_idx: usize,
    pub(super) age: f32,
    pub(super) max_age: f32,
    pub(super) alive: bool,
}

impl Default for WorldParticle {
    fn default() -> Self {
        Self {
            kind: WorldParticleKind::CampfireSmoke,
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            size: 0.4,
            grow_rate: 0.0,
            rotation: 0.0,
            spin: 0.0,
            color: [1.0, 1.0, 1.0],
            base_alpha: 1.0,
            phase: 0.0,
            freq: 1.0,
            base_sprite_idx: 0,
            age: 0.0,
            max_age: 1.0,
            alive: false,
        }
    }
}

#[derive(Resource)]
pub struct WorldParticlePool {
    pub(super) particles: Vec<WorldParticle>,
    pub(super) cursor: usize,
    pub(super) uv_rects: [[f32; 4]; TOTAL_WORLD_SPRITES],
    pub(super) mesh_handle: Handle<Mesh>,
    pub(super) last_cam_pos: Vec3,
    pub(super) has_last_cam: bool,
    pub(super) rng: u64,
}

impl WorldParticlePool {
    #[inline]
    pub(super) fn next_u32(&mut self) -> u32 {
        crate::core::FastRng::step_u32(&mut self.rng)
    }

    #[inline]
    pub(super) fn next_f32(&mut self) -> f32 {
        crate::core::FastRng::step_f32(&mut self.rng)
    }

    #[inline]
    pub(super) fn spawn(&mut self, p: WorldParticle) {
        let slot = self.cursor;
        self.cursor = (self.cursor + 1) % MAX_WORLD_PARTICLES;
        self.particles[slot] = p;
    }

    pub fn clear(&mut self) {
        for p in self.particles.iter_mut() {
            p.alive = false;
        }
        self.cursor = 0;
        self.has_last_cam = false;
    }
}
