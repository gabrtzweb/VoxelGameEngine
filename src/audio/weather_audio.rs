use bevy::{
    audio::{AudioPlayer, AudioSink, PlaybackSettings, Volume},
    prelude::*,
};

use super::settings::AudioSettings;
use crate::environment::weather::{TriggerThunderEvent, WeatherManager, WindState};
use crate::player::PlayerEnvironmentStatus;

#[derive(Component)]
pub struct RainAudioLoop;

#[derive(Component)]
pub struct WindAudioLoop;

#[derive(Component)]
pub struct SnowAudioLoop;

#[derive(Component)]
pub struct SandstormAudioLoop;

/// Acoustic thunderclap waiting for speed-of-sound physical arrival.
#[derive(Debug, Clone)]
pub struct PendingThunder {
    pub delay: f32,
    pub distance: f32,
}

#[derive(Resource, Default)]
pub struct PendingThunderQueue(pub Vec<PendingThunder>);

/// Audio handles library for environmental phenomena.
#[derive(Resource)]
pub struct WeatherSoundAssets {
    pub rain_loop: Handle<AudioSource>,
    pub wind_loop: Handle<AudioSource>,
    pub snow_loop: Handle<AudioSource>,
    pub sandstorm_loop: Handle<AudioSource>,

    pub lightning_impacts: [Handle<AudioSource>; 3],
    pub thunders_near: [Handle<AudioSource>; 3],
    pub thunders_mid: [Handle<AudioSource>; 3],
    pub thunders_far: [Handle<AudioSource>; 3],
}

pub struct WeatherAudioPlugin;

impl Plugin for WeatherAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingThunderQueue>()
            .add_systems(Startup, setup_weather_audio)
            .add_observer(queue_lightning_thunder)
            .add_systems(Update, (update_weather_audio_loops, tick_thunder_queue));
    }
}

fn setup_weather_audio(mut commands: Commands, asset_server: Res<AssetServer>) {
    let rain_loop = asset_server.load("sounds/weather/rain1.ogg");
    let wind_loop = asset_server.load("sounds/weather/wary_wind1.ogg");
    let snow_loop = asset_server.load("sounds/weather/snow-01.ogg");
    let sandstorm_loop = asset_server.load("sounds/weather/sandstorm-01.ogg");

    let lightning_impacts = [
        asset_server.load("sounds/weather/lightning_impact1.ogg"),
        asset_server.load("sounds/weather/lightning_impact2.ogg"),
        asset_server.load("sounds/weather/lightning_impact3.ogg"),
    ];

    let thunders_near = [
        asset_server.load("sounds/weather/thunder1.ogg"),
        asset_server.load("sounds/weather/thunder2.ogg"),
        asset_server.load("sounds/weather/thunder3.ogg"),
    ];

    let thunders_mid = [
        asset_server.load("sounds/weather/thunder1_long.ogg"),
        asset_server.load("sounds/weather/thunder2_long.ogg"),
        asset_server.load("sounds/weather/thunder3_long.ogg"),
    ];

    let thunders_far = [
        asset_server.load("sounds/weather/thunder1_distance.ogg"),
        asset_server.load("sounds/weather/thunder2_distance.ogg"),
        asset_server.load("sounds/weather/thunder3_distance.ogg"),
    ];

    commands.insert_resource(WeatherSoundAssets {
        rain_loop: rain_loop.clone(),
        wind_loop: wind_loop.clone(),
        snow_loop: snow_loop.clone(),
        sandstorm_loop: sandstorm_loop.clone(),
        lightning_impacts,
        thunders_near,
        thunders_mid,
        thunders_far,
    });

    // Spawn 4 persistent ambient loops with initial 0.0 volume
    commands.spawn((
        RainAudioLoop,
        AudioPlayer(rain_loop),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
    ));

    commands.spawn((
        WindAudioLoop,
        AudioPlayer(wind_loop),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
    ));

    commands.spawn((
        SnowAudioLoop,
        AudioPlayer(snow_loop),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
    ));

    commands.spawn((
        SandstormAudioLoop,
        AudioPlayer(sandstorm_loop),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
    ));
}

/// Dynamically modulates loop audio levels based on live weather intensities and wind speeds.
fn update_weather_audio_loops(
    settings: Res<AudioSettings>,
    world_session: Option<Res<crate::world::WorldSession>>,
    weather: Option<Res<WeatherManager>>,
    wind: Option<Res<WindState>>,
    env_status: Option<Res<PlayerEnvironmentStatus>>,
    mut rain_query: Query<
        &mut AudioSink,
        (
            With<RainAudioLoop>,
            Without<WindAudioLoop>,
            Without<SnowAudioLoop>,
            Without<SandstormAudioLoop>,
        ),
    >,
    mut wind_query: Query<
        &mut AudioSink,
        (
            With<WindAudioLoop>,
            Without<RainAudioLoop>,
            Without<SnowAudioLoop>,
            Without<SandstormAudioLoop>,
        ),
    >,
    mut snow_query: Query<
        &mut AudioSink,
        (
            With<SnowAudioLoop>,
            Without<RainAudioLoop>,
            Without<WindAudioLoop>,
            Without<SandstormAudioLoop>,
        ),
    >,
    mut sand_query: Query<
        &mut AudioSink,
        (
            With<SandstormAudioLoop>,
            Without<RainAudioLoop>,
            Without<WindAudioLoop>,
            Without<SnowAudioLoop>,
        ),
    >,
) {
    let session_active = world_session.as_ref().is_some_and(|s| s.is_active);
    let env_atten = env_status.as_ref().map_or(1.0, |env| {
        if env.is_camera_in_water {
            0.18
        } else {
            (1.0 - env.underground_factor * 0.85).clamp(0.15, 1.0)
        }
    });
    let master = if session_active {
        settings.effective_master() * settings.weather_volume * 0.50 * env_atten
    } else {
        0.0
    };

    let rain_target = weather
        .as_ref()
        .map_or(0.0, |w| w.rain_intensity * 0.90 * master);

    let wind_speed = wind.as_ref().map_or(0.0, |w| w.current_wind.length());
    let wind_target = ((wind_speed / 9.0).clamp(0.0, 1.0) * 0.70 * master).max(
        weather.as_ref().map_or(0.0, |w| {
            if w.current.is_storm() {
                0.45 * master
            } else {
                0.0
            }
        }),
    );

    let snow_target = weather
        .as_ref()
        .map_or(0.0, |w| w.snow_intensity * 0.65 * master);

    let sand_target = weather
        .as_ref()
        .map_or(0.0, |w| w.dust_intensity * 0.85 * master);

    let update_loop_sink = |sink: &mut AudioSink, vol: f32| {
        if vol <= 0.0001 {
            sink.set_volume(Volume::Linear(0.0));
            if !sink.is_paused() {
                sink.pause();
            }
        } else {
            sink.set_volume(Volume::Linear(vol));
            if sink.is_paused() {
                sink.play();
            }
        }
    };

    for mut sink in &mut rain_query {
        update_loop_sink(&mut sink, rain_target);
    }

    for mut sink in &mut wind_query {
        update_loop_sink(&mut sink, wind_target);
    }

    for mut sink in &mut snow_query {
        update_loop_sink(&mut sink, snow_target);
    }

    for mut sink in &mut sand_query {
        update_loop_sink(&mut sink, sand_target);
    }
}

/// Receives strike events from the lightning system and schedules speed-of-sound acoustic arrival.
fn queue_lightning_thunder(
    trigger: On<TriggerThunderEvent>,
    mut queue: ResMut<PendingThunderQueue>,
) {
    let ev = trigger.event();
    // Physical speed of sound: ~343 m/s. Min delay 0.08s, capped at 4.5s.
    let delay = (ev.distance_to_camera / 343.0).clamp(0.08, 4.5);
    queue.0.push(PendingThunder {
        delay,
        distance: ev.distance_to_camera,
    });
}

/// Advances acoustic delay timers and plays distance-attenuated thunder claps upon soundwave arrival.
fn tick_thunder_queue(
    time: Res<Time>,
    world_session: Option<Res<crate::world::WorldSession>>,
    assets: Option<Res<WeatherSoundAssets>>,
    settings: Res<AudioSettings>,
    env_status: Option<Res<PlayerEnvironmentStatus>>,
    mut queue: ResMut<PendingThunderQueue>,
    mut clip_cursor: Local<usize>,
    mut commands: Commands,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active) {
        if !queue.0.is_empty() {
            queue.0.clear();
        }
        return;
    }
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    let Some(ref sound_assets) = assets else {
        return;
    };
    let env_atten = env_status.as_ref().map_or(1.0, |env| {
        if env.is_camera_in_water {
            0.20
        } else {
            (1.0 - env.underground_factor * 0.80).clamp(0.20, 1.0)
        }
    });
    let master = settings.effective_master() * settings.weather_volume * 0.50 * env_atten;

    queue.0.retain_mut(|thunder| {
        thunder.delay -= dt;
        if thunder.delay <= 0.0 {
            if master <= 0.001 {
                return false;
            }
            let dist = thunder.distance;
            let idx_a = *clip_cursor % 3;
            let idx_b = (*clip_cursor + 1) % 3;
            *clip_cursor = clip_cursor.wrapping_add(1);

            // Pick clip and volume according to physical distance to lightning strike
            if dist < 42.0 {
                // Near Strike (<42m): instantaneous sharp lightning crack + heavy thunder
                let impact_clip = sound_assets.lightning_impacts[idx_a].clone();
                let thunder_clip = sound_assets.thunders_near[idx_b].clone();

                let vol_crack = (1.0 * master).clamp(0.0, 1.0);
                let vol_thunder = (0.95 * master).clamp(0.0, 1.0);

                commands.spawn((
                    AudioPlayer(impact_clip),
                    PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol_crack)),
                ));
                commands.spawn((
                    AudioPlayer(thunder_clip),
                    PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol_thunder)),
                ));
            } else if dist < 110.0 {
                // Medium Distance (42m - 110m): deep rolling prolonged thunder
                let thunder_clip = sound_assets.thunders_mid[idx_a].clone();
                let dist_atten = (1.0 - (dist - 42.0) / 120.0).clamp(0.35, 0.90);
                let vol = (dist_atten * master).clamp(0.0, 1.0);

                commands.spawn((
                    AudioPlayer(thunder_clip),
                    PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol)),
                ));
            } else {
                // Distant Strike (>110m): low muffled acoustic rumble echoing across mountains
                let thunder_clip = sound_assets.thunders_far[idx_b].clone();
                let dist_atten = (1.0 - (dist / 280.0)).clamp(0.15, 0.55);
                let vol = (dist_atten * master).clamp(0.0, 1.0);

                commands.spawn((
                    AudioPlayer(thunder_clip),
                    PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol)),
                ));
            }

            false // Remove from queue
        } else {
            true // Keep waiting
        }
    });
}
