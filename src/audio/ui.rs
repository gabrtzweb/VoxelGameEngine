use crate::menu::{HeldInventoryItem, MenuState};
use bevy::{
    audio::{AudioPlayer, PlaybackSettings, Volume},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::Button,
};

/// Types of cohesive Dark-Iron user interface tactile audio feedback.
#[derive(Event, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiSound {
    Click,
    Hover,
    Confirm,
    Back,
    TabSwitch,
    OpenMenu,
    CloseMenu,
    SlotPick,
    SlotPlace,
    Error,
}

impl UiSound {
    pub const ALL: [UiSound; 10] = [
        Self::Click,
        Self::Hover,
        Self::Confirm,
        Self::Back,
        Self::TabSwitch,
        Self::OpenMenu,
        Self::CloseMenu,
        Self::SlotPick,
        Self::SlotPlace,
        Self::Error,
    ];

    pub const fn asset_path(self) -> &'static str {
        match self {
            Self::Click => "sounds/ui/click.wav",
            Self::Hover => "sounds/ui/hover.wav",
            Self::Confirm => "sounds/ui/confirm.wav",
            Self::Back => "sounds/ui/back.wav",
            Self::TabSwitch => "sounds/ui/tab.wav",
            Self::OpenMenu => "sounds/ui/open.wav",
            Self::CloseMenu => "sounds/ui/close.wav",
            Self::SlotPick => "sounds/ui/slot_pick.wav",
            Self::SlotPlace => "sounds/ui/slot_place.wav",
            Self::Error => "sounds/ui/error.wav",
        }
    }

    const fn base_gain(self) -> f32 {
        match self {
            Self::Hover => 0.12,
            Self::SlotPick | Self::SlotPlace => 0.25,
            Self::OpenMenu | Self::CloseMenu | Self::TabSwitch => 0.23,
            Self::Click | Self::Back | Self::Confirm | Self::Error => 0.30,
        }
    }

    const fn uses_subtle_pitch(self) -> bool {
        matches!(
            self,
            Self::Click | Self::Hover | Self::SlotPick | Self::SlotPlace
        )
    }
}

pub type PlayUiSoundEvent = UiSound;

#[derive(Resource)]
struct UiAudioCache {
    click: Handle<AudioSource>,
    hover: Handle<AudioSource>,
    confirm: Handle<AudioSource>,
    back: Handle<AudioSource>,
    tab_switch: Handle<AudioSource>,
    open_menu: Handle<AudioSource>,
    close_menu: Handle<AudioSource>,
    slot_pick: Handle<AudioSource>,
    slot_place: Handle<AudioSource>,
    error: Handle<AudioSource>,
}

impl UiAudioCache {
    fn get(&self, sound: UiSound) -> Handle<AudioSource> {
        match sound {
            UiSound::Click => self.click.clone(),
            UiSound::Hover => self.hover.clone(),
            UiSound::Confirm => self.confirm.clone(),
            UiSound::Back => self.back.clone(),
            UiSound::TabSwitch => self.tab_switch.clone(),
            UiSound::OpenMenu => self.open_menu.clone(),
            UiSound::CloseMenu => self.close_menu.clone(),
            UiSound::SlotPick => self.slot_pick.clone(),
            UiSound::SlotPlace => self.slot_place.clone(),
            UiSound::Error => self.error.clone(),
        }
    }
}

impl FromWorld for UiAudioCache {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();
        Self {
            click: asset_server.load(UiSound::Click.asset_path()),
            hover: asset_server.load(UiSound::Hover.asset_path()),
            confirm: asset_server.load(UiSound::Confirm.asset_path()),
            back: asset_server.load(UiSound::Back.asset_path()),
            tab_switch: asset_server.load(UiSound::TabSwitch.asset_path()),
            open_menu: asset_server.load(UiSound::OpenMenu.asset_path()),
            close_menu: asset_server.load(UiSound::CloseMenu.asset_path()),
            slot_pick: asset_server.load(UiSound::SlotPick.asset_path()),
            slot_place: asset_server.load(UiSound::SlotPlace.asset_path()),
            error: asset_server.load(UiSound::Error.asset_path()),
        }
    }
}

pub struct UiAudioPlugin;

impl Plugin for UiAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiAudioCache>()
            .add_observer(handle_play_ui_sound)
            .add_systems(
                Update,
                (
                    detect_button_click_sound,
                    detect_button_hover_sound,
                    detect_menu_transition_sound,
                    detect_inventory_slot_sound,
                ),
            );
    }
}

fn handle_play_ui_sound(
    trigger: On<UiSound>,
    cache: Res<UiAudioCache>,
    audio_settings: Option<Res<crate::audio::AudioSettings>>,
    mut rng_state: Local<u64>,
    mut commands: Commands,
) {
    let sound = *trigger.event();
    let ui_vol = audio_settings.as_deref().map_or(0.8, |s| s.ui_volume);
    let master_vol = audio_settings
        .as_deref()
        .map_or(0.85, |s| s.effective_master());
    let final_vol = (ui_vol * master_vol * sound.base_gain()).clamp(0.0, 1.0);
    if final_vol <= 0.001 {
        return;
    }

    let speed = if sound.uses_subtle_pitch() {
        if *rng_state == 0 {
            *rng_state = 0x517C_C1B7_2722_0A95;
        }
        0.97 + crate::core::FastRng::step_f32(&mut rng_state) * 0.06
    } else {
        1.0
    };

    commands.spawn((
        AudioPlayer::new(cache.get(sound)),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(final_vol))
            .with_speed(speed),
    ));
}

fn detect_button_click_sound(
    mouse: Res<ButtonInput<MouseButton>>,
    menu_state: Option<Res<State<MenuState>>>,
    buttons_query: Query<(&Hovered, Has<Pressed>), With<Button>>,
    mut commands: Commands,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    // Never play generic UI click sounds during gameplay or inside the Inventory / Creative menu
    if menu_state.is_some_and(|s| matches!(*s.get(), MenuState::None | MenuState::Inventory)) {
        return;
    }

    for (hovered, is_pressed) in &buttons_query {
        if hovered.get() || is_pressed {
            commands.trigger(UiSound::Click);
            break;
        }
    }
}

fn detect_button_hover_sound(
    time: Res<Time<Real>>,
    mut cursor_moved: MessageReader<CursorMoved>,
    menu_state: Option<Res<State<MenuState>>>,
    buttons_query: Query<(Entity, &Hovered), With<Button>>,
    mut last_hovered: Local<Option<Entity>>,
    mut cooldown: Local<f32>,
    mut commands: Commands,
) {
    *cooldown = (*cooldown - time.delta_secs()).max(0.0);

    if menu_state.is_some_and(|s| *s.get() == MenuState::None) {
        cursor_moved.clear();
        *last_hovered = None;
        return;
    }

    if cursor_moved.is_empty() {
        return;
    }
    cursor_moved.clear();

    let currently_hovered = buttons_query
        .iter()
        .find_map(|(e, h)| if h.get() { Some(e) } else { None });

    if currently_hovered != *last_hovered {
        if currently_hovered.is_some() && *cooldown <= 0.0 {
            commands.trigger(UiSound::Hover);
            *cooldown = 0.045;
        }
        *last_hovered = currently_hovered;
    }
}

fn is_menu_bar_tab(state: MenuState) -> bool {
    matches!(
        state,
        MenuState::Inventory
            | MenuState::Skills
            | MenuState::Journal
            | MenuState::Quests
            | MenuState::WorldMap
            | MenuState::Settings
            | MenuState::Pause
            | MenuState::Controls
    )
}

fn detect_menu_transition_sound(
    menu_state: Option<Res<State<MenuState>>>,
    mut prev_state: Local<Option<MenuState>>,
    mut commands: Commands,
) {
    let Some(state) = menu_state else {
        return;
    };
    let current = *state.get();
    let Some(prev) = *prev_state else {
        *prev_state = Some(current);
        return;
    };
    if prev == current {
        return;
    }
    *prev_state = Some(current);

    let is_transition_screen = |s: MenuState| {
        matches!(
            s,
            MenuState::MainMenu | MenuState::Loading | MenuState::RaceSelection
        )
    };
    if is_transition_screen(prev) || is_transition_screen(current) {
        return;
    }

    if prev == MenuState::None && current != MenuState::None {
        commands.trigger(UiSound::OpenMenu);
    } else if prev != MenuState::None && current == MenuState::None {
        commands.trigger(UiSound::CloseMenu);
    } else if is_menu_bar_tab(prev) && is_menu_bar_tab(current) {
        commands.trigger(UiSound::TabSwitch);
    }
}

fn detect_inventory_slot_sound(
    menu_state: Option<Res<State<MenuState>>>,
    held: Option<Res<HeldInventoryItem>>,
    mut prev_held: Local<Option<crate::world::Voxel>>,
    mut initialized: Local<bool>,
    mut commands: Commands,
) {
    let Some(held_res) = held else {
        return;
    };
    if !*initialized {
        *prev_held = held_res.voxel;
        *initialized = true;
        return;
    }
    if !held_res.is_changed() {
        return;
    }
    let current = held_res.voxel;
    let prev = *prev_held;
    *prev_held = current;

    if !menu_state.is_some_and(|s| *s.get() == MenuState::Inventory) {
        return;
    }

    match (prev, current) {
        (None, Some(_)) => commands.trigger(UiSound::SlotPick),
        (Some(_), None) => commands.trigger(UiSound::SlotPlace),
        (Some(a), Some(b)) if a != b => commands.trigger(UiSound::SlotPlace),
        _ => {}
    }
}
