use crate::{
    audio::{PlaySfxEvent, PlaySpatialSfxEvent},
    player::{CharacterAppearance, CharacterRace, SelectedSubrace, VoiceProfile},
};
use bevy::prelude::*;

pub const VOICE_AUDIO_PATHS: &[&str] = &[
    "sounds/voices/male/hurt_01.wav",
    "sounds/voices/male/attack_01.wav",
    "sounds/voices/male/jump_01.wav",
    "sounds/voices/female/hurt_01.wav",
    "sounds/voices/female/attack_01.wav",
    "sounds/voices/female/jump_01.wav",
];

#[derive(Event, Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum PlayerVoiceEvent {
    Hurt,
    Attack,
    Jump,
    Death,
    Preview {
        voice: VoiceProfile,
        race: CharacterRace,
    },
    NpcHurt {
        voice: VoiceProfile,
        race: CharacterRace,
        position: Vec3,
    },
    NpcAttack {
        voice: VoiceProfile,
        race: CharacterRace,
        position: Vec3,
    },
    NpcDeath {
        voice: VoiceProfile,
        race: CharacterRace,
        position: Vec3,
    },
}

#[derive(Resource)]
struct PlayerVoiceCache {
    male_hurt: Handle<AudioSource>,
    male_attack: Handle<AudioSource>,
    male_jump: Handle<AudioSource>,
    female_hurt: Handle<AudioSource>,
    female_attack: Handle<AudioSource>,
    female_jump: Handle<AudioSource>,
    rng_state: u64,
}

impl FromWorld for PlayerVoiceCache {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        Self {
            male_hurt: server.load("sounds/voices/male/hurt_01.wav"),
            male_attack: server.load("sounds/voices/male/attack_01.wav"),
            male_jump: server.load("sounds/voices/male/jump_01.wav"),
            female_hurt: server.load("sounds/voices/female/hurt_01.wav"),
            female_attack: server.load("sounds/voices/female/attack_01.wav"),
            female_jump: server.load("sounds/voices/female/jump_01.wav"),
            rng_state: 0x94D0_49BB_1331_11EB,
        }
    }
}

pub struct PlayerVoicePlugin;

impl Plugin for PlayerVoicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerVoiceCache>()
            .add_observer(handle_player_voice_event);
    }
}

#[derive(Clone, Copy)]
enum VoiceKind {
    Hurt,
    Attack,
    Jump,
    Death,
}

impl PlayerVoiceCache {
    fn handle(&self, female: bool, kind: VoiceKind) -> Handle<AudioSource> {
        match (female, kind) {
            (false, VoiceKind::Hurt | VoiceKind::Death) => self.male_hurt.clone(),
            (false, VoiceKind::Attack) => self.male_attack.clone(),
            (false, VoiceKind::Jump) => self.male_jump.clone(),
            (true, VoiceKind::Hurt | VoiceKind::Death) => self.female_hurt.clone(),
            (true, VoiceKind::Attack) => self.female_attack.clone(),
            (true, VoiceKind::Jump) => self.female_jump.clone(),
        }
    }
}

fn handle_player_voice_event(
    trigger: On<PlayerVoiceEvent>,
    time: Res<Time<Real>>,
    appearance: Option<Res<CharacterAppearance>>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    mut cache: ResMut<PlayerVoiceCache>,
    mut last_hurt_time: Local<f64>,
    mut last_attack_time: Local<f64>,
    mut last_jump_time: Local<f64>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    let default_voice = appearance
        .as_deref()
        .map_or(VoiceProfile::MaleStandard, |a| a.voice);
    let default_race = selected_subrace
        .as_deref()
        .map_or(CharacterRace::Human, |s| s.0.rig_race());

    let (voice, race, kind, vol, spatial_pos) = match *trigger.event() {
        PlayerVoiceEvent::Hurt => {
            if now - *last_hurt_time < 0.25 {
                return;
            }
            *last_hurt_time = now;
            (default_voice, default_race, VoiceKind::Hurt, 0.78, None)
        }
        PlayerVoiceEvent::Attack => {
            if now - *last_attack_time < 0.30 {
                return;
            }
            *last_attack_time = now;
            (default_voice, default_race, VoiceKind::Attack, 0.55, None)
        }
        PlayerVoiceEvent::Jump => {
            if now - *last_jump_time < 0.35 {
                return;
            }
            *last_jump_time = now;
            (default_voice, default_race, VoiceKind::Jump, 0.48, None)
        }
        PlayerVoiceEvent::Death => (default_voice, default_race, VoiceKind::Death, 0.85, None),
        PlayerVoiceEvent::Preview { voice, race } => (voice, race, VoiceKind::Hurt, 0.80, None),
        PlayerVoiceEvent::NpcHurt {
            voice,
            race,
            position,
        } => (voice, race, VoiceKind::Hurt, 0.78, Some(position)),
        PlayerVoiceEvent::NpcAttack {
            voice,
            race,
            position,
        } => (voice, race, VoiceKind::Attack, 0.62, Some(position)),
        PlayerVoiceEvent::NpcDeath {
            voice,
            race,
            position,
        } => (voice, race, VoiceKind::Death, 0.85, Some(position)),
    };

    let handle = cache.handle(voice.is_female(), kind);
    let rand = crate::core::FastRng::step_f32(&mut cache.rng_state);
    let death_mult = if matches!(kind, VoiceKind::Death) {
        0.82
    } else {
        1.0
    };
    let speed = voice.pitch_multiplier()
        * race.voice_pitch_multiplier()
        * death_mult
        * (0.96 + rand * 0.08);

    if let Some(pos) = spatial_pos {
        commands.trigger(PlaySpatialSfxEvent::new(handle, pos, vol, 26.0).with_speed(speed));
    } else {
        commands.trigger(PlaySfxEvent::new(handle, vol).with_speed(speed));
    }
}
