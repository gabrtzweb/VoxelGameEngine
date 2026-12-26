use crate::{
    audio::{PlaySfxEvent, material::SoundMaterial},
    player::{Player, PlayerEnvironmentStatus, PlayerMotion, PlayerStance},
    world::{VOXEL_SIZE, Voxel, VoxelWorld},
};
use bevy::{platform::collections::HashMap, prelude::*};

/// Domain event emitted on footstep/landing/water transitions so `environment` spawns VFX cleanly.
#[derive(Event, Clone, Copy, Debug)]
pub enum FootstepVfxEvent {
    Dust {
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
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum StepSoundCategory {
    Walk(SoundMaterial),
    Run(SoundMaterial),
    Land(SoundMaterial),
    WaterWade,
    Swim,
    SplashEnter,
    SplashExit,
}

#[derive(Resource)]
pub struct FootstepAudioState {
    distance_accum: f32,
    was_grounded: bool,
    was_in_water: bool,
    water_splash_cooldown: f32,
    dry_time: f32,
    prev_velocity_y: f32,
    swim_timer: f32,
    rng_state: u64,
    handles: HashMap<StepSoundCategory, Vec<Handle<AudioSource>>>,
}

impl Default for FootstepAudioState {
    fn default() -> Self {
        Self {
            distance_accum: 0.0,
            was_grounded: true,
            was_in_water: false,
            water_splash_cooldown: 0.0,
            dry_time: 1.0,
            prev_velocity_y: 0.0,
            swim_timer: 0.0,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            handles: HashMap::default(),
        }
    }
}

impl FootstepAudioState {
    fn next_float(&mut self) -> f32 {
        crate::core::FastRng::step_f32(&mut self.rng_state)
    }

    fn get_sound(
        &mut self,
        category: StepSoundCategory,
        asset_server: &AssetServer,
    ) -> Option<Handle<AudioSource>> {
        self.handles.entry(category).or_insert_with(|| {
            let paths: &[&str] = match category {
                StepSoundCategory::Walk(mat) => mat.walk_sounds(),
                StepSoundCategory::Run(mat) => mat.run_sounds(),
                StepSoundCategory::Land(mat) => mat.land_sounds(),
                StepSoundCategory::WaterWade => SoundMaterial::Water.walk_sounds(),
                StepSoundCategory::Swim => &[
                    "sounds/liquids/swim1.ogg",
                    "sounds/liquids/swim2.ogg",
                    "sounds/liquids/swim3.ogg",
                    "sounds/liquids/swim4.ogg",
                    "sounds/liquids/swim5.ogg",
                    "sounds/liquids/swim6.ogg",
                    "sounds/liquids/swim7.ogg",
                    "sounds/liquids/swim8.ogg",
                    "sounds/liquids/swim9.ogg",
                    "sounds/liquids/swim10.ogg",
                    "sounds/liquids/swim11.ogg",
                    "sounds/liquids/swim12.ogg",
                    "sounds/liquids/swim13.ogg",
                    "sounds/liquids/swim14.ogg",
                    "sounds/liquids/swim15.ogg",
                    "sounds/liquids/swim16.ogg",
                    "sounds/liquids/swim17.ogg",
                    "sounds/liquids/swim18.ogg",
                ],
                StepSoundCategory::SplashEnter => &["sounds/liquids/splash.ogg"],
                StepSoundCategory::SplashExit => &["sounds/liquids/splash2.ogg"],
            };
            paths.iter().map(|p| asset_server.load(*p)).collect()
        });

        let rand = self.next_float();
        let list = self.handles.get(&category)?;
        if list.is_empty() {
            None
        } else {
            let idx = (rand * list.len() as f32) as usize % list.len();
            Some(list[idx].clone())
        }
    }
}

pub struct FootstepAudioPlugin;

impl Plugin for FootstepAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FootstepAudioState>()
            .add_systems(Update, update_player_footstep_audio);
    }
}

fn detect_floor_voxel(world: &VoxelWorld, player_pos: Vec3) -> Voxel {
    let probe_pos = player_pos - Vec3::new(0.0, 0.15, 0.0);
    let mut block_pos = (probe_pos / VOXEL_SIZE).floor().as_ivec3();

    if let Some(v) = world.get_voxel(block_pos)
        && !v.is_empty()
        && v.is_collidable()
    {
        return v;
    }

    // Check one block lower in case player is standing on half-slab or top edge
    block_pos.y -= 1;
    if let Some(v) = world.get_voxel(block_pos)
        && !v.is_empty()
        && v.is_collidable()
    {
        return v;
    }

    Voxel::Grass
}

#[inline]
fn dust_color_for_voxel(v: Voxel) -> [f32; 3] {
    let c = v.fallback_color();
    let r = c[0] as f32 / 255.0;
    let g = c[1] as f32 / 255.0;
    let b = c[2] as f32 / 255.0;
    [
        r * 0.65 + 0.86 * 0.35,
        g * 0.65 + 0.83 * 0.35,
        b * 0.65 + 0.77 * 0.35,
    ]
}

fn update_player_footstep_audio(
    time: Res<Time>,
    world_session: Option<Res<crate::world::WorldSession>>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    world_res: Option<Res<VoxelWorld>>,
    env_status: Option<Res<PlayerEnvironmentStatus>>,
    selected_subrace: Option<Res<crate::player::SelectedSubrace>>,
    player_query: Query<(&Transform, &PlayerMotion), With<Player>>,
    asset_server: Res<AssetServer>,
    mut state: ResMut<FootstepAudioState>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    if !world_session.as_ref().is_some_and(|s| s.is_active)
        || menu_state
            .as_ref()
            .is_some_and(|s| *s.get() != crate::menu::MenuState::None)
        || dt <= 0.0
    {
        return;
    }
    let Ok((transform, motion)) = player_query.single() else {
        return;
    };
    let Some(world) = world_res else {
        return;
    };

    let noise_mult = selected_subrace
        .as_ref()
        .map_or(1.0, |s| s.0.attributes().footstep_noise_multiplier);

    let submersion = env_status.as_ref().map_or(0.0, |s| s.submersion);
    let is_cam_fluid = env_status
        .as_ref()
        .is_some_and(|s| s.camera_fluid.is_some());
    let active_fluid = env_status
        .as_ref()
        .and_then(|s| s.submerged_fluid.or(s.camera_fluid))
        .unwrap_or(Voxel::LiquidWater);
    let water_tint_raw = env_status
        .as_ref()
        .map_or([0.32, 0.62, 0.88, 1.0], |s| s.current_biome.water_color());
    let water_tint = [water_tint_raw[0], water_tint_raw[1], water_tint_raw[2]];
    let in_water = submersion > 0.08 || is_cam_fluid;

    // 1. Fluid entry & exit splash detection (supports all 9 liquids, debounced against brief air pockets)
    state.water_splash_cooldown = (state.water_splash_cooldown - dt).max(0.0);
    let prev_dry_time = state.dry_time;
    if in_water {
        state.dry_time = 0.0;
        if !state.was_in_water {
            if prev_dry_time >= 0.15 && state.water_splash_cooldown <= 0.0 {
                let fall_speed = ((-state.prev_velocity_y) / 6.5).clamp(0.35, 2.0);
                let surface_y = detect_water_surface_y(&world, transform.translation);
                commands.trigger(FootstepVfxEvent::Splash3D {
                    position: Vec3::new(
                        transform.translation.x,
                        surface_y,
                        transform.translation.z,
                    ),
                    width: 0.95,
                    speed: fall_speed,
                    fluid: active_fluid,
                    water_tint,
                });
                let rand_pitch = 0.94 + state.next_float() * 0.12;
                if let Some(sound) = state.get_sound(StepSoundCategory::SplashEnter, &asset_server)
                {
                    commands.trigger(PlaySfxEvent::new(sound, 0.36).with_speed(rand_pitch));
                }
                state.water_splash_cooldown = 0.40;
            }
            state.was_in_water = true;
        }
    } else {
        state.dry_time = (state.dry_time + dt).min(10.0);
        if state.was_in_water && state.dry_time >= 0.15 {
            if state.water_splash_cooldown <= 0.0 {
                let rand_pitch = 0.94 + state.next_float() * 0.12;
                if let Some(sound) = state.get_sound(StepSoundCategory::SplashExit, &asset_server) {
                    commands.trigger(PlaySfxEvent::new(sound, 0.36).with_speed(rand_pitch));
                }
                state.water_splash_cooldown = 0.40;
            }
            state.was_in_water = false;
        }
    }

    // 2. Landing detection
    if !state.was_grounded && motion.grounded && state.prev_velocity_y < -2.2 {
        let floor_voxel = detect_floor_voxel(&world, transform.translation);
        let mat = SoundMaterial::from_voxel(floor_voxel);
        let fall_severity = ((-state.prev_velocity_y - 2.2) / 8.0).clamp(0.4, 1.0);
        let category = if in_water {
            let fall_speed = ((-state.prev_velocity_y) / 6.5).clamp(0.55, 2.0);
            let surface_y = detect_water_surface_y(&world, transform.translation);
            commands.trigger(FootstepVfxEvent::Splash3D {
                position: Vec3::new(transform.translation.x, surface_y, transform.translation.z),
                width: 0.95,
                speed: fall_speed,
                fluid: active_fluid,
                water_tint,
            });
            StepSoundCategory::SplashEnter
        } else {
            commands.trigger(FootstepVfxEvent::Dust {
                position: transform.translation,
                count: (6.0 + fall_severity * 5.0).round() as u8,
                color: dust_color_for_voxel(floor_voxel),
                spread: 0.42,
            });
            StepSoundCategory::Land(mat)
        };

        let rand_pitch = if in_water {
            0.92 + state.next_float() * 0.16
        } else {
            (0.92 + state.next_float() * 0.16) * mat.pitch_multiplier()
        };

        if let Some(sound) = state.get_sound(category, &asset_server) {
            commands.trigger(
                PlaySfxEvent::new(sound, 0.78 * fall_severity * noise_mult).with_speed(rand_pitch),
            );
        }
    }

    state.was_grounded = motion.grounded;
    state.prev_velocity_y = motion.velocity.y;

    // 3. Movement audio: ground walking/running or water swimming/wading
    let horiz_velocity = Vec2::new(motion.velocity.x, motion.velocity.z);
    let horiz_speed = horiz_velocity.length();

    if in_water && submersion > 0.35 && !motion.grounded {
        // Swimming audio
        let move_speed = motion.velocity.length();
        if move_speed > 0.6 {
            state.swim_timer += dt;
            if state.swim_timer >= 0.82 {
                state.swim_timer = 0.0;
                let rand_pitch = 0.93 + state.next_float() * 0.14;
                if let Some(sound) = state.get_sound(StepSoundCategory::Swim, &asset_server) {
                    commands.trigger(PlaySfxEvent::new(sound, 0.68).with_speed(rand_pitch));
                }
            }
        } else {
            state.swim_timer = 0.70; // Ready for immediate stroke when swimming starts
        }
        state.distance_accum = 0.0;
    } else if motion.grounded && !motion.flying && horiz_speed > 0.35 {
        // Grounded movement: calculate step cadence interval
        let is_running = horiz_speed > 5.8;
        let is_crouching = motion.stance == PlayerStance::Crouching;
        let is_crawling = motion.stance == PlayerStance::Crawling;

        let step_distance = if is_running {
            2.25
        } else if is_crouching {
            1.85
        } else if is_crawling {
            1.30
        } else {
            2.55
        };

        state.distance_accum += horiz_speed * dt;

        if state.distance_accum >= step_distance {
            state.distance_accum = 0.0;

            let rand_pitch = 0.94 + state.next_float() * 0.12;

            if in_water && submersion > 0.05 {
                // Wading in shallow water
                commands.trigger(FootstepVfxEvent::Splash {
                    position: transform.translation + Vec3::new(0.0, 0.15, 0.0),
                    intensity: 0.45,
                    water_tint,
                });
                if let Some(sound) = state.get_sound(StepSoundCategory::WaterWade, &asset_server) {
                    commands.trigger(PlaySfxEvent::new(sound, 0.74).with_speed(rand_pitch));
                }
            } else {
                let floor_voxel = detect_floor_voxel(&world, transform.translation);
                if !is_crouching && !is_crawling {
                    commands.trigger(FootstepVfxEvent::Dust {
                        position: transform.translation,
                        count: if is_running { 4 } else { 2 },
                        color: dust_color_for_voxel(floor_voxel),
                        spread: if is_running { 0.28 } else { 0.16 },
                    });
                }
                let mat = SoundMaterial::from_voxel(floor_voxel);
                let category = if is_running {
                    StepSoundCategory::Run(mat)
                } else {
                    StepSoundCategory::Walk(mat)
                };

                // Attenuated ~32% for comfortable auditory mix
                let step_volume = if is_crouching || is_crawling {
                    0.38
                } else if is_running {
                    0.92
                } else {
                    0.78
                } * noise_mult;

                let step_pitch = rand_pitch * mat.pitch_multiplier();
                if let Some(sound) = state.get_sound(category, &asset_server) {
                    commands.trigger(PlaySfxEvent::new(sound, step_volume).with_speed(step_pitch));
                }
            }
        }
    } else {
        // Decay distance accumulator slightly when stopped
        state.distance_accum = (state.distance_accum - dt * 2.0).max(0.0);
    }
}

/// Scans upward from player feet to find the exact top fluid surface Y for flush 3D splashes.
fn detect_water_surface_y(world: &VoxelWorld, pos: Vec3) -> f32 {
    let bx = pos.x.floor() as i32;
    let bz = pos.z.floor() as i32;
    let start_y = pos.y.floor() as i32;
    let mut top_fluid_y: Option<i32> = None;
    for dy in -1..=3 {
        let y = start_y + dy;
        if world
            .get_voxel(IVec3::new(bx, y, bz))
            .is_some_and(Voxel::is_fluid)
        {
            top_fluid_y = Some(y);
        }
    }
    top_fluid_y.map_or(pos.y + 0.15, |y| y as f32 + 0.88)
}
