pub mod controls;
pub mod diorama;
pub mod inventory;
pub mod journal;
pub mod loading;
pub mod main_menu;
pub mod menu_bar;
pub mod pause;
pub mod quests;
pub mod race_selection;
pub mod screenshots;
pub mod settings;
pub mod skills;
pub mod text_input;
pub mod theme;

pub use theme::ThemedButton;

use bevy::{
    picking::hover::Hovered,
    post_process::dof::{DepthOfField, DepthOfFieldMode},
    prelude::*,
    ui::Pressed,
    ui_widgets::Button,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    gameplay::BlockIcons,
    player::{InspectorInteraction, PlayerCamera},
    world::Voxel,
};

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MenuState {
    #[default]
    MainMenu,
    RaceSelection,
    Loading,
    None,
    Pause,
    Settings,
    Controls,
    Inventory,
    Skills,
    Quests,
    WorldMap,
    Journal,
    Screenshots,
}

impl MenuState {
    #[inline]
    pub const fn is_in_game_menu(self) -> bool {
        !matches!(
            self,
            Self::None | Self::MainMenu | Self::RaceSelection | Self::Loading
        )
    }

    #[inline]
    pub const fn is_system_menu(self) -> bool {
        matches!(
            self,
            Self::Pause | Self::Settings | Self::Controls | Self::Screenshots
        )
    }

    #[inline]
    pub const fn pauses_simulation(self, pause_mode: MenuPauseMode) -> bool {
        match self {
            Self::Loading => true,
            Self::None | Self::MainMenu | Self::RaceSelection => false,
            Self::Pause | Self::Settings | Self::Controls | Self::Screenshots => {
                matches!(
                    pause_mode,
                    MenuPauseMode::SystemOnly | MenuPauseMode::AllMenus
                )
            }
            Self::Inventory | Self::Skills | Self::Quests | Self::WorldMap | Self::Journal => {
                matches!(pause_mode, MenuPauseMode::AllMenus)
            }
        }
    }

    #[inline]
    pub const fn shows_menu_bar(self, in_active_session: bool) -> bool {
        in_active_session && self.is_in_game_menu()
    }

    #[inline]
    pub const fn is_main_menu_flow(self, return_target: MenuState) -> bool {
        match self {
            Self::MainMenu | Self::RaceSelection => true,
            Self::Settings | Self::Controls | Self::Screenshots => {
                matches!(return_target, Self::MainMenu)
            }
            _ => false,
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuReturnTarget(pub MenuState);

impl Default for MenuReturnTarget {
    fn default() -> Self {
        Self(MenuState::Pause)
    }
}

pub use crate::core::config::{BackgroundDimming, MenuBlurIntensity, MenuPauseMode, ScreenMode};

#[derive(Component)]
pub struct MenuBackdrop;

#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HeldInventoryItem {
    pub voxel: Option<Voxel>,
    pub count: u16,
    pub durability: Option<u16>,
}

#[derive(Component)]
pub struct CustomCursor;

#[derive(Component)]
pub struct CustomCursorHeldIcon;

#[derive(Component)]
pub struct CustomCursorHeldCount;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(dead_code)]
pub enum CursorMode {
    #[default]
    Default,
    PointingHand,
    Grabbing,
    Crosshair,
    IBeam,
    NotAllowed,
    ResizeAll,
    ResizeEw,
    ResizeNs,
    ResizeNesw,
    ResizeNwse,
    Shift,
    Busy,
}

#[derive(Resource, Clone)]
#[allow(dead_code)]
pub struct CursorTextures {
    pub default: Handle<Image>,
    pub pointing_hand: Handle<Image>,
    pub grabbing: Handle<Image>,
    pub crosshair: Handle<Image>,
    pub ibeam: Handle<Image>,
    pub not_allowed: Handle<Image>,
    pub resize_all: Handle<Image>,
    pub resize_ew: Handle<Image>,
    pub resize_ns: Handle<Image>,
    pub resize_nesw: Handle<Image>,
    pub resize_nwse: Handle<Image>,
    pub shift: Handle<Image>,
    pub busy: Handle<Image>,
}

impl CursorTextures {
    pub fn get(&self, mode: CursorMode) -> Handle<Image> {
        match mode {
            CursorMode::Default => self.default.clone(),
            CursorMode::PointingHand => self.pointing_hand.clone(),
            CursorMode::Grabbing => self.grabbing.clone(),
            CursorMode::Crosshair => self.crosshair.clone(),
            CursorMode::IBeam => self.ibeam.clone(),
            CursorMode::NotAllowed => self.not_allowed.clone(),
            CursorMode::ResizeAll => self.resize_all.clone(),
            CursorMode::ResizeEw => self.resize_ew.clone(),
            CursorMode::ResizeNs => self.resize_ns.clone(),
            CursorMode::ResizeNesw => self.resize_nesw.clone(),
            CursorMode::ResizeNwse => self.resize_nwse.clone(),
            CursorMode::Shift => self.shift.clone(),
            CursorMode::Busy => self.busy.clone(),
        }
    }
}

#[derive(Resource)]
pub struct BusyCursorAnimation {
    pub timer: Timer,
    pub frame: usize,
}

impl Default for BusyCursorAnimation {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(0.08, TimerMode::Repeating),
            frame: 0,
        }
    }
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<MenuState>()
            .init_resource::<MenuReturnTarget>()
            .init_resource::<crate::core::CoreRuntimeBridge>()
            .init_resource::<theme::DarkFantasyUiKit>()
            .init_resource::<HeldInventoryItem>()
            .init_resource::<CursorMode>()
            .init_resource::<BusyCursorAnimation>()
            .add_plugins((
                main_menu::MainMenuPlugin,
                diorama::MenuDioramaPlugin,
                race_selection::RaceSelectionMenuPlugin,
                loading::LoadingScreenPlugin,
                pause::PauseMenuPlugin,
                settings::SettingsMenuPlugin,
                controls::ControlsMenuPlugin,
                inventory::InventoryMenuPlugin,
                skills::SkillsMenuPlugin,
                quests::QuestsMenuPlugin,
                journal::JournalMenuPlugin,
                screenshots::ScreenshotsMenuPlugin,
                menu_bar::MenuBarPlugin,
            ))
            .add_systems(Startup, setup_custom_cursor)
            .add_systems(
                Update,
                (
                    handle_menu_key_inputs,
                    manage_cursor_grab_mode,
                    manage_cursor_mode,
                    animate_busy_cursor,
                    update_custom_cursor,
                    sync_camera_fov,
                    manage_menu_blur,
                    manage_menu_time_pause,
                    update_menu_backdrop_color,
                    apply_startup_fullscreen_mode,
                    manage_fullscreen_unfocus_minimize,
                    sync_core_runtime_bridge,
                ),
            )
            .add_systems(
                Update,
                theme::update_fantasy_buttons
                    .run_if(|state: Res<State<MenuState>>| *state.get() != MenuState::None),
            );
    }
}

fn sync_core_runtime_bridge(
    menu_state: Res<State<MenuState>>,
    menu_return: Res<MenuReturnTarget>,
    inspector: Option<Res<InspectorInteraction>>,
    mut bridge: ResMut<crate::core::CoreRuntimeBridge>,
) {
    let current = *menu_state.get();
    let is_inspector_open = inspector.as_ref().is_some_and(|i| i.active);
    let next = crate::core::CoreRuntimeBridge {
        is_gameplay: current == MenuState::None && !is_inspector_open,
        is_menu_open: current != MenuState::None,
        is_main_menu_flow: current.is_main_menu_flow(menu_return.0),
        is_inspector_open,
    };
    if *bridge != next {
        *bridge = next;
    }
}

fn setup_custom_cursor(mut commands: Commands, asset_server: Res<AssetServer>) {
    let textures = CursorTextures {
        default: asset_server.load("textures/interfaces/cursors/default.png"),
        pointing_hand: asset_server.load("textures/interfaces/cursors/pointing_hand.png"),
        grabbing: asset_server.load("textures/interfaces/cursors/grabbing.png"),
        crosshair: asset_server.load("textures/interfaces/cursors/crosshair.png"),
        ibeam: asset_server.load("textures/interfaces/cursors/ibeam.png"),
        not_allowed: asset_server.load("textures/interfaces/cursors/not_allowed.png"),
        resize_all: asset_server.load("textures/interfaces/cursors/resize_all.png"),
        resize_ew: asset_server.load("textures/interfaces/cursors/resize_ew.png"),
        resize_ns: asset_server.load("textures/interfaces/cursors/resize_ns.png"),
        resize_nesw: asset_server.load("textures/interfaces/cursors/resize_nesw.png"),
        resize_nwse: asset_server.load("textures/interfaces/cursors/resize_nwse.png"),
        shift: asset_server.load("textures/interfaces/cursors/shift.png"),
        busy: asset_server.load("textures/interfaces/cursors/busy.png"),
    };

    commands.insert_resource(textures.clone());

    commands.spawn((
        CustomCursor,
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(0.0),
            width: px(64.0),
            height: px(64.0),
            ..default()
        },
        ImageNode {
            image: textures.default,
            ..default()
        },
        GlobalZIndex(10000),
        Visibility::Hidden,
        bevy::picking::Pickable::IGNORE,
    ));

    // Spawn held item icon just below the custom cursor so modals (e.g. GlobalZIndex(450)) never cover it
    commands
        .spawn((
            CustomCursorHeldIcon,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                width: px(52.0),
                height: px(52.0),
                ..default()
            },
            ImageNode::default(),
            Visibility::Hidden,
            GlobalZIndex(9995),
            bevy::picking::Pickable::IGNORE,
        ))
        .with_children(|icon| {
            icon.spawn((
                CustomCursorHeldCount,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                crate::core::text_shadow_default(),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(2.0),
                    bottom: px(1.0),
                    ..default()
                },
                bevy::picking::Pickable::IGNORE,
            ));
        });
}

fn animate_busy_cursor(
    time: Res<Time>,
    cursor_mode: Res<CursorMode>,
    mut animation: ResMut<BusyCursorAnimation>,
) {
    if *cursor_mode == CursorMode::Busy {
        animation.timer.tick(time.delta());
        if animation.timer.just_finished() {
            animation.frame = (animation.frame + 1) % 13;
        }
    } else if animation.frame != 0 {
        animation.frame = 0;
    }
}

fn manage_cursor_mode(
    menu_state: Res<State<MenuState>>,
    held_item: Res<HeldInventoryItem>,
    keyboard: Res<ButtonInput<KeyCode>>,
    buttons_query: Query<(&Hovered, Has<Pressed>), With<Button>>,
    mut cursor_mode: ResMut<CursorMode>,
) {
    if *menu_state.get() == MenuState::None {
        if *cursor_mode != CursorMode::Default {
            *cursor_mode = CursorMode::Default;
        }
        return;
    }

    if *menu_state.get() == MenuState::Loading {
        if *cursor_mode != CursorMode::Busy {
            *cursor_mode = CursorMode::Busy;
        }
        return;
    }

    // Preserve external cursor mode requests (e.g. resize, not allowed); Busy is owned by MenuState::Loading above
    if matches!(
        *cursor_mode,
        CursorMode::ResizeAll
            | CursorMode::ResizeEw
            | CursorMode::ResizeNs
            | CursorMode::ResizeNesw
            | CursorMode::ResizeNwse
            | CursorMode::IBeam
            | CursorMode::Crosshair
            | CursorMode::NotAllowed
    ) {
        return;
    }

    let is_shift = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);
    let is_hovering_button = buttons_query
        .iter()
        .any(|(hovered, pressed)| hovered.get() || pressed);

    let next_mode = if held_item.voxel.is_some() {
        CursorMode::Grabbing
    } else if is_shift && *menu_state.get() == MenuState::Inventory {
        CursorMode::Shift
    } else if is_hovering_button {
        CursorMode::PointingHand
    } else {
        CursorMode::Default
    };

    if *cursor_mode != next_mode {
        *cursor_mode = next_mode;
    }
}

fn handle_menu_key_inputs(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    menu_state: Res<State<MenuState>>,
    menu_return_target: Res<MenuReturnTarget>,
    mut next_state: ResMut<NextState<MenuState>>,
    mut search_query: Option<ResMut<crate::menu::inventory::CreativeSearchQuery>>,
    mut journal_search: Option<ResMut<crate::menu::journal::JournalSearchQuery>>,
    mut pause_saves_ui: Option<ResMut<pause::PauseSavesUiState>>,
    mut journal_view: Option<ResMut<crate::menu::journal::JournalView>>,
    mut settings_detail: Option<ResMut<settings::SettingsDetailOpen>>,
    mut controls_detail: Option<ResMut<controls::ControlsDetailOpen>>,
    waypoints: Option<Res<crate::map::world_map::WorldWaypoints>>,
) {
    if waypoints.as_ref().is_some_and(|w| w.editing_id.is_some()) {
        return;
    }
    let current = *menu_state.get();
    let any_search_focused = search_query.as_ref().is_some_and(|s| s.is_focused)
        || journal_search.as_ref().is_some_and(|s| s.is_focused)
        || pause_saves_ui.as_ref().is_some_and(|s| s.input_focused);

    if keyboard.just_pressed(KeyCode::Escape) {
        if let Some(ref mut js) = journal_search
            && js.is_focused
        {
            js.is_focused = false;
            return;
        }
        if let Some(ref mut ps) = pause_saves_ui
            && ps.input_focused
        {
            ps.input_focused = false;
            return;
        }
        if let Some(ref mut sq) = search_query
            && sq.is_focused
        {
            sq.is_focused = false;
            return;
        }
        match current {
            MenuState::None => next_state.set(MenuState::Pause),
            MenuState::Pause => next_state.set(MenuState::None),
            MenuState::Settings => {
                if let Some(ref mut detail) = settings_detail
                    && detail.0
                {
                    detail.0 = false;
                } else {
                    next_state.set(menu_return_target.0);
                }
            }
            MenuState::Controls => {
                if let Some(ref mut detail) = controls_detail
                    && detail.0
                {
                    detail.0 = false;
                } else {
                    next_state.set(menu_return_target.0);
                }
            }
            MenuState::RaceSelection => next_state.set(MenuState::MainMenu),
            MenuState::Inventory => {
                next_state.set(MenuState::None);
            }
            MenuState::Skills => {
                next_state.set(MenuState::None);
            }
            MenuState::Quests => {
                next_state.set(MenuState::None);
            }
            MenuState::WorldMap => {
                next_state.set(MenuState::None);
            }
            MenuState::Journal => {
                if let Some(ref mut jv) = journal_view
                    && matches!(**jv, crate::menu::journal::JournalView::Detail(_))
                {
                    **jv = crate::menu::journal::JournalView::Hub;
                } else {
                    next_state.set(MenuState::None);
                }
            }
            MenuState::MainMenu | MenuState::Loading | MenuState::Screenshots => {}
        }
    }

    let is_inv = control_settings
        .as_ref()
        .map_or(keyboard.just_pressed(KeyCode::Tab), |c| {
            c.is_action_just_pressed(crate::core::InputAction::Inventory, &keyboard, &mouse)
        });
    if is_inv {
        if any_search_focused {
            return;
        }
        match current {
            MenuState::None => next_state.set(MenuState::Inventory),
            MenuState::Inventory => {
                next_state.set(MenuState::None);
            }
            _ => {}
        }
    }

    let is_skills = control_settings
        .as_ref()
        .map_or(keyboard.just_pressed(KeyCode::KeyH), |c| {
            c.is_action_just_pressed(crate::core::InputAction::Skills, &keyboard, &mouse)
        });
    if is_skills {
        if any_search_focused {
            return;
        }
        match current {
            MenuState::None => next_state.set(MenuState::Skills),
            MenuState::Skills => next_state.set(MenuState::None),
            _ => {}
        }
    }

    let is_quests = control_settings
        .as_ref()
        .map_or(keyboard.just_pressed(KeyCode::KeyK), |c| {
            c.is_action_just_pressed(crate::core::InputAction::Quests, &keyboard, &mouse)
        });
    if is_quests {
        if any_search_focused {
            return;
        }
        match current {
            MenuState::None => next_state.set(MenuState::Quests),
            MenuState::Quests => next_state.set(MenuState::None),
            _ => {}
        }
    }

    let is_map = control_settings
        .as_ref()
        .map_or(keyboard.just_pressed(KeyCode::KeyM), |c| {
            c.is_action_just_pressed(crate::core::InputAction::WorldMap, &keyboard, &mouse)
        });
    if is_map {
        if any_search_focused {
            return;
        }
        match current {
            MenuState::None => next_state.set(MenuState::WorldMap),
            MenuState::WorldMap => next_state.set(MenuState::None),
            _ => {}
        }
    }

    let is_journal = control_settings
        .as_ref()
        .map_or(keyboard.just_pressed(KeyCode::KeyJ), |c| {
            c.is_action_just_pressed(crate::core::InputAction::Journal, &keyboard, &mouse)
        });
    if is_journal {
        if any_search_focused {
            return;
        }
        match current {
            MenuState::None => next_state.set(MenuState::Journal),
            MenuState::Journal => next_state.set(MenuState::None),
            _ => {}
        }
    }
}

fn manage_cursor_grab_mode(
    menu_state: Res<State<MenuState>>,
    inspector: Res<InspectorInteraction>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    cursor_options: Option<Single<&mut CursorOptions>>,
) {
    let settings_changed = local_config.as_ref().is_some_and(|s| s.is_changed());
    if !menu_state.is_changed() && !inspector.is_changed() && !settings_changed {
        return;
    }

    let Some(cursor_options) = cursor_options else {
        return;
    };
    let mut cursor_options = cursor_options.into_inner();

    let unlock_borderless = local_config.as_ref().is_some_and(|s| {
        s.screen_mode_enum() == ScreenMode::BorderlessFullscreen && !s.mouse_lock_borderless
    });

    let (target_visible, target_grab) = if *menu_state.get() != MenuState::None {
        let grab = if unlock_borderless {
            CursorGrabMode::None
        } else {
            CursorGrabMode::Confined
        };
        (false, grab)
    } else if inspector.active {
        (true, CursorGrabMode::None)
    } else {
        (false, CursorGrabMode::Locked)
    };

    if cursor_options.visible != target_visible {
        cursor_options.visible = target_visible;
    }
    if cursor_options.grab_mode != target_grab {
        cursor_options.grab_mode = target_grab;
    }
}

fn update_custom_cursor(
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    menu_state: Res<State<MenuState>>,
    held_item: Res<HeldInventoryItem>,
    block_icons: Option<Res<BlockIcons>>,
    cursor_query: Single<(&mut Node, &mut ImageNode, &mut Visibility), With<CustomCursor>>,
    held_icon_query: Single<
        (&mut Node, &mut ImageNode, &mut Visibility),
        (With<CustomCursorHeldIcon>, Without<CustomCursor>),
    >,
    mut held_count_query: Query<(&mut Text, &mut TextFont), With<CustomCursorHeldCount>>,
    cursor_mode: Res<CursorMode>,
    cursor_textures: Res<CursorTextures>,
    busy_animation: Res<BusyCursorAnimation>,
    ui_scale: Option<Res<bevy::ui::UiScale>>,
) {
    let (mut cursor_node, mut cursor_image, mut cursor_vis) = cursor_query.into_inner();
    let (mut held_node, mut held_icon, mut held_vis) = held_icon_query.into_inner();

    if *menu_state.get() == MenuState::None {
        if *cursor_vis != Visibility::Hidden {
            *cursor_vis = Visibility::Hidden;
        }
        if *held_vis != Visibility::Hidden {
            *held_vis = Visibility::Hidden;
        }
        return;
    }

    let Some(window) = window else {
        if *cursor_vis != Visibility::Hidden {
            *cursor_vis = Visibility::Hidden;
        }
        if *held_vis != Visibility::Hidden {
            *held_vis = Visibility::Hidden;
        }
        return;
    };

    if let Some(pos) = window.cursor_position() {
        if *cursor_vis != Visibility::Visible {
            *cursor_vis = Visibility::Visible;
        }
        let scale = ui_scale.map_or(1.0, |s| s.0);
        let next_left = px(pos.x / scale);
        let next_top = px(pos.y / scale);
        if cursor_node.left != next_left {
            cursor_node.left = next_left;
        }
        if cursor_node.top != next_top {
            cursor_node.top = next_top;
        }

        let current_mode = *cursor_mode;
        let mode_handle = cursor_textures.get(current_mode);
        if cursor_image.image != mode_handle {
            cursor_image.image = mode_handle;
        }

        let next_rect = if current_mode == CursorMode::Busy {
            let frame_y = busy_animation.frame as f32 * 32.0;
            Some(Rect::new(0.0, frame_y, 32.0, frame_y + 32.0))
        } else {
            None
        };
        if cursor_image.rect != next_rect {
            cursor_image.rect = next_rect;
        }

        if let (Some(voxel), Some(ref icons)) = (held_item.voxel, block_icons) {
            const FIXED_GUI_SCALE: f32 = 3.0;
            // ~10% larger than the 16*3 slot icon so lifted items feel closer to the camera
            let icon_size = 17.6 * FIXED_GUI_SCALE;
            let sz = px(icon_size);
            if held_node.width != sz {
                held_node.width = sz;
            }
            if held_node.height != sz {
                held_node.height = sz;
            }
            let h_left = px((pos.x / scale) - icon_size * 0.45);
            let h_top = px((pos.y / scale) - icon_size * 0.45);
            if held_node.left != h_left {
                held_node.left = h_left;
            }
            if held_node.top != h_top {
                held_node.top = h_top;
            }

            if *held_vis != Visibility::Visible {
                *held_vis = Visibility::Visible;
            }
            let item_handle = icons.get(voxel);
            if held_icon.image != item_handle {
                held_icon.image = item_handle;
            }
            let cnt_str = if held_item.count > 1 {
                format!("{}", held_item.count)
            } else {
                String::new()
            };
            let cnt_font_size = FontSize::Px((3.4 * FIXED_GUI_SCALE).max(10.0));
            for (mut txt, mut tf) in &mut held_count_query {
                if txt.0 != cnt_str {
                    txt.0 = cnt_str.clone();
                }
                if tf.font_size != cnt_font_size {
                    tf.font_size = cnt_font_size;
                }
            }
        } else {
            if *held_vis != Visibility::Hidden {
                *held_vis = Visibility::Hidden;
            }
            for (mut txt, _) in &mut held_count_query {
                if !txt.0.is_empty() {
                    txt.0.clear();
                }
            }
        }
    } else {
        *cursor_vis = Visibility::Hidden;
        *held_vis = Visibility::Hidden;
    }
}

fn manage_menu_blur(
    mut commands: Commands,
    menu_state: Res<State<MenuState>>,
    main_menu_phase: Option<Res<main_menu::MainMenuPhase>>,
    world_session: Option<Res<crate::world::WorldSession>>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    camera_query: Query<Entity, (With<Camera3d>, With<PlayerCamera>)>,
) {
    let settings_changed = local_config.as_ref().is_some_and(|s| s.is_changed());
    let phase_changed = main_menu_phase.as_ref().is_some_and(|p| p.is_changed());
    let session_changed = world_session.as_ref().is_some_and(|s| s.is_changed());
    if !menu_state.is_changed() && !settings_changed && !phase_changed && !session_changed {
        return;
    }

    let state = *menu_state.get();
    let is_menu_open = state != MenuState::None && state != MenuState::Loading;
    let session_active = world_session.as_ref().is_some_and(|s| s.is_active);

    // On the pre-game Main Menu diorama, use curated cinematic DoF blur per screen:
    //   Splash ("Press any key") -> Medium
    //   Create Character (RaceSelection zoom-in) -> Off (razor sharp)
    //   Action Menu / Settings / Controls / Screenshots -> Low
    // During active gameplay, always respect the player's Accessibility blur setting.
    let blur_intensity = if !session_active {
        let phase = main_menu_phase
            .as_deref()
            .copied()
            .unwrap_or(main_menu::MainMenuPhase::Splash);
        match state {
            MenuState::MainMenu if phase == main_menu::MainMenuPhase::Splash => {
                MenuBlurIntensity::Medium
            }
            MenuState::RaceSelection => MenuBlurIntensity::Off,
            _ => MenuBlurIntensity::Low,
        }
    } else {
        local_config
            .as_ref()
            .map_or(MenuBlurIntensity::High, |s| s.menu_blur_intensity)
    };

    for camera_entity in &camera_query {
        if is_menu_open && blur_intensity != MenuBlurIntensity::Off {
            let (coc, f_stops) = blur_intensity.params();
            commands.entity(camera_entity).insert(DepthOfField {
                mode: DepthOfFieldMode::Gaussian,
                focal_distance: 0.1,
                aperture_f_stops: f_stops,
                max_circle_of_confusion_diameter: coc,
                max_depth: 2000.0,
                ..default()
            });
        } else if !is_menu_open {
            let depth_blur_enabled = local_config.as_ref().is_some_and(|s| s.depth_blur);
            if let Some(dof) = crate::player::gameplay_depth_of_field(depth_blur_enabled) {
                commands.entity(camera_entity).insert(dof);
            } else {
                commands.entity(camera_entity).remove::<DepthOfField>();
            }
        } else {
            commands.entity(camera_entity).remove::<DepthOfField>();
        }
    }
}

fn update_menu_backdrop_color(
    local_config: Res<crate::core::LocalConfig>,
    mut backdrop_query: Query<&mut BackgroundColor, With<MenuBackdrop>>,
) {
    if !local_config.is_changed() {
        return;
    }
    let alpha = local_config.background_dimming.alpha();
    for mut bg in &mut backdrop_query {
        bg.0 = Color::srgba(0.0, 0.0, 0.0, alpha);
    }
}

fn manage_menu_time_pause(
    menu_state: Res<State<MenuState>>,
    world_session: Option<Res<crate::world::WorldSession>>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    mut virtual_time: ResMut<Time<Virtual>>,
) {
    let settings_changed = local_config.as_ref().is_some_and(|s| s.is_changed());
    let session_changed = world_session.as_ref().is_some_and(|s| s.is_changed());
    if !menu_state.is_changed() && !settings_changed && !session_changed {
        return;
    }

    let state = *menu_state.get();
    let session_active = world_session.as_ref().is_some_and(|s| s.is_active);

    // On ANY pre-game menu over the live 3D Campfire Diorama (MainMenu, RaceSelection,
    // Settings, Controls, Screenshots), keep virtual time running so the forest, smoke,
    // fireflies, and waving grass NEVER freeze!
    if !session_active && state != MenuState::Loading {
        virtual_time.unpause();
        return;
    }

    let pause_mode = local_config
        .as_ref()
        .map_or(MenuPauseMode::SystemOnly, |s| s.menu_pause_mode);

    if state.pauses_simulation(pause_mode) {
        virtual_time.pause();
    } else {
        virtual_time.unpause();
    }
}

type CameraProjectionQuery<'w, 's> =
    Option<Single<'w, 's, &'static mut Projection, (With<Camera3d>, With<PlayerCamera>)>>;

fn apply_startup_fullscreen_mode(
    mut applied: Local<bool>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    mut window_q: Query<&mut Window, With<PrimaryWindow>>,
    monitor_q: Query<&bevy::window::Monitor, With<bevy::window::PrimaryMonitor>>,
) {
    if *applied {
        return;
    }
    let Some(cfg) = local_config else {
        return;
    };
    let screen_mode = cfg.screen_mode_enum();
    if screen_mode != ScreenMode::ExclusiveFullscreen {
        *applied = true;
        return;
    }
    let Some(monitor) = monitor_q.iter().next() else {
        return;
    };
    if let Ok(mut window) = window_q.single_mut() {
        window.mode =
            screen_mode.to_window_mode_with_resolution(cfg.fullscreen_resolution, Some(monitor));
        *applied = true;
    }
}

/// Minimizes the game window automatically when losing focus (Alt+Tab or clicking another monitor)
/// in Exclusive Fullscreen mode, matching standard PC game fullscreen behavior.
fn manage_fullscreen_unfocus_minimize(
    mut was_focused: Local<bool>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    mut window_q: Query<&mut Window, With<PrimaryWindow>>,
) {
    let Ok(mut window) = window_q.single_mut() else {
        return;
    };
    let focused = window.focused;
    let is_exclusive = local_config
        .as_deref()
        .is_some_and(|s| s.screen_mode_enum() == ScreenMode::ExclusiveFullscreen);

    if *was_focused && !focused && is_exclusive {
        window.set_minimized(true);
    }
    *was_focused = focused;
}

fn sync_camera_fov(
    settings: Res<crate::core::LocalConfig>,
    camera_projection: CameraProjectionQuery,
) {
    if !settings.is_changed() {
        return;
    }

    let Some(camera_projection) = camera_projection else {
        return;
    };

    if let Projection::Perspective(ref mut perspective) = *camera_projection.into_inner() {
        perspective.fov = settings.fov_degrees.to_radians();
    }
}
