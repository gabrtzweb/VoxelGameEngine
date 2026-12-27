pub mod liquids;

use bevy::{math::Rot2, picking::Pickable, prelude::*, ui::UiTransform};

pub use liquids::{FluidVisualCategory, FluidVisualProfile, fluid_visual_profile};

use crate::{
    audio::{PlaySfxEvent, SoundMaterial},
    core::{FastRng, LocalConfig},
    environment::weather::WeatherManager,
    menu::MenuState,
    player::{GameMode, Player, PlayerEnvironmentStatus, PlayerMotion, PlayerVitals},
    world::{VOXEL_SIZE, Voxel, VoxelWorld, WorldSession},
};

const POOL_SIZE: usize = 52;
const EXIT_DEBOUNCE_SECS: f32 = 0.12;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ScreenVisualsSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenParticleKind {
    Splatter,
    WaterSplash,
    Drop,
    Sand,
    Dust,
    Snow,
    Fire,
}

impl ScreenParticleKind {
    pub const ALL_PATHS: &'static [&'static str] = &[
        "textures/effects/screen/splatter_0.png",
        "textures/effects/screen/splatter_1.png",
        "textures/effects/screen/splatter_2.png",
        "textures/effects/screen/splatter_3.png",
        "textures/effects/screen/water_0.png",
        "textures/effects/screen/water_1.png",
        "textures/effects/screen/drop_0.png",
        "textures/effects/screen/sand_0.png",
        "textures/effects/screen/sand_1.png",
        "textures/effects/screen/sand_2.png",
        "textures/effects/screen/sand_3.png",
        "textures/effects/screen/sand_4.png",
        "textures/effects/screen/sand_5.png",
        "textures/effects/screen/dust_0.png",
        "textures/effects/screen/dust_1.png",
        "textures/effects/screen/dust_2.png",
        "textures/effects/screen/snow_0.png",
        "textures/effects/screen/snow_1.png",
        "textures/effects/screen/snow_2.png",
        "textures/effects/screen/snow_3.png",
        "textures/effects/screen/fire_0.png",
        "textures/effects/screen/fire_1.png",
    ];
}

/// Shared multi-variant Nearest-filtered pixel-art screen-effect sprites (also used by HUD portrait).
#[derive(Resource, Clone)]
pub struct ScreenEffectTextures {
    pub splatters: [Handle<Image>; 4],
    pub water: [Handle<Image>; 2],
    pub drop: Handle<Image>,
    pub sand: [Handle<Image>; 6],
    pub dust: [Handle<Image>; 3],
    pub snow: [Handle<Image>; 4],
    pub fire: [Handle<Image>; 2],
}

impl ScreenEffectTextures {
    pub fn pick_variant(&self, kind: ScreenParticleKind, rng_val: f32) -> Handle<Image> {
        let pick = |slice: &[Handle<Image>]| -> Handle<Image> {
            let idx = ((rng_val.clamp(0.0, 0.9999) * slice.len() as f32) as usize) % slice.len();
            slice[idx].clone()
        };
        match kind {
            ScreenParticleKind::Splatter => pick(&self.splatters),
            ScreenParticleKind::WaterSplash => pick(&self.water),
            ScreenParticleKind::Drop => self.drop.clone(),
            ScreenParticleKind::Sand => pick(&self.sand),
            ScreenParticleKind::Dust => pick(&self.dust),
            ScreenParticleKind::Snow => pick(&self.snow),
            ScreenParticleKind::Fire => pick(&self.fire),
        }
    }
}

#[derive(Resource)]
struct ScreenEffectAudio {
    heartbeat_in: Handle<AudioSource>,
    heartbeat_out: Handle<AudioSource>,
    /// Reserved for future explosive shockwaves / heavy stun events.
    #[allow(dead_code)]
    ringing_short: Handle<AudioSource>,
}

/// Live camera/portrait visual conditions read by post-processing, facial expressions, and the HUD portrait.
#[derive(Resource, Debug, Clone)]
pub struct ScreenVisualsState {
    pub damage_flash: f32,
    pub low_health_pulse: f32,
    pub ripple_strength: f32,
    pub wet_lens_strength: f32,
    pub frost_strength: f32,
    pub heat_strength: f32,
    pub fluid_coat_tint: [f32; 3],
    pub fluid_coat_strength: f32,
    pub wet_timer: f32,
    pub wet_fluid: Option<Voxel>,
    pub rain_exposure: f32,
    pub snow_exposure: f32,
    pub sand_exposure: f32,
    pub in_fluid: Option<Voxel>,
    pub recent_damage_impulse: f32,
    /// Pending damage blood-splatter count for the HUD portrait mini-pool.
    pub portrait_damage_burst: u8,
    /// Pending liquid-entry splash count for the HUD portrait mini-pool.
    pub portrait_splash_burst: u8,
    /// Cached tint for the portrait splash burst.
    pub portrait_splash_tint: [f32; 3],
    pub portrait_splash_viscous: bool,
    pub near_campfire: bool,
}

impl Default for ScreenVisualsState {
    fn default() -> Self {
        Self {
            damage_flash: 0.0,
            low_health_pulse: 0.0,
            ripple_strength: 0.0,
            wet_lens_strength: 0.0,
            frost_strength: 0.0,
            heat_strength: 0.0,
            fluid_coat_tint: [0.35, 0.65, 0.92],
            fluid_coat_strength: 0.0,
            wet_timer: 0.0,
            wet_fluid: None,
            rain_exposure: 0.0,
            snow_exposure: 0.0,
            sand_exposure: 0.0,
            in_fluid: None,
            recent_damage_impulse: 0.0,
            portrait_damage_burst: 0,
            portrait_splash_burst: 0,
            portrait_splash_tint: [0.35, 0.65, 0.92],
            portrait_splash_viscous: false,
            near_campfire: false,
        }
    }
}

#[derive(Component)]
struct ScreenVisualsRoot;

struct ParticleSpawn {
    kind: ScreenParticleKind,
    uv: Vec2,
    vel: Vec2,
    lifetime: f32,
    size_px: f32,
    base_alpha: f32,
    tint: [f32; 3],
    rotation_rad: f32,
    rot_vel: f32,
    cling_time: f32,
    slide_accel: f32,
    drag: f32,
}

#[derive(Component)]
struct ScreenParticleSlot {
    active: bool,
    uv: Vec2,
    vel: Vec2,
    age: f32,
    lifetime: f32,
    base_alpha: f32,
    tint: [f32; 3],
    rotation_rad: f32,
    rot_vel: f32,
    cling_time: f32,
    slide_accel: f32,
    drag: f32,
}

impl Default for ScreenParticleSlot {
    fn default() -> Self {
        Self {
            active: false,
            uv: Vec2::ZERO,
            vel: Vec2::ZERO,
            age: 0.0,
            lifetime: 1.0,
            base_alpha: 1.0,
            tint: [1.0, 1.0, 1.0],
            rotation_rad: 0.0,
            rot_vel: 0.0,
            cling_time: 0.0,
            slide_accel: 0.0,
            drag: 0.0,
        }
    }
}

#[derive(Default)]
struct ScreenVisualsInternal {
    last_health: Option<f32>,
    last_max_health: f32,
    last_fluid: Option<Voxel>,
    dry_debounce: f32,
    heartbeat_timer: f32,
    heartbeat_phase_out: bool,
    rain_delay: f32,
    drip_delay: f32,
    sand_delay: f32,
    snow_delay: f32,
    ember_delay: f32,
    rng_state: u64,
}

pub struct ScreenVisualsPlugin;

impl Plugin for ScreenVisualsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ScreenVisualsState>()
            .add_systems(Startup, setup_screen_visuals)
            .add_systems(
                Update,
                update_screen_visuals
                    .in_set(ScreenVisualsSet)
                    .after(crate::player::PlayerSet::Movement),
            );
    }
}

fn load_nearest(asset_server: &AssetServer, path: &'static str) -> Handle<Image> {
    // Global `ImagePlugin::default_nearest()` in `main.rs` enforces crisp Nearest pixel-art sampling.
    asset_server.load(path)
}

fn setup_screen_visuals(mut commands: Commands, asset_server: Res<AssetServer>) {
    let textures = ScreenEffectTextures {
        splatters: [
            load_nearest(&asset_server, "textures/effects/screen/splatter_0.png"),
            load_nearest(&asset_server, "textures/effects/screen/splatter_1.png"),
            load_nearest(&asset_server, "textures/effects/screen/splatter_2.png"),
            load_nearest(&asset_server, "textures/effects/screen/splatter_3.png"),
        ],
        water: [
            load_nearest(&asset_server, "textures/effects/screen/water_0.png"),
            load_nearest(&asset_server, "textures/effects/screen/water_1.png"),
        ],
        drop: load_nearest(&asset_server, "textures/effects/screen/drop_0.png"),
        sand: [
            load_nearest(&asset_server, "textures/effects/screen/sand_0.png"),
            load_nearest(&asset_server, "textures/effects/screen/sand_1.png"),
            load_nearest(&asset_server, "textures/effects/screen/sand_2.png"),
            load_nearest(&asset_server, "textures/effects/screen/sand_3.png"),
            load_nearest(&asset_server, "textures/effects/screen/sand_4.png"),
            load_nearest(&asset_server, "textures/effects/screen/sand_5.png"),
        ],
        dust: [
            load_nearest(&asset_server, "textures/effects/screen/dust_0.png"),
            load_nearest(&asset_server, "textures/effects/screen/dust_1.png"),
            load_nearest(&asset_server, "textures/effects/screen/dust_2.png"),
        ],
        snow: [
            load_nearest(&asset_server, "textures/effects/screen/snow_0.png"),
            load_nearest(&asset_server, "textures/effects/screen/snow_1.png"),
            load_nearest(&asset_server, "textures/effects/screen/snow_2.png"),
            load_nearest(&asset_server, "textures/effects/screen/snow_3.png"),
        ],
        fire: [
            load_nearest(&asset_server, "textures/effects/screen/fire_0.png"),
            load_nearest(&asset_server, "textures/effects/screen/fire_1.png"),
        ],
    };

    commands.insert_resource(ScreenEffectAudio {
        heartbeat_in: asset_server.load("sounds/vitals/heartbeat_in.ogg"),
        heartbeat_out: asset_server.load("sounds/vitals/heartbeat_out.ogg"),
        ringing_short: asset_server.load("sounds/vitals/ringing_short.ogg"),
    });

    commands
        .spawn((
            ScreenVisualsRoot,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                width: percent(100.0),
                height: percent(100.0),
                overflow: Overflow::clip(),
                ..default()
            },
            Visibility::Hidden,
            ZIndex(40),
        ))
        .with_children(|root| {
            for _ in 0..POOL_SIZE {
                root.spawn((
                    ScreenParticleSlot::default(),
                    Pickable::IGNORE,
                    UiTransform::IDENTITY,
                    ImageNode {
                        image: textures.drop.clone(),
                        color: Color::srgba(1.0, 1.0, 1.0, 0.0),
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(0.0),
                        top: percent(0.0),
                        width: px(64.0),
                        height: px(64.0),
                        ..default()
                    },
                    Visibility::Hidden,
                ));
            }
        });

    commands.insert_resource(textures);
}

fn next_rand(rng: &mut u64) -> f32 {
    if *rng == 0 {
        *rng = 0xD1B5_4A32_D192_ED03;
    }
    FastRng::step_f32(rng)
}

/// Returns a random UV heavily biased toward the screen perimeter so the crosshair stays clear.
fn pick_edge_uv(rng: &mut u64) -> Vec2 {
    let side = (next_rand(rng) * 4.0) as u32 % 4;
    let t = next_rand(rng);
    let inset = -0.02 + next_rand(rng) * 0.24;
    match side {
        0 => Vec2::new(t * 0.96, inset),
        1 => Vec2::new(t * 0.96, 0.92 - inset),
        2 => Vec2::new(inset, t * 0.90),
        _ => Vec2::new(0.92 - inset, t * 0.90),
    }
}

fn detect_ground_is_sand(world: &VoxelWorld, player_pos: Vec3) -> bool {
    let probe = player_pos - Vec3::new(0.0, 0.18, 0.0);
    let mut bpos = (probe / VOXEL_SIZE).floor().as_ivec3();
    for _ in 0..2 {
        if let Some(v) = world.get_voxel(bpos)
            && !v.is_empty()
            && v.is_collidable()
        {
            return SoundMaterial::from_voxel(v) == SoundMaterial::Sand;
        }
        bpos.y -= 1;
    }
    false
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_screen_visuals(
    mut commands: Commands,
    time: Res<Time>,
    (world_session, menu_state, local_config, game_mode, vitals, env_status, weather, world): (
        Option<Res<WorldSession>>,
        Option<Res<State<MenuState>>>,
        Option<Res<LocalConfig>>,
        Option<Res<GameMode>>,
        Option<Res<PlayerVitals>>,
        Option<Res<PlayerEnvironmentStatus>>,
        Option<Res<WeatherManager>>,
        Option<Res<VoxelWorld>>,
    ),
    textures: Option<Res<ScreenEffectTextures>>,
    sfx_audio: Option<Res<ScreenEffectAudio>>,
    player_q: Query<(&Transform, &PlayerMotion), With<Player>>,
    mut fx: ResMut<ScreenVisualsState>,
    mut root_q: Query<&mut Visibility, With<ScreenVisualsRoot>>,
    mut pool_q: Query<
        (
            &mut ScreenParticleSlot,
            &mut Node,
            &mut UiTransform,
            &mut ImageNode,
            &mut Visibility,
        ),
        Without<ScreenVisualsRoot>,
    >,
    mut internal: Local<ScreenVisualsInternal>,
    mut spawn_queue: Local<Vec<ParticleSpawn>>,
) {
    let dt = time.delta_secs().clamp(0.0, 0.1);
    let in_gameplay = world_session.as_ref().is_some_and(|s| s.is_active)
        && menu_state
            .as_ref()
            .is_none_or(|s| *s.get() == MenuState::None);
    let intensity_mult = local_config
        .as_ref()
        .map_or(1.0, |c| c.screen_effects.multiplier());

    if !in_gameplay || dt <= 0.0 {
        for mut vis in &mut root_q {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
        if !in_gameplay {
            fx.damage_flash = 0.0;
            fx.low_health_pulse = 0.0;
            fx.ripple_strength = 0.0;
            fx.wet_lens_strength = 0.0;
            fx.recent_damage_impulse = 0.0;
            internal.last_health = vitals.as_ref().map(|v| v.health);
            internal.last_max_health = vitals.as_ref().map_or(0.0, |v| v.max_health);
        }
        return;
    }

    let Some(textures) = textures else {
        return;
    };

    // Decay transient camera impulses smoothly
    fx.damage_flash = (fx.damage_flash - dt * 1.85).max(0.0);
    fx.low_health_pulse = (fx.low_health_pulse - dt * 2.2).max(0.0);
    fx.ripple_strength = (fx.ripple_strength - dt * 1.25).max(0.0);
    fx.recent_damage_impulse = (fx.recent_damage_impulse - dt / 0.6).max(0.0);

    let is_survival = game_mode
        .as_ref()
        .is_some_and(|m| **m == GameMode::Survival);
    spawn_queue.clear();
    let tau = std::f32::consts::TAU;

    // 1. Damage tracking, organic blood splatters, and low-health heartbeat
    // (NOTE: `ringing_short.ogg` is reserved for future explosions / shockwaves.)
    if let Some(ref v) = vitals {
        fx.near_campfire = v.near_campfire;
        let hp_ratio = (v.health / v.max_health.max(1.0)).clamp(0.0, 1.0);

        if is_survival {
            if let Some(prev_hp) = internal.last_health {
                let max_shrank = v.max_health + 0.01 < internal.last_max_health;
                let dmg = prev_hp - v.health;
                if !max_shrank && dmg >= 0.5 && v.health > 0.0 {
                    let sev = (dmg / 25.0).clamp(0.32, 1.0);
                    fx.damage_flash = (fx.damage_flash + 0.35 + sev * 0.55).min(1.0);
                    fx.recent_damage_impulse = 1.0;

                    let blood_count = (2 + (sev * 5.0) as u8).min(7);
                    fx.portrait_damage_burst = fx.portrait_damage_burst.saturating_add(2).min(6);
                    if intensity_mult > 0.0 {
                        for _ in 0..blood_count {
                            let uv = pick_edge_uv(&mut internal.rng_state);
                            let size = 72.0 + next_rand(&mut internal.rng_state) * 120.0;
                            let life = 1.2 + next_rand(&mut internal.rng_state) * 1.4;
                            spawn_queue.push(ParticleSpawn {
                                kind: ScreenParticleKind::Splatter,
                                uv,
                                vel: Vec2::new(
                                    (next_rand(&mut internal.rng_state) - 0.5) * 0.01,
                                    0.0,
                                ),
                                lifetime: life,
                                size_px: size,
                                base_alpha: 0.44 + sev * 0.32,
                                tint: [0.62, 0.04, 0.06],
                                rotation_rad: next_rand(&mut internal.rng_state) * tau,
                                rot_vel: 0.0,
                                cling_time: 0.35 + next_rand(&mut internal.rng_state) * 0.55,
                                slide_accel: 0.035 + next_rand(&mut internal.rng_state) * 0.045,
                                drag: 1.5,
                            });
                        }
                    }
                }
            }
            internal.last_health = Some(v.health);
            internal.last_max_health = v.max_health;

            // Low-health rhythmic heartbeat audio + synchronized crimson pulse
            if hp_ratio < 0.28 && v.health > 0.0 {
                let sev = ((0.28 - hp_ratio) / 0.28).clamp(0.0, 1.0);
                let beat_interval = 1.15 - sev * 0.60;
                internal.heartbeat_timer -= dt;
                if internal.heartbeat_timer <= 0.0 {
                    let vol = 0.25 + sev * 0.30;
                    if let Some(ref audio) = sfx_audio {
                        let sound = if internal.heartbeat_phase_out {
                            audio.heartbeat_out.clone()
                        } else {
                            audio.heartbeat_in.clone()
                        };
                        commands.trigger(PlaySfxEvent::new(sound, vol));
                    }
                    if !internal.heartbeat_phase_out {
                        fx.low_health_pulse = (0.35 + sev * 0.55).min(0.95);
                        internal.heartbeat_phase_out = true;
                        internal.heartbeat_timer = 0.22;
                    } else {
                        fx.low_health_pulse = (fx.low_health_pulse + 0.20 + sev * 0.25).min(0.95);
                        internal.heartbeat_phase_out = false;
                        internal.heartbeat_timer = (beat_interval - 0.22).max(0.30);
                    }
                }
            } else {
                internal.heartbeat_timer = 0.0;
                internal.heartbeat_phase_out = false;
            }
        } else {
            internal.last_health = Some(v.health);
            internal.last_max_health = v.max_health;
            internal.heartbeat_timer = 0.0;
            internal.heartbeat_phase_out = false;
        }
    }

    // 2. Fluid entry / submersion / wet exit effects (all 11 liquids)
    let biome_water = env_status
        .as_ref()
        .map_or([0.32, 0.62, 0.88, 1.0], |e| e.current_biome.water_color());
    let raw_fluid = env_status.as_ref().and_then(|e| {
        e.camera_fluid.or_else(|| {
            if e.submersion > 0.65 {
                e.submerged_fluid
            } else {
                None
            }
        })
    });

    let active_fluid = if raw_fluid.is_some() {
        internal.dry_debounce = 0.0;
        raw_fluid
    } else if internal.last_fluid.is_some() {
        internal.dry_debounce += dt;
        if internal.dry_debounce < EXIT_DEBOUNCE_SECS {
            internal.last_fluid
        } else {
            None
        }
    } else {
        None
    };

    if active_fluid != internal.last_fluid {
        match (internal.last_fluid, active_fluid) {
            (None, Some(fluid)) => {
                let profile = fluid_visual_profile(fluid, biome_water);
                fx.fluid_coat_tint = profile.tint;
                if profile.triggers_ripple {
                    fx.ripple_strength = 1.0;
                } else if profile.category == FluidVisualCategory::Molten {
                    fx.heat_strength = (fx.heat_strength + 0.70).min(1.0);
                } else {
                    fx.ripple_strength = (fx.ripple_strength + 0.40).min(1.0);
                }

                fx.portrait_splash_burst = 3;
                fx.portrait_splash_tint = profile.tint;
                fx.portrait_splash_viscous = profile.category == FluidVisualCategory::Viscous
                    || profile.category == FluidVisualCategory::Creamy;

                if intensity_mult > 0.0 {
                    let kind = match profile.category {
                        FluidVisualCategory::ThinClear => ScreenParticleKind::WaterSplash,
                        FluidVisualCategory::Creamy | FluidVisualCategory::Viscous => {
                            ScreenParticleKind::Splatter
                        }
                        FluidVisualCategory::Molten => ScreenParticleKind::Fire,
                    };
                    for i in 0..profile.splash_count {
                        let angle = (i as f32 / profile.splash_count.max(1) as f32) * tau
                            + (next_rand(&mut internal.rng_state) - 0.5) * 0.65;
                        let r = 0.24 + next_rand(&mut internal.rng_state) * 0.26;
                        let uv = Vec2::new(0.46 + angle.cos() * r, 0.46 + angle.sin() * r * 0.85)
                            .clamp(Vec2::splat(-0.02), Vec2::splat(0.92));
                        let speed = 0.04 + next_rand(&mut internal.rng_state) * 0.09;
                        let size = 76.0 + next_rand(&mut internal.rng_state) * 118.0;
                        spawn_queue.push(ParticleSpawn {
                            kind,
                            uv,
                            vel: Vec2::new(angle.cos() * speed, angle.sin() * speed * 0.7),
                            lifetime: 0.85 + next_rand(&mut internal.rng_state) * 0.85,
                            size_px: size,
                            base_alpha: match profile.category {
                                FluidVisualCategory::ThinClear => 0.34,
                                FluidVisualCategory::Creamy => 0.46,
                                FluidVisualCategory::Viscous => 0.54,
                                FluidVisualCategory::Molten => 0.60,
                            },
                            tint: profile.tint,
                            rotation_rad: next_rand(&mut internal.rng_state) * tau,
                            rot_vel: (next_rand(&mut internal.rng_state) - 0.5) * 0.35,
                            cling_time: 0.25 + next_rand(&mut internal.rng_state) * 0.45,
                            slide_accel: if profile.category == FluidVisualCategory::Molten {
                                -0.14
                            } else {
                                profile.drip_speed * 0.30
                            },
                            drag: 2.2,
                        });
                    }
                }
            }
            (Some(prev_fluid), None) => {
                let profile = fluid_visual_profile(prev_fluid, biome_water);
                fx.wet_fluid = Some(prev_fluid);
                fx.wet_timer = profile.wet_duration;
                fx.fluid_coat_tint = profile.tint;
            }
            (Some(_), Some(new_fluid)) => {
                let profile = fluid_visual_profile(new_fluid, biome_water);
                fx.fluid_coat_tint = profile.tint;
            }
            (None, None) => {}
        }
        internal.last_fluid = active_fluid;
    }

    fx.in_fluid = active_fluid;

    let mut wet_lens_target = 0.0f32;
    if let Some(fluid) = active_fluid {
        let profile = fluid_visual_profile(fluid, biome_water);
        fx.fluid_coat_tint = profile.tint;
        fx.fluid_coat_strength +=
            (profile.coat_alpha - fx.fluid_coat_strength) * (dt * 6.0).min(1.0);
        fx.wet_timer = 0.0;

        // Ambient floating fire sparks inside molten liquids (bubbles handled in 3D by fluid_bubbles.rs!)
        if intensity_mult > 0.0 && profile.category == FluidVisualCategory::Molten {
            internal.ember_delay -= dt;
            if internal.ember_delay <= 0.0 {
                internal.ember_delay =
                    (0.12 + next_rand(&mut internal.rng_state) * 0.28) / intensity_mult.max(0.25);
                spawn_queue.push(ParticleSpawn {
                    kind: ScreenParticleKind::Fire,
                    uv: Vec2::new(
                        next_rand(&mut internal.rng_state) * 0.94,
                        0.68 + next_rand(&mut internal.rng_state) * 0.30,
                    ),
                    vel: Vec2::new(
                        (next_rand(&mut internal.rng_state) - 0.5) * 0.08,
                        -(0.16 + next_rand(&mut internal.rng_state) * 0.14),
                    ),
                    lifetime: 0.7 + next_rand(&mut internal.rng_state) * 0.75,
                    size_px: 34.0 + next_rand(&mut internal.rng_state) * 44.0,
                    base_alpha: 0.56,
                    tint: [1.0, 0.72, 0.30],
                    rotation_rad: next_rand(&mut internal.rng_state) * tau,
                    rot_vel: (next_rand(&mut internal.rng_state) - 0.5) * 0.6,
                    cling_time: 0.0,
                    slide_accel: -0.05,
                    drag: 0.4,
                });
            }
        }
    } else if fx.wet_timer > 0.0
        && let Some(wf) = fx.wet_fluid
    {
        let profile = fluid_visual_profile(wf, biome_water);
        fx.wet_timer = (fx.wet_timer - dt).max(0.0);
        let wet_ratio = (fx.wet_timer / profile.wet_duration.max(0.1)).clamp(0.0, 1.0);
        let target_coat = profile.coat_alpha * 0.60 * wet_ratio;
        fx.fluid_coat_strength += (target_coat - fx.fluid_coat_strength) * (dt * 4.5).min(1.0);

        if matches!(
            profile.category,
            FluidVisualCategory::ThinClear | FluidVisualCategory::Creamy
        ) {
            wet_lens_target = wet_lens_target.max(wet_ratio * 0.95);
        }

        // Sparse organic viscous splatters clinging & sliding down after exiting thick/molten liquids
        if intensity_mult > 0.0
            && matches!(
                profile.category,
                FluidVisualCategory::Viscous | FluidVisualCategory::Creamy
            )
        {
            internal.drip_delay -= dt;
            if internal.drip_delay <= 0.0 {
                internal.drip_delay = (0.28 + next_rand(&mut internal.rng_state) * 0.55)
                    / (intensity_mult.max(0.25) * (0.4 + wet_ratio * 0.6));
                spawn_queue.push(ParticleSpawn {
                    kind: ScreenParticleKind::Splatter,
                    uv: pick_edge_uv(&mut internal.rng_state),
                    vel: Vec2::ZERO,
                    lifetime: 1.4 + next_rand(&mut internal.rng_state) * 1.4,
                    size_px: 56.0 + next_rand(&mut internal.rng_state) * 96.0,
                    base_alpha: 0.42 * wet_ratio + 0.14,
                    tint: profile.tint,
                    rotation_rad: next_rand(&mut internal.rng_state) * tau,
                    rot_vel: 0.0,
                    cling_time: 0.4 + next_rand(&mut internal.rng_state) * 0.7,
                    slide_accel: profile.drip_speed * 0.45,
                    drag: 1.2,
                });
            }
        }
        if fx.wet_timer <= 0.0 {
            fx.wet_fluid = None;
        }
    } else {
        fx.fluid_coat_strength = (fx.fluid_coat_strength - dt * 1.4).max(0.0);
    }

    // 3. Weather & Biome exposure: Rain (refractive wet lens), Snow, Frost, Heat, Sand/Dust
    let has_roof = env_status.as_ref().is_some_and(|e| e.has_roof_overhead);
    let rain_i = weather.as_ref().map_or(0.0, |w| w.rain_intensity);
    let snow_i = weather.as_ref().map_or(0.0, |w| w.snow_intensity);
    let dust_i = weather.as_ref().map_or(0.0, |w| w.dust_intensity);
    let temp = vitals.as_ref().map_or(50.0, |v| v.temperature);

    let rain_target = if !has_roof && active_fluid.is_none() && rain_i > 0.15 {
        rain_i
    } else {
        0.0
    };
    fx.rain_exposure += (rain_target - fx.rain_exposure) * (dt * 2.5).min(1.0);
    wet_lens_target = wet_lens_target.max(fx.rain_exposure * 0.85);
    fx.wet_lens_strength += (wet_lens_target - fx.wet_lens_strength) * (dt * 3.0).min(1.0);

    let snow_target = if !has_roof && active_fluid.is_none() && snow_i > 0.15 {
        snow_i
    } else {
        0.0
    };
    fx.snow_exposure += (snow_target - fx.snow_exposure) * (dt * 2.5).min(1.0);

    let on_moving_sand = if let (Some(w), Ok((tf, motion))) = (world.as_deref(), player_q.single())
    {
        let h_speed = motion.velocity.x.hypot(motion.velocity.z);
        motion.grounded
            && !motion.flying
            && h_speed > 1.2
            && detect_ground_is_sand(w, tf.translation)
    } else {
        false
    };
    let sand_target = if active_fluid.is_none() {
        let wind_sand = if !has_roof && dust_i > 0.15 {
            dust_i
        } else {
            0.0
        };
        let walk_sand = if on_moving_sand { 0.65 } else { 0.0 };
        wind_sand.max(walk_sand)
    } else {
        0.0
    };
    fx.sand_exposure += (sand_target - fx.sand_exposure) * (dt * 3.5).min(1.0);

    // Frost vignette aligned with the cold HUD badge (`< 32.0`) plus snowy weather
    let cold_target = if temp < 32.0 {
        ((32.0 - temp) / 26.0).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let frost_target = cold_target.max(fx.snow_exposure * 0.45);
    fx.frost_strength += (frost_target - fx.frost_strength) * (dt * 2.0).min(1.0);

    // Heat shimmer from extreme heat, molten fluid, or mild campfire glow
    let hot_target = if temp > 72.0 {
        ((temp - 72.0) / 28.0).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let molten_heat = if active_fluid.is_some_and(|f| {
        matches!(
            f,
            Voxel::LiquidLava | Voxel::LiquidCoreMagma | Voxel::LiquidMolten
        )
    }) {
        0.95
    } else {
        0.0
    };
    let campfire_warm = if fx.near_campfire { 0.18 } else { 0.0 };
    let heat_target = hot_target.max(molten_heat).max(campfire_warm);
    fx.heat_strength += (heat_target - fx.heat_strength) * (dt * 2.0).min(1.0);

    // Irregular randomized spawning for crisp Enhanced Visuals multi-variant sprites
    if intensity_mult > 0.0 {
        // Rain: subtle occasional translucent water blotches complementing the wet-lens shader
        if fx.rain_exposure > 0.15 {
            internal.rain_delay -= dt;
            if internal.rain_delay <= 0.0 {
                internal.rain_delay = (0.35 + next_rand(&mut internal.rng_state) * 0.90)
                    / (fx.rain_exposure * intensity_mult).max(0.2);
                spawn_queue.push(ParticleSpawn {
                    kind: ScreenParticleKind::WaterSplash,
                    uv: pick_edge_uv(&mut internal.rng_state),
                    vel: Vec2::ZERO,
                    lifetime: 0.9 + next_rand(&mut internal.rng_state) * 0.85,
                    size_px: 52.0 + next_rand(&mut internal.rng_state) * 78.0,
                    base_alpha: 0.20 + fx.rain_exposure * 0.14,
                    tint: [0.80, 0.92, 1.0],
                    rotation_rad: next_rand(&mut internal.rng_state) * tau,
                    rot_vel: 0.0,
                    cling_time: 0.30 + next_rand(&mut internal.rng_state) * 0.45,
                    slide_accel: 0.06 + next_rand(&mut internal.rng_state) * 0.07,
                    drag: 1.5,
                });
            }
        }

        // Snow / Frost: varied irregular snowflake clusters drifting & tumbling slowly
        if fx.snow_exposure > 0.15 || fx.frost_strength > 0.30 {
            let snow_rate = fx.snow_exposure.max(fx.frost_strength * 0.65);
            internal.snow_delay -= dt;
            if internal.snow_delay <= 0.0 {
                internal.snow_delay = (0.18 + next_rand(&mut internal.rng_state) * 0.55)
                    / (snow_rate * intensity_mult).max(0.2);
                spawn_queue.push(ParticleSpawn {
                    kind: ScreenParticleKind::Snow,
                    uv: Vec2::new(
                        -0.02 + next_rand(&mut internal.rng_state) * 0.94,
                        -0.04 + next_rand(&mut internal.rng_state) * 0.32,
                    ),
                    vel: Vec2::new(
                        (next_rand(&mut internal.rng_state) - 0.5) * 0.09,
                        0.06 + next_rand(&mut internal.rng_state) * 0.08,
                    ),
                    lifetime: 1.8 + next_rand(&mut internal.rng_state) * 1.6,
                    size_px: 48.0 + next_rand(&mut internal.rng_state) * 92.0,
                    base_alpha: 0.34 + snow_rate * 0.24,
                    tint: [0.90, 0.96, 1.0],
                    rotation_rad: next_rand(&mut internal.rng_state) * tau,
                    rot_vel: (next_rand(&mut internal.rng_state) - 0.5) * 0.55,
                    cling_time: 0.0,
                    slide_accel: 0.02,
                    drag: 0.15,
                });
            }
        }

        // Sand & Dust: alternating organic 6-variant sand grain grids & soft 3-variant dust puffs
        if fx.sand_exposure > 0.15 {
            internal.sand_delay -= dt;
            if internal.sand_delay <= 0.0 {
                internal.sand_delay = (0.10 + next_rand(&mut internal.rng_state) * 0.38)
                    / (fx.sand_exposure * intensity_mult).max(0.2);
                let is_dust = next_rand(&mut internal.rng_state) < 0.36;
                let from_left = next_rand(&mut internal.rng_state) < 0.5;
                let y = next_rand(&mut internal.rng_state) * 0.86;
                let uv = if from_left {
                    Vec2::new(-0.04 + next_rand(&mut internal.rng_state) * 0.20, y)
                } else {
                    Vec2::new(0.76 + next_rand(&mut internal.rng_state) * 0.20, y)
                };
                let vx = if from_left {
                    0.16 + next_rand(&mut internal.rng_state) * 0.20
                } else {
                    -(0.16 + next_rand(&mut internal.rng_state) * 0.20)
                };
                spawn_queue.push(ParticleSpawn {
                    kind: if is_dust {
                        ScreenParticleKind::Dust
                    } else {
                        ScreenParticleKind::Sand
                    },
                    uv,
                    vel: Vec2::new(vx, (next_rand(&mut internal.rng_state) - 0.4) * 0.08),
                    lifetime: 0.75 + next_rand(&mut internal.rng_state) * 0.85,
                    size_px: if is_dust {
                        110.0 + next_rand(&mut internal.rng_state) * 120.0
                    } else {
                        68.0 + next_rand(&mut internal.rng_state) * 96.0
                    },
                    base_alpha: if is_dust {
                        0.22 + fx.sand_exposure * 0.18
                    } else {
                        0.32 + fx.sand_exposure * 0.24
                    },
                    tint: [0.88, 0.76, 0.54],
                    rotation_rad: next_rand(&mut internal.rng_state) * tau,
                    rot_vel: (next_rand(&mut internal.rng_state) - 0.5) * 0.8,
                    cling_time: 0.0,
                    slide_accel: 0.015,
                    drag: 0.35,
                });
            }
        }

        // Heat / Campfire / Lava nearby: drifting organic fire sparks
        if fx.heat_strength > 0.28 && active_fluid.is_none() {
            internal.ember_delay -= dt;
            if internal.ember_delay <= 0.0 {
                internal.ember_delay = (0.18 + next_rand(&mut internal.rng_state) * 0.48)
                    / (fx.heat_strength * intensity_mult).max(0.2);
                spawn_queue.push(ParticleSpawn {
                    kind: ScreenParticleKind::Fire,
                    uv: Vec2::new(
                        next_rand(&mut internal.rng_state) * 0.94,
                        0.72 + next_rand(&mut internal.rng_state) * 0.26,
                    ),
                    vel: Vec2::new(
                        (next_rand(&mut internal.rng_state) - 0.5) * 0.12,
                        -(0.18 + next_rand(&mut internal.rng_state) * 0.18),
                    ),
                    lifetime: 0.85 + next_rand(&mut internal.rng_state) * 0.80,
                    size_px: 28.0 + next_rand(&mut internal.rng_state) * 44.0,
                    base_alpha: 0.50 + fx.heat_strength * 0.25,
                    tint: [1.0, 0.66, 0.26],
                    rotation_rad: next_rand(&mut internal.rng_state) * tau,
                    rot_vel: (next_rand(&mut internal.rng_state) - 0.5) * 0.9,
                    cling_time: 0.0,
                    slide_accel: -0.04,
                    drag: 0.3,
                });
            }
        }
    }

    // 4. Toggle visibility & simulate fixed particle pool
    let show_root = intensity_mult > 0.0;
    for mut vis in &mut root_q {
        let target = if show_root {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != target {
            *vis = target;
        }
    }

    if !show_root {
        return;
    }

    let mut queue_iter = spawn_queue.into_iter();
    for (mut slot, mut node, mut ui_tf, mut img, mut vis) in &mut pool_q {
        if slot.active {
            slot.age += dt;
            if slot.age >= slot.lifetime || slot.uv.y > 1.18 || slot.uv.y < -0.22 {
                slot.active = false;
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
                continue;
            }
            // Organic cling -> slide physics
            if slot.drag > 0.0 {
                let damp = (-slot.drag * dt).exp();
                slot.vel *= damp;
            }
            if slot.age >= slot.cling_time {
                let accel = slot.slide_accel * dt;
                slot.vel.y += accel;
            }
            let delta = slot.vel * dt;
            slot.uv += delta;
            slot.rotation_rad += slot.rot_vel * dt;

            let life_t = (slot.age / slot.lifetime).clamp(0.0, 1.0);
            let fade_in = (life_t / 0.10).clamp(0.0, 1.0);
            let fade_out = ((1.0 - life_t) / 0.45).clamp(0.0, 1.0);
            let alpha =
                (slot.base_alpha * fade_in * fade_out * fade_out * intensity_mult).clamp(0.0, 1.0);
            node.left = percent(slot.uv.x * 100.0);
            node.top = percent(slot.uv.y * 100.0);
            ui_tf.rotation = Rot2::radians(slot.rotation_rad);
            img.color = Color::srgba(slot.tint[0], slot.tint[1], slot.tint[2], alpha);
        } else if let Some(sp) = queue_iter.next() {
            let rv = next_rand(&mut internal.rng_state);
            slot.active = true;
            slot.uv = sp.uv;
            slot.vel = sp.vel;
            slot.age = 0.0;
            slot.lifetime = sp.lifetime;
            slot.base_alpha = sp.base_alpha;
            slot.tint = sp.tint;
            slot.rotation_rad = sp.rotation_rad;
            slot.rot_vel = sp.rot_vel;
            slot.cling_time = sp.cling_time;
            slot.slide_accel = sp.slide_accel;
            slot.drag = sp.drag;

            img.image = textures.pick_variant(sp.kind, rv);
            img.color = Color::srgba(
                sp.tint[0],
                sp.tint[1],
                sp.tint[2],
                (sp.base_alpha * 0.35 * intensity_mult).clamp(0.0, 1.0),
            );
            node.left = percent(sp.uv.x * 100.0);
            node.top = percent(sp.uv.y * 100.0);
            node.width = px(sp.size_px);
            node.height = px(sp.size_px);
            ui_tf.rotation = Rot2::radians(sp.rotation_rad);
            if *vis != Visibility::Visible {
                *vis = Visibility::Visible;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        core::config::ScreenEffectsIntensity,
        player::{
            CharacterAppearance, CharacterFaceState, CharacterSubrace, FacialExpression,
            appearance::compose_character_skin_bytes_with_condition,
        },
    };
    use std::path::Path;

    #[test]
    fn screen_effect_assets_and_vitals_audio_exist_on_disk() {
        for rel in ScreenParticleKind::ALL_PATHS {
            let path = Path::new("assets").join(rel);
            assert!(path.exists(), "missing screen sprite: {}", path.display());
        }
        for audio in [
            "assets/sounds/vitals/heartbeat_in.ogg",
            "assets/sounds/vitals/heartbeat_out.ogg",
            "assets/sounds/vitals/ringing_short.ogg",
        ] {
            assert!(Path::new(audio).exists(), "missing vitals audio: {audio}");
        }
    }

    #[test]
    fn screen_effects_intensity_cycles_and_defaults_full() {
        assert_eq!(
            ScreenEffectsIntensity::default(),
            ScreenEffectsIntensity::Full
        );
        assert_eq!(
            ScreenEffectsIntensity::Off.next(),
            ScreenEffectsIntensity::Subtle
        );
        assert_eq!(
            ScreenEffectsIntensity::Subtle.next(),
            ScreenEffectsIntensity::Full
        );
        assert_eq!(
            ScreenEffectsIntensity::Full.next(),
            ScreenEffectsIntensity::Off
        );
        assert_eq!(
            ScreenEffectsIntensity::Off.prev(),
            ScreenEffectsIntensity::Full
        );
        assert_eq!(ScreenEffectsIntensity::Off.multiplier(), 0.0);
        assert!(ScreenEffectsIntensity::Subtle.multiplier() > 0.0);
        assert_eq!(ScreenEffectsIntensity::Full.multiplier(), 1.0);
    }

    #[test]
    fn facial_expressions_and_injuries_modify_skin_atlas() {
        let app = CharacterAppearance::default();
        let origin = CharacterSubrace::default();
        let neutral = compose_character_skin_bytes_with_condition(
            &app,
            origin,
            CharacterFaceState {
                expression: FacialExpression::Neutral,
                injury_tier: 0,
            },
        );
        let pain = compose_character_skin_bytes_with_condition(
            &app,
            origin,
            CharacterFaceState {
                expression: FacialExpression::Pain,
                injury_tier: 0,
            },
        );
        let blink = compose_character_skin_bytes_with_condition(
            &app,
            origin,
            CharacterFaceState {
                expression: FacialExpression::Blink,
                injury_tier: 0,
            },
        );
        let battered = compose_character_skin_bytes_with_condition(
            &app,
            origin,
            CharacterFaceState {
                expression: FacialExpression::Neutral,
                injury_tier: 3,
            },
        );
        assert_ne!(neutral, pain);
        assert_ne!(neutral, blink);
        assert_ne!(neutral, battered);
        assert_ne!(pain, blink);
    }
}
