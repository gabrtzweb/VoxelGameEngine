use super::smooth_in_out_alpha;
use super::*;
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::fluid_splashes::{WaterSplash3DPool, fluid_splash_palette};
use crate::{
    environment::{
        DayPhase, EnvironmentState,
        weather::{WeatherManager, WindState},
    },
    generation::BiomeType,
    player::{PlayerCamera, PlayerEnvironmentStatus},
    simulation::VoxelLightRegistry,
    world::{Voxel, storage::VoxelWorld},
};

/// Emits, simulates, and renders all batched world particles (bubbles, footstep dust,
/// blinking fireflies, pollen, water splashes, and campfire smoke) in a single draw call.
#[allow(clippy::too_many_arguments)]
pub fn update_world_particles(
    time: Res<Time>,
    voxel_world: Res<VoxelWorld>,
    wind: Option<Res<WindState>>,
    weather: Option<Res<WeatherManager>>,
    env_state: Option<Res<EnvironmentState>>,
    env_status: Option<Res<PlayerEnvironmentStatus>>,
    light_registry: Option<Res<VoxelLightRegistry>>,
    generator: Option<Res<crate::generation::TerrainGenerator>>,
    mut burst_queue: ResMut<WorldParticleBurstQueue>,
    mut pool: Option<ResMut<WorldParticlePool>>,
    mut splash_3d_pool: Option<ResMut<WaterSplash3DPool>>,
    mut meshes: ResMut<Assets<Mesh>>,
    camera_query: Query<
        &Transform,
        (
            With<Camera3d>,
            With<PlayerCamera>,
            Without<WorldParticleBatchMesh>,
        ),
    >,
    mut batch_query: Query<(&mut Transform, &mut Visibility), With<WorldParticleBatchMesh>>,
    mut fire_cache: Local<(f32, Vec<(IVec3, Voxel)>)>,
    mut cotton_cache: Local<(f32, Vec<IVec3>)>,
) {
    let Some(ref mut pool) = pool else {
        burst_queue.bursts.clear();
        return;
    };
    let Ok(cam_transform) = camera_query.single() else {
        burst_queue.bursts.clear();
        return;
    };
    let Ok((mut batch_tf, mut batch_vis)) = batch_query.single_mut() else {
        burst_queue.bursts.clear();
        return;
    };

    let dt = time.delta_secs().min(0.1);
    if dt <= 0.0 {
        return;
    }

    let cam_pos = cam_transform.translation;
    batch_tf.translation = cam_pos;
    if pool.has_last_cam && (cam_pos - pool.last_cam_pos).length_squared() > 4096.0 {
        pool.clear();
    }
    pool.last_cam_pos = cam_pos;
    pool.has_last_cam = true;

    let wind_vec = wind.as_ref().map_or(Vec3::ZERO, |w| w.current_wind);
    let time_of_day = env_state.as_ref().map_or(0.5, |e| e.time_of_day);
    let day_phase = DayPhase::from_time(time_of_day);
    let day_light = {
        let sun = ((time_of_day - 0.25) * TAU).sin().clamp(-1.0, 1.0);
        0.28 + 0.72 * ((sun + 0.25) / 1.25).clamp(0.0, 1.0)
    };

    let status = env_status.as_deref().copied().unwrap_or_default();
    let is_stormy = weather.as_ref().is_some_and(|w| {
        w.rain_intensity > 0.25 || w.snow_intensity > 0.20 || w.dust_intensity > 0.20
    });

    // -------------------------------------------------------------
    // 1. Drain Footstep Dust & Water Entry / Item Splash Bursts
    // -------------------------------------------------------------
    for burst in burst_queue.bursts.drain(..) {
        match burst {
            WorldParticleBurst::FootstepDust {
                position,
                count,
                color,
                spread,
            } => {
                let is_landing = count >= 5 || spread >= 0.28;
                let cloud_prob = if is_landing { 0.75 } else { 0.45 };
                for _ in 0..count {
                    let use_cloud = pool.next_f32() < cloud_prob;
                    let jx = (pool.next_f32() - 0.5) * spread * 2.0;
                    let jz = (pool.next_f32() - 0.5) * spread * 2.0;
                    let jy = 0.05 + pool.next_f32() * 0.08;
                    let vx = jx * 1.4 + (pool.next_f32() - 0.5) * 0.45 + wind_vec.x * 0.08;
                    let vz = jz * 1.4 + (pool.next_f32() - 0.5) * 0.45 + wind_vec.z * 0.08;
                    let vy = if use_cloud {
                        0.28 + pool.next_f32() * 0.42
                    } else {
                        0.35 + pool.next_f32() * 0.55
                    };
                    let max_age = if use_cloud {
                        0.55 + pool.next_f32() * 0.28
                    } else {
                        0.45 + pool.next_f32() * 0.22
                    };
                    let size = if use_cloud {
                        0.56 + pool.next_f32() * 0.26
                    } else {
                        0.42 + pool.next_f32() * 0.20
                    };
                    let rot = pool.next_f32() * TAU;
                    let spin = (pool.next_f32() - 0.5) * 2.5;
                    let shade = 0.90 + pool.next_f32() * 0.16;

                    pool.spawn(WorldParticle {
                        kind: WorldParticleKind::FootstepDust,
                        position: position + Vec3::new(jx, jy, jz),
                        velocity: Vec3::new(vx, vy, vz),
                        size,
                        grow_rate: if use_cloud { 0.48 } else { 0.35 },
                        rotation: rot,
                        spin,
                        color: [color[0] * shade, color[1] * shade, color[2] * shade],
                        base_alpha: if use_cloud { 0.74 } else { 0.78 },
                        phase: 0.0,
                        freq: 0.0,
                        base_sprite_idx: if use_cloud {
                            SPRITE_DUST_CLOUD_START
                        } else {
                            SPRITE_DUST_START
                        },
                        age: 0.0,
                        max_age,
                        alive: true,
                    });
                }
            }
            WorldParticleBurst::Splash {
                position,
                intensity,
                water_tint,
            } => {
                let clamped = intensity.clamp(0.35, 1.8);
                let count = ((6.0 + clamped * 5.0).round() as usize).clamp(4, 18);
                for _ in 0..count {
                    let angle = pool.next_f32() * TAU;
                    let radial = (0.7 + pool.next_f32() * 1.5) * clamped.sqrt();
                    let vy = (1.6 + pool.next_f32() * 2.3) * clamped.clamp(0.55, 1.35);
                    let ox = angle.cos() * (0.08 + pool.next_f32() * 0.22);
                    let oz = angle.sin() * (0.08 + pool.next_f32() * 0.22);
                    let variant = SPRITE_SPLASH_START + (pool.next_u32() as usize % 3);
                    let size = 0.38 + pool.next_f32() * 0.20;
                    let max_age = 0.45 + pool.next_f32() * 0.40;
                    let tint = [
                        water_tint[0] * 0.45 + 0.55,
                        water_tint[1] * 0.45 + 0.55,
                        water_tint[2] * 0.35 + 0.65,
                    ];

                    let rot = pool.next_f32() * TAU;
                    let spin = (pool.next_f32() - 0.5) * 4.0;
                    let particle = WorldParticle {
                        kind: WorldParticleKind::WaterSplash,
                        position: position + Vec3::new(ox, 0.05, oz),
                        velocity: Vec3::new(angle.cos() * radial, vy, angle.sin() * radial),
                        size,
                        grow_rate: 0.0,
                        rotation: rot,
                        spin,
                        color: tint,
                        base_alpha: 0.92,
                        phase: 0.0,
                        freq: 0.0,
                        base_sprite_idx: variant,
                        age: 0.0,
                        max_age,
                        alive: true,
                    };
                    pool.spawn(particle);
                }
            }
            WorldParticleBurst::Splash3D {
                position,
                width,
                speed,
                fluid,
                water_tint,
            } => {
                let clamped_speed = speed.clamp(0.15, 2.2);
                let energy = clamped_speed.powf(1.25);
                let clamped_width = width.clamp(0.30, 1.80);
                let wave_w = (clamped_width * (0.72 + energy * 0.42)).clamp(0.28, 2.1);
                let height = (0.14 + energy * 0.52 + clamped_width * 0.16).clamp(0.20, 1.65);
                let max_age = (0.48 + energy * 0.24).clamp(0.48, 0.96);
                let (curtain_tint, foam_tint, ring_tint, ring_alpha, is_emissive) =
                    fluid_splash_palette(fluid, water_tint);

                // Spawn 3D procedural splash crown + surface ring scaled physically by impact velocity
                if let Some(ref mut sp) = splash_3d_pool {
                    sp.spawn_wave(
                        position,
                        wave_w,
                        height,
                        curtain_tint,
                        foam_tint,
                        ring_tint,
                        ring_alpha,
                        is_emissive,
                        0.0,
                        max_age,
                    );
                    // Only genuinely hard impacts trigger a secondary central rebound plume
                    if clamped_speed > 0.95 {
                        sp.spawn_wave(
                            position,
                            wave_w * 0.58,
                            height * 1.28,
                            curtain_tint,
                            foam_tint,
                            ring_tint,
                            ring_alpha,
                            is_emissive,
                            0.26,
                            max_age * 0.92,
                        );
                    }
                }

                // Crisp pixel droplets arcing upward from the splash rim, scaled by impact energy
                let droplet_count = ((3.0 + energy * 10.0).round() as usize).clamp(3, 24);
                let droplet_col = [
                    foam_tint[0].min(1.0),
                    foam_tint[1].min(1.0),
                    foam_tint[2].min(1.0),
                ];
                for _ in 0..droplet_count {
                    let angle = pool.next_f32() * TAU;
                    let rim = clamped_width * (0.25 + pool.next_f32() * 0.35);
                    let radial = (0.55 + pool.next_f32() * 1.35) * (0.65 + clamped_speed * 0.45);
                    let vy = (2.2 + pool.next_f32() * 2.8) * (0.60 + clamped_speed * 0.55);
                    let variant = SPRITE_SPLASH_START + (pool.next_u32() as usize % 3);
                    let size = 0.14 + pool.next_f32() * 0.10;
                    let max_age = 0.45 + pool.next_f32() * 0.45;
                    let rot = pool.next_f32() * TAU;
                    let spin = (pool.next_f32() - 0.5) * 4.0;
                    let particle = WorldParticle {
                        kind: WorldParticleKind::WaterSplash,
                        position: position + Vec3::new(angle.cos() * rim, 0.12, angle.sin() * rim),
                        velocity: Vec3::new(angle.cos() * radial, vy, angle.sin() * radial),
                        size,
                        grow_rate: 0.0,
                        rotation: rot,
                        spin,
                        color: droplet_col,
                        base_alpha: 0.92,
                        phase: 0.0,
                        freq: 0.0,
                        base_sprite_idx: variant,
                        age: 0.0,
                        max_age,
                        alive: true,
                    };
                    pool.spawn(particle);
                }

                // Underwater air bubbles bursting beneath the water surface on plunge (clear water only)
                if fluid.is_water() {
                    let bubble_count =
                        ((10.0 + clamped_speed * 10.0).round() as usize).clamp(8, 24);
                    for _ in 0..bubble_count {
                        let angle = pool.next_f32() * TAU;
                        let rad = clamped_width * (0.10 + pool.next_f32() * 0.55);
                        let plunge_depth = 0.25 + pool.next_f32() * (0.65 + clamped_speed * 0.55);
                        let spawn_pos = Vec3::new(
                            position.x + angle.cos() * rad,
                            position.y - plunge_depth,
                            position.z + angle.sin() * rad,
                        );
                        if voxel_world
                            .get_voxel(spawn_pos.floor().as_ivec3())
                            .is_some_and(Voxel::is_water)
                        {
                            let b_variant = SPRITE_BUBBLE_START + (pool.next_u32() as usize % 3);
                            let b_size = 0.08 + pool.next_f32() * 0.07;
                            let b_max_age = 1.4 + pool.next_f32() * 1.4;
                            let b_phase = pool.next_f32() * TAU;
                            let b_freq = 2.6 + pool.next_f32() * 2.4;
                            let bubble = WorldParticle {
                                kind: WorldParticleKind::Bubble,
                                position: spawn_pos,
                                velocity: Vec3::new(
                                    angle.cos() * (0.25 + pool.next_f32() * 0.35),
                                    0.75 + pool.next_f32() * 0.85,
                                    angle.sin() * (0.25 + pool.next_f32() * 0.35),
                                ),
                                size: b_size,
                                grow_rate: 0.015,
                                rotation: 0.0,
                                spin: 0.0,
                                color: [0.85, 0.96, 1.0],
                                base_alpha: 0.90,
                                phase: b_phase,
                                freq: b_freq,
                                base_sprite_idx: b_variant,
                                age: 0.0,
                                max_age: b_max_age,
                                alive: true,
                            };
                            pool.spawn(bubble);
                        }
                    }
                }
            }
            WorldParticleBurst::BoneMeal {
                position,
                radius,
                style,
            } => {
                let count = match style {
                    BoneMealParticleStyle::BigGrowth => 28usize,
                    BoneMealParticleStyle::Flora | BoneMealParticleStyle::Aquatic => 18usize,
                };
                for i in 0..count {
                    let angle = pool.next_f32() * TAU;
                    let r_frac = 0.20 + pool.next_f32().sqrt() * radius;
                    let v_spread = match style {
                        BoneMealParticleStyle::BigGrowth => (pool.next_f32() - 0.15) * 1.4,
                        _ => (pool.next_f32() - 0.30) * 0.75,
                    };
                    let ox = angle.cos() * r_frac;
                    let oz = angle.sin() * r_frac;
                    let oy = v_spread;

                    let vx = angle.cos() * (0.28 + pool.next_f32() * 0.55)
                        + (pool.next_f32() - 0.5) * 0.25;
                    let vz = angle.sin() * (0.28 + pool.next_f32() * 0.55)
                        + (pool.next_f32() - 0.5) * 0.25;
                    let vy = match style {
                        BoneMealParticleStyle::BigGrowth => 0.75 + pool.next_f32() * 0.95,
                        BoneMealParticleStyle::Aquatic => 0.38 + pool.next_f32() * 0.55,
                        BoneMealParticleStyle::Flora => 0.48 + pool.next_f32() * 0.70,
                    };

                    // Crisp pixel sparkles (cells 0..3) and occasional tiny leaf/petal mote (cell 3)
                    let sprite = SPRITE_BONEMEAL_START
                        + if i % 5 == 0 {
                            3
                        } else {
                            pool.next_u32() as usize % 3
                        };

                    let color = match style {
                        BoneMealParticleStyle::Aquatic => match pool.next_u32() % 4 {
                            0 => [0.36, 0.98, 0.78], // aqua mint
                            1 => [0.58, 1.00, 0.70], // seafoam green
                            2 => [0.46, 0.90, 1.00], // crystal cyan
                            _ => [0.92, 1.00, 0.88], // warm pearl glint
                        },
                        BoneMealParticleStyle::BigGrowth => match pool.next_u32() % 4 {
                            0 => [0.42, 0.98, 0.40], // lush emerald
                            1 => [0.76, 1.00, 0.44], // bright spring lime
                            2 => [1.00, 0.93, 0.54], // sunlit pollen gold
                            _ => [0.64, 1.00, 0.68], // soft mint
                        },
                        BoneMealParticleStyle::Flora => match pool.next_u32() % 4 {
                            0 => [0.48, 0.96, 0.42], // vibrant emerald
                            1 => [0.72, 1.00, 0.48], // spring lime
                            2 => [0.98, 0.95, 0.60], // cream-gold sparkle
                            _ => [0.56, 0.98, 0.64], // fresh mint
                        },
                    };

                    let size = 0.11 + pool.next_f32() * 0.08;
                    let max_age = 0.55 + pool.next_f32() * 0.55;
                    let rot = if sprite == SPRITE_BONEMEAL_START + 3 {
                        pool.next_f32() * TAU
                    } else {
                        0.0
                    };
                    let spin = if sprite == SPRITE_BONEMEAL_START + 3 {
                        (pool.next_f32() - 0.5) * 3.0
                    } else {
                        0.0
                    };

                    let phase = pool.next_f32() * TAU;
                    let freq = 8.5 + pool.next_f32() * 6.0;
                    pool.spawn(WorldParticle {
                        kind: WorldParticleKind::BoneMeal,
                        position: position + Vec3::new(ox, oy, oz),
                        velocity: Vec3::new(vx, vy, vz),
                        size,
                        grow_rate: -0.025,
                        rotation: rot,
                        spin,
                        color,
                        base_alpha: 0.96,
                        phase,
                        freq,
                        base_sprite_idx: sprite,
                        age: 0.0,
                        max_age,
                        alive: true,
                    });
                }
            }
        }
    }

    // -------------------------------------------------------------
    // 2. Active Block Emitters via VoxelLightRegistry:
    //    - Lit Campfires -> Rising Smoke (NEVER torches)
    //    - Submerged GeothermalVents & Magma -> Rising Bubbles
    // -------------------------------------------------------------
    if let Some(ref registry) = light_registry {
        let max_dist_sq = 48.0 * 48.0;
        for (&pos, state) in &registry.entries {
            let center = pos.as_vec3() + Vec3::splat(0.5);
            if (center - cam_pos).length_squared() > max_dist_sq {
                continue;
            }

            if state.voxel == Voxel::Campfire {
                let spawn_prob = (4.2 * dt).min(1.0);
                if pool.next_f32() < spawn_prob {
                    let use_small = pool.next_f32() < 0.45;
                    let ox = (pool.next_f32() - 0.5) * 0.34;
                    let oz = (pool.next_f32() - 0.5) * 0.34;
                    // Also spawn rising glowing embers alongside campfire smoke
                    if pool.next_f32() < 0.55 {
                        let ev = SPRITE_EMBER_START + (pool.next_u32() as usize % 3);
                        let e_size = 0.08 + pool.next_f32() * 0.06;
                        let e_age = 1.4 + pool.next_f32() * 1.4;
                        let e_phase = pool.next_f32() * TAU;
                        let e_freq = 2.0 + pool.next_f32() * 2.0;
                        let ember = WorldParticle {
                            kind: WorldParticleKind::Ember,
                            position: center + Vec3::new(ox, 0.22, oz),
                            velocity: Vec3::new(
                                (pool.next_f32() - 0.5) * 0.35,
                                0.85 + pool.next_f32() * 0.75,
                                (pool.next_f32() - 0.5) * 0.35,
                            ),
                            size: e_size,
                            grow_rate: -0.025,
                            rotation: 0.0,
                            spin: 0.0,
                            color: [1.75, 0.85, 0.22],
                            base_alpha: 1.0,
                            phase: e_phase,
                            freq: e_freq,
                            base_sprite_idx: ev,
                            age: 0.0,
                            max_age: e_age,
                            alive: true,
                        };
                        pool.spawn(ember);
                    }
                    let vx = wind_vec.x * 0.14 + (pool.next_f32() - 0.5) * 0.14;
                    let vz = wind_vec.z * 0.14 + (pool.next_f32() - 0.5) * 0.14;
                    let vy = if use_small {
                        0.92 + pool.next_f32() * 0.40
                    } else {
                        0.78 + pool.next_f32() * 0.36
                    };
                    let size = if use_small {
                        0.32 + pool.next_f32() * 0.16
                    } else {
                        0.52 + pool.next_f32() * 0.22
                    };
                    let max_age = if use_small {
                        3.4 + pool.next_f32() * 1.6
                    } else {
                        5.8 + pool.next_f32() * 2.6
                    };
                    let shade = 0.88 + pool.next_f32() * 0.12;
                    let variant_offset = pool.next_u32() as usize % 2;
                    let group_start = if use_small {
                        SPRITE_SMOKE_SMALL_START
                    } else {
                        SPRITE_SMOKE_START
                    };

                    let rot = pool.next_f32() * TAU;
                    let spin = (pool.next_f32() - 0.5) * 0.45;
                    let phase = pool.next_f32() * TAU;
                    let freq = 1.2 + pool.next_f32() * 0.6;
                    let particle = WorldParticle {
                        kind: WorldParticleKind::CampfireSmoke,
                        position: Vec3::new(
                            pos.x as f32 + 0.5 + ox,
                            pos.y as f32 + 0.72,
                            pos.z as f32 + 0.5 + oz,
                        ),
                        velocity: Vec3::new(vx, vy, vz),
                        size,
                        grow_rate: if use_small { 0.10 } else { 0.14 },
                        rotation: rot,
                        spin,
                        color: [0.76 * shade, 0.74 * shade, 0.72 * shade],
                        base_alpha: if use_small { 0.66 } else { 0.72 },
                        phase,
                        freq,
                        base_sprite_idx: group_start + variant_offset,
                        age: 0.0,
                        max_age,
                        alive: true,
                    };
                    pool.spawn(particle);
                }
            } else if matches!(state.voxel, Voxel::GeothermalVent | Voxel::Magma)
                && voxel_world
                    .get_voxel(pos + IVec3::Y)
                    .is_some_and(Voxel::is_water)
            {
                let rate = if state.voxel == Voxel::GeothermalVent {
                    5.5
                } else {
                    2.8
                };
                if pool.next_f32() < (rate * dt).min(1.0) {
                    let speed_mult = if state.voxel == Voxel::GeothermalVent {
                        1.15
                    } else {
                        0.95
                    };
                    spawn_bubble_at(pool, pos, speed_mult);
                    if pool.next_f32() < 0.42 {
                        spawn_steam_at(pool, pos);
                    }
                }
            }
        }
    }

    // Extra lightweight underwater probes so dense hydrothermal/magma clusters beyond
    // per-chunk point-light cap also emit rising bubbles.
    if status.is_camera_in_water || cam_pos.y <= 24.0 {
        for _ in 0..16 {
            let ox = ((pool.next_f32() - 0.5) * 34.0).round() as i32;
            let oz = ((pool.next_f32() - 0.5) * 34.0).round() as i32;
            let oy = (-14.0 + pool.next_f32() * 20.0).round() as i32;
            let pos = IVec3::new(
                cam_pos.x.floor() as i32 + ox,
                cam_pos.y.floor() as i32 + oy,
                cam_pos.z.floor() as i32 + oz,
            );
            if let Some(v) = voxel_world.get_voxel(pos)
                && matches!(v, Voxel::GeothermalVent | Voxel::Magma)
                && voxel_world
                    .get_voxel(pos + IVec3::Y)
                    .is_some_and(Voxel::is_water)
                && pool.next_f32() < 0.45
            {
                spawn_bubble_at(pool, pos, 1.0);
                if pool.next_f32() < 0.35 {
                    spawn_steam_at(pool, pos);
                }
            }
        }
    }

    let is_block_lab = generator.as_deref().is_some_and(|g| g.block_lab_mode);

    // -------------------------------------------------------------
    // 3. Blinking Fireflies (Evening & Night in Forest / Swamp Biomes)
    // -------------------------------------------------------------
    let is_firefly_time = matches!(day_phase, DayPhase::Evening | DayPhase::Night);
    if !is_block_lab
        && is_firefly_time
        && !status.is_underground
        && !status.is_camera_in_water
        && !is_stormy
    {
        let firefly_rate = match status.current_biome {
            BiomeType::WillowMarsh | BiomeType::MangroveSwamp | BiomeType::Mudflats => 7.5,
            BiomeType::VerdantWoods
            | BiomeType::AutumnForest
            | BiomeType::MistyWoods
            | BiomeType::Grasslands
            | BiomeType::FlowerMeadow
            | BiomeType::SakuraGrove
            | BiomeType::Rainforest
            | BiomeType::BambooGrove
            | BiomeType::Taiga => 4.0,
            _ => 0.0,
        };

        if firefly_rate > 0.0 && pool.next_f32() < (firefly_rate * dt).min(1.0) {
            let wx = (cam_pos.x + (pool.next_f32() - 0.5) * 44.0).floor() as i32;
            let wz = (cam_pos.z + (pool.next_f32() - 0.5) * 44.0).floor() as i32;
            let scan_top = (cam_pos.y + 8.0).floor() as i32;
            let scan_bot = (cam_pos.y - 10.0).floor() as i32;

            for y in (scan_bot..=scan_top).rev() {
                let ground_pos = IVec3::new(wx, y, wz);
                if let Some(v) = voxel_world.get_voxel(ground_pos)
                    && v.is_collidable()
                    && !v.is_leaves()
                    && voxel_world.get_voxel(ground_pos + IVec3::Y) == Some(Voxel::Air)
                {
                    let spawn_pos = Vec3::new(
                        wx as f32 + 0.5 + (pool.next_f32() - 0.5) * 0.6,
                        y as f32 + 1.3 + pool.next_f32() * 2.5,
                        wz as f32 + 0.5 + (pool.next_f32() - 0.5) * 0.6,
                    );
                    let variant = SPRITE_FIREFLY_START + (pool.next_u32() as usize % 3);
                    let warm_mix = pool.next_f32();
                    let tint = [
                        0.82 + 0.18 * warm_mix,
                        0.98 - 0.08 * warm_mix,
                        0.28 + 0.08 * (1.0 - warm_mix),
                    ];
                    let vel = Vec3::new(
                        (pool.next_f32() - 0.5) * 0.35,
                        (pool.next_f32() - 0.5) * 0.14,
                        (pool.next_f32() - 0.5) * 0.35,
                    );
                    let size = 0.38 + pool.next_f32() * 0.14;
                    let phase = pool.next_f32() * TAU;
                    let freq = 1.4 + pool.next_f32() * 1.4;
                    let max_age = 8.0 + pool.next_f32() * 6.0;
                    let particle = WorldParticle {
                        kind: WorldParticleKind::Firefly,
                        position: spawn_pos,
                        velocity: vel,
                        size,
                        grow_rate: 0.0,
                        rotation: 0.0,
                        spin: 0.0,
                        color: tint,
                        base_alpha: 1.0,
                        phase,
                        freq,
                        base_sprite_idx: variant,
                        age: 0.0,
                        max_age,
                        alive: true,
                    };
                    pool.spawn(particle);
                    break;
                }
            }
        }
    }

    // -------------------------------------------------------------
    // 4. Daytime Ambient Pollen (Morning & Noon in Floral / Lush Biomes)
    // -------------------------------------------------------------
    let is_pollen_time = matches!(day_phase, DayPhase::Morning | DayPhase::Noon);
    if !is_block_lab
        && is_pollen_time
        && !status.is_underground
        && !status.is_camera_in_water
        && !is_stormy
    {
        let pollen_rate = match status.current_biome {
            BiomeType::FlowerMeadow | BiomeType::Grasslands | BiomeType::SakuraGrove => 9.0,
            BiomeType::VerdantWoods
            | BiomeType::AutumnForest
            | BiomeType::MistyWoods
            | BiomeType::Rainforest
            | BiomeType::BambooGrove
            | BiomeType::MangroveSwamp
            | BiomeType::WillowMarsh => 4.8,
            _ => 0.0,
        };

        if pollen_rate > 0.0 && pool.next_f32() < (pollen_rate * dt).min(1.0) {
            let wx = (cam_pos.x + (pool.next_f32() - 0.5) * 38.0).floor() as i32;
            let wz = (cam_pos.z + (pool.next_f32() - 0.5) * 38.0).floor() as i32;
            let wy = (cam_pos.y - 1.5 + pool.next_f32() * 6.5).floor() as i32;
            let spawn_voxel = IVec3::new(wx, wy, wz);

            if voxel_world.get_voxel(spawn_voxel) == Some(Voxel::Air) {
                let has_ground_below = (1..=8).any(|dy| {
                    voxel_world
                        .get_voxel(spawn_voxel - IVec3::Y * dy)
                        .is_some_and(Voxel::is_collidable)
                });
                if has_ground_below {
                    let variant = SPRITE_POLLEN_START + (pool.next_u32() as usize % 3);
                    let pos = Vec3::new(
                        wx as f32 + pool.next_f32(),
                        wy as f32 + pool.next_f32(),
                        wz as f32 + pool.next_f32(),
                    );
                    let vel = Vec3::new(
                        wind_vec.x * 0.24 + (pool.next_f32() - 0.5) * 0.22,
                        (pool.next_f32() - 0.45) * 0.14,
                        wind_vec.z * 0.24 + (pool.next_f32() - 0.5) * 0.22,
                    );
                    let size = 0.34 + pool.next_f32() * 0.14;
                    let phase = pool.next_f32() * TAU;
                    let freq = 1.5 + pool.next_f32() * 1.2;
                    let max_age = 6.0 + pool.next_f32() * 4.0;
                    let particle = WorldParticle {
                        kind: WorldParticleKind::Pollen,
                        position: pos,
                        velocity: vel,
                        size,
                        grow_rate: 0.0,
                        rotation: 0.0,
                        spin: 0.0,
                        color: [1.0, 0.98, 0.85],
                        base_alpha: 0.82,
                        phase,
                        freq,
                        base_sprite_idx: variant,
                        age: 0.0,
                        max_age,
                        alive: true,
                    };
                    pool.spawn(particle);
                }
            }
        }
    }

    // -------------------------------------------------------------
    // 5. Daytime Butterflies (Floral Meadows, Sakura, Lavender & Lush Forests)
    // -------------------------------------------------------------
    if !is_block_lab
        && is_pollen_time
        && !status.is_underground
        && !status.is_camera_in_water
        && !is_stormy
    {
        let butterfly_rate = match status.current_biome {
            BiomeType::FlowerMeadow | BiomeType::SakuraGrove | BiomeType::Grasslands => 1.65,
            BiomeType::VerdantWoods
            | BiomeType::AutumnForest
            | BiomeType::BambooGrove
            | BiomeType::Rainforest
            | BiomeType::SandyBeach
            | BiomeType::WillowMarsh => 0.75,
            _ => 0.0,
        };

        if butterfly_rate > 0.0 && pool.next_f32() < (butterfly_rate * dt).min(1.0) {
            let wx = (cam_pos.x + (pool.next_f32() - 0.5) * 30.0).floor() as i32;
            let wz = (cam_pos.z + (pool.next_f32() - 0.5) * 30.0).floor() as i32;
            let base_y = cam_pos.y.floor() as i32;
            for wy in (base_y - 4..=base_y + 5).rev() {
                let here = IVec3::new(wx, wy, wz);
                let below = IVec3::new(wx, wy - 1, wz);
                if voxel_world.get_voxel(here) == Some(Voxel::Air)
                    && voxel_world
                        .get_voxel(below)
                        .is_some_and(Voxel::is_collidable)
                {
                    let variant = SPRITE_BUTTERFLY_START + (pool.next_u32() as usize % 3) * 3;
                    let spawn_pos = Vec3::new(
                        wx as f32 + pool.next_f32(),
                        wy as f32 + 0.65 + pool.next_f32() * 1.4,
                        wz as f32 + pool.next_f32(),
                    );
                    let heading = pool.next_f32() * TAU;
                    let spd = 0.45 + pool.next_f32() * 0.45;
                    let vel = Vec3::new(
                        heading.cos() * spd,
                        (pool.next_f32() - 0.5) * 0.25,
                        heading.sin() * spd,
                    );
                    let size = 0.23 + pool.next_f32() * 0.07;
                    let phase = pool.next_f32() * TAU;
                    let freq = 2.6 + pool.next_f32() * 1.6;
                    let max_age = 10.0 + pool.next_f32() * 6.0;
                    pool.spawn(WorldParticle {
                        kind: WorldParticleKind::Butterfly,
                        position: spawn_pos,
                        velocity: vel,
                        size,
                        grow_rate: 0.0,
                        rotation: 0.0,
                        spin: 0.0,
                        color: [1.0, 1.0, 1.0],
                        base_alpha: 1.0,
                        phase,
                        freq,
                        base_sprite_idx: variant,
                        age: 0.0,
                        max_age,
                        alive: true,
                    });
                    break;
                }
            }
        }
    }

    // -------------------------------------------------------------
    // 6. Rain Drop Ground Splashes (on sky-exposed blocks during Rain/Storm)
    // -------------------------------------------------------------
    let rain_intensity = weather.as_ref().map_or(0.0, |w| w.rain_intensity);
    if rain_intensity > 0.12 && !status.is_underground && !status.is_camera_in_water {
        let attempts = ((rain_intensity * 95.0 * dt).round() as usize).clamp(1, 14);
        let base_y = cam_pos.y.floor() as i32;
        for _ in 0..attempts {
            let wx = (cam_pos.x + (pool.next_f32() - 0.5) * 24.0).floor() as i32;
            let wz = (cam_pos.z + (pool.next_f32() - 0.5) * 24.0).floor() as i32;
            for wy in (base_y - 6..=base_y + 8).rev() {
                let here = IVec3::new(wx, wy, wz);
                let below = IVec3::new(wx, wy - 1, wz);
                if voxel_world.get_voxel(here) == Some(Voxel::Air)
                    && let Some(ground) = voxel_world.get_voxel(below)
                    && (ground.is_collidable() || ground.is_fluid())
                {
                    // Quick sky-exposure check so rain splashes don't spawn under roofs/trees
                    let sheltered = (1..=12).any(|dy| {
                        voxel_world
                            .get_voxel(here + IVec3::Y * dy)
                            .is_some_and(Voxel::is_collidable)
                    });
                    if !sheltered {
                        let variant = SPRITE_RAIN_DROP_START + (pool.next_u32() as usize % 3);
                        let surface_y_offset = if ground.is_fluid() { -0.08 } else { 0.04 };
                        let spawn_pos = Vec3::new(
                            wx as f32 + pool.next_f32(),
                            wy as f32 + surface_y_offset,
                            wz as f32 + pool.next_f32(),
                        );
                        let vx = (pool.next_f32() - 0.5) * 0.45;
                        let vz = (pool.next_f32() - 0.5) * 0.45;
                        let vy = 0.55 + pool.next_f32() * 0.55;
                        let size = 0.16 + pool.next_f32() * 0.09;
                        let max_age = 0.22 + pool.next_f32() * 0.14;
                        pool.spawn(WorldParticle {
                            kind: WorldParticleKind::RainDrop,
                            position: spawn_pos,
                            velocity: Vec3::new(vx, vy, vz),
                            size,
                            grow_rate: 0.22,
                            rotation: 0.0,
                            spin: 0.0,
                            color: [0.85, 0.93, 1.0],
                            base_alpha: 0.85,
                            phase: 0.0,
                            freq: 0.0,
                            base_sprite_idx: variant,
                            age: 0.0,
                            max_age,
                            alive: true,
                        });
                    }
                    break;
                }
            }
        }
    }

    // -------------------------------------------------------------
    // 7. Underwater Plankton / Dust Motes (when submerged in water)
    // -------------------------------------------------------------
    if status.is_camera_in_water {
        let uw_attempts = ((65.0 * dt).round() as usize).clamp(2, 10);
        for _ in 0..uw_attempts {
            let offset = Vec3::new(
                (pool.next_f32() - 0.5) * 16.0,
                (pool.next_f32() - 0.5) * 10.0,
                (pool.next_f32() - 0.5) * 16.0,
            );
            let spawn_pos = cam_pos + offset;
            if voxel_world
                .get_voxel(spawn_pos.floor().as_ivec3())
                .is_some_and(Voxel::is_water)
            {
                let variant = SPRITE_UW_DUST_START + (pool.next_u32() as usize % 3);
                let size = 0.060 + pool.next_f32() * 0.055;
                let max_age = 3.5 + pool.next_f32() * 3.0;
                let phase = pool.next_f32() * TAU;
                let freq = 0.7 + pool.next_f32() * 0.8;
                let particle = WorldParticle {
                    kind: WorldParticleKind::UnderwaterDust,
                    position: spawn_pos,
                    velocity: Vec3::new(
                        (pool.next_f32() - 0.5) * 0.14,
                        (pool.next_f32() - 0.45) * 0.10,
                        (pool.next_f32() - 0.5) * 0.14,
                    ),
                    size,
                    grow_rate: 0.0,
                    rotation: 0.0,
                    spin: 0.0,
                    color: [0.70, 0.94, 1.0],
                    base_alpha: 0.60,
                    phase,
                    freq,
                    base_sprite_idx: variant,
                    age: 0.0,
                    max_age,
                    alive: true,
                };
                pool.spawn(particle);
            }
        }
    }

    // -------------------------------------------------------------
    // 8. Rising Embers above exposed Lava / CoreMagma / Molten
    // -------------------------------------------------------------
    if !status.is_camera_in_water {
        let base_y = cam_pos.y.floor() as i32;
        for _ in 0..26 {
            let wx = (cam_pos.x + (pool.next_f32() - 0.5) * 28.0).floor() as i32;
            let wz = (cam_pos.z + (pool.next_f32() - 0.5) * 28.0).floor() as i32;
            let wy = base_y + (pool.next_u32() % 15) as i32 - 7;
            let check = IVec3::new(wx, wy, wz);
            if matches!(
                voxel_world.get_voxel(check),
                Some(Voxel::LiquidLava | Voxel::LiquidCoreMagma | Voxel::LiquidMolten)
            ) && voxel_world.get_voxel(check + IVec3::Y) == Some(Voxel::Air)
            {
                let variant = SPRITE_EMBER_START + (pool.next_u32() as usize % 3);
                let size = 0.09 + pool.next_f32() * 0.07;
                let max_age = 1.6 + pool.next_f32() * 1.8;
                let phase = pool.next_f32() * TAU;
                let freq = 1.8 + pool.next_f32() * 2.0;
                let ox = 0.15 + pool.next_f32() * 0.70;
                let oz = 0.15 + pool.next_f32() * 0.70;
                let ember = WorldParticle {
                    kind: WorldParticleKind::Ember,
                    position: Vec3::new(wx as f32 + ox, wy as f32 + 0.95, wz as f32 + oz),
                    velocity: Vec3::new(
                        (pool.next_f32() - 0.5) * 0.35,
                        0.80 + pool.next_f32() * 0.90,
                        (pool.next_f32() - 0.5) * 0.35,
                    ),
                    size,
                    grow_rate: -0.02,
                    rotation: 0.0,
                    spin: 0.0,
                    color: [2.0, 0.88, 0.22],
                    base_alpha: 1.0,
                    phase,
                    freq,
                    base_sprite_idx: variant,
                    age: 0.0,
                    max_age,
                    alive: true,
                };
                pool.spawn(ember);
            }
        }
    }

    // -------------------------------------------------------------
    // 8b. Colored Rising Embers above Elemental Fire Blocks
    // (Scanned directly from VoxelWorld because fires aren't in VoxelLightRegistry.entries)
    // -------------------------------------------------------------
    if !status.is_camera_in_water {
        fire_cache.0 -= dt;
        if fire_cache.0 <= 0.0 {
            fire_cache.0 = 0.45;
            fire_cache.1.clear();
            let base = cam_pos.floor().as_ivec3();
            'fire_scan: for dy in -4..=6 {
                for dz in -12..=12 {
                    for dx in -12..=12 {
                        let p = base + IVec3::new(dx, dy, dz);
                        if let Some(v) = voxel_world.get_voxel(p)
                            && matches!(
                                v,
                                Voxel::ElementFire
                                    | Voxel::ElementBlueFire
                                    | Voxel::ElementGreenFire
                                    | Voxel::ElementPurpleFire
                            )
                        {
                            fire_cache.1.push((p, v));
                            if fire_cache.1.len() >= 64 {
                                break 'fire_scan;
                            }
                        }
                    }
                }
            }
        }

        for &(pos, cached_v) in &fire_cache.1 {
            if voxel_world.get_voxel(pos) != Some(cached_v) {
                continue;
            }
            let ember_color = match cached_v {
                Voxel::ElementFire => [1.80, 0.88, 0.22],
                Voxel::ElementBlueFire => [0.32, 1.05, 2.20],
                Voxel::ElementGreenFire => [0.32, 1.95, 0.50],
                Voxel::ElementPurpleFire => [1.60, 0.42, 2.20],
                _ => continue,
            };
            let spawn_prob = (6.0 * dt).min(1.0);
            if pool.next_f32() < spawn_prob {
                let center = pos.as_vec3() + Vec3::splat(0.5);
                let ev = SPRITE_EMBER_START + (pool.next_u32() as usize % 3);
                let ox = (pool.next_f32() - 0.5) * 0.58;
                let oy = (pool.next_f32() - 0.15) * 0.45;
                let oz = (pool.next_f32() - 0.5) * 0.58;
                let e_size = 0.08 + pool.next_f32() * 0.065;
                let e_age = 1.2 + pool.next_f32() * 1.4;
                let e_phase = pool.next_f32() * TAU;
                let e_freq = 2.0 + pool.next_f32() * 2.2;
                let e_vel = Vec3::new(
                    (pool.next_f32() - 0.5) * 0.38,
                    0.75 + pool.next_f32() * 0.85,
                    (pool.next_f32() - 0.5) * 0.38,
                );
                pool.spawn(WorldParticle {
                    kind: WorldParticleKind::Ember,
                    position: center + Vec3::new(ox, oy, oz),
                    velocity: e_vel,
                    size: e_size,
                    grow_rate: -0.025,
                    rotation: 0.0,
                    spin: 0.0,
                    color: ember_color,
                    base_alpha: 1.0,
                    phase: e_phase,
                    freq: e_freq,
                    base_sprite_idx: ev,
                    age: 0.0,
                    max_age: e_age,
                    alive: true,
                });
            }
        }
    }

    // -------------------------------------------------------------
    // 8c. Drifting Cotton Wisps from nearby Cottongrass Blocks
    // -------------------------------------------------------------
    if !status.is_camera_in_water {
        cotton_cache.0 -= dt;
        if cotton_cache.0 <= 0.0 {
            cotton_cache.0 = 0.65;
            cotton_cache.1.clear();
            let base = cam_pos.floor().as_ivec3();
            'cotton_scan: for dy in -4..=6 {
                for dz in -14..=14 {
                    for dx in -14..=14 {
                        let p = base + IVec3::new(dx, dy, dz);
                        if voxel_world.get_voxel(p) == Some(Voxel::VegeCottongrass) {
                            cotton_cache.1.push(p);
                            if cotton_cache.1.len() >= 64 {
                                break 'cotton_scan;
                            }
                        }
                    }
                }
            }
        }

        let spawn_prob = (0.75 * dt).min(1.0);
        for &pos in &cotton_cache.1 {
            if voxel_world.get_voxel(pos) != Some(Voxel::VegeCottongrass) {
                continue;
            }
            if pool.next_f32() < spawn_prob {
                let variant = SPRITE_COTTON_START + (pool.next_u32() as usize % 3);
                let ox = 0.18 + pool.next_f32() * 0.64;
                let oy = 0.70 + pool.next_f32() * 0.25;
                let oz = 0.18 + pool.next_f32() * 0.64;
                let vx = wind_vec.x * 0.20 + (pool.next_f32() - 0.5) * 0.16;
                let vz = wind_vec.z * 0.20 + (pool.next_f32() - 0.5) * 0.16;
                let vy = 0.12 + pool.next_f32() * 0.12;
                let size = 0.08 + pool.next_f32() * 0.05;
                let max_age = 5.5 + pool.next_f32() * 4.0;
                let rot = pool.next_f32() * TAU;
                let spin = (pool.next_f32() - 0.5) * 1.0;
                let phase = pool.next_f32() * TAU;
                let freq = 1.4 + pool.next_f32() * 1.1;
                pool.spawn(WorldParticle {
                    kind: WorldParticleKind::Cotton,
                    position: Vec3::new(pos.x as f32 + ox, pos.y as f32 + oy, pos.z as f32 + oz),
                    velocity: Vec3::new(vx, vy, vz),
                    size,
                    grow_rate: 0.0,
                    rotation: rot,
                    spin,
                    color: [0.98, 0.97, 0.94],
                    base_alpha: 0.92,
                    phase,
                    freq,
                    base_sprite_idx: variant,
                    age: 0.0,
                    max_age,
                    alive: true,
                });
            }
        }
    }

    // -------------------------------------------------------------
    // 9. Waterfall Mist, Spray Droplets & Plunge Bubbles
    // -------------------------------------------------------------
    if !status.is_camera_in_water && !is_block_lab {
        let base_y = cam_pos.y.floor() as i32;
        const CARDINALS: [IVec3; 4] = [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z];
        for _ in 0..96 {
            let wx = (cam_pos.x + (pool.next_f32() - 0.5) * 44.0).floor() as i32;
            let wz = (cam_pos.z + (pool.next_f32() - 0.5) * 44.0).floor() as i32;
            let wy = base_y + (pool.next_u32() % 21) as i32 - 8;
            let check = IVec3::new(wx, wy, wz);
            if !voxel_world.get_voxel(check).is_some_and(Voxel::is_water)
                || !voxel_world
                    .get_voxel(check + IVec3::Y)
                    .is_some_and(Voxel::is_water)
            {
                continue;
            }
            let mut air_dir = Vec3::ZERO;
            let mut air_count = 0u32;
            for dir in CARDINALS {
                if voxel_world.get_voxel(check + dir) == Some(Voxel::Air) {
                    air_dir += dir.as_vec3();
                    air_count += 1;
                }
            }
            if air_count == 0 {
                continue;
            }
            let air_dir = air_dir.normalize_or(Vec3::X);
            let lateral = Vec3::new(-air_dir.z, 0.0, air_dir.x);

            // Mid-column falling spray droplet drifting outward
            if pool.next_f32() < 0.42 {
                let mid_pos = Vec3::new(
                    wx as f32 + 0.5,
                    wy as f32 + pool.next_f32(),
                    wz as f32 + 0.5,
                ) + air_dir * 0.52
                    + lateral * ((pool.next_f32() - 0.5) * 0.65);
                let sprite = SPRITE_SPLASH_START + (pool.next_u32() as usize % 3);
                let size = 0.13 + pool.next_f32() * 0.08;
                let max_age = 0.34 + pool.next_f32() * 0.24;
                let spin = (pool.next_f32() - 0.5) * 5.0;
                let vel = air_dir * (0.50 + pool.next_f32() * 0.65)
                    + lateral * ((pool.next_f32() - 0.5) * 0.42)
                    + Vec3::Y * (0.28 + pool.next_f32() * 0.55);
                pool.spawn(WorldParticle {
                    kind: WorldParticleKind::WaterSplash,
                    position: mid_pos,
                    velocity: vel,
                    size,
                    grow_rate: 0.0,
                    rotation: 0.0,
                    spin,
                    color: [0.84, 0.96, 1.0],
                    base_alpha: 0.88,
                    phase: 0.0,
                    freq: 0.0,
                    base_sprite_idx: sprite,
                    age: 0.0,
                    max_age,
                    alive: true,
                });
            }

            // Walk down up to 10 blocks to find the waterfall impact base (solid floor or pool surface)
            let mut impact_y: Option<(i32, bool)> = None;
            for step in 0..=10 {
                let cy = wy - step;
                let cur = IVec3::new(wx, cy, wz);
                let below = IVec3::new(wx, cy - 1, wz);
                let Some(below_vox) = voxel_world.get_voxel(below) else {
                    break;
                };
                if below_vox.is_collidable() {
                    impact_y = Some((cy, false));
                    break;
                }
                if below_vox.is_water() {
                    let cur_has_air = CARDINALS
                        .iter()
                        .any(|&d| voxel_world.get_voxel(cur + d) == Some(Voxel::Air));
                    let below_water_neighbors = CARDINALS
                        .iter()
                        .filter(|&&d| {
                            voxel_world
                                .get_voxel(below + d)
                                .is_some_and(Voxel::is_water)
                        })
                        .count();
                    if cur_has_air && below_water_neighbors >= 2 {
                        impact_y = Some((cy, true));
                        break;
                    }
                }
            }

            if let Some((base_wy, hit_water_pool)) = impact_y {
                let impact_pos = Vec3::new(wx as f32 + 0.5, base_wy as f32 + 0.12, wz as f32 + 0.5)
                    + air_dir * 0.48
                    + lateral * ((pool.next_f32() - 0.5) * 0.55);

                // 1. Two Waterfall Mist Wisps (lively yet soft, never opaque smoke clouds)
                for _ in 0..2 {
                    let mist_sprite = SPRITE_STEAM_START + (pool.next_u32() as usize % 3);
                    let mist_size = 0.48 + pool.next_f32() * 0.37;
                    let mist_alpha = 0.34 + pool.next_f32() * 0.14;
                    let mist_age = 1.1 + pool.next_f32() * 0.70;
                    let mist_rot = pool.next_f32() * TAU;
                    let mist_spin = (pool.next_f32() - 0.5) * 0.60;
                    let mist_phase = pool.next_f32() * TAU;
                    let mist_offset = lateral * ((pool.next_f32() - 0.5) * 0.42);
                    let mist_vel = air_dir * (0.40 + pool.next_f32() * 0.65)
                        + lateral * ((pool.next_f32() - 0.5) * 0.45)
                        + Vec3::Y * (0.30 + pool.next_f32() * 0.32);
                    pool.spawn(WorldParticle {
                        kind: WorldParticleKind::CampfireSmoke,
                        position: impact_pos + mist_offset,
                        velocity: mist_vel,
                        size: mist_size,
                        grow_rate: 0.28,
                        rotation: mist_rot,
                        spin: mist_spin,
                        color: [0.88, 0.96, 1.0],
                        base_alpha: mist_alpha,
                        phase: mist_phase,
                        freq: 1.6,
                        base_sprite_idx: mist_sprite,
                        age: 0.0,
                        max_age: mist_age,
                        alive: true,
                    });
                }

                // 2. Crisp Bouncing Spray Droplets (3-5 droplets fanning out from impact)
                let drop_count = 3 + (pool.next_u32() % 3) as usize;
                for _ in 0..drop_count {
                    let drop_sprite = SPRITE_SPLASH_START + (pool.next_u32() as usize % 3);
                    let drop_size = 0.15 + pool.next_f32() * 0.10;
                    let drop_age = 0.38 + pool.next_f32() * 0.26;
                    let drop_spin = (pool.next_f32() - 0.5) * 7.0;
                    let drop_offset = lateral * ((pool.next_f32() - 0.5) * 0.38);
                    let drop_vel = air_dir * (0.70 + pool.next_f32() * 1.20)
                        + lateral * ((pool.next_f32() - 0.5) * 1.25)
                        + Vec3::Y * (1.60 + pool.next_f32() * 1.60);
                    pool.spawn(WorldParticle {
                        kind: WorldParticleKind::WaterSplash,
                        position: impact_pos + drop_offset + Vec3::Y * 0.06,
                        velocity: drop_vel,
                        size: drop_size,
                        grow_rate: 0.0,
                        rotation: 0.0,
                        spin: drop_spin,
                        color: [0.84, 0.96, 1.0],
                        base_alpha: 0.92,
                        phase: 0.0,
                        freq: 0.0,
                        base_sprite_idx: drop_sprite,
                        age: 0.0,
                        max_age: drop_age,
                        alive: true,
                    });
                }

                // 3. Plunge Pool Bubbles when hitting water (1-2 bubbles)
                if hit_water_pool && pool.next_f32() < 0.70 {
                    let bubble_count = 1 + (pool.next_u32() % 2) as usize;
                    for _ in 0..bubble_count {
                        let b_sprite = SPRITE_BUBBLE_START + (pool.next_u32() as usize % 3);
                        let b_size = 0.15 + pool.next_f32() * 0.09;
                        let b_age = 0.55 + pool.next_f32() * 0.45;
                        let b_phase = pool.next_f32() * TAU;
                        let b_freq = 4.0 + pool.next_f32() * 3.0;
                        let b_vy = 0.70 + pool.next_f32() * 0.45;
                        let b_offset = lateral * ((pool.next_f32() - 0.5) * 0.45)
                            + air_dir * ((pool.next_f32() - 0.5) * 0.25);
                        pool.spawn(WorldParticle {
                            kind: WorldParticleKind::Bubble,
                            position: impact_pos + b_offset - Vec3::Y * 0.35,
                            velocity: Vec3::new(0.0, b_vy, 0.0),
                            size: b_size,
                            grow_rate: 0.015,
                            rotation: 0.0,
                            spin: 0.0,
                            color: [0.88, 0.97, 1.0],
                            base_alpha: 0.90,
                            phase: b_phase,
                            freq: b_freq,
                            base_sprite_idx: b_sprite,
                            age: 0.0,
                            max_age: b_age,
                            alive: true,
                        });
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------
    // 5. Simulate All Active Particles & Build Single Batched Mesh
    // -------------------------------------------------------------
    let cam_right = *cam_transform.right();
    let cam_up = *cam_transform.up();
    let uv_rects = pool.uv_rects;

    let Some(mut mesh) = meshes.get_mut(&pool.mesh_handle) else {
        return;
    };
    let super::super::ParticleMeshBuffers {
        mut positions,
        mut normals,
        mut uvs,
        mut colors,
        mut indices,
    } = super::super::take_particle_mesh_buffers(&mut mesh);
    let mut cursor_v = 0u32;

    for p in pool.particles.iter_mut() {
        if !p.alive {
            continue;
        }

        p.age += dt;
        if p.age >= p.max_age {
            p.alive = false;
            continue;
        }

        match p.kind {
            WorldParticleKind::Bubble => {
                let wobble_x = (p.age * p.freq + p.phase).sin() * 0.22;
                let wobble_z = (p.age * p.freq * 0.87 + p.phase + 1.1).cos() * 0.22;
                let next_pos = p.position + Vec3::new(wobble_x, p.velocity.y, wobble_z) * dt;
                let check_iv = next_pos.floor().as_ivec3();
                if let Some(v) = voxel_world.get_voxel(check_iv)
                    && v.is_water()
                {
                    p.position = next_pos;
                } else {
                    // Convert to animated bubble pop right at the water surface
                    p.kind = WorldParticleKind::BubblePop;
                    p.position = Vec3::new(next_pos.x, check_iv.y as f32 - 0.06, next_pos.z);
                    p.velocity = Vec3::ZERO;
                    p.size = 0.40;
                    p.age = 0.0;
                    p.max_age = 0.24;
                    p.base_sprite_idx = SPRITE_BUBBLE_POP_START;
                }
            }
            WorldParticleKind::BubblePop => {
                // Stationary surface pop animation (3 frames)
            }
            WorldParticleKind::FootstepDust => {
                p.velocity.x *= (1.0 - 4.0 * dt).max(0.0);
                p.velocity.z *= (1.0 - 4.0 * dt).max(0.0);
                p.velocity.y -= 0.45 * dt;
                p.position += p.velocity * dt;
                p.size += p.grow_rate * dt;
                p.rotation += p.spin * dt;
            }
            WorldParticleKind::Firefly => {
                let wander_x = (p.age * 0.7 + p.phase).sin() * 0.42;
                let wander_y = (p.age * 1.1 + p.phase * 1.7).cos() * 0.16;
                let wander_z = (p.age * 0.63 + p.phase * 2.3).cos() * 0.42;
                let next_pos = p.position
                    + (p.velocity + Vec3::new(wander_x, wander_y, wander_z) + wind_vec * 0.08) * dt;
                let iv = next_pos.floor().as_ivec3();
                if voxel_world
                    .get_voxel(iv)
                    .is_some_and(|v| v.is_collidable() || v.is_water())
                {
                    p.velocity = -p.velocity;
                } else {
                    p.position = next_pos;
                }
            }
            WorldParticleKind::Pollen => {
                let drift_x = (p.age * p.freq + p.phase).sin() * 0.18;
                let drift_y = (p.age * p.freq * 0.8 + p.phase).cos() * 0.10;
                let drift_z = (p.age * p.freq * 0.9 + p.phase + 1.4).sin() * 0.18;
                p.position += (p.velocity + Vec3::new(drift_x, drift_y, drift_z)) * dt;
            }
            WorldParticleKind::CampfireSmoke => {
                let sway_x = (p.age * p.freq + p.phase).sin() * 0.16;
                let sway_z = (p.age * p.freq * 0.85 + p.phase + 1.2).cos() * 0.16;
                let next_pos = p.position
                    + Vec3::new(
                        p.velocity.x + wind_vec.x * 0.16 + sway_x,
                        p.velocity.y,
                        p.velocity.z + wind_vec.z * 0.16 + sway_z,
                    ) * dt;
                if voxel_world
                    .get_voxel(next_pos.floor().as_ivec3())
                    .is_some_and(Voxel::is_solid_opaque)
                {
                    p.alive = false;
                    continue;
                }
                p.position = next_pos;
                p.size += p.grow_rate * dt;
                p.rotation += p.spin * dt;
            }
            WorldParticleKind::WaterSplash => {
                p.velocity.y -= 11.5 * dt;
                p.position += p.velocity * dt;
                p.rotation += p.spin * dt;
            }
            WorldParticleKind::RainDrop => {
                p.velocity.y -= 6.8 * dt;
                p.position += p.velocity * dt;
                p.size += p.grow_rate * dt;
            }
            WorldParticleKind::Ember => {
                let swirl_x = (p.age * p.freq + p.phase).sin() * 0.32;
                let swirl_z = (p.age * p.freq * 0.9 + p.phase + 1.5).cos() * 0.32;
                p.position += Vec3::new(
                    p.velocity.x + swirl_x + wind_vec.x * 0.18,
                    p.velocity.y,
                    p.velocity.z + swirl_z + wind_vec.z * 0.18,
                ) * dt;
                p.size = (p.size + p.grow_rate * dt).max(0.03);
            }
            WorldParticleKind::UnderwaterDust => {
                let drift_x = (p.age * p.freq + p.phase).sin() * 0.12;
                let drift_y = (p.age * p.freq * 0.7 + p.phase).cos() * 0.08;
                let drift_z = (p.age * p.freq * 0.85 + p.phase + 1.1).cos() * 0.12;
                let next_pos =
                    p.position + (p.velocity + Vec3::new(drift_x, drift_y, drift_z)) * dt;
                if !voxel_world
                    .get_voxel(next_pos.floor().as_ivec3())
                    .is_some_and(Voxel::is_water)
                {
                    p.alive = false;
                    continue;
                }
                p.position = next_pos;
            }
            WorldParticleKind::Butterfly => {
                // Organic fluttering wander with gentle vertical bobbing
                let turn = (p.age * p.freq * 0.45 + p.phase).sin() * 1.4 * dt;
                let (s, c) = turn.sin_cos();
                let vx = p.velocity.x * c - p.velocity.z * s;
                let vz = p.velocity.x * s + p.velocity.z * c;
                p.velocity.x = vx;
                p.velocity.z = vz;
                let bob_y = (p.age * p.freq + p.phase).sin() * 0.55;
                let next_pos = p.position + Vec3::new(p.velocity.x, bob_y, p.velocity.z) * dt;
                let vox = IVec3::new(
                    next_pos.x.floor() as i32,
                    next_pos.y.floor() as i32,
                    next_pos.z.floor() as i32,
                );
                if voxel_world.get_voxel(vox).is_some_and(Voxel::is_collidable) {
                    p.velocity.x = -p.velocity.x;
                    p.velocity.z = -p.velocity.z;
                    p.position.y += 0.35 * dt;
                } else {
                    p.position = next_pos;
                }
            }
            WorldParticleKind::BoneMeal => {
                // Smooth outward decelerating shimmer with gentle spiral upward float
                p.velocity.x *= (1.0 - 2.8 * dt).max(0.0);
                p.velocity.z *= (1.0 - 2.8 * dt).max(0.0);
                p.velocity.y *= (1.0 - 1.2 * dt).max(0.0);
                let flutter_x = (p.age * 4.5 + p.phase).sin() * 0.14;
                let flutter_z = (p.age * 4.2 + p.phase + 1.3).cos() * 0.14;
                p.position += Vec3::new(
                    p.velocity.x + flutter_x,
                    p.velocity.y,
                    p.velocity.z + flutter_z,
                ) * dt;
                p.size = (p.size + p.grow_rate * dt).max(0.04);
                p.rotation += p.spin * dt;
            }
            WorldParticleKind::Cotton => {
                // Drifting cotton seed: gentle breeze carry, buoyant lift
                // transitioning to soft descent, and sinusoidal sway.
                p.velocity.y = p.velocity.y * (1.0 - 0.55 * dt).max(0.0) - 0.08 * 0.55 * dt;
                let sway_x = (p.age * p.freq + p.phase).sin() * 0.16;
                let sway_y = (p.age * p.freq * 0.75 + p.phase).cos() * 0.09;
                let sway_z = (p.age * p.freq * 0.88 + p.phase + 1.3).cos() * 0.16;
                let next_pos = p.position
                    + Vec3::new(
                        p.velocity.x + wind_vec.x * 0.10 + sway_x,
                        p.velocity.y + sway_y,
                        p.velocity.z + wind_vec.z * 0.10 + sway_z,
                    ) * dt;
                if voxel_world
                    .get_voxel(next_pos.floor().as_ivec3())
                    .is_some_and(|v| v.is_collidable() || v.is_water())
                {
                    p.alive = false;
                    continue;
                }
                p.position = next_pos;
                p.rotation += p.spin * dt;
            }
        }

        let progress = (p.age / p.max_age).clamp(0.0, 1.0);
        let sprite_idx = match p.kind {
            WorldParticleKind::BubblePop => {
                SPRITE_BUBBLE_POP_START + ((progress * 3.0).floor() as usize).min(2)
            }
            WorldParticleKind::FootstepDust => {
                p.base_sprite_idx + ((progress * 6.0).floor() as usize).min(5)
            }
            WorldParticleKind::Butterfly => {
                let flap_frame = ((p.age * 7.5 + p.phase) as usize) % 3;
                p.base_sprite_idx + flap_frame
            }
            WorldParticleKind::CampfireSmoke => {
                if p.base_sprite_idx >= SPRITE_STEAM_START {
                    p.base_sprite_idx
                } else {
                    let group_start = if p.base_sprite_idx >= SPRITE_SMOKE_SMALL_START {
                        SPRITE_SMOKE_SMALL_START
                    } else {
                        SPRITE_SMOKE_START
                    };
                    let local =
                        (p.base_sprite_idx - group_start) + ((progress * 4.0).floor() as usize);
                    group_start + local.min(5)
                }
            }
            _ => p.base_sprite_idx,
        };

        let (rgb, alpha) = match p.kind {
            WorldParticleKind::Bubble => {
                let light = (0.35 + 0.65 * day_light).min(1.0);
                let a = p.base_alpha * smooth_in_out_alpha(p.age, p.max_age, 0.12, 0.4);
                (
                    [p.color[0] * light, p.color[1] * light, p.color[2] * light],
                    a,
                )
            }
            WorldParticleKind::BubblePop => {
                let light = (0.35 + 0.65 * day_light).min(1.0);
                let a = 1.0 - progress * 0.35;
                (
                    [p.color[0] * light, p.color[1] * light, p.color[2] * light],
                    a,
                )
            }
            WorldParticleKind::FootstepDust => {
                let t = 1.0 - progress;
                let a = p.base_alpha * (t * t * (3.0 - 2.0 * t));
                (
                    [
                        p.color[0] * day_light,
                        p.color[1] * day_light,
                        p.color[2] * day_light,
                    ],
                    a,
                )
            }
            WorldParticleKind::Firefly => {
                // Pulsing emissive blink glow — never dimmed by night `day_light`!
                let blink = (0.5 + 0.5 * (p.age * p.freq + p.phase).sin()).powf(2.2);
                let glow = 0.25 + 1.35 * blink;
                let fade = smooth_in_out_alpha(p.age, p.max_age, 0.9, 1.4);
                let a = fade * (0.20 + 0.80 * blink);
                ([p.color[0] * glow, p.color[1] * glow, p.color[2] * glow], a)
            }
            WorldParticleKind::Pollen => {
                let a = p.base_alpha * smooth_in_out_alpha(p.age, p.max_age, 0.8, 1.4);
                (
                    [
                        p.color[0] * day_light,
                        p.color[1] * day_light,
                        p.color[2] * day_light,
                    ],
                    a,
                )
            }
            WorldParticleKind::CampfireSmoke => {
                let smoke_light = 0.42 + 0.58 * day_light;
                let a = p.base_alpha * smooth_in_out_alpha(p.age, p.max_age, 0.25, 2.4);
                (
                    [
                        p.color[0] * smoke_light,
                        p.color[1] * smoke_light,
                        p.color[2] * smoke_light,
                    ],
                    a,
                )
            }
            WorldParticleKind::WaterSplash => {
                let a = p.base_alpha * (1.0 - progress * progress);
                (
                    [
                        p.color[0] * day_light,
                        p.color[1] * day_light,
                        p.color[2] * day_light,
                    ],
                    a,
                )
            }
            WorldParticleKind::RainDrop => {
                let a = p.base_alpha * (1.0 - progress);
                (
                    [
                        p.color[0] * (0.45 + 0.55 * day_light),
                        p.color[1] * (0.45 + 0.55 * day_light),
                        p.color[2] * (0.45 + 0.55 * day_light),
                    ],
                    a,
                )
            }
            WorldParticleKind::Butterfly => {
                let a = p.base_alpha * smooth_in_out_alpha(p.age, p.max_age, 0.7, 1.4);
                (
                    [
                        p.color[0] * day_light,
                        p.color[1] * day_light,
                        p.color[2] * day_light,
                    ],
                    a,
                )
            }
            WorldParticleKind::Ember => {
                let flicker = 0.78 + 0.35 * (p.age * 9.0 + p.phase).sin();
                let a = p.base_alpha * smooth_in_out_alpha(p.age, p.max_age, 0.15, 0.75);
                (
                    [
                        p.color[0] * flicker,
                        p.color[1] * flicker,
                        p.color[2] * flicker,
                    ],
                    a,
                )
            }
            WorldParticleKind::UnderwaterDust => {
                let uw_light = 0.25 + 0.75 * day_light;
                let a = p.base_alpha * smooth_in_out_alpha(p.age, p.max_age, 0.6, 1.0);
                (
                    [
                        p.color[0] * uw_light,
                        p.color[1] * uw_light,
                        p.color[2] * uw_light,
                    ],
                    a,
                )
            }
            WorldParticleKind::BoneMeal => {
                let twinkle = 0.78 + 0.28 * (p.age * p.freq + p.phase).sin();
                let lit = (0.55 + 0.55 * day_light) * twinkle;
                let a = p.base_alpha * smooth_in_out_alpha(p.age, p.max_age, 0.06, 0.28);
                ([p.color[0] * lit, p.color[1] * lit, p.color[2] * lit], a)
            }
            WorldParticleKind::Cotton => {
                let a = p.base_alpha * smooth_in_out_alpha(p.age, p.max_age, 0.6, 1.2);
                (
                    [
                        p.color[0] * (0.45 + 0.55 * day_light),
                        p.color[1] * (0.45 + 0.55 * day_light),
                        p.color[2] * (0.45 + 0.55 * day_light),
                    ],
                    a,
                )
            }
        };

        if alpha <= 0.01 {
            continue;
        }

        let half = p.size * 0.5;
        let (sin_r, cos_r) = p.rotation.sin_cos();
        let rot_r = (cam_right * cos_r + cam_up * sin_r) * half;
        let rot_u = (-cam_right * sin_r + cam_up * cos_r) * half;

        let rel_pos = p.position - cam_pos;
        let c0 = rel_pos - rot_r - rot_u;
        let c1 = rel_pos + rot_r - rot_u;
        let c2 = rel_pos + rot_r + rot_u;
        let c3 = rel_pos - rot_r + rot_u;

        let uv = uv_rects[sprite_idx];
        let col = [rgb[0], rgb[1], rgb[2], alpha];

        positions.extend_from_slice(&[c0.to_array(), c1.to_array(), c2.to_array(), c3.to_array()]);
        normals.extend_from_slice(&[[0.0, 1.0, 0.0]; 4]);
        uvs.extend_from_slice(&[
            [uv[0], uv[3]],
            [uv[2], uv[3]],
            [uv[2], uv[1]],
            [uv[0], uv[1]],
        ]);
        colors.extend_from_slice(&[col; 4]);
        indices.extend_from_slice(&[
            cursor_v,
            cursor_v + 1,
            cursor_v + 2,
            cursor_v,
            cursor_v + 2,
            cursor_v + 3,
        ]);
        cursor_v += 4;
    }

    super::super::commit_particle_mesh_buffers(
        &mut mesh,
        &mut batch_vis,
        super::super::ParticleMeshBuffers {
            positions,
            normals,
            uvs,
            colors,
            indices,
        },
    );
}
