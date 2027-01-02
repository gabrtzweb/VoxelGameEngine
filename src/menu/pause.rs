use bevy::prelude::*;
use bevy::{picking::hover::Hovered, ui_widgets::Button};

use crate::{
    core::{AppFont, Localization, text_shadow_default},
    generation::TerrainGenerator,
    meshing::{ChunkMaterial, ChunkMeshRegistry, sync_chunk_render},
    player::{PLAYER_EYE_HEIGHT, Player, PlayerCamera, PlayerMotion},
    simulation::{VoxelLightRegistry, sync_chunk_lights},
    world::{VoxelWorld, WorldModificationStore},
};

use super::{
    MenuReturnTarget, MenuState,
    menu_bar::MENU_BAR_HEIGHT,
    theme::{
        DarkFantasyUiKit, FantasyButtonStyle, FantasyButtonText, palette, spawn_divider_h,
        spawn_divider_v, spawn_fantasy_ribbon_bg, spawn_left_docked_banner_bg,
    },
};

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PauseSubmenu {
    #[default]
    None,
    WorldSession,
    SaveWorld,
    LoadSave,
}

#[derive(Resource, Debug, Clone, Default)]
pub struct PauseSavesUiState {
    pub new_save_name: String,
    pub cursor: usize,
    pub input_focused: bool,
    pub confirm_overwrite_slot: Option<String>,
}

#[derive(Component)]
struct PauseMenuRoot;

#[derive(Component)]
struct WorldSessionPanel;

#[derive(Component)]
struct SaveWorldPanel;

#[derive(Component)]
struct LoadSavePanel;

#[derive(Component)]
struct PauseSaveNameBox;

#[derive(Component)]
struct PauseSaveNameText;

#[derive(Component)]
struct PauseCreateSaveBtn;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
enum PauseSaveRowAction {
    Overwrite(String),
    Delete(String),
    Load(String),
}

#[derive(Component)]
struct PauseBannerRightEdge;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum PauseMenuAction {
    Resume,
    SaveWorld,
    LoadSave,
    Settings,
    Controls,
    WorldSession,
    Screenshots,
    Restart,
    Quit,
    ExitGame,
}

#[derive(Component)]
struct ToggleUndiscoveredCompendiumButton;

#[derive(Component)]
struct ToggleUndiscoveredCompendiumBadge;

#[derive(Component)]
struct TogglePreloadWorldMapButton;

#[derive(Component)]
struct TogglePreloadWorldMapBadge;

#[derive(Component)]
struct ToggleTimeFlowButton;

#[derive(Component)]
struct ToggleTimeFlowBadge;

#[derive(Component)]
struct CycleGameModeButton;

#[derive(Component)]
struct CycleGameModeBadge;

pub struct PauseMenuPlugin;

impl Plugin for PauseMenuPlugin {
    fn build(&self, app: &mut App) {
        let pause_visible = |state: Res<State<MenuState>>| {
            matches!(
                *state.get(),
                MenuState::Pause | MenuState::Settings | MenuState::Controls
            )
        };
        app.init_resource::<PauseSubmenu>()
            .init_resource::<PauseSavesUiState>()
            .add_systems(
                Update,
                (
                    sync_pause_sidebar_visibility,
                    (
                        handle_pause_menu_buttons,
                        update_pause_button_hover,
                        update_pause_themed_buttons,
                        sync_world_session_panel,
                        handle_session_compendium_toggle,
                        handle_session_time_flow_toggle,
                        handle_session_game_mode_cycle,
                        handle_pause_saves_input_and_actions,
                    )
                        .run_if(pause_visible),
                ),
            );
    }
}

type PauseSidebarExtraParams<'w> = (
    Option<Res<'w, TerrainGenerator>>,
    Option<Res<'w, crate::environment::EnvironmentState>>,
    Res<'w, AssetServer>,
    ResMut<'w, PauseSavesUiState>,
    Option<ResMut<'w, crate::world::ActiveCampaignSave>>,
);

fn sync_pause_sidebar_visibility(
    mut commands: Commands,
    kit: Res<DarkFantasyUiKit>,
    menu_state: Res<State<MenuState>>,
    menu_return_target: Res<MenuReturnTarget>,
    world_session: Option<Res<crate::world::WorldSession>>,
    diorama: Option<Res<crate::menu::diorama::MenuDioramaState>>,
    mut pause_submenu: ResMut<PauseSubmenu>,
    root_query: Query<Entity, With<PauseMenuRoot>>,
    loc: Option<Res<Localization>>,
    app_font: Option<Res<AppFont>>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    game_mode: Option<Res<crate::player::GameMode>>,
    (terrain_gen, env_state, asset_server, mut saves_ui, mut active_save): PauseSidebarExtraParams,
) {
    let in_active_session = world_session.as_ref().map_or_else(
        || menu_return_target.0 != MenuState::MainMenu,
        |s| s.is_active,
    ) || diorama.as_ref().is_some_and(|d| d.editing);
    let current = *menu_state.get();
    let should_show = in_active_session
        && matches!(
            current,
            MenuState::Pause | MenuState::Settings | MenuState::Controls
        );
    let existing = root_query.iter().next();

    if current != MenuState::Pause && *pause_submenu != PauseSubmenu::None {
        *pause_submenu = PauseSubmenu::None;
        saves_ui.input_focused = false;
        saves_ui.confirm_overwrite_slot = None;
    }

    let is_diorama = diorama.as_ref().is_some_and(|d| d.editing);
    let is_display = terrain_gen.as_deref().is_some_and(|g| g.block_lab_mode);
    let is_adventure = !is_diorama
        && terrain_gen
            .as_deref()
            .is_some_and(crate::world::is_adventure_world);
    let is_time_paused = env_state.as_deref().is_some_and(|e| e.is_time_paused);

    let dirty_rebuild =
        should_show && existing.is_some() && active_save.as_ref().is_some_and(|s| s.saves_dirty);

    if dirty_rebuild {
        if let Some(entity) = existing {
            commands.entity(entity).despawn();
        }
        if let Some(ref mut s) = active_save {
            s.saves_dirty = false;
        }
        spawn_pause_sidebar(
            &mut commands,
            &kit,
            &asset_server,
            loc.as_deref(),
            app_font.as_ref(),
            local_config.as_deref(),
            game_mode.as_deref(),
            is_adventure,
            is_display,
            is_diorama,
            is_time_paused,
            &saves_ui,
            *pause_submenu,
        );
    } else if should_show && existing.is_none() {
        *pause_submenu = PauseSubmenu::None;
        saves_ui.input_focused = false;
        saves_ui.confirm_overwrite_slot = None;
        if let Some(ref mut s) = active_save {
            s.saves_dirty = false;
        }
        spawn_pause_sidebar(
            &mut commands,
            &kit,
            &asset_server,
            loc.as_deref(),
            app_font.as_ref(),
            local_config.as_deref(),
            game_mode.as_deref(),
            is_adventure,
            is_display,
            is_diorama,
            is_time_paused,
            &saves_ui,
            *pause_submenu,
        );
    } else if !should_show && let Some(entity) = existing {
        *pause_submenu = PauseSubmenu::None;
        saves_ui.input_focused = false;
        saves_ui.confirm_overwrite_slot = None;
        commands.entity(entity).despawn();
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_pause_sidebar(
    commands: &mut Commands,
    kit: &DarkFantasyUiKit,
    asset_server: &AssetServer,
    loc: Option<&Localization>,
    app_font: Option<&Res<AppFont>>,
    local_config: Option<&crate::core::LocalConfig>,
    game_mode: Option<&crate::player::GameMode>,
    is_adventure: bool,
    is_display: bool,
    is_diorama: bool,
    is_time_paused: bool,
    saves_ui: &PauseSavesUiState,
    active_submenu: PauseSubmenu,
) {
    let font_handle = app_font.map(|f| f.source());

    let make_font = |size: f32| {
        let mut tf = TextFont {
            font_size: FontSize::Px(size),
            ..default()
        };
        if let Some(ref font) = font_handle {
            tf.font = font.clone();
        }
        tf
    };

    let dimming_alpha = local_config.map_or(0.65, |s| s.background_dimming.alpha());
    let can_save = is_adventure || is_display || is_diorama;
    let can_load = !is_diorama;
    let loaded_saves = crate::world::list_campaign_saves();
    let manual_saves: Vec<&crate::world::CampaignSaveMeta> =
        loaded_saves.iter().filter(|s| !s.is_autosave).collect();
    let manual_count = manual_saves.len();
    let max_manual = crate::world::MAX_MANUAL_SAVES;
    let max_total = max_manual + crate::world::MAX_AUTO_SAVES;

    commands
        .spawn((
            PauseMenuRoot,
            crate::menu::MenuBackdrop,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(MENU_BAR_HEIGHT),
                right: px(0.0),
                bottom: px(0.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, dimming_alpha)),
            ZIndex(290),
        ))
        .with_children(|backdrop| {
            // Column 1: Left-Docked Full-Height System Drawer (Dark Fantasy Banner)
            backdrop
                .spawn((
                    Node {
                        position_type: PositionType::Relative,
                        width: px(palette::DRAWER_COL1_WIDTH),
                        min_width: px(palette::DRAWER_COL1_WIDTH),
                        flex_shrink: 0.0,
                        height: percent(100.0),
                        padding: UiRect::vertical(px(28.0)),
                        display: Display::Flex,
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::Stretch,
                        row_gap: px(4.0),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|sidebar| {
                    spawn_left_docked_banner_bg(sidebar, kit, false);

                    let resume_lbl = loc.map_or("Resume Game", |l| l.t("menu.pause.resume"));
                    let save_lbl = loc.map_or("Save World", |l| l.t("menu.pause.save_world"));
                    let load_lbl = loc.map_or("Load Save", |l| l.t("menu.pause.load_save"));
                    let settings_lbl =
                        loc.map_or("Settings & Options", |l| l.t("menu.pause.settings"));
                    let controls_lbl =
                        loc.map_or("Controls & Keybinds", |l| l.t("menu.pause.controls"));
                    let session_lbl =
                        loc.map_or("World & Session", |l| l.t("menu.pause.world_session"));
                    let screenshots_lbl =
                        loc.map_or("Screenshots", |l| l.t("menu.pause.screenshots"));
                    let restart_lbl = loc.map_or("Restart World", |l| l.t("menu.pause.restart"));
                    let quit_lbl = loc.map_or("Return to Main Menu", |l| l.t("menu.pause.quit"));
                    let exit_lbl = loc.map_or("Exit Game", |l| l.t("menu.pause.exit_game"));

                    // Block 1: Session actions
                    spawn_sidebar_item(
                        sidebar,
                        kit,
                        PauseMenuAction::Resume,
                        resume_lbl,
                        false,
                        &make_font,
                    );
                    if can_save {
                        spawn_sidebar_item(
                            sidebar,
                            kit,
                            PauseMenuAction::SaveWorld,
                            save_lbl,
                            is_adventure,
                            &make_font,
                        );
                    } else {
                        spawn_disabled_sidebar_item(sidebar, save_lbl, &make_font);
                    }
                    if can_load {
                        spawn_sidebar_item(
                            sidebar,
                            kit,
                            PauseMenuAction::LoadSave,
                            load_lbl,
                            true,
                            &make_font,
                        );
                    } else {
                        spawn_disabled_sidebar_item(sidebar, load_lbl, &make_font);
                    }
                    spawn_sidebar_item(
                        sidebar,
                        kit,
                        PauseMenuAction::Restart,
                        restart_lbl,
                        false,
                        &make_font,
                    );

                    spawn_divider_h(
                        sidebar,
                        kit,
                        px(palette::DRAWER_COL1_WIDTH - 48.0),
                        UiRect::new(px(24.0), px(24.0), px(6.0), px(6.0)),
                        Color::WHITE,
                    );

                    // Block 2: Configuration & Submenus
                    for (action, label, has_submenu) in [
                        (PauseMenuAction::Settings, settings_lbl, true),
                        (PauseMenuAction::Controls, controls_lbl, true),
                        (PauseMenuAction::WorldSession, session_lbl, true),
                        (PauseMenuAction::Screenshots, screenshots_lbl, true),
                    ] {
                        spawn_sidebar_item(sidebar, kit, action, label, has_submenu, &make_font);
                    }

                    // Push Block 3 to the bottom of the full-height sidebar
                    sidebar.spawn(Node {
                        flex_grow: 1.0,
                        ..default()
                    });

                    spawn_divider_h(
                        sidebar,
                        kit,
                        px(palette::DRAWER_COL1_WIDTH - 48.0),
                        UiRect::new(px(24.0), px(24.0), px(4.0), px(4.0)),
                        Color::WHITE,
                    );

                    // Block 3: Destructive / Exit actions anchored at footer
                    for (action, label, has_submenu) in [
                        (PauseMenuAction::Quit, quit_lbl, false),
                        (PauseMenuAction::ExitGame, exit_lbl, false),
                    ] {
                        spawn_sidebar_item(sidebar, kit, action, label, has_submenu, &make_font);
                    }

                    // Subtle version footer
                    sidebar
                        .spawn((
                            Node {
                                padding: UiRect::new(px(26.0), px(24.0), px(12.0), px(0.0)),
                                ..default()
                            },
                            ZIndex(2),
                        ))
                        .with_children(|foot| {
                            foot.spawn((
                                Text::new("v0.4.0"),
                                make_font(12.0),
                                TextColor(Color::srgba(0.55, 0.59, 0.67, 0.60)),
                            ));
                        });
                });

            // Column 2: World & Session Submenu Drawer
            backdrop
                .spawn((
                    WorldSessionPanel,
                    Node {
                        position_type: PositionType::Relative,
                        width: px(palette::DRAWER_COL2_WIDTH + 15.0),
                        min_width: px(palette::DRAWER_COL2_WIDTH + 15.0),
                        flex_shrink: 0.0,
                        height: percent(100.0),
                        display: if active_submenu == PauseSubmenu::WorldSession {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Stretch,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|panel_outer| {
                    spawn_left_docked_banner_bg(panel_outer, kit, false);
                    spawn_divider_v(
                        panel_outer,
                        kit,
                        percent(92.0),
                        UiRect::horizontal(px(2.0)),
                        Color::WHITE,
                    );
                    panel_outer
                        .spawn((
                            Node {
                                flex_grow: 1.0,
                                height: percent(100.0),
                                padding: UiRect::vertical(px(28.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::FlexStart,
                                align_items: AlignItems::Stretch,
                                row_gap: px(4.0),
                                ..default()
                            },
                            ZIndex(2),
                        ))
                        .with_children(|panel| {
                            let show_undiscovered =
                                local_config.is_some_and(|s| s.show_undiscovered_compendium);
                            let compendium_toggle_lbl = loc
                                .map_or("Show Undiscovered Compendium", |l| {
                                    l.t("menu.session.show_undiscovered_compendium")
                                });
                            let badge_str = if show_undiscovered {
                                loc.map_or("ON", |l| l.t("map.state.on"))
                            } else {
                                loc.map_or("OFF", |l| l.t("map.state.off"))
                            };

                            // Functional top button: Show Undiscovered Compendium
                            panel
                                .spawn((
                                    Button,
                                    Hovered::default(),
                                    ToggleUndiscoveredCompendiumButton,
                                    FantasyButtonStyle {
                                        idle_tex: None,
                                        hover_tex: kit.hover_frame.clone(),
                                        active: false,
                                        idle_text: palette::TEXT_PRIMARY,
                                        hover_text: palette::TEXT_SILVER_BRIGHT,
                                        pressed_text: palette::TEXT_ACCENT,
                                    },
                                    Node {
                                        position_type: PositionType::Relative,
                                        width: px(palette::DRAWER_COL2_WIDTH - 24.0),
                                        height: px(46.0),
                                        margin: UiRect::horizontal(px(12.0)),
                                        padding: UiRect::horizontal(px(14.0)),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::SpaceBetween,
                                        column_gap: px(12.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|row| {
                                    spawn_fantasy_ribbon_bg(
                                        row,
                                        kit.hover_frame.clone(),
                                        BorderRect::axes(24.0, 12.0),
                                        Color::WHITE,
                                        false,
                                    );
                                    row.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        FantasyButtonText,
                                        Text::new(compendium_toggle_lbl),
                                        make_font(15.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                    row.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        ToggleUndiscoveredCompendiumBadge,
                                        Text::new(badge_str),
                                        make_font(14.0),
                                        TextColor(if show_undiscovered {
                                            palette::TEXT_ACCENT
                                        } else {
                                            palette::TEXT_MUTED
                                        }),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                });

                            // Functional top button 2: Preload Full World Map
                            let preload_map =
                                local_config.is_some_and(|s| s.preload_full_world_map);
                            let preload_toggle_lbl = loc.map_or("Preload Full World Map", |l| {
                                l.t("menu.session.preload_full_world_map")
                            });
                            let preload_badge_str = if preload_map {
                                loc.map_or("ON", |l| l.t("map.state.on"))
                            } else {
                                loc.map_or("OFF", |l| l.t("map.state.off"))
                            };

                            panel
                                .spawn((
                                    Button,
                                    Hovered::default(),
                                    TogglePreloadWorldMapButton,
                                    FantasyButtonStyle {
                                        idle_tex: None,
                                        hover_tex: kit.hover_frame.clone(),
                                        active: false,
                                        idle_text: palette::TEXT_PRIMARY,
                                        hover_text: palette::TEXT_SILVER_BRIGHT,
                                        pressed_text: palette::TEXT_ACCENT,
                                    },
                                    Node {
                                        position_type: PositionType::Relative,
                                        width: px(palette::DRAWER_COL2_WIDTH - 24.0),
                                        height: px(46.0),
                                        margin: UiRect::horizontal(px(12.0)),
                                        padding: UiRect::horizontal(px(14.0)),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::SpaceBetween,
                                        column_gap: px(12.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|row| {
                                    spawn_fantasy_ribbon_bg(
                                        row,
                                        kit.hover_frame.clone(),
                                        BorderRect::axes(24.0, 12.0),
                                        Color::WHITE,
                                        false,
                                    );
                                    row.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        FantasyButtonText,
                                        Text::new(preload_toggle_lbl),
                                        make_font(15.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                    row.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        TogglePreloadWorldMapBadge,
                                        Text::new(preload_badge_str),
                                        make_font(14.0),
                                        TextColor(if preload_map {
                                            palette::TEXT_ACCENT
                                        } else {
                                            palette::TEXT_MUTED
                                        }),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                });

                            // Functional top button 3: Time Flow (Per-World Independent)
                            let time_flow_lbl =
                                loc.map_or("Time Flow", |l| l.t("menu.settings.time_flow"));
                            let time_flow_badge = if is_time_paused {
                                loc.map_or("Paused", |l| l.t("common.paused"))
                            } else {
                                loc.map_or("Running", |l| l.t("common.running"))
                            };

                            panel
                                .spawn((
                                    Button,
                                    Hovered::default(),
                                    ToggleTimeFlowButton,
                                    FantasyButtonStyle {
                                        idle_tex: None,
                                        hover_tex: kit.hover_frame.clone(),
                                        active: false,
                                        idle_text: palette::TEXT_PRIMARY,
                                        hover_text: palette::TEXT_SILVER_BRIGHT,
                                        pressed_text: palette::TEXT_ACCENT,
                                    },
                                    Node {
                                        position_type: PositionType::Relative,
                                        width: px(palette::DRAWER_COL2_WIDTH - 24.0),
                                        height: px(46.0),
                                        margin: UiRect::horizontal(px(12.0)),
                                        padding: UiRect::horizontal(px(14.0)),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::SpaceBetween,
                                        column_gap: px(12.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|row| {
                                    spawn_fantasy_ribbon_bg(
                                        row,
                                        kit.hover_frame.clone(),
                                        BorderRect::axes(24.0, 12.0),
                                        Color::WHITE,
                                        false,
                                    );
                                    row.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        FantasyButtonText,
                                        Text::new(time_flow_lbl),
                                        make_font(15.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                    row.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        ToggleTimeFlowBadge,
                                        Text::new(time_flow_badge),
                                        make_font(14.0),
                                        TextColor(if is_time_paused {
                                            palette::TEXT_MUTED
                                        } else {
                                            palette::TEXT_ACCENT
                                        }),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                });

                            // Functional top button 4: Game Mode selector (Survival / Creative / Spectator)
                            let current_gm = game_mode.copied().unwrap_or_default();
                            let gm_lbl = loc.map_or("Game Mode", |l| l.t("menu.session.game_mode"));
                            let gm_badge_str =
                                loc.map_or(current_gm.label(), |l| l.t(current_gm.loc_key()));

                            panel
                                .spawn((
                                    Button,
                                    Hovered::default(),
                                    CycleGameModeButton,
                                    FantasyButtonStyle {
                                        idle_tex: None,
                                        hover_tex: kit.hover_frame.clone(),
                                        active: false,
                                        idle_text: palette::TEXT_PRIMARY,
                                        hover_text: palette::TEXT_SILVER_BRIGHT,
                                        pressed_text: palette::TEXT_ACCENT,
                                    },
                                    Node {
                                        position_type: PositionType::Relative,
                                        width: px(palette::DRAWER_COL2_WIDTH - 24.0),
                                        height: px(46.0),
                                        margin: UiRect::horizontal(px(12.0)),
                                        padding: UiRect::horizontal(px(14.0)),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::SpaceBetween,
                                        column_gap: px(12.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|row| {
                                    spawn_fantasy_ribbon_bg(
                                        row,
                                        kit.hover_frame.clone(),
                                        BorderRect::axes(24.0, 12.0),
                                        Color::WHITE,
                                        false,
                                    );
                                    row.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        FantasyButtonText,
                                        Text::new(gm_lbl),
                                        make_font(15.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                    row.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        CycleGameModeBadge,
                                        Text::new(gm_badge_str),
                                        make_font(14.0),
                                        TextColor(palette::TEXT_ACCENT),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                });
                        });
                });

            // Column 2 (Alt): Save World Submenu Drawer (Adventure Only)
            let host_lbl = loc.map_or("Host", |l| l.t("menu.saves.host"));
            let auto_lbl = loc.map_or("AUTO", |l| l.t("menu.saves.auto_badge"));
            let empty_str = loc.map_or("No campaign saves yet.", |l| l.t("menu.saves.empty"));
            let title_save = loc.map_or("Save World", |l| l.t("menu.saves.title_save"));
            let new_save_ph = loc.map_or("New Save", |l| l.t("menu.saves.new_save"));
            let create_lbl = loc.map_or("Save", |l| l.t("menu.saves.create"));
            let overwrite_lbl = loc.map_or("Overwrite", |l| l.t("menu.saves.overwrite"));
            let confirm_lbl = loc.map_or("Confirm?", |l| l.t("menu.saves.confirm_overwrite"));
            let limit_lbl = loc.map_or("Manual save limit reached (9 / 9).", |l| {
                l.t("menu.saves.limit_reached")
            });
            let title_load = loc.map_or("Load Save", |l| l.t("menu.saves.title_load"));

            backdrop
                .spawn((
                    SaveWorldPanel,
                    Node {
                        position_type: PositionType::Relative,
                        width: px(540.0),
                        min_width: px(540.0),
                        flex_shrink: 0.0,
                        height: percent(100.0),
                        display: if active_submenu == PauseSubmenu::SaveWorld {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Stretch,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|panel_outer| {
                    spawn_left_docked_banner_bg(panel_outer, kit, false);
                    spawn_divider_v(
                        panel_outer,
                        kit,
                        percent(92.0),
                        UiRect::horizontal(px(2.0)),
                        Color::WHITE,
                    );
                    panel_outer
                        .spawn((
                            Node {
                                flex_grow: 1.0,
                                height: percent(100.0),
                                padding: UiRect::new(px(20.0), px(22.0), px(28.0), px(24.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Stretch,
                                row_gap: px(12.0),
                                ..default()
                            },
                            ZIndex(2),
                        ))
                        .with_children(|col| {
                            col.spawn(Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Baseline,
                                ..default()
                            })
                            .with_children(|hdr| {
                                hdr.spawn((
                                    bevy::picking::Pickable::IGNORE,
                                    Text::new(title_save),
                                    make_font(22.0),
                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                    text_shadow_default(),
                                ));
                                hdr.spawn((
                                    bevy::picking::Pickable::IGNORE,
                                    Text::new(format!("{manual_count} / {max_manual}")),
                                    make_font(13.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });

                            spawn_divider_h(col, kit, percent(100.0), UiRect::ZERO, Color::WHITE);

                            let at_limit = manual_count >= max_manual;
                            if at_limit {
                                col.spawn((
                                    bevy::picking::Pickable::IGNORE,
                                    Text::new(limit_lbl),
                                    make_font(12.5),
                                    TextColor(palette::TEXT_ACCENT),
                                ));
                            } else {
                                col.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Stretch,
                                    column_gap: px(8.0),
                                    ..default()
                                })
                                .with_children(|new_row| {
                                    let (name_display, is_placeholder) =
                                        crate::menu::text_input::format_text_input_display(
                                            &saves_ui.new_save_name,
                                            saves_ui.cursor,
                                            saves_ui.input_focused,
                                            new_save_ph,
                                        );
                                    let name_color = if is_placeholder {
                                        palette::TEXT_MUTED
                                    } else {
                                        palette::TEXT_SILVER_BRIGHT
                                    };
                                    new_row
                                        .spawn((
                                            Button,
                                            Hovered::default(),
                                            PauseSaveNameBox,
                                            Node {
                                                flex_grow: 1.0,
                                                height: px(40.0),
                                                padding: UiRect::horizontal(px(12.0)),
                                                border: UiRect::all(px(1.5)),
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                overflow: Overflow::clip(),
                                                ..default()
                                            },
                                            BackgroundColor(palette::PANEL_INNER_BG),
                                            BorderColor::all(if saves_ui.input_focused {
                                                palette::CRIMSON_BORDER
                                            } else {
                                                palette::PANEL_BORDER_SUBTLE
                                            }),
                                        ))
                                        .with_children(|inp| {
                                            inp.spawn((
                                                bevy::picking::Pickable::IGNORE,
                                                PauseSaveNameText,
                                                Text::new(name_display),
                                                make_font(14.0),
                                                TextColor(name_color),
                                            ));
                                        });

                                    new_row
                                        .spawn((
                                            Button,
                                            Hovered::default(),
                                            crate::menu::ThemedButton::crimson(),
                                            PauseCreateSaveBtn,
                                            Node {
                                                width: px(96.0),
                                                height: px(40.0),
                                                border: UiRect::all(px(1.5)),
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                            BackgroundColor(palette::CRIMSON_BG),
                                            BorderColor::all(palette::CRIMSON_BORDER),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                bevy::picking::Pickable::IGNORE,
                                                Text::new(create_lbl),
                                                make_font(14.0),
                                                TextColor(palette::TEXT_SILVER_BRIGHT),
                                                text_shadow_default(),
                                            ));
                                        });
                                });
                            }

                            col.spawn(Node {
                                flex_grow: 1.0,
                                min_height: px(0.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(8.0),
                                overflow: Overflow::scroll_y(),
                                ..default()
                            })
                            .with_children(|list| {
                                if manual_saves.is_empty() {
                                    list.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        Text::new(empty_str),
                                        make_font(13.5),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                }
                                for save in &manual_saves {
                                    let (hh, mm) = crate::environment::time::clock_hour_minute(
                                        save.time_of_day,
                                    );
                                    let host_name = if save.host_character_name.is_empty() {
                                        "Adventurer"
                                    } else {
                                        &save.host_character_name
                                    };
                                    let sub_line = format!(
                                        "Day {} · {:02}:{:02}  •  {}: {}  •  {}",
                                        save.day_count,
                                        hh,
                                        mm,
                                        host_lbl,
                                        host_name,
                                        save.saved_at_display
                                    );
                                    let is_confirming = saves_ui.confirm_overwrite_slot.as_deref()
                                        == Some(save.slot_id.as_str());

                                    list.spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Stretch,
                                        column_gap: px(6.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    })
                                    .with_children(|row| {
                                        row.spawn((
                                            bevy::picking::Pickable::IGNORE,
                                            Node {
                                                flex_grow: 1.0,
                                                padding: UiRect::axes(px(12.0), px(9.0)),
                                                border: UiRect::all(px(1.5)),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Column,
                                                row_gap: px(2.0),
                                                ..default()
                                            },
                                            BackgroundColor(palette::PANEL_INNER_BG),
                                            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                        ))
                                        .with_children(
                                            |card| {
                                                card.spawn((
                                                    bevy::picking::Pickable::IGNORE,
                                                    Text::new(save.name.clone()),
                                                    make_font(15.0),
                                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                                    text_shadow_default(),
                                                ));
                                                card.spawn((
                                                    bevy::picking::Pickable::IGNORE,
                                                    Text::new(sub_line),
                                                    make_font(11.0),
                                                    TextColor(palette::TEXT_MUTED),
                                                ));
                                            },
                                        );

                                        row.spawn((
                                            Button,
                                            Hovered::default(),
                                            if is_confirming {
                                                crate::menu::ThemedButton::crimson()
                                            } else {
                                                crate::menu::ThemedButton::default()
                                            },
                                            PauseSaveRowAction::Overwrite(save.slot_id.clone()),
                                            Node {
                                                width: px(92.0),
                                                flex_shrink: 0.0,
                                                border: UiRect::all(px(1.5)),
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(if is_confirming {
                                                palette::CRIMSON_BG_HOVER
                                            } else {
                                                palette::PANEL_INNER_BG
                                            }),
                                            BorderColor::all(if is_confirming {
                                                palette::CRIMSON_BORDER
                                            } else {
                                                palette::PANEL_BORDER_SUBTLE
                                            }),
                                        ))
                                        .with_children(
                                            |ow| {
                                                ow.spawn((
                                                    bevy::picking::Pickable::IGNORE,
                                                    Text::new(if is_confirming {
                                                        confirm_lbl
                                                    } else {
                                                        overwrite_lbl
                                                    }),
                                                    make_font(12.5),
                                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                                ));
                                            },
                                        );

                                        row.spawn((
                                            Button,
                                            Hovered::default(),
                                            crate::menu::ThemedButton {
                                                normal_bg: palette::PANEL_INNER_BG,
                                                normal_border: palette::PANEL_BORDER_SUBTLE,
                                                hover_bg: palette::CRIMSON_BG_HOVER,
                                                hover_border: palette::CRIMSON_BORDER,
                                                pressed_bg: palette::BTN_PRESSED_BG,
                                            },
                                            PauseSaveRowAction::Delete(save.slot_id.clone()),
                                            Node {
                                                width: px(38.0),
                                                flex_shrink: 0.0,
                                                border: UiRect::all(px(1.5)),
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(palette::PANEL_INNER_BG),
                                            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                        ))
                                        .with_children(
                                            |del| {
                                                crate::menu::theme::spawn_ui_icon(
                                                    del,
                                                    asset_server,
                                                    crate::menu::theme::UiIcon::Trash,
                                                    15.0,
                                                    palette::TEXT_ACCENT,
                                                );
                                            },
                                        );
                                    });
                                }
                            });
                        });
                });

            // Column 2 (Alt): Load Save Submenu Drawer (All World Modes)
            backdrop
                .spawn((
                    LoadSavePanel,
                    Node {
                        position_type: PositionType::Relative,
                        width: px(540.0),
                        min_width: px(540.0),
                        flex_shrink: 0.0,
                        height: percent(100.0),
                        display: if active_submenu == PauseSubmenu::LoadSave {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Stretch,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|panel_outer| {
                    spawn_left_docked_banner_bg(panel_outer, kit, false);
                    spawn_divider_v(
                        panel_outer,
                        kit,
                        percent(92.0),
                        UiRect::horizontal(px(2.0)),
                        Color::WHITE,
                    );
                    panel_outer
                        .spawn((
                            Node {
                                flex_grow: 1.0,
                                height: percent(100.0),
                                padding: UiRect::new(px(20.0), px(22.0), px(28.0), px(24.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Stretch,
                                row_gap: px(12.0),
                                ..default()
                            },
                            ZIndex(2),
                        ))
                        .with_children(|col| {
                            col.spawn(Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Baseline,
                                ..default()
                            })
                            .with_children(|hdr| {
                                hdr.spawn((
                                    bevy::picking::Pickable::IGNORE,
                                    Text::new(title_load),
                                    make_font(22.0),
                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                    text_shadow_default(),
                                ));
                                hdr.spawn((
                                    bevy::picking::Pickable::IGNORE,
                                    Text::new(format!("{} / {}", loaded_saves.len(), max_total)),
                                    make_font(13.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });

                            spawn_divider_h(col, kit, percent(100.0), UiRect::ZERO, Color::WHITE);

                            col.spawn(Node {
                                flex_grow: 1.0,
                                min_height: px(0.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(8.0),
                                overflow: Overflow::scroll_y(),
                                ..default()
                            })
                            .with_children(|list| {
                                if loaded_saves.is_empty() {
                                    list.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        Text::new(empty_str),
                                        make_font(13.5),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                }
                                for save in &loaded_saves {
                                    let (hh, mm) = crate::environment::time::clock_hour_minute(
                                        save.time_of_day,
                                    );
                                    let host_name = if save.host_character_name.is_empty() {
                                        "Adventurer"
                                    } else {
                                        &save.host_character_name
                                    };
                                    let sub_line = format!(
                                        "Day {} · {:02}:{:02}  •  {}: {}  •  {}",
                                        save.day_count,
                                        hh,
                                        mm,
                                        host_lbl,
                                        host_name,
                                        save.saved_at_display
                                    );

                                    list.spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Stretch,
                                        column_gap: px(6.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    })
                                    .with_children(|row| {
                                        row.spawn((
                                            Button,
                                            Hovered::default(),
                                            crate::menu::ThemedButton::subtle(),
                                            PauseSaveRowAction::Load(save.slot_id.clone()),
                                            Node {
                                                flex_grow: 1.0,
                                                padding: UiRect::axes(px(12.0), px(9.0)),
                                                border: UiRect::all(px(1.5)),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Column,
                                                row_gap: px(2.0),
                                                ..default()
                                            },
                                            BackgroundColor(palette::PANEL_INNER_BG),
                                            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                        ))
                                        .with_children(
                                            |card| {
                                                card.spawn((
                                                    bevy::picking::Pickable::IGNORE,
                                                    Node {
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: px(8.0),
                                                        ..default()
                                                    },
                                                ))
                                                .with_children(|top| {
                                                    top.spawn((
                                                        bevy::picking::Pickable::IGNORE,
                                                        Text::new(save.name.clone()),
                                                        make_font(15.0),
                                                        TextColor(palette::TEXT_SILVER_BRIGHT),
                                                        text_shadow_default(),
                                                    ));
                                                    if save.is_autosave {
                                                        top.spawn((
                                                            bevy::picking::Pickable::IGNORE,
                                                            Node {
                                                                padding: UiRect::axes(
                                                                    px(6.0),
                                                                    px(1.0),
                                                                ),
                                                                border: UiRect::all(px(1.0)),
                                                                ..default()
                                                            },
                                                            BackgroundColor(Color::srgba(
                                                                0.48, 0.10, 0.13, 0.85,
                                                            )),
                                                            BorderColor::all(
                                                                palette::CRIMSON_BORDER,
                                                            ),
                                                        ))
                                                        .with_children(|b| {
                                                            b.spawn((
                                                                bevy::picking::Pickable::IGNORE,
                                                                Text::new(auto_lbl),
                                                                make_font(10.0),
                                                                TextColor(
                                                                    palette::TEXT_SILVER_BRIGHT,
                                                                ),
                                                            ));
                                                        });
                                                    }
                                                });
                                                card.spawn((
                                                    bevy::picking::Pickable::IGNORE,
                                                    Text::new(sub_line),
                                                    make_font(11.0),
                                                    TextColor(palette::TEXT_MUTED),
                                                ));
                                            },
                                        );

                                        row.spawn((
                                            Button,
                                            Hovered::default(),
                                            crate::menu::ThemedButton {
                                                normal_bg: palette::PANEL_INNER_BG,
                                                normal_border: palette::PANEL_BORDER_SUBTLE,
                                                hover_bg: palette::CRIMSON_BG_HOVER,
                                                hover_border: palette::CRIMSON_BORDER,
                                                pressed_bg: palette::BTN_PRESSED_BG,
                                            },
                                            PauseSaveRowAction::Delete(save.slot_id.clone()),
                                            Node {
                                                width: px(38.0),
                                                flex_shrink: 0.0,
                                                border: UiRect::all(px(1.5)),
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(palette::PANEL_INNER_BG),
                                            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                        ))
                                        .with_children(
                                            |del| {
                                                crate::menu::theme::spawn_ui_icon(
                                                    del,
                                                    asset_server,
                                                    crate::menu::theme::UiIcon::Trash,
                                                    15.0,
                                                    palette::TEXT_ACCENT,
                                                );
                                            },
                                        );
                                    });
                                }
                            });
                        });
                });

            // Ragged banner right edge when Pause / WorldSession / SaveWorld / LoadSave is rightmost visible drawer
            backdrop.spawn((
                PauseBannerRightEdge,
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.banner_edge_right.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    width: px(32.0),
                    min_width: px(32.0),
                    flex_shrink: 0.0,
                    height: percent(100.0),
                    margin: UiRect::left(px(-2.0)),
                    display: Display::Flex,
                    ..default()
                },
            ));
        });
}

fn spawn_disabled_sidebar_item(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    make_font: &impl Fn(f32) -> TextFont,
) {
    parent
        .spawn((
            bevy::picking::Pickable::IGNORE,
            Node {
                position_type: PositionType::Relative,
                width: px(palette::DRAWER_COL1_WIDTH - 28.0),
                height: px(46.0),
                margin: UiRect::horizontal(px(14.0)),
                padding: UiRect::horizontal(px(16.0)),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            ZIndex(2),
        ))
        .with_children(|row| {
            row.spawn((
                bevy::picking::Pickable::IGNORE,
                Text::new(label),
                make_font(16.0),
                TextColor(Color::srgba(0.50, 0.52, 0.57, 0.50)),
                text_shadow_default(),
            ));
        });
}

fn spawn_sidebar_item(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
    action: PauseMenuAction,
    label: &str,
    has_submenu: bool,
    make_font: &impl Fn(f32) -> TextFont,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            FantasyButtonStyle {
                idle_tex: None,
                hover_tex: kit.hover_frame.clone(),
                active: false,
                idle_text: palette::TEXT_PRIMARY,
                hover_text: palette::TEXT_SILVER_BRIGHT,
                pressed_text: palette::TEXT_ACCENT,
            },
            Node {
                position_type: PositionType::Relative,
                width: px(palette::DRAWER_COL1_WIDTH - 28.0),
                height: px(46.0),
                margin: UiRect::horizontal(px(14.0)),
                padding: UiRect::horizontal(px(16.0)),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            ZIndex(2),
        ))
        .with_children(|btn| {
            spawn_fantasy_ribbon_bg(
                btn,
                kit.hover_frame.clone(),
                BorderRect::axes(24.0, 12.0),
                Color::WHITE,
                false,
            );

            btn.spawn((
                bevy::picking::Pickable::IGNORE,
                FantasyButtonText,
                Text::new(label),
                make_font(16.0),
                TextColor(palette::TEXT_PRIMARY),
                text_shadow_default(),
                ZIndex(2),
            ));

            if has_submenu {
                btn.spawn((
                    bevy::picking::Pickable::IGNORE,
                    ImageNode {
                        image: kit.ui_chevron_right.clone(),
                        color: palette::TEXT_MUTED,
                        ..default()
                    },
                    Node {
                        width: px(14.0),
                        height: px(14.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    ZIndex(2),
                ));
            }
        });
}

fn sync_world_session_panel(
    pause_submenu: Res<PauseSubmenu>,
    menu_state: Res<State<MenuState>>,
    added_edge: Query<(), Added<PauseBannerRightEdge>>,
    mut session_q: Query<
        &mut Node,
        (
            With<WorldSessionPanel>,
            Without<SaveWorldPanel>,
            Without<LoadSavePanel>,
            Without<PauseBannerRightEdge>,
        ),
    >,
    mut save_q: Query<
        &mut Node,
        (
            With<SaveWorldPanel>,
            Without<WorldSessionPanel>,
            Without<LoadSavePanel>,
            Without<PauseBannerRightEdge>,
        ),
    >,
    mut load_q: Query<
        &mut Node,
        (
            With<LoadSavePanel>,
            Without<WorldSessionPanel>,
            Without<SaveWorldPanel>,
            Without<PauseBannerRightEdge>,
        ),
    >,
    mut edge_query: Query<
        &mut Node,
        (
            With<PauseBannerRightEdge>,
            Without<WorldSessionPanel>,
            Without<SaveWorldPanel>,
            Without<LoadSavePanel>,
        ),
    >,
) {
    if !pause_submenu.is_changed() && !menu_state.is_changed() && added_edge.is_empty() {
        return;
    }
    let in_pause = *menu_state.get() == MenuState::Pause;
    let show_session = in_pause && *pause_submenu == PauseSubmenu::WorldSession;
    let show_save = in_pause && *pause_submenu == PauseSubmenu::SaveWorld;
    let show_load = in_pause && *pause_submenu == PauseSubmenu::LoadSave;

    for mut node in &mut session_q {
        node.display = if show_session {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut node in &mut save_q {
        node.display = if show_save {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut node in &mut load_q {
        node.display = if show_load {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut node in &mut edge_query {
        node.display = if in_pause {
            Display::Flex
        } else {
            Display::None
        };
    }
}

fn handle_session_time_flow_toggle(
    mouse: Res<ButtonInput<MouseButton>>,
    menu_state: Res<State<MenuState>>,
    pause_submenu: Res<PauseSubmenu>,
    loc: Option<Res<Localization>>,
    mut env_state: Option<ResMut<crate::environment::EnvironmentState>>,
    terrain_gen: Option<Res<TerrainGenerator>>,
    mut local_config: Option<ResMut<crate::core::LocalConfig>>,
    btn_q: Query<&Hovered, (With<Button>, With<ToggleTimeFlowButton>)>,
    mut badge_q: Query<(&mut Text, &mut TextColor), With<ToggleTimeFlowBadge>>,
) {
    let Some(ref mut env) = env_state else {
        return;
    };
    let in_world_session =
        *menu_state.get() == MenuState::Pause && *pause_submenu == PauseSubmenu::WorldSession;
    let clicked = in_world_session && mouse.just_pressed(MouseButton::Left);
    let mut toggled = false;
    for hovered in &btn_q {
        if clicked && hovered.get() {
            env.is_time_paused = !env.is_time_paused;
            toggled = true;
        }
    }
    if toggled
        && terrain_gen.as_deref().is_some_and(|g| g.block_lab_mode)
        && let Some(ref mut cfg) = local_config
    {
        cfg.display_world_time_paused = env.is_time_paused;
        let _ = cfg.save();
    }
    if toggled || env.is_changed() {
        let paused = env.is_time_paused;
        let label = if paused {
            loc.as_deref().map_or("Paused", |l| l.t("common.paused"))
        } else {
            loc.as_deref().map_or("Running", |l| l.t("common.running"))
        };
        for (mut text, mut color) in &mut badge_q {
            text.0 = label.to_string();
            color.0 = if paused {
                palette::TEXT_MUTED
            } else {
                palette::TEXT_ACCENT
            };
        }
    }
}

type PauseSavesActionParams<'w, 's> = (
    Query<'w, 's, &'static Hovered, (With<Button>, With<PauseSaveNameBox>)>,
    Query<'w, 's, (&'static mut Text, &'static mut TextColor), With<PauseSaveNameText>>,
    Query<'w, 's, &'static mut BorderColor, With<PauseSaveNameBox>>,
    Query<'w, 's, &'static Hovered, (With<Button>, With<PauseCreateSaveBtn>)>,
    Query<'w, 's, (&'static Hovered, &'static PauseSaveRowAction), With<Button>>,
);

fn handle_pause_saves_input_and_actions(
    mouse: Res<ButtonInput<MouseButton>>,
    mut key_events: MessageReader<bevy::input::keyboard::KeyboardInput>,
    pause_submenu: Res<PauseSubmenu>,
    loc: Option<Res<Localization>>,
    mut saves_ui: ResMut<PauseSavesUiState>,
    mut active_save: Option<ResMut<crate::world::ActiveCampaignSave>>,
    mut toast_state: Option<ResMut<crate::player::hud::GameModeToastState>>,
    (name_box_q, mut name_text_q, mut name_border_q, create_btn_q, row_btn_q): PauseSavesActionParams,
) {
    let clicked = mouse.just_pressed(MouseButton::Left);
    let in_save = *pause_submenu == PauseSubmenu::SaveWorld;
    let in_load = *pause_submenu == PauseSubmenu::LoadSave;

    if !in_save && !in_load {
        saves_ui.input_focused = false;
        saves_ui.confirm_overwrite_slot = None;
        return;
    }

    if in_save {
        let mut focus_changed = false;
        if clicked {
            let mut focused = false;
            for hovered in &name_box_q {
                if hovered.get() {
                    focused = true;
                    break;
                }
            }
            if focused != saves_ui.input_focused {
                saves_ui.input_focused = focused;
                if focused {
                    saves_ui.cursor = saves_ui.new_save_name.chars().count();
                }
                focus_changed = true;
                for mut bc in &mut name_border_q {
                    *bc = BorderColor::all(if focused {
                        palette::CRIMSON_BORDER
                    } else {
                        palette::PANEL_BORDER_SUBTLE
                    });
                }
            }
        }

        let mut text_changed = false;
        let mut submit = false;
        if saves_ui.input_focused {
            let mut cursor = saves_ui.cursor;
            for ev in key_events.read() {
                match crate::menu::text_input::apply_keyboard_input_with_cursor(
                    ev,
                    &mut saves_ui.new_save_name,
                    &mut cursor,
                    28,
                    false,
                ) {
                    crate::menu::text_input::TextInputOutcome::Modified
                    | crate::menu::text_input::TextInputOutcome::CursorMoved => text_changed = true,
                    crate::menu::text_input::TextInputOutcome::Submitted => {
                        saves_ui.input_focused = false;
                        focus_changed = true;
                        submit = true;
                    }
                    crate::menu::text_input::TextInputOutcome::Cancelled => {
                        saves_ui.input_focused = false;
                        focus_changed = true;
                        for mut bc in &mut name_border_q {
                            *bc = BorderColor::all(palette::PANEL_BORDER_SUBTLE);
                        }
                    }
                    crate::menu::text_input::TextInputOutcome::Unchanged => {}
                }
            }
            saves_ui.cursor = cursor;
        } else {
            key_events.clear();
        }

        if text_changed || focus_changed {
            let ph = loc
                .as_deref()
                .map_or("New Save", |l| l.t("menu.saves.new_save"));
            let (display, is_placeholder) = crate::menu::text_input::format_text_input_display(
                &saves_ui.new_save_name,
                saves_ui.cursor,
                saves_ui.input_focused,
                ph,
            );
            let color = if is_placeholder {
                palette::TEXT_MUTED
            } else {
                palette::TEXT_SILVER_BRIGHT
            };
            for (mut t, mut c) in &mut name_text_q {
                t.0 = display.clone();
                c.0 = color;
            }
        }

        let clicked_create = clicked && create_btn_q.iter().any(|h| h.get());
        if (submit || clicked_create)
            && let Some(ref mut act) = active_save
        {
            if crate::world::manual_save_count() >= crate::world::MAX_MANUAL_SAVES {
                if let Some(ref mut toast) = toast_state {
                    let msg = loc
                        .as_deref()
                        .map_or("Manual save limit reached (9 / 9).", |l| {
                            l.t("menu.saves.limit_reached")
                        });
                    toast.show_message(msg);
                }
            } else {
                let raw = saves_ui.new_save_name.trim().to_string();
                let name = if raw.is_empty() {
                    format!("Save {}", crate::world::manual_save_count() + 1)
                } else {
                    raw
                };
                act.pending_save = Some(crate::world::SaveWorldRequest::NewManual { name });
                saves_ui.new_save_name.clear();
                saves_ui.cursor = 0;
                saves_ui.input_focused = false;
                saves_ui.confirm_overwrite_slot = None;
                act.saves_dirty = true;
            }
        }
    }

    if !clicked {
        return;
    }

    for (hovered, action) in &row_btn_q {
        if !hovered.get() {
            continue;
        }
        match action {
            PauseSaveRowAction::Overwrite(slot_id) if in_save => {
                if saves_ui.confirm_overwrite_slot.as_deref() == Some(slot_id.as_str()) {
                    if let Some(ref mut act) = active_save {
                        act.pending_save = Some(crate::world::SaveWorldRequest::Overwrite {
                            slot_id: slot_id.clone(),
                        });
                        act.saves_dirty = true;
                    }
                    saves_ui.confirm_overwrite_slot = None;
                } else {
                    saves_ui.confirm_overwrite_slot = Some(slot_id.clone());
                    if let Some(ref mut act) = active_save {
                        act.saves_dirty = true;
                    }
                }
            }
            PauseSaveRowAction::Delete(slot_id) => {
                if let Err(err) = crate::world::delete_campaign_save(slot_id) {
                    error!("Failed to delete campaign save '{slot_id}': {err}");
                }
                if saves_ui.confirm_overwrite_slot.as_deref() == Some(slot_id.as_str()) {
                    saves_ui.confirm_overwrite_slot = None;
                }
                if let Some(ref mut act) = active_save {
                    if act.current_slot_id.as_deref() == Some(slot_id.as_str()) {
                        act.current_slot_id = None;
                    }
                    act.saves_dirty = true;
                }
            }
            PauseSaveRowAction::Load(slot_id) if in_load => {
                if let Some(ref mut act) = active_save {
                    act.pending_load_slot = Some(slot_id.clone());
                }
                saves_ui.confirm_overwrite_slot = None;
            }
            _ => {}
        }
        break;
    }
}

fn handle_session_compendium_toggle(
    mouse: Res<ButtonInput<MouseButton>>,
    menu_state: Res<State<MenuState>>,
    pause_submenu: Res<PauseSubmenu>,
    loc: Option<Res<Localization>>,
    mut local_config: Option<ResMut<crate::core::LocalConfig>>,
    mut compendium_btn_q: Query<
        &Hovered,
        (
            With<Button>,
            With<ToggleUndiscoveredCompendiumButton>,
            Without<TogglePreloadWorldMapButton>,
        ),
    >,
    mut preload_btn_q: Query<
        &Hovered,
        (
            With<Button>,
            With<TogglePreloadWorldMapButton>,
            Without<ToggleUndiscoveredCompendiumButton>,
        ),
    >,
    mut compendium_badge_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<ToggleUndiscoveredCompendiumBadge>,
            Without<TogglePreloadWorldMapBadge>,
        ),
    >,
    mut preload_badge_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<TogglePreloadWorldMapBadge>,
            Without<ToggleUndiscoveredCompendiumBadge>,
        ),
    >,
) {
    let Some(ref mut cfg) = local_config else {
        return;
    };

    let in_world_session =
        *menu_state.get() == MenuState::Pause && *pause_submenu == PauseSubmenu::WorldSession;
    let clicked = in_world_session && mouse.just_pressed(MouseButton::Left);
    let mut toggled = false;

    for hovered in &mut compendium_btn_q {
        if clicked && hovered.get() {
            cfg.show_undiscovered_compendium = !cfg.show_undiscovered_compendium;
            toggled = true;
        }
    }

    for hovered in &mut preload_btn_q {
        if clicked && hovered.get() {
            cfg.preload_full_world_map = !cfg.preload_full_world_map;
            toggled = true;
        }
    }

    if toggled {
        cfg.save_debounced();
    }

    if toggled || cfg.is_changed() {
        let on_str = loc.as_deref().map_or("ON", |l| l.t("map.state.on"));
        let off_str = loc.as_deref().map_or("OFF", |l| l.t("map.state.off"));

        let comp_enabled = cfg.show_undiscovered_compendium;
        for (mut text, mut color) in &mut compendium_badge_q {
            text.0 = if comp_enabled { on_str } else { off_str }.to_string();
            color.0 = if comp_enabled {
                palette::TEXT_ACCENT
            } else {
                palette::TEXT_MUTED
            };
        }

        let preload_enabled = cfg.preload_full_world_map;
        for (mut text, mut color) in &mut preload_badge_q {
            text.0 = if preload_enabled { on_str } else { off_str }.to_string();
            color.0 = if preload_enabled {
                palette::TEXT_ACCENT
            } else {
                palette::TEXT_MUTED
            };
        }
    }
}

fn handle_session_game_mode_cycle(
    mouse: Res<ButtonInput<MouseButton>>,
    menu_state: Res<State<MenuState>>,
    pause_submenu: Res<PauseSubmenu>,
    loc: Option<Res<Localization>>,
    mut game_mode: Option<ResMut<crate::player::GameMode>>,
    mut player_motion_q: Query<&mut crate::player::PlayerMotion, With<crate::player::Player>>,
    mut btn_q: Query<&Hovered, (With<Button>, With<CycleGameModeButton>)>,
    mut badge_q: Query<&mut Text, With<CycleGameModeBadge>>,
) {
    let Some(ref mut gm) = game_mode else {
        return;
    };
    let in_world_session =
        *menu_state.get() == MenuState::Pause && *pause_submenu == PauseSubmenu::WorldSession;
    let clicked = in_world_session && mouse.just_pressed(MouseButton::Left);
    let mut changed = false;

    for hovered in &mut btn_q {
        if clicked && hovered.get() {
            **gm = match **gm {
                crate::player::GameMode::Survival => crate::player::GameMode::Creative,
                crate::player::GameMode::Creative => crate::player::GameMode::Spectator,
                crate::player::GameMode::Spectator => crate::player::GameMode::Survival,
            };
            if **gm == crate::player::GameMode::Survival {
                for mut motion in &mut player_motion_q {
                    motion.flying = false;
                }
            } else if **gm == crate::player::GameMode::Spectator {
                for mut motion in &mut player_motion_q {
                    motion.flying = true;
                    motion.grounded = false;
                }
            }
            changed = true;
        }
    }

    if changed || gm.is_changed() {
        let label = loc
            .as_deref()
            .map_or(gm.label(), |l| l.t(gm.loc_key()))
            .to_string();
        for mut text in &mut badge_q {
            text.0 = label.clone();
        }
    }
}

fn update_pause_themed_buttons(
    saves_ui: Res<PauseSavesUiState>,
    mut themed_q: Query<
        (
            &Hovered,
            Has<bevy::ui::Pressed>,
            &crate::menu::ThemedButton,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (
            With<Button>,
            Without<FantasyButtonStyle>,
            Without<PauseSaveNameBox>,
        ),
    >,
    mut name_box_q: Query<(&Hovered, &mut BorderColor), With<PauseSaveNameBox>>,
) {
    for (hovered, is_pressed, style, mut bg, mut border) in &mut themed_q {
        let (bg_col, border_col) = style.colors(hovered.get(), is_pressed);
        bg.0 = bg_col;
        *border = BorderColor::all(border_col);
    }
    for (hovered, mut border) in &mut name_box_q {
        let next = if saves_ui.input_focused {
            palette::CRIMSON_BORDER
        } else if hovered.get() {
            palette::PANEL_BORDER
        } else {
            palette::PANEL_BORDER_SUBTLE
        };
        let target = BorderColor::all(next);
        if *border != target {
            *border = target;
        }
    }
}

fn update_pause_button_hover(
    menu_state: Res<State<MenuState>>,
    pause_submenu: Res<PauseSubmenu>,
    mut buttons_query: Query<(&PauseMenuAction, &mut FantasyButtonStyle), With<Button>>,
) {
    let current = *menu_state.get();
    for (action, mut fantasy) in &mut buttons_query {
        let is_selected_submenu = matches!(
            (action, current),
            (PauseMenuAction::Settings, MenuState::Settings)
                | (PauseMenuAction::Controls, MenuState::Controls)
        ) || (current == MenuState::Pause
            && matches!(
                (action, *pause_submenu),
                (PauseMenuAction::WorldSession, PauseSubmenu::WorldSession)
                    | (PauseMenuAction::SaveWorld, PauseSubmenu::SaveWorld)
                    | (PauseMenuAction::LoadSave, PauseSubmenu::LoadSave)
            ));
        if fantasy.active != is_selected_submenu {
            fantasy.active = is_selected_submenu;
        }
    }
}

type PauseRestartParams<'w, 's> = (
    Option<ResMut<'w, VoxelWorld>>,
    Option<ResMut<'w, WorldModificationStore>>,
    Option<Res<'w, TerrainGenerator>>,
    Option<ResMut<'w, VoxelLightRegistry>>,
    Option<ResMut<'w, ChunkMeshRegistry>>,
    Option<ResMut<'w, Assets<Mesh>>>,
    Option<Res<'w, ChunkMaterial>>,
    Option<Res<'w, crate::player::GameMode>>,
    Option<Res<'w, crate::player::WorldSpawnPoint>>,
);

type PauseSessionParams<'w> = (
    Option<ResMut<'w, crate::menu::main_menu::MainMenuPhase>>,
    Option<ResMut<'w, crate::menu::diorama::MenuDioramaState>>,
    Option<ResMut<'w, crate::player::hud::GameModeToastState>>,
    Option<ResMut<'w, crate::player::CharacterRoster>>,
    Option<Res<'w, crate::player::PlayerExperience>>,
    Option<ResMut<'w, crate::menu::journal::JournalProgress>>,
);

fn handle_pause_menu_buttons(
    buttons_query: Query<(&Hovered, &PauseMenuAction), With<Button>>,
    mouse: Res<ButtonInput<MouseButton>>,
    menu_state: Res<State<MenuState>>,
    mut next_state: ResMut<NextState<MenuState>>,
    mut menu_return_target: ResMut<MenuReturnTarget>,
    mut player_query: Query<(&mut Transform, &mut PlayerMotion), With<Player>>,
    mut camera_query: Query<(&mut Transform, &mut PlayerCamera), (With<Camera3d>, Without<Player>)>,
    (
        mut world_query,
        mut modifications_query,
        terrain_generator_query,
        mut light_registry_query,
        mut mesh_registry_query,
        mut meshes_query,
        chunk_material_query,
        game_mode_query,
        world_spawn_query,
    ): PauseRestartParams,
    (
        mut main_menu_phase,
        mut diorama_state,
        mut toast_state,
        mut char_roster,
        player_xp,
        mut journal_progress,
    ): PauseSessionParams,
    lightning_entities_query: Query<
        Entity,
        Or<(
            With<crate::environment::weather::lightning::LightningBoltEntity>,
            With<crate::environment::weather::lightning::LightningImpactLight>,
        )>,
    >,
    mut commands: Commands,
    mut pause_submenu: ResMut<PauseSubmenu>,
    mut app_exit: MessageWriter<bevy::app::AppExit>,
) {
    let left_clicked = mouse.just_pressed(MouseButton::Left);
    if !left_clicked {
        return;
    }

    let current = *menu_state.get();
    for (hovered, action) in &buttons_query {
        if hovered.get() {
            match action {
                PauseMenuAction::Resume => {
                    *pause_submenu = PauseSubmenu::None;
                    next_state.set(MenuState::None);
                }
                PauseMenuAction::SaveWorld => {
                    if let (Some(ref mut roster), Some(xp), Some(ref mut jp)) = (
                        char_roster.as_deref_mut(),
                        player_xp.as_deref(),
                        journal_progress.as_deref_mut(),
                    ) && let Some(active) = roster.active_mut()
                    {
                        xp.write_to_saved(&mut active.progression);
                        jp.write_to_saved(&mut active.progression);
                        jp.dirty_save = false;
                        roster.save_to_disk();
                    }

                    if let (Some(world), Some(ref mut diorama)) =
                        (world_query.as_deref(), diorama_state.as_deref_mut())
                        && diorama.editing
                    {
                        match crate::menu::diorama::save_diorama_from_world(
                            world,
                            &mut diorama.data,
                        ) {
                            Ok(count) => {
                                info!(
                                    "Saved menu panorama ({count} blocks) to assets/scenes/menu_diorama.dworld"
                                );
                                if let Some(ref mut toast) = toast_state {
                                    toast.show_message("Panorama saved!");
                                }
                            }
                            Err(err) => {
                                error!("Failed to save menu panorama: {err}");
                                if let Some(ref mut toast) = toast_state {
                                    toast.show_message("Failed to save panorama!");
                                }
                            }
                        }
                    } else if let (Some(world), Some(terrain_gen)) =
                        (world_query.as_deref(), terrain_generator_query.as_deref())
                        && terrain_gen.block_lab_mode
                    {
                        match crate::generation::generator::chunk_fill::save_display_world_layout(
                            world,
                            terrain_gen,
                        ) {
                            Ok(count) => {
                                let prefab_summary =
                                    match crate::generation::prefabs::export_all_library_plots(
                                        world,
                                        terrain_gen,
                                    ) {
                                        Ok((0, _)) => " (no prefab changes)".to_string(),
                                        Ok((modified, _)) => {
                                            format!(" ({modified} prefab(s) updated)")
                                        }
                                        Err(e) => {
                                            error!("Failed to export prefabs: {e}");
                                            String::new()
                                        }
                                    };
                                info!(
                                    "Saved Display World layout ({count} blocks){prefab_summary}"
                                );
                                if let Some(ref mut toast) = toast_state {
                                    toast.show_message(format!(
                                        "Display World{prefab_summary} saved!"
                                    ));
                                }
                            }
                            Err(err) => error!("Failed to save Display World layout: {err}"),
                        }
                    } else if terrain_generator_query
                        .as_deref()
                        .is_some_and(crate::world::is_adventure_world)
                    {
                        if current != MenuState::Pause {
                            next_state.set(MenuState::Pause);
                            *pause_submenu = PauseSubmenu::SaveWorld;
                        } else if *pause_submenu == PauseSubmenu::SaveWorld {
                            *pause_submenu = PauseSubmenu::None;
                        } else {
                            *pause_submenu = PauseSubmenu::SaveWorld;
                        }
                    } else {
                        info!("Character progression saved to characters.json.");
                        if let Some(ref mut toast) = toast_state {
                            toast.show_message("Character progress saved!");
                        }
                    }
                }
                PauseMenuAction::LoadSave => {
                    if current != MenuState::Pause {
                        next_state.set(MenuState::Pause);
                        *pause_submenu = PauseSubmenu::LoadSave;
                    } else if *pause_submenu == PauseSubmenu::LoadSave {
                        *pause_submenu = PauseSubmenu::None;
                    } else {
                        *pause_submenu = PauseSubmenu::LoadSave;
                    }
                }
                PauseMenuAction::Settings => {
                    *pause_submenu = PauseSubmenu::None;
                    menu_return_target.0 = MenuState::Pause;
                    if current == MenuState::Settings {
                        next_state.set(MenuState::Pause);
                    } else {
                        next_state.set(MenuState::Settings);
                    }
                }
                PauseMenuAction::Controls => {
                    *pause_submenu = PauseSubmenu::None;
                    menu_return_target.0 = MenuState::Pause;
                    if current == MenuState::Controls {
                        next_state.set(MenuState::Pause);
                    } else {
                        next_state.set(MenuState::Controls);
                    }
                }
                PauseMenuAction::WorldSession => {
                    if current != MenuState::Pause {
                        next_state.set(MenuState::Pause);
                        *pause_submenu = PauseSubmenu::WorldSession;
                    } else if *pause_submenu == PauseSubmenu::WorldSession {
                        *pause_submenu = PauseSubmenu::None;
                    } else {
                        *pause_submenu = PauseSubmenu::WorldSession;
                    }
                }
                PauseMenuAction::Screenshots => {
                    *pause_submenu = PauseSubmenu::None;
                    menu_return_target.0 = MenuState::Pause;
                    next_state.set(MenuState::Screenshots);
                }
                PauseMenuAction::Restart => {
                    for entity in &lightning_entities_query {
                        commands.entity(entity).despawn();
                    }

                    // Teleport player and camera to active world spawn (preserving Spectator flight!)
                    let is_spectator = game_mode_query
                        .as_deref()
                        .is_some_and(|gm| *gm == crate::player::GameMode::Spectator);
                    let spawn_pos = world_spawn_query
                        .as_deref()
                        .map_or(Vec3::new(-10.0, 10.38, 14.0), |ws| ws.0);
                    for (mut transform, mut motion) in &mut player_query {
                        transform.translation = spawn_pos;
                        motion.velocity = Vec3::ZERO;
                        motion.flying = is_spectator;
                    }

                    for (mut transform, mut camera) in &mut camera_query {
                        let cam_pos = spawn_pos + Vec3::Y * PLAYER_EYE_HEIGHT;
                        let look_target = cam_pos + Vec3::new(14.0, -2.0, -10.0);
                        *transform =
                            Transform::from_translation(cam_pos).looking_at(look_target, Vec3::Y);
                        let new_pc = PlayerCamera::from_transform(&transform);
                        *camera = new_pc;
                    }

                    // Reverse chunk modifications cleanly on loaded chunks
                    if let (
                        Some(ref mut world),
                        Some(ref mut modifications),
                        Some(terrain_gen),
                        Some(ref mut light_reg),
                        Some(ref mut mesh_reg),
                        Some(ref mut meshes),
                        Some(chunk_mat),
                    ) = (
                        world_query.as_deref_mut(),
                        modifications_query.as_deref_mut(),
                        terrain_generator_query.as_deref(),
                        light_registry_query.as_deref_mut(),
                        mesh_registry_query.as_deref_mut(),
                        meshes_query.as_deref_mut(),
                        chunk_material_query.as_deref(),
                    ) {
                        let modified_coords = modifications.modified_chunks();
                        modifications.clear();

                        for coord in modified_coords {
                            let fresh_chunk = terrain_gen.generate_chunk(coord);
                            world.insert_chunk(coord, fresh_chunk);
                            sync_chunk_lights(&mut commands, world, coord, light_reg);
                            sync_chunk_render(
                                &mut commands,
                                world,
                                coord,
                                mesh_reg,
                                meshes,
                                chunk_mat,
                            );
                        }
                    }

                    // Unified teardown resets vitals, queues, waypoints, LOD meshes, caches, weather & inventory
                    commands.queue(|w: &mut World| {
                        crate::menu::loading::teardown_world_session(w, false);
                    });

                    info!(
                        "Game restarted: player teleported to spawn, world modifications reversed, day reset to 1, weather reset to Clear Sky"
                    );
                    next_state.set(MenuState::None);
                }
                PauseMenuAction::Quit => {
                    if let Some(ref mut diorama) = diorama_state
                        && diorama.editing
                    {
                        // Exit panorama editor cleanly back to Main Menu without tearing down the backdrop
                        diorama.request_exit_edit = true;
                        if let Some(ref mut phase) = main_menu_phase {
                            **phase = crate::menu::main_menu::MainMenuPhase::ActionMenu;
                        }
                        *pause_submenu = PauseSubmenu::None;
                        menu_return_target.0 = MenuState::MainMenu;
                        return;
                    }
                    // Defer all world/mesh cleanup until the opaque Loading Screen is ALREADY
                    // covering 100% of the screen so zero unloaded-void frame is ever visible!
                    if let Some(ref mut phase) = main_menu_phase {
                        **phase = crate::menu::main_menu::MainMenuPhase::ActionMenu;
                    }
                    commands
                        .insert_resource(crate::menu::loading::LoadingPurpose::ReturningToMainMenu);
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::Loading);
                    info!("Exiting session to Main Menu via loading screen");
                }
                PauseMenuAction::ExitGame => {
                    app_exit.write(bevy::app::AppExit::Success);
                }
            }
        }
    }
}
