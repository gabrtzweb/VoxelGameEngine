use crate::core::LocalConfig;
use bevy::prelude::*;

/// Central volume settings configuration across the engine.
#[derive(Resource, Reflect, Debug, Clone)]
#[reflect(Resource)]
pub struct AudioSettings {
    /// Global master volume multiplier [0.0..=1.0].
    pub master_volume: f32,
    /// Environmental and meteorological phenomena volume [0.0..=1.0].
    pub weather_volume: f32,
    /// Sound effects volume (block breaks, footsteps, combat, interactions) [0.0..=1.0].
    pub sfx_volume: f32,
    /// Background music score volume [0.0..=1.0].
    pub music_volume: f32,
    /// Ambient biome background murmurs and nature loops [0.0..=1.0].
    pub ambient_volume: f32,
    /// User interface click and interaction feedback volume [0.0..=1.0].
    pub ui_volume: f32,
    /// Automatically mute audio when the game window loses focus.
    pub mute_on_unfocus: bool,
    /// Runtime mute flag managed by `sync_mute_on_unfocus` when window loses focus.
    #[reflect(ignore)]
    pub unfocused_muted: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master_volume: 0.85,
            weather_volume: 0.75,
            sfx_volume: 0.85,
            music_volume: 0.50,
            ambient_volume: 0.65,
            ui_volume: 0.8,
            mute_on_unfocus: false,
            unfocused_muted: false,
        }
    }
}

impl AudioSettings {
    pub fn from_local_config(config: &LocalConfig) -> Self {
        Self {
            master_volume: config.master_volume,
            weather_volume: config.weather_volume,
            sfx_volume: config.sfx_volume,
            music_volume: config.music_volume,
            ambient_volume: config.ambient_volume,
            ui_volume: config.ui_volume,
            mute_on_unfocus: config.mute_on_unfocus,
            unfocused_muted: false,
        }
    }

    #[inline]
    pub fn effective_master(&self) -> f32 {
        if self.unfocused_muted {
            0.0
        } else {
            self.master_volume
        }
    }
}
