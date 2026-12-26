use bevy::{
    asset::Assets,
    audio::{
        AudioLoader, AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, Decodable,
        DefaultSpatialScale, GlobalVolume, Pitch, PlaybackMode, PlaybackSettings, SpatialAudioSink,
        SpatialListener, SpatialScale,
    },
    ecs::system::SystemParam,
    prelude::*,
    transform::TransformSystems,
};
use rodio::{
    DeviceSinkBuilder, MixerDeviceSink, Player, Source, SpatialPlayer,
    cpal::traits::{DeviceTrait, HostTrait},
};

/// Public resource exposing detected OS audio output devices and the user's selected device.
///
/// `selected_device = None` tracks the OS default output device automatically (switching live
/// if the user changes output device in Windows Sound Mixer while the game is running).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct UnderwaterMuffled;

#[derive(Resource, Debug, Clone, Default)]
pub struct AudioOutputDevices {
    /// `None` = follow OS System Default automatically; `Some(name)` = pin a specific device.
    pub selected_device: Option<String>,
    /// Last enumerated list of OS audio output device names.
    pub available_devices: Vec<String>,
    /// Name of the device currently bound to the active `MixerDeviceSink`.
    pub active_device_name: Option<String>,
    /// Incremented/set when the user explicitly requests a switch.
    pub dirty: bool,
}

fn device_display_name(dev: &rodio::cpal::Device) -> Option<String> {
    dev.description()
        .ok()
        .map(|d| d.name().trim().to_string())
        .filter(|s| !s.is_empty())
}

impl AudioOutputDevices {
    pub fn with_selected(selected: Option<String>) -> Self {
        let mut s = Self {
            selected_device: selected,
            available_devices: Vec::new(),
            active_device_name: None,
            dirty: false,
        };
        s.refresh();
        s
    }

    /// Re-enumerates available OS audio output devices (preserving non-empty unique names).
    pub fn refresh(&mut self) {
        let host = rodio::cpal::default_host();
        let mut list = Vec::new();
        if let Ok(devices) = host.output_devices() {
            for dev in devices {
                if let Some(name) = device_display_name(&dev)
                    && !list.iter().any(|n: &String| n == &name)
                {
                    list.push(name);
                }
            }
        }
        self.available_devices = list;
    }

    /// Cycles forward: `System Default -> dev[0] -> dev[1] -> ... -> System Default`.
    pub fn cycle_next(&mut self) {
        self.refresh();
        if self.available_devices.is_empty() {
            self.selected_device = None;
            self.dirty = true;
            return;
        }
        self.selected_device = match &self.selected_device {
            None => Some(self.available_devices[0].clone()),
            Some(cur) => {
                if let Some(pos) = self.available_devices.iter().position(|d| d == cur) {
                    if pos + 1 < self.available_devices.len() {
                        Some(self.available_devices[pos + 1].clone())
                    } else {
                        None
                    }
                } else {
                    Some(self.available_devices[0].clone())
                }
            }
        };
        self.dirty = true;
    }

    /// Cycles backward: `System Default -> dev[last] -> ... -> dev[0] -> System Default`.
    pub fn cycle_prev(&mut self) {
        self.refresh();
        if self.available_devices.is_empty() {
            self.selected_device = None;
            self.dirty = true;
            return;
        }
        self.selected_device = match &self.selected_device {
            None => Some(self.available_devices[self.available_devices.len() - 1].clone()),
            Some(cur) => {
                if let Some(pos) = self.available_devices.iter().position(|d| d == cur) {
                    if pos > 0 {
                        Some(self.available_devices[pos - 1].clone())
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
        };
        self.dirty = true;
    }

    /// Concise display label truncated nicely for the Settings stepper widget.
    pub fn display_label(&self, default_label: &str) -> String {
        let raw = self.selected_device.as_deref().unwrap_or(default_label);
        truncate_device_label(raw, 28)
    }
}

fn truncate_device_label(name: &str, max_chars: usize) -> String {
    let count = name.chars().count();
    if count <= max_chars {
        return name.to_string();
    }
    let keep = max_chars.saturating_sub(3);
    let mut out: String = name.chars().take(keep).collect();
    out.push_str("...");
    out
}

fn current_default_device_name() -> Option<String> {
    rodio::cpal::default_host()
        .default_output_device()
        .and_then(|d| device_display_name(&d))
}

fn open_sink_for_selection(selected: Option<&str>) -> (Option<MixerDeviceSink>, Option<String>) {
    let host = rodio::cpal::default_host();

    if let Some(target_name) = selected
        && let Ok(devices) = host.output_devices()
    {
        for dev in devices {
            if let Some(name) = device_display_name(&dev)
                && name == target_name
            {
                match DeviceSinkBuilder::from_device(dev).and_then(|b| b.open_stream()) {
                    Ok(mut sink) => {
                        sink.log_on_drop(false);
                        return (Some(sink), Some(name));
                    }
                    Err(err) => {
                        warn!(
                            "Failed to open audio output device '{target_name}': {err}. Falling back to default."
                        );
                    }
                }
                break;
            }
        }
        warn!(
            "Selected audio output device '{target_name}' not found. Falling back to system default."
        );
    }

    let default_name = current_default_device_name();
    let stream = DeviceSinkBuilder::open_default_sink()
        .inspect_err(|err| {
            warn!("No audio output device available: {err}");
        })
        .map(|mut s| {
            s.log_on_drop(false);
            s
        })
        .ok();
    let active = if stream.is_some() { default_name } else { None };
    (stream, active)
}

#[derive(Resource)]
struct SwitchableAudioOutput {
    stream: Option<MixerDeviceSink>,
}

#[derive(Component, Default)]
struct SwitchablePlaybackDespawnMarker;

#[derive(Component, Default)]
struct SwitchablePlaybackRemoveMarker;

#[derive(SystemSet, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct SwitchableAudioPlaybackSystems;

#[derive(SystemParam)]
struct EarPositions<'w, 's> {
    query: Query<'w, 's, (Entity, &'static GlobalTransform, &'static SpatialListener)>,
}

impl<'w, 's> EarPositions<'w, 's> {
    fn get(&self) -> (Vec3, Vec3) {
        self.query
            .iter()
            .next()
            .map(|(_, transform, settings)| {
                (
                    transform.transform_point(settings.left_ear_offset),
                    transform.transform_point(settings.right_ear_offset),
                )
            })
            .unwrap_or_else(|| {
                let settings = SpatialListener::default();
                (settings.left_ear_offset, settings.right_ear_offset)
            })
    }
}

/// Drop-in replacement for `bevy::audio::AudioPlugin` supporting live OS audio output device
/// selection and automatic tracking of Windows/OS default device changes.
///
/// Use with `DefaultPlugins.build().disable::<bevy::audio::AudioPlugin>()`.
pub struct SwitchableAudioOutputPlugin {
    pub global_volume: GlobalVolume,
    pub default_spatial_scale: SpatialScale,
}

impl Default for SwitchableAudioOutputPlugin {
    fn default() -> Self {
        Self {
            global_volume: GlobalVolume::default(),
            default_spatial_scale: SpatialScale::default(),
        }
    }
}

impl Plugin for SwitchableAudioOutputPlugin {
    fn build(&self, app: &mut App) {
        let initial_selected = app
            .world()
            .get_resource::<crate::core::LocalConfig>()
            .and_then(|cfg| cfg.audio_output_device.clone());

        let mut devices_res = AudioOutputDevices::with_selected(initial_selected.clone());
        let (stream, active_name) = open_sink_for_selection(initial_selected.as_deref());
        devices_res.active_device_name = active_name;

        app.insert_resource(self.global_volume)
            .insert_resource(DefaultSpatialScale(self.default_spatial_scale))
            .insert_resource(devices_res)
            .insert_resource(SwitchableAudioOutput { stream })
            .configure_sets(
                PostUpdate,
                SwitchableAudioPlaybackSystems.after(TransformSystems::Propagate),
            )
            .add_systems(
                PostUpdate,
                (
                    sync_audio_output_device,
                    play_queued_audio_system::<AudioSource>,
                    cleanup_finished_audio::<AudioSource>,
                    play_queued_audio_system::<Pitch>,
                    cleanup_finished_audio::<Pitch>,
                    update_emitter_positions,
                    update_listener_positions,
                )
                    .chain()
                    .in_set(SwitchableAudioPlaybackSystems),
            )
            .init_asset::<AudioSource>()
            .init_asset_loader::<AudioLoader>()
            .init_asset::<Pitch>();
    }
}

fn attach_decoder_to_player<S: Decodable>(
    audio_source: &S,
    settings: &PlaybackSettings,
    override_start_pos: Option<std::time::Duration>,
    muffled: bool,
) -> Box<dyn Source + Send>
where
    S::Decoder: 'static,
{
    let decoder = audio_source.decoder();
    let start_position = override_start_pos.or(settings.start_position);
    let base: Box<dyn Source + Send> = match settings.mode {
        PlaybackMode::Loop => match (settings.start_position, settings.duration) {
            (Some(sp), Some(dur)) => Box::new(
                decoder
                    .skip_duration(sp)
                    .take_duration(dur)
                    .repeat_infinite(),
            ),
            (Some(sp), None) => Box::new(decoder.skip_duration(sp).repeat_infinite()),
            (None, Some(dur)) => Box::new(decoder.take_duration(dur).repeat_infinite()),
            (None, None) => Box::new(decoder.repeat_infinite()),
        },
        PlaybackMode::Once | PlaybackMode::Despawn | PlaybackMode::Remove => {
            match (start_position, settings.duration) {
                (Some(sp), Some(dur)) => Box::new(decoder.skip_duration(sp).take_duration(dur)),
                (Some(sp), None) => Box::new(decoder.skip_duration(sp)),
                (None, Some(dur)) => Box::new(decoder.take_duration(dur)),
                (None, None) => Box::new(decoder),
            }
        }
    };
    if muffled {
        Box::new(base.low_pass(1450))
    } else {
        base
    }
}

fn sync_audio_output_device(
    time: Res<Time<Real>>,
    mut devices: ResMut<AudioOutputDevices>,
    mut output: ResMut<SwitchableAudioOutput>,
    audio_sources: Res<Assets<AudioSource>>,
    ear_positions: EarPositions,
    default_spatial_scale: Res<DefaultSpatialScale>,
    active_nonspatial: Query<(
        Entity,
        &AudioPlayer<AudioSource>,
        &PlaybackSettings,
        &AudioSink,
        Has<UnderwaterMuffled>,
    )>,
    active_spatial: Query<(
        Entity,
        &AudioPlayer<AudioSource>,
        &PlaybackSettings,
        Option<&GlobalTransform>,
        &SpatialAudioSink,
        Has<UnderwaterMuffled>,
    )>,
    mut poll_timer: Local<f32>,
    mut commands: Commands,
) {
    let mut should_switch = devices.dirty;
    if should_switch {
        devices.dirty = false;
    }

    // When following System Default, periodically detect OS default output changes
    // (e.g., plugging in headphones and changing output in Windows Sound Mixer).
    if !should_switch && devices.selected_device.is_none() {
        *poll_timer += time.delta_secs();
        if *poll_timer >= 3.0 {
            *poll_timer = 0.0;
            let os_default = current_default_device_name();
            if os_default.is_some() && os_default != devices.active_device_name {
                info!(
                    "Detected OS default audio output change: {:?} -> {:?}",
                    devices.active_device_name, os_default
                );
                devices.refresh();
                should_switch = true;
            }
        }
    }

    if !should_switch {
        return;
    }

    let (new_stream, active_name) = open_sink_for_selection(devices.selected_device.as_deref());
    let Some(new_stream) = new_stream else {
        warn!("Could not switch audio output device; keeping current stream.");
        return;
    };

    let new_mixer = new_stream.mixer();
    let (left_ear, right_ear) = ear_positions.get();

    // Seamlessly re-attach active non-spatial sinks (music, ambience, weather loops)
    // to the new output mixer preserving volume, speed, paused, muted, and position.
    for (entity, source_handle, settings, old_sink, muffled) in &active_nonspatial {
        let Some(audio_source) = audio_sources.get(&source_handle.0) else {
            continue;
        };
        let pos = old_sink.position();
        let vol = old_sink.volume();
        let spd = old_sink.speed();
        let paused = old_sink.is_paused();
        let muted = old_sink.is_muted();

        let override_pos = if matches!(settings.mode, PlaybackMode::Loop) {
            None
        } else {
            Some(pos)
        };

        let player = Player::connect_new(new_mixer);
        player.append(attach_decoder_to_player(
            audio_source,
            settings,
            override_pos,
            muffled,
        ));
        let mut new_sink = AudioSink::new(player);
        new_sink.set_speed(spd);
        new_sink.set_volume(vol);
        if muted {
            new_sink.mute();
        }
        if paused {
            new_sink.pause();
        }
        old_sink.stop();
        commands.entity(entity).insert(new_sink);
    }

    // Seamlessly re-attach active spatial sinks to the new output mixer.
    for (entity, source_handle, settings, maybe_tf, old_sink, muffled) in &active_spatial {
        let Some(audio_source) = audio_sources.get(&source_handle.0) else {
            continue;
        };
        let pos = old_sink.position();
        let vol = old_sink.volume();
        let spd = old_sink.speed();
        let paused = old_sink.is_paused();
        let muted = old_sink.is_muted();
        let scale = settings.spatial_scale.unwrap_or(default_spatial_scale.0).0;
        let emitter_translation = maybe_tf.map_or(Vec3::ZERO, |t| t.translation() * scale);

        let override_pos = if matches!(settings.mode, PlaybackMode::Loop) {
            None
        } else {
            Some(pos)
        };

        let player = SpatialPlayer::connect_new(
            new_mixer,
            emitter_translation.into(),
            (left_ear * scale).into(),
            (right_ear * scale).into(),
        );
        player.append(attach_decoder_to_player(
            audio_source,
            settings,
            override_pos,
            muffled,
        ));
        let mut new_sink = SpatialAudioSink::new(player);
        new_sink.set_speed(spd);
        new_sink.set_volume(vol);
        if muted {
            new_sink.mute();
        }
        if paused {
            new_sink.pause();
        }
        old_sink.stop();
        commands.entity(entity).insert(new_sink);
    }

    output.stream = Some(new_stream);
    devices.active_device_name = active_name;
    info!(
        "Switched audio output device to {:?}",
        devices.active_device_name
    );
}

fn play_queued_audio_system<S: Asset + Decodable>(
    audio_output: Res<SwitchableAudioOutput>,
    audio_sources: Res<Assets<S>>,
    global_volume: Res<GlobalVolume>,
    query_nonplaying: Query<
        (
            Entity,
            &AudioPlayer<S>,
            &PlaybackSettings,
            Option<&GlobalTransform>,
            Has<UnderwaterMuffled>,
        ),
        (Without<AudioSink>, Without<SpatialAudioSink>),
    >,
    ear_positions: EarPositions,
    default_spatial_scale: Res<DefaultSpatialScale>,
    mut commands: Commands,
) where
    S::Decoder: 'static,
{
    let Some(stream) = audio_output.stream.as_ref() else {
        return;
    };
    let mixer = stream.mixer();

    for (entity, source_handle, settings, maybe_emitter_transform, muffled) in &query_nonplaying {
        let Some(audio_source) = audio_sources.get(&source_handle.0) else {
            continue;
        };
        if settings.spatial {
            let (left_ear, right_ear) = ear_positions.get();
            let scale = settings.spatial_scale.unwrap_or(default_spatial_scale.0).0;
            let emitter_translation =
                maybe_emitter_transform.map_or(Vec3::ZERO, |t| t.translation() * scale);

            let player = SpatialPlayer::connect_new(
                mixer,
                emitter_translation.into(),
                (left_ear * scale).into(),
                (right_ear * scale).into(),
            );
            player.append(attach_decoder_to_player(
                audio_source,
                settings,
                None,
                muffled,
            ));

            let mut sink = SpatialAudioSink::new(player);
            if settings.muted {
                sink.mute();
            }
            sink.set_speed(settings.speed);
            sink.set_volume(settings.volume * global_volume.volume);
            if settings.paused {
                sink.pause();
            }
            match settings.mode {
                PlaybackMode::Loop | PlaybackMode::Once => commands.entity(entity).insert(sink),
                PlaybackMode::Despawn => commands
                    .entity(entity)
                    .insert((sink, SwitchablePlaybackDespawnMarker)),
                PlaybackMode::Remove => commands
                    .entity(entity)
                    .insert((sink, SwitchablePlaybackRemoveMarker)),
            };
        } else {
            let player = Player::connect_new(mixer);
            player.append(attach_decoder_to_player(
                audio_source,
                settings,
                None,
                muffled,
            ));

            let mut sink = AudioSink::new(player);
            if settings.muted {
                sink.mute();
            }
            sink.set_speed(settings.speed);
            sink.set_volume(settings.volume * global_volume.volume);
            if settings.paused {
                sink.pause();
            }
            match settings.mode {
                PlaybackMode::Loop | PlaybackMode::Once => commands.entity(entity).insert(sink),
                PlaybackMode::Despawn => commands
                    .entity(entity)
                    .insert((sink, SwitchablePlaybackDespawnMarker)),
                PlaybackMode::Remove => commands
                    .entity(entity)
                    .insert((sink, SwitchablePlaybackRemoveMarker)),
            };
        }
    }
}

fn cleanup_finished_audio<T: Decodable + Asset>(
    mut commands: Commands,
    query_nonspatial_despawn: Query<
        (Entity, &AudioSink),
        (With<SwitchablePlaybackDespawnMarker>, With<AudioPlayer<T>>),
    >,
    query_spatial_despawn: Query<
        (Entity, &SpatialAudioSink),
        (With<SwitchablePlaybackDespawnMarker>, With<AudioPlayer<T>>),
    >,
    query_nonspatial_remove: Query<
        (Entity, &AudioSink),
        (With<SwitchablePlaybackRemoveMarker>, With<AudioPlayer<T>>),
    >,
    query_spatial_remove: Query<
        (Entity, &SpatialAudioSink),
        (With<SwitchablePlaybackRemoveMarker>, With<AudioPlayer<T>>),
    >,
) {
    for (entity, sink) in &query_nonspatial_despawn {
        if sink.empty() {
            commands.entity(entity).despawn();
        }
    }
    for (entity, sink) in &query_spatial_despawn {
        if sink.empty() {
            commands.entity(entity).despawn();
        }
    }
    for (entity, sink) in &query_nonspatial_remove {
        if sink.empty() {
            commands.entity(entity).remove::<(
                AudioPlayer<T>,
                AudioSink,
                PlaybackSettings,
                SwitchablePlaybackRemoveMarker,
            )>();
        }
    }
    for (entity, sink) in &query_spatial_remove {
        if sink.empty() {
            commands.entity(entity).remove::<(
                AudioPlayer<T>,
                SpatialAudioSink,
                PlaybackSettings,
                SwitchablePlaybackRemoveMarker,
            )>();
        }
    }
}

fn update_emitter_positions(
    mut emitters: Query<
        (&GlobalTransform, &SpatialAudioSink, &PlaybackSettings),
        Or<(Changed<GlobalTransform>, Changed<PlaybackSettings>)>,
    >,
    default_spatial_scale: Res<DefaultSpatialScale>,
) {
    for (transform, sink, settings) in emitters.iter_mut() {
        let scale = settings.spatial_scale.unwrap_or(default_spatial_scale.0).0;
        let translation = transform.translation() * scale;
        sink.set_emitter_position(translation);
    }
}

fn update_listener_positions(
    mut emitters: Query<(&SpatialAudioSink, &PlaybackSettings)>,
    changed_listener: Query<
        (),
        (
            Or<(
                Changed<SpatialListener>,
                Changed<GlobalTransform>,
                Changed<PlaybackSettings>,
            )>,
            With<SpatialListener>,
        ),
    >,
    ear_positions: EarPositions,
    default_spatial_scale: Res<DefaultSpatialScale>,
) {
    if !default_spatial_scale.is_changed() && changed_listener.is_empty() {
        return;
    }
    let (left_ear, right_ear) = ear_positions.get();
    for (sink, settings) in emitters.iter_mut() {
        let scale = settings.spatial_scale.unwrap_or(default_spatial_scale.0).0;
        sink.set_ears_position(left_ear * scale, right_ear * scale);
    }
}
