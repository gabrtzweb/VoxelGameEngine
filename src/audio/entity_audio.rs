use crate::{
    audio::PlaySpatialSfxEvent,
    entities::{AnimalKind, Mob, MobKind},
    menu::MenuState,
    player::Player,
};
use bevy::{platform::collections::HashMap, prelude::*};

pub const ENTITY_AUDIO_PATHS: &[&str] = &[
    // cow
    "sounds/entities/cow/idle_01.ogg",
    "sounds/entities/cow/idle_02.ogg",
    "sounds/entities/cow/idle_03.ogg",
    "sounds/entities/cow/hurt_01.ogg",
    "sounds/entities/cow/hurt_02.ogg",
    "sounds/entities/cow/hurt_03.ogg",
    "sounds/entities/cow/death_01.ogg",
    "sounds/entities/cow/death_02.ogg",
    // pig
    "sounds/entities/pig/idle_01.ogg",
    "sounds/entities/pig/idle_02.ogg",
    "sounds/entities/pig/idle_03.ogg",
    "sounds/entities/pig/hurt_01.ogg",
    "sounds/entities/pig/hurt_02.ogg",
    "sounds/entities/pig/hurt_03.ogg",
    "sounds/entities/pig/death_01.ogg",
    "sounds/entities/pig/death_02.ogg",
    // sheep
    "sounds/entities/sheep/idle_01.ogg",
    "sounds/entities/sheep/idle_02.ogg",
    "sounds/entities/sheep/idle_03.ogg",
    "sounds/entities/sheep/hurt_01.ogg",
    "sounds/entities/sheep/hurt_02.ogg",
    "sounds/entities/sheep/death_01.ogg",
    // chicken
    "sounds/entities/chicken/idle_01.ogg",
    "sounds/entities/chicken/idle_02.ogg",
    "sounds/entities/chicken/idle_03.ogg",
    "sounds/entities/chicken/hurt_01.ogg",
    "sounds/entities/chicken/hurt_02.ogg",
    "sounds/entities/chicken/hurt_03.ogg",
    "sounds/entities/chicken/death_01.ogg",
    "sounds/entities/chicken/death_02.ogg",
    // rabbit
    "sounds/entities/rabbit/idle_01.ogg",
    "sounds/entities/rabbit/idle_02.ogg",
    "sounds/entities/rabbit/idle_03.ogg",
    "sounds/entities/rabbit/hurt_01.ogg",
    "sounds/entities/rabbit/hurt_02.ogg",
    "sounds/entities/rabbit/hurt_03.ogg",
    "sounds/entities/rabbit/death_01.ogg",
    "sounds/entities/rabbit/death_02.ogg",
    // deer
    "sounds/entities/deer/idle_01.ogg",
    "sounds/entities/deer/idle_02.ogg",
    "sounds/entities/deer/idle_03.ogg",
    "sounds/entities/deer/hurt_01.ogg",
    "sounds/entities/deer/hurt_02.ogg",
    "sounds/entities/deer/death_01.ogg",
    "sounds/entities/deer/death_02.ogg",
    // wolf
    "sounds/entities/wolf/idle_01.ogg",
    "sounds/entities/wolf/idle_02.ogg",
    "sounds/entities/wolf/idle_03.ogg",
    "sounds/entities/wolf/howl_01.ogg",
    "sounds/entities/wolf/howl_02.ogg",
    "sounds/entities/wolf/hurt_01.ogg",
    "sounds/entities/wolf/hurt_02.ogg",
    "sounds/entities/wolf/death_01.ogg",
    "sounds/entities/wolf/death_02.ogg",
    "sounds/entities/wolf/attack_01.ogg",
    "sounds/entities/wolf/attack_02.ogg",
    "sounds/entities/wolf/attack_03.ogg",
    // bear
    "sounds/entities/bear/idle_01.ogg",
    "sounds/entities/bear/idle_02.ogg",
    "sounds/entities/bear/idle_03.ogg",
    "sounds/entities/bear/hurt_01.ogg",
    "sounds/entities/bear/hurt_02.ogg",
    "sounds/entities/bear/hurt_03.ogg",
    "sounds/entities/bear/death_01.ogg",
    "sounds/entities/bear/death_02.ogg",
    "sounds/entities/bear/death_03.ogg",
    "sounds/entities/bear/attack_01.ogg",
    "sounds/entities/bear/attack_02.ogg",
    "sounds/entities/bear/attack_03.ogg",
    // fox
    "sounds/entities/fox/idle_01.ogg",
    "sounds/entities/fox/idle_02.ogg",
    "sounds/entities/fox/idle_03.ogg",
    "sounds/entities/fox/hurt_01.ogg",
    "sounds/entities/fox/hurt_02.ogg",
    "sounds/entities/fox/death_01.ogg",
    "sounds/entities/fox/death_02.ogg",
    // boar
    "sounds/entities/boar/idle_01.ogg",
    "sounds/entities/boar/idle_02.ogg",
    "sounds/entities/boar/idle_03.ogg",
    "sounds/entities/boar/hurt_01.ogg",
    "sounds/entities/boar/hurt_02.ogg",
    "sounds/entities/boar/hurt_03.ogg",
    "sounds/entities/boar/death_01.ogg",
    "sounds/entities/boar/death_02.ogg",
    "sounds/entities/boar/attack_01.ogg",
    "sounds/entities/boar/attack_02.ogg",
    // goat
    "sounds/entities/goat/idle_01.ogg",
    "sounds/entities/goat/hurt_01.ogg",
    "sounds/entities/goat/hurt_02.ogg",
    "sounds/entities/goat/hurt_03.ogg",
    "sounds/entities/goat/death_01.ogg",
    "sounds/entities/goat/death_02.ogg",
    "sounds/entities/goat/death_03.ogg",
    // songbird
    "sounds/entities/songbird/idle_01.ogg",
    "sounds/entities/songbird/idle_02.ogg",
    "sounds/entities/songbird/idle_03.ogg",
    "sounds/entities/songbird/hurt_01.ogg",
    "sounds/entities/songbird/hurt_02.ogg",
    "sounds/entities/songbird/hurt_03.ogg",
    "sounds/entities/songbird/death_01.ogg",
    "sounds/entities/songbird/death_02.ogg",
    "sounds/entities/songbird/death_03.ogg",
    // owl
    "sounds/entities/owl/idle_01.ogg",
    "sounds/entities/owl/idle_02.ogg",
    "sounds/entities/owl/idle_03.ogg",
    "sounds/entities/owl/hurt_01.ogg",
    "sounds/entities/owl/hurt_02.ogg",
    "sounds/entities/owl/death_01.ogg",
    "sounds/entities/owl/death_02.ogg",
    // fish
    "sounds/entities/fish/flop_01.ogg",
    "sounds/entities/fish/flop_02.ogg",
    "sounds/entities/fish/flop_03.ogg",
];

#[derive(Event, Debug, Clone, Copy)]
pub enum EntityAudioEvent {
    AnimalIdle { kind: AnimalKind, position: Vec3 },
    AnimalHurt { kind: AnimalKind, position: Vec3 },
    AnimalDeath { kind: AnimalKind, position: Vec3 },
    AnimalAttack { kind: AnimalKind, position: Vec3 },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum AnimalSoundKind {
    Idle,
    Hurt,
    Death,
    Attack,
}

fn species_paths(kind: AnimalKind, sound: AnimalSoundKind) -> &'static [&'static str] {
    use AnimalKind::*;
    use AnimalSoundKind::*;
    match (kind, sound) {
        (Cow, Idle) => &[
            "sounds/entities/cow/idle_01.ogg",
            "sounds/entities/cow/idle_02.ogg",
            "sounds/entities/cow/idle_03.ogg",
        ],
        (Cow, Hurt) => &[
            "sounds/entities/cow/hurt_01.ogg",
            "sounds/entities/cow/hurt_02.ogg",
            "sounds/entities/cow/hurt_03.ogg",
        ],
        (Cow, Death) => &[
            "sounds/entities/cow/death_01.ogg",
            "sounds/entities/cow/death_02.ogg",
        ],
        (Pig, Idle) => &[
            "sounds/entities/pig/idle_01.ogg",
            "sounds/entities/pig/idle_02.ogg",
            "sounds/entities/pig/idle_03.ogg",
        ],
        (Pig, Hurt) => &[
            "sounds/entities/pig/hurt_01.ogg",
            "sounds/entities/pig/hurt_02.ogg",
            "sounds/entities/pig/hurt_03.ogg",
        ],
        (Pig, Death) => &[
            "sounds/entities/pig/death_01.ogg",
            "sounds/entities/pig/death_02.ogg",
        ],
        (Sheep, Idle) => &[
            "sounds/entities/sheep/idle_01.ogg",
            "sounds/entities/sheep/idle_02.ogg",
            "sounds/entities/sheep/idle_03.ogg",
        ],
        (Sheep, Hurt) => &[
            "sounds/entities/sheep/hurt_01.ogg",
            "sounds/entities/sheep/hurt_02.ogg",
        ],
        (Sheep, Death) => &["sounds/entities/sheep/death_01.ogg"],
        (Chicken, Idle) => &[
            "sounds/entities/chicken/idle_01.ogg",
            "sounds/entities/chicken/idle_02.ogg",
            "sounds/entities/chicken/idle_03.ogg",
        ],
        (Chicken, Hurt) => &[
            "sounds/entities/chicken/hurt_01.ogg",
            "sounds/entities/chicken/hurt_02.ogg",
            "sounds/entities/chicken/hurt_03.ogg",
        ],
        (Chicken, Death) => &[
            "sounds/entities/chicken/death_01.ogg",
            "sounds/entities/chicken/death_02.ogg",
        ],
        (Rabbit, Idle) => &[
            "sounds/entities/rabbit/idle_01.ogg",
            "sounds/entities/rabbit/idle_02.ogg",
            "sounds/entities/rabbit/idle_03.ogg",
        ],
        (Rabbit, Hurt) => &[
            "sounds/entities/rabbit/hurt_01.ogg",
            "sounds/entities/rabbit/hurt_02.ogg",
            "sounds/entities/rabbit/hurt_03.ogg",
        ],
        (Rabbit, Death) => &[
            "sounds/entities/rabbit/death_01.ogg",
            "sounds/entities/rabbit/death_02.ogg",
        ],
        (Deer, Idle) => &[
            "sounds/entities/deer/idle_01.ogg",
            "sounds/entities/deer/idle_02.ogg",
            "sounds/entities/deer/idle_03.ogg",
        ],
        (Deer, Hurt) => &[
            "sounds/entities/deer/hurt_01.ogg",
            "sounds/entities/deer/hurt_02.ogg",
        ],
        (Deer, Death) => &[
            "sounds/entities/deer/death_01.ogg",
            "sounds/entities/deer/death_02.ogg",
        ],
        (Wolf, Idle) => &[
            "sounds/entities/wolf/idle_01.ogg",
            "sounds/entities/wolf/idle_02.ogg",
            "sounds/entities/wolf/idle_03.ogg",
            "sounds/entities/wolf/howl_01.ogg",
            "sounds/entities/wolf/howl_02.ogg",
        ],
        (Wolf, Hurt) => &[
            "sounds/entities/wolf/hurt_01.ogg",
            "sounds/entities/wolf/hurt_02.ogg",
        ],
        (Wolf, Death) => &[
            "sounds/entities/wolf/death_01.ogg",
            "sounds/entities/wolf/death_02.ogg",
        ],
        (Wolf, Attack) => &[
            "sounds/entities/wolf/attack_01.ogg",
            "sounds/entities/wolf/attack_02.ogg",
            "sounds/entities/wolf/attack_03.ogg",
        ],
        (Bear, Idle) => &[
            "sounds/entities/bear/idle_01.ogg",
            "sounds/entities/bear/idle_02.ogg",
            "sounds/entities/bear/idle_03.ogg",
        ],
        (Bear, Hurt) => &[
            "sounds/entities/bear/hurt_01.ogg",
            "sounds/entities/bear/hurt_02.ogg",
            "sounds/entities/bear/hurt_03.ogg",
        ],
        (Bear, Death) => &[
            "sounds/entities/bear/death_01.ogg",
            "sounds/entities/bear/death_02.ogg",
            "sounds/entities/bear/death_03.ogg",
        ],
        (Bear, Attack) => &[
            "sounds/entities/bear/attack_01.ogg",
            "sounds/entities/bear/attack_02.ogg",
            "sounds/entities/bear/attack_03.ogg",
        ],
        (Fox, Idle) => &[
            "sounds/entities/fox/idle_01.ogg",
            "sounds/entities/fox/idle_02.ogg",
            "sounds/entities/fox/idle_03.ogg",
        ],
        (Fox, Hurt) => &[
            "sounds/entities/fox/hurt_01.ogg",
            "sounds/entities/fox/hurt_02.ogg",
        ],
        (Fox, Death) => &[
            "sounds/entities/fox/death_01.ogg",
            "sounds/entities/fox/death_02.ogg",
        ],
        (Boar, Idle) => &[
            "sounds/entities/boar/idle_01.ogg",
            "sounds/entities/boar/idle_02.ogg",
            "sounds/entities/boar/idle_03.ogg",
        ],
        (Boar, Hurt) => &[
            "sounds/entities/boar/hurt_01.ogg",
            "sounds/entities/boar/hurt_02.ogg",
            "sounds/entities/boar/hurt_03.ogg",
        ],
        (Boar, Death) => &[
            "sounds/entities/boar/death_01.ogg",
            "sounds/entities/boar/death_02.ogg",
        ],
        (Boar, Attack) => &[
            "sounds/entities/boar/attack_01.ogg",
            "sounds/entities/boar/attack_02.ogg",
        ],
        (Goat, Idle) => &["sounds/entities/goat/idle_01.ogg"],
        (Goat, Hurt) => &[
            "sounds/entities/goat/hurt_01.ogg",
            "sounds/entities/goat/hurt_02.ogg",
            "sounds/entities/goat/hurt_03.ogg",
        ],
        (Goat, Death) => &[
            "sounds/entities/goat/death_01.ogg",
            "sounds/entities/goat/death_02.ogg",
            "sounds/entities/goat/death_03.ogg",
        ],
        (Songbird, Idle) => &[
            "sounds/entities/songbird/idle_01.ogg",
            "sounds/entities/songbird/idle_02.ogg",
            "sounds/entities/songbird/idle_03.ogg",
        ],
        (Songbird, Hurt) => &[
            "sounds/entities/songbird/hurt_01.ogg",
            "sounds/entities/songbird/hurt_02.ogg",
            "sounds/entities/songbird/hurt_03.ogg",
        ],
        (Songbird, Death) => &[
            "sounds/entities/songbird/death_01.ogg",
            "sounds/entities/songbird/death_02.ogg",
            "sounds/entities/songbird/death_03.ogg",
        ],
        (Owl, Idle) => &[
            "sounds/entities/owl/idle_01.ogg",
            "sounds/entities/owl/idle_02.ogg",
            "sounds/entities/owl/idle_03.ogg",
        ],
        (Owl, Hurt) => &[
            "sounds/entities/owl/hurt_01.ogg",
            "sounds/entities/owl/hurt_02.ogg",
        ],
        (Owl, Death) => &[
            "sounds/entities/owl/death_01.ogg",
            "sounds/entities/owl/death_02.ogg",
        ],
        (Cod | Salmon | TropicalFish | Pufferfish, Hurt | Death) => &[
            "sounds/entities/fish/flop_01.ogg",
            "sounds/entities/fish/flop_02.ogg",
            "sounds/entities/fish/flop_03.ogg",
        ],
        _ => &[],
    }
}

fn species_pitch(kind: AnimalKind, sound: AnimalSoundKind) -> f32 {
    match (kind, sound) {
        (AnimalKind::Wolf, _) => 0.82,
        (AnimalKind::Goat, _) => 0.82,
        (AnimalKind::Fox, _) => 0.92,
        (AnimalKind::Pig, AnimalSoundKind::Hurt) => 1.12,
        _ => 1.0,
    }
}

#[derive(Resource)]
struct EntityAudioCache {
    handles: HashMap<(AnimalKind, AnimalSoundKind), Vec<Handle<AudioSource>>>,
    rng_state: u64,
}

impl Default for EntityAudioCache {
    fn default() -> Self {
        Self {
            handles: HashMap::default(),
            rng_state: 0xD1B5_4A32_D192_ED03,
        }
    }
}

impl EntityAudioCache {
    fn next_f32(&mut self) -> f32 {
        crate::core::FastRng::step_f32(&mut self.rng_state)
    }

    fn get_or_load(
        &mut self,
        kind: AnimalKind,
        sound: AnimalSoundKind,
        asset_server: &AssetServer,
    ) -> Option<Handle<AudioSource>> {
        self.handles.entry((kind, sound)).or_insert_with(|| {
            species_paths(kind, sound)
                .iter()
                .map(|p| asset_server.load(*p))
                .collect()
        });
        let list = self.handles.get(&(kind, sound))?;
        if list.is_empty() {
            return None;
        }
        let idx = (crate::core::FastRng::step_f32(&mut self.rng_state) * list.len() as f32)
            as usize
            % list.len();
        Some(list[idx].clone())
    }
}

pub struct EntityAudioPlugin;

impl Plugin for EntityAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EntityAudioCache>()
            .add_observer(handle_entity_audio)
            .add_systems(Update, update_animal_idle_audio);
    }
}

fn handle_entity_audio(
    trigger: On<EntityAudioEvent>,
    asset_server: Res<AssetServer>,
    mut cache: ResMut<EntityAudioCache>,
    mut commands: Commands,
) {
    let (kind, sound, position, volume, max_dist) = match *trigger.event() {
        EntityAudioEvent::AnimalIdle { kind, position } => {
            (kind, AnimalSoundKind::Idle, position, 0.55, 24.0)
        }
        EntityAudioEvent::AnimalHurt { kind, position } => {
            (kind, AnimalSoundKind::Hurt, position, 0.85, 28.0)
        }
        EntityAudioEvent::AnimalDeath { kind, position } => {
            (kind, AnimalSoundKind::Death, position, 0.90, 30.0)
        }
        EntityAudioEvent::AnimalAttack { kind, position } => {
            (kind, AnimalSoundKind::Attack, position, 0.85, 26.0)
        }
    };

    let Some(handle) = cache.get_or_load(kind, sound, &asset_server) else {
        return;
    };
    let speed = species_pitch(kind, sound) * (0.93 + cache.next_f32() * 0.14);
    commands
        .trigger(PlaySpatialSfxEvent::new(handle, position, volume, max_dist).with_speed(speed));
}

fn is_fish(kind: AnimalKind) -> bool {
    matches!(
        kind,
        AnimalKind::Cod | AnimalKind::Salmon | AnimalKind::TropicalFish | AnimalKind::Pufferfish
    )
}

fn update_animal_idle_audio(
    time: Res<Time>,
    world_session: Option<Res<crate::world::WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    player_q: Query<&Transform, With<Player>>,
    mob_q: Query<(Entity, &Transform, &Mob)>,
    mut timers: Local<HashMap<Entity, f32>>,
    mut rng_state: Local<u64>,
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
    let Ok(player_tf) = player_q.single() else {
        return;
    };
    if *rng_state == 0 {
        *rng_state = 0xA076_1D64_78BD_642F;
    }

    let player_pos = player_tf.translation;
    let mut emitted_this_frame = false;

    for (entity, tf, mob) in &mob_q {
        let MobKind::Animal(kind) = mob.kind else {
            continue;
        };
        if is_fish(kind) {
            continue;
        }
        let timer = timers
            .entry(entity)
            .or_insert_with(|| 9.0 + crate::core::FastRng::step_f32(&mut rng_state) * 15.0);
        *timer -= dt;
        if *timer <= 0.0 {
            *timer = 9.0 + crate::core::FastRng::step_f32(&mut rng_state) * 15.0;
            if !emitted_this_frame && tf.translation.distance_squared(player_pos) <= 24.0 * 24.0 {
                commands.trigger(EntityAudioEvent::AnimalIdle {
                    kind,
                    position: tf.translation + Vec3::Y * 0.6,
                });
                emitted_this_frame = true;
            }
        }
    }

    // Periodically prune despawned entities so the map stays small.
    if timers.len() > 256 {
        timers.retain(|e, _| mob_q.contains(*e));
    }
}
