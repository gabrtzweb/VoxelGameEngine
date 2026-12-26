use crate::{
    audio::PlaySpatialSfxEvent,
    menu::MenuState,
    player::Player,
    world::{Voxel, VoxelWorld},
};
use bevy::prelude::*;

pub const FIRE_AUDIO_PATHS: &[&str] = &[
    "sounds/fire/campfire_01.ogg",
    "sounds/fire/campfire_02.ogg",
    "sounds/fire/campfire_03.ogg",
    "sounds/fire/campfire_04.ogg",
    "sounds/fire/campfire_05.ogg",
    "sounds/fire/fire_01.ogg",
    "sounds/fire/fire_02.ogg",
    "sounds/fire/fire_03.ogg",
    "sounds/fire/fire_04.ogg",
    "sounds/fire/ignite_01.ogg",
    "sounds/fire/extinguish_01.ogg",
    "sounds/fire/extinguish_02.ogg",
    "sounds/fire/extinguish_03.ogg",
];

#[derive(Event, Debug, Clone, Copy)]
pub enum FireAudioEvent {
    Ignite(Vec3),
    Extinguish(Vec3),
}

#[derive(Resource)]
struct FireAudioCache {
    campfire: Vec<Handle<AudioSource>>,
    fire: Vec<Handle<AudioSource>>,
    ignite: Vec<Handle<AudioSource>>,
    extinguish: Vec<Handle<AudioSource>>,
    rng_state: u64,
}

impl FromWorld for FireAudioCache {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        let load_all = |paths: &[&'static str]| paths.iter().map(|p| server.load(*p)).collect();
        Self {
            campfire: load_all(&[
                "sounds/fire/campfire_01.ogg",
                "sounds/fire/campfire_02.ogg",
                "sounds/fire/campfire_03.ogg",
                "sounds/fire/campfire_04.ogg",
                "sounds/fire/campfire_05.ogg",
            ]),
            fire: load_all(&[
                "sounds/fire/fire_01.ogg",
                "sounds/fire/fire_02.ogg",
                "sounds/fire/fire_03.ogg",
                "sounds/fire/fire_04.ogg",
            ]),
            ignite: load_all(&["sounds/fire/ignite_01.ogg"]),
            extinguish: load_all(&[
                "sounds/fire/extinguish_01.ogg",
                "sounds/fire/extinguish_02.ogg",
                "sounds/fire/extinguish_03.ogg",
            ]),
            rng_state: 0x3C6E_F372_FE94_F82A,
        }
    }
}

fn pick_fire(rng: &mut u64, list: &[Handle<AudioSource>]) -> Option<Handle<AudioSource>> {
    if list.is_empty() {
        return None;
    }
    let idx = (crate::core::FastRng::step_f32(rng) * list.len() as f32) as usize % list.len();
    Some(list[idx].clone())
}

pub struct FireAudioPlugin;

impl Plugin for FireAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FireAudioCache>()
            .add_observer(handle_fire_audio_event)
            .add_systems(Update, update_nearby_fire_audio);
    }
}

fn handle_fire_audio_event(
    trigger: On<FireAudioEvent>,
    mut cache: ResMut<FireAudioCache>,
    mut commands: Commands,
) {
    let cache = &mut *cache;
    match *trigger.event() {
        FireAudioEvent::Ignite(pos) => {
            if let Some(handle) = pick_fire(&mut cache.rng_state, &cache.ignite) {
                let speed = 0.94 + crate::core::FastRng::step_f32(&mut cache.rng_state) * 0.12;
                commands
                    .trigger(PlaySpatialSfxEvent::new(handle, pos, 0.72, 18.0).with_speed(speed));
            }
        }
        FireAudioEvent::Extinguish(pos) => {
            if let Some(handle) = pick_fire(&mut cache.rng_state, &cache.extinguish) {
                let speed = 0.94 + crate::core::FastRng::step_f32(&mut cache.rng_state) * 0.12;
                commands
                    .trigger(PlaySpatialSfxEvent::new(handle, pos, 0.65, 18.0).with_speed(speed));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FlameKind {
    Campfire,
    Fire,
    Small,
}

fn classify_flame(v: Voxel) -> Option<FlameKind> {
    match v {
        Voxel::Campfire => Some(FlameKind::Campfire),
        Voxel::ElementFire
        | Voxel::ElementBlueFire
        | Voxel::ElementGreenFire
        | Voxel::ElementPurpleFire => Some(FlameKind::Fire),
        Voxel::TorchFire
        | Voxel::TorchWarm
        | Voxel::TorchCold
        | Voxel::TorchBlue
        | Voxel::TorchGreen
        | Voxel::TorchRed
        | Voxel::CandleLit
        | Voxel::CandleHolderLit => Some(FlameKind::Small),
        _ => None,
    }
}

fn update_nearby_fire_audio(
    time: Res<Time>,
    world_session: Option<Res<crate::world::WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    world: Option<Res<VoxelWorld>>,
    player_q: Query<&Transform, With<Player>>,
    mut cache: ResMut<FireAudioCache>,
    mut timer: Local<f32>,
    mut commands: Commands,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active)
        || menu_state
            .as_ref()
            .is_some_and(|s| *s.get() != MenuState::None)
    {
        return;
    }
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    *timer -= dt;
    if *timer > 0.0 {
        return;
    }

    let cache = &mut *cache;
    *timer = 1.8 + crate::core::FastRng::step_f32(&mut cache.rng_state) * 1.0;

    let Some(world) = world else {
        return;
    };
    let Ok(player_tf) = player_q.single() else {
        return;
    };
    let base = player_tf.translation.floor().as_ivec3();
    let p = player_tf.translation;

    let mut best_strong: Option<(f32, FlameKind, Vec3)> = None;
    let mut best_small: Option<(f32, Vec3)> = None;

    'scan: for dy in -3..=3 {
        for dz in -5..=5 {
            for dx in -5..=5 {
                let bp = base + IVec3::new(dx, dy, dz);
                let Some(v) = world.get_voxel(bp) else {
                    continue;
                };
                let Some(kind) = classify_flame(v) else {
                    continue;
                };
                let center = bp.as_vec3() + Vec3::splat(0.5);
                let d2 = center.distance_squared(p);
                match kind {
                    FlameKind::Campfire | FlameKind::Fire => {
                        if best_strong.is_none_or(|(bd, _, _)| d2 < bd) {
                            best_strong = Some((d2, kind, center));
                            if d2 <= 4.0 {
                                break 'scan;
                            }
                        }
                    }
                    FlameKind::Small => {
                        if best_small.is_none_or(|(bd, _)| d2 < bd) {
                            best_small = Some((d2, center));
                        }
                    }
                }
            }
        }
    }

    if let Some((_, kind, pos)) = best_strong {
        let list = match kind {
            FlameKind::Campfire => &cache.campfire,
            _ => &cache.fire,
        };
        if let Some(handle) = pick_fire(&mut cache.rng_state, list) {
            let speed = 0.94 + crate::core::FastRng::step_f32(&mut cache.rng_state) * 0.12;
            commands.trigger(PlaySpatialSfxEvent::new(handle, pos, 0.55, 16.0).with_speed(speed));
        }
    } else if let Some((_, pos)) = best_small
        && let Some(handle) = pick_fire(&mut cache.rng_state, &cache.campfire)
    {
        let speed = 1.18 + crate::core::FastRng::step_f32(&mut cache.rng_state) * 0.14;
        commands.trigger(PlaySpatialSfxEvent::new(handle, pos, 0.20, 9.0).with_speed(speed));
    }
}
