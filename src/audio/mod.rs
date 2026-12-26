pub mod ambience;
pub mod block_audio;
pub mod entity_audio;
pub mod fire_audio;
pub mod footsteps;
pub mod gameplay_sfx;
pub mod material;
pub mod music;
pub mod output;
pub mod settings;
pub mod sfx;
pub mod ui;
pub mod voice;
pub mod weather_audio;

use bevy::prelude::*;

pub use ambience::AmbientAudioPlugin;
pub use block_audio::BlockAudioPlugin;
pub use entity_audio::{EntityAudioEvent, EntityAudioPlugin};
pub use fire_audio::{FireAudioEvent, FireAudioPlugin};
pub use footsteps::{FootstepAudioPlugin, FootstepVfxEvent};
pub use gameplay_sfx::{BoneMealSfxStyle, GameplaySfxEvent, GameplaySfxPlugin};
pub use material::SoundMaterial;
pub use music::GameplayMusicPlugin;
pub use output::{AudioOutputDevices, SwitchableAudioOutputPlugin, UnderwaterMuffled};
pub use settings::AudioSettings;
pub use sfx::{PlaySfxEvent, PlaySpatialSfxEvent, SfxPlugin};
pub use ui::{PlayUiSoundEvent, UiAudioPlugin, UiSound};
pub use voice::{PlayerVoiceEvent, PlayerVoicePlugin};
pub use weather_audio::WeatherAudioPlugin;

/// Central game engine audio plugin handling settings, spatial SFX, block acoustics, footsteps, UI, ambient biomes, and weather audio.
pub struct EngineAudioPlugin;

impl Plugin for EngineAudioPlugin {
    fn build(&self, app: &mut App) {
        let initial_settings = app
            .world()
            .get_resource::<crate::core::LocalConfig>()
            .map(AudioSettings::from_local_config)
            .unwrap_or_default();

        app.insert_resource(initial_settings)
            .register_type::<AudioSettings>()
            .register_type::<SoundMaterial>()
            .add_systems(Update, sync_mute_on_unfocus)
            .add_plugins((
                SfxPlugin,
                BlockAudioPlugin,
                EntityAudioPlugin,
                FireAudioPlugin,
                FootstepAudioPlugin,
                GameplaySfxPlugin,
                PlayerVoicePlugin,
                UiAudioPlugin,
                AmbientAudioPlugin,
                WeatherAudioPlugin,
                GameplayMusicPlugin,
            ));
    }
}

/// Globally mutes all audio sinks (music, ambience, weather, footsteps, SFX, UI) when the game
/// window loses focus and `mute_on_unfocus` is enabled in Audio Settings.
fn sync_mute_on_unfocus(
    window_q: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut audio_settings: ResMut<AudioSettings>,
    mut global_volume: ResMut<GlobalVolume>,
    mut was_muted: Local<bool>,
) {
    let mute_enabled = audio_settings.mute_on_unfocus;
    let is_focused = window_q.single().map_or(true, |w| w.focused);
    let should_mute = mute_enabled && !is_focused;

    if should_mute != *was_muted {
        *was_muted = should_mute;
        audio_settings.unfocused_muted = should_mute;
        global_volume.volume = if should_mute {
            bevy::audio::Volume::Linear(0.0)
        } else {
            bevy::audio::Volume::Linear(1.0)
        };
    }
}
