use std::sync::Arc;

use bevy::{
    ecs::system::SystemParam,
    picking::{Pickable, hover::Hovered},
    prelude::*,
    ui::Pressed,
    ui_widgets::Button,
};

use crate::{
    audio::UiSound,
    core::{AppFont, Localization, text_shadow_default},
    generation::TerrainGenerator,
    player::{
        CharacterReady, CharacterSubrace, PLAYER_EYE_HEIGHT, Player, PlayerCamera, PlayerMotion,
        SelectedRace, SelectedSubrace, WorldSpawnPoint,
    },
    world::{VOXEL_SIZE, WorldSession},
};

use super::{
    GameSettings, MenuReturnTarget, MenuState, ThemedButton,
    theme::{
        DarkFantasyUiKit, FantasyButtonStyle, FantasyButtonText, palette,
        spawn_banner_header, spawn_divider_h, spawn_divider_h_tagged, spawn_divider_v,
        spawn_expandable_banner_bg, spawn_fantasy_ribbon_bg, spawn_nine_slice_panel,
    },
};

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MainMenuPhase {
    #[default]
    Splash,
    ActionMenu,
    NewGameModeSelect,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectedWorldMode {
    #[default]
    Sandbox,
    Laboratory,
}

#[derive(Component)]
pub struct MainMenuRoot;

#[derive(Component)]
pub struct MainMenuSplashContainer;

#[derive(Component)]
pub struct MainMenuActionContainer;

#[derive(Component)]
pub struct MainMenuNewGameContainer;

#[derive(Component)]
pub struct MainMenuPromptText;

#[derive(Component)]
pub struct MainMenuSplashTitleText;

#[derive(Component)]
pub struct MainMenuSplashVersionText;

#[derive(Component, Clone, Copy)]
pub struct MainMenuSplashDivider;

#[derive(Component)]
pub struct MainMenuQuitModal;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainMenuButtonAction {
    NewGame,
    StartSandbox,
    StartLaboratory,
    BackToActionMenu,
    SelectCharacter,
    SelectRosterSlot(usize),
    EditActiveCharacter,
    DeleteActiveCharacter,
    Settings,
    Controls,
    Screenshots,
    Quit,
    ConfirmQuit,
    CancelQuit,
}

#[derive(Component)]
pub struct MainMenuButtonLabel;

#[derive(Component)]
struct MainMenuDisabledButton;

pub struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MainMenuPhase>()
            .init_resource::<SelectedWorldMode>()
            .add_systems(OnEnter(MenuState::MainMenu), spawn_main_menu)
            .add_systems(OnExit(MenuState::MainMenu), despawn_main_menu)
            .add_systems(
                Update,
                (
                    handle_main_menu_splash_inputs,
                    handle_main_menu_action_buttons,
                    refresh_main_menu_on_roster_change,
                    update_main_menu_button_hover,
                    animate_main_menu_splash,
                    sync_main_menu_phase,
                )
                    .chain()
                    .run_if(in_state(MenuState::MainMenu)),
            );
    }
}

fn spawn_text_nav_button(
    parent: &mut ChildSpawnerCommands,
    action: MainMenuButtonAction,
    label: &str,
    font: TextFont,
    kit: &DarkFantasyUiKit,
    primary: bool,
) {
    let idle_col = if primary {
        palette::TEXT_SILVER_BRIGHT
    } else {
        palette::TEXT_NAV_IDLE
    };
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            FantasyButtonStyle {
                idle_tex: None,
                hover_tex: kit.hover_frame.clone(),
                active: false,
                idle_text: idle_col,
                hover_text: palette::TEXT_SILVER_BRIGHT,
                pressed_text: palette::TEXT_ACCENT,
            },
            Node {
                position_type: PositionType::Relative,
                width: px(296.0),
                height: px(48.0),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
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
                Pickable::IGNORE,
                FantasyButtonText,
                Text::new(label),
                font,
                TextColor(idle_col),
                text_shadow_default(),
                ZIndex(2),
            ));
        });
}

fn spawn_disabled_text_nav_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    font: TextFont,
) {
    parent
        .spawn((
            MainMenuDisabledButton,
            Node {
                width: px(296.0),
                height: px(48.0),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|btn| {
            btn.spawn((
                Pickable::IGNORE,
                Text::new(label),
                font,
                TextColor(Color::srgba(0.48, 0.47, 0.52, 0.50)),
            ));
        });
}

fn spawn_fantasy_button(
    parent: &mut ChildSpawnerCommands,
    action: MainMenuButtonAction,
    label: &str,
    font: TextFont,
    text_color: Color,
    idle_tex: Handle<Image>,
    hover_tex: Handle<Image>,
    node: Node,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            FantasyButtonStyle {
                idle_tex: Some(idle_tex.clone()),
                hover_tex,
                active: false,
                idle_text: text_color,
                hover_text: palette::TEXT_SILVER_BRIGHT,
                pressed_text: palette::TEXT_ACCENT,
            },
            node,
        ))
        .with_children(|btn| {
            spawn_fantasy_ribbon_bg(btn, idle_tex, BorderRect::axes(24.0, 12.0), Color::WHITE, true);
            btn.spawn((
                Pickable::IGNORE,
                FantasyButtonText,
                Text::new(label),
                font,
                TextColor(text_color),
                text_shadow_default(),
                ZIndex(2),
            ));
        });
}

fn spawn_disabled_fantasy_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    font: TextFont,
    idle_tex: Handle<Image>,
    node: Node,
) {
    parent
        .spawn((MainMenuDisabledButton, node))
        .with_children(|btn| {
            spawn_fantasy_ribbon_bg(
                btn,
                idle_tex,
                BorderRect::axes(24.0, 12.0),
                Color::srgba(0.40, 0.38, 0.44, 0.55),
                true,
            );
            btn.spawn((
                Pickable::IGNORE,
                Text::new(label),
                font,
                TextColor(Color::srgba(0.48, 0.47, 0.52, 0.55)),
                text_shadow_default(),
                ZIndex(2),
            ));
        });
}

fn spawn_main_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<Localization>>,
    _game_settings: Option<Res<GameSettings>>,
    phase: Res<MainMenuPhase>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    _appearance: Option<Res<crate::player::CharacterAppearance>>,
    roster: Option<Res<crate::player::CharacterRoster>>,
    character_ready: Option<Res<CharacterReady>>,
) {
    let kit = DarkFantasyUiKit::load(&asset_server);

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

    let title_str = loc
        .as_ref()
        .map_or("VOXEL ENGINE", |l| l.t("menu.main.title"));
    let version_str = loc
        .as_ref()
        .map_or("Alpha 0.3.0", |l| l.t("menu.main.version"));
    let press_any_str = loc
        .as_ref()
        .map_or("Press any key to start", |l| l.t("menu.main.press_any_key"));

    let new_game_str = loc
        .as_ref()
        .map_or("New Game", |l| l.t("menu.main.new_game"));
    let new_game_title_str = loc
        .as_ref()
        .map_or("SELECT WORLD MODE", |l| l.t("menu.main.new_game.title"));
    let new_game_subtitle_str = loc
        .as_ref()
        .map_or("Choose how you want to begin your journey", |l| {
            l.t("menu.main.new_game.subtitle")
        });
    let sbx_title_str = loc
        .as_ref()
        .map_or("Sandbox World", |l| l.t("menu.main.mode.sandbox.title"));
    let sbx_tag_str = loc
        .as_ref()
        .map_or("INFINITE PROCEDURAL", |l| l.t("menu.main.mode.sandbox.tag"));
    let sbx_desc_str = loc.as_ref().map_or(
        "An infinite procedurally generated world with diverse biomes and total freedom to explore and build.",
        |l| l.t("menu.main.mode.sandbox.desc"),
    );
    let sbx_cta_str = loc
        .as_ref()
        .map_or("Start Sandbox  >", |l| l.t("menu.main.mode.sandbox.cta"));
    let lab_title_str = loc
        .as_ref()
        .map_or("Laboratory", |l| l.t("menu.main.mode.laboratory.title"));
    let lab_tag_str = loc
        .as_ref()
        .map_or("BIOME ATLAS", |l| l.t("menu.main.mode.laboratory.tag"));
    let lab_desc_str = loc.as_ref().map_or(
        "A compact circular world showcasing all 26 biomes side-by-side in radial slices for rapid inspection.",
        |l| l.t("menu.main.mode.laboratory.desc"),
    );
    let lab_cta_str = loc
        .as_ref()
        .map_or("Start Laboratory  >", |l| l.t("menu.main.mode.laboratory.cta"));
    let settings_str = "Settings & Options";
    let controls_str = "Controls & Keybinds";
    let quit_str = loc
        .as_ref()
        .map_or("Quit to Desktop", |l| l.t("menu.main.quit"));
    let create_hint_str = loc
        .as_ref()
        .map_or("Create a character first to play", |l| {
            l.t("menu.main.create_character_hint")
        });
    let create_char_btn_str = loc
        .as_ref()
        .map_or("Create Character  >", |l| l.t("menu.main.create_character"));

    let is_char_ready = character_ready.is_some_and(|r| r.0);
    let subrace = selected_subrace.map_or(CharacterSubrace::default(), |s| s.0);

    let current_phase = *phase;

    commands
        .spawn((
            MainMenuRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                width: percent(100.0),
                height: percent(100.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            ZIndex(300),
        ))
        .with_children(|root| {
            // Live 3D Campfire Diorama renders directly behind the Main Menu UI!
            // Keep only a subtle dark vignette so title & menu buttons remain crisp and readable.
            root.spawn((
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    width: percent(100.0),
                    height: percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.16)),
                ZIndex(1),
            ));

            // Splash Screen Container (Centered Title + Press Any Key)
            let splash_display = if current_phase == MainMenuPhase::Splash {
                Display::Flex
            } else {
                Display::None
            };
            let splash_visibility = if current_phase == MainMenuPhase::Splash {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };

            root.spawn((
                MainMenuSplashContainer,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(0.0),
                    bottom: px(0.0),
                    display: splash_display,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::vertical(percent(14.0)),
                    ..default()
                },
                splash_visibility,
                ZIndex(10),
            ))
            .with_children(|splash| {
                splash
                    .spawn(Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(6.0),
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            MainMenuSplashTitleText,
                            Text::new(title_str),
                            TextLayout::justify(Justify::Center),
                            make_font(76.0),
                            TextColor(Color::srgba(0.93, 0.92, 0.90, 0.0)),
                            TextShadow {
                                offset: Vec2::new(3.0, 3.0),
                                color: Color::srgba(0.0, 0.0, 0.0, 0.0),
                            },
                        ));
                        spawn_divider_h_tagged(
                            hdr,
                            &kit,
                            px(420.0),
                            UiRect::vertical(px(6.0)),
                            Color::srgba(1.0, 1.0, 1.0, 0.0),
                            MainMenuSplashDivider,
                        );
                        hdr.spawn((
                            MainMenuSplashVersionText,
                            Text::new(version_str),
                            TextLayout::justify(Justify::Center),
                            make_font(20.0),
                            TextColor(Color::srgba(0.84, 0.28, 0.32, 0.0)),
                            TextShadow {
                                offset: Vec2::new(1.5, 1.5),
                                color: Color::srgba(0.0, 0.0, 0.0, 0.0),
                            },
                        ));
                    });

                splash.spawn((
                    MainMenuPromptText,
                    Text::new(press_any_str),
                    make_font(24.0),
                    TextColor(Color::srgba(0.96, 0.97, 1.0, 0.0)),
                    TextShadow {
                        offset: Vec2::new(2.5, 2.5),
                        color: Color::srgba(0.0, 0.0, 0.0, 0.0),
                    },
                ));
            });

            // Action Menu Container (Expandable Witcher 3 vertical strip + optional New Game cascade + right Character showcase)
            let show_action_shell = current_phase != MainMenuPhase::Splash;
            let action_display = if show_action_shell {
                Display::Flex
            } else {
                Display::None
            };
            let action_visibility = if show_action_shell {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            let is_new_game_open = current_phase == MainMenuPhase::NewGameModeSelect;
            let new_game_display = if is_new_game_open {
                Display::Flex
            } else {
                Display::None
            };
            let new_game_visibility = if is_new_game_open {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };

            root.spawn((
                MainMenuActionContainer,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(0.0),
                    bottom: px(0.0),
                    display: action_display,
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Stretch,
                    ..default()
                },
                action_visibility,
                ZIndex(10),
            ))
            .with_children(|action_root| {
                // LEFT SIDE: Expandable Witcher 3 vertical strip (Column 1 Nav + optional Column 2 New Game Cascade)
                action_root
                    .spawn(Node {
                        position_type: PositionType::Relative,
                        margin: UiRect::left(px(54.0)),
                        height: percent(100.0),
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Stretch,
                        ..default()
                    })
                    .with_children(|left_strip| {
                        spawn_expandable_banner_bg(left_strip, &kit);

                        // Column 1: Top Header & Navigation Column (384px fixed)
                        left_strip
                            .spawn((
                                Node {
                                    width: px(384.0),
                                    min_width: px(384.0),
                                    flex_shrink: 0.0,
                                    height: percent(100.0),
                                    padding: UiRect::new(px(34.0), px(34.0), px(88.0), px(44.0)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::FlexStart,
                                    row_gap: px(6.0),
                                    ..default()
                                },
                                ZIndex(2),
                            ))
                            .with_children(|left_col| {
                                spawn_banner_header(
                                    left_col,
                                    &kit,
                                    loc.as_deref(),
                                    font_handle.as_ref(),
                                );

                                // 1. Continue (placeholder until saves/progression exist)
                                spawn_disabled_text_nav_button(
                                    left_col,
                                    "Continue",
                                    make_font(19.0),
                                );

                                // 2. New Game (locked until a character is created/selected)
                                if is_char_ready {
                                    spawn_text_nav_button(
                                        left_col,
                                        MainMenuButtonAction::NewGame,
                                        new_game_str,
                                        make_font(19.0),
                                        &kit,
                                        true,
                                    );
                                } else {
                                    left_col
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            align_items: AlignItems::Center,
                                            row_gap: px(2.0),
                                            margin: UiRect::bottom(px(4.0)),
                                            ..default()
                                        })
                                        .with_children(|locked| {
                                            spawn_disabled_text_nav_button(
                                                locked,
                                                new_game_str,
                                                make_font(19.0),
                                            );
                                            locked.spawn((
                                                Pickable::IGNORE,
                                                Text::new(create_hint_str),
                                                make_font(12.5),
                                                TextColor(palette::TEXT_ACCENT),
                                                text_shadow_default(),
                                            ));
                                        });
                                }

                                // 3. Load Save (placeholder until saves exist)
                                spawn_disabled_text_nav_button(
                                    left_col,
                                    "Load Save",
                                    make_font(19.0),
                                );

                                // 4-7. Secondary text-only navigation items (Title Case, uniform size)
                                let screenshots_str = loc
                                    .as_deref()
                                    .map_or("Screenshots", |l| l.t("menu.main.screenshots"));
                                let secondary = [
                                    (MainMenuButtonAction::Settings, settings_str),
                                    (MainMenuButtonAction::Controls, controls_str),
                                    (MainMenuButtonAction::Screenshots, screenshots_str),
                                    (MainMenuButtonAction::Quit, quit_str),
                                ];

                                for (action, label) in secondary {
                                    spawn_text_nav_button(
                                        left_col,
                                        action,
                                        label,
                                        make_font(19.0),
                                        &kit,
                                        false,
                                    );
                                }
                            });

                        // Column 2: Cascading World Mode Selector inside the expanded left banner
                        left_strip
                            .spawn((
                                MainMenuNewGameContainer,
                                Node {
                                    height: percent(100.0),
                                    display: new_game_display,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Stretch,
                                    ..default()
                                },
                                new_game_visibility,
                                ZIndex(2),
                            ))
                            .with_children(|ng_outer| {
                                spawn_divider_v(
                                    ng_outer,
                                    &kit,
                                    percent(88.0),
                                    UiRect::horizontal(px(4.0)),
                                    Color::WHITE,
                                );

                                ng_outer
                                    .spawn(Node {
                                        width: px(420.0),
                                        height: percent(100.0),
                                        padding: UiRect::new(
                                            px(24.0),
                                            px(44.0),
                                            px(88.0),
                                            px(44.0),
                                        ),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::FlexStart,
                                        align_items: AlignItems::Stretch,
                                        row_gap: px(16.0),
                                        ..default()
                                    })
                                    .with_children(|ng_col| {
                                        ng_col
                                            .spawn(Node {
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Column,
                                                align_items: AlignItems::FlexStart,
                                                row_gap: px(4.0),
                                                ..default()
                                            })
                                            .with_children(|hdr| {
                                                hdr.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(new_game_title_str),
                                                    make_font(24.0),
                                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                                    text_shadow_default(),
                                                ));
                                                hdr.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(new_game_subtitle_str),
                                                    make_font(13.5),
                                                    TextColor(palette::TEXT_MUTED),
                                                    text_shadow_default(),
                                                ));
                                                spawn_divider_h(
                                                    hdr,
                                                    &kit,
                                                    percent(100.0),
                                                    UiRect::vertical(px(4.0)),
                                                    Color::WHITE,
                                                );
                                            });

                                        ng_col
                                            .spawn(Node {
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Column,
                                                align_items: AlignItems::Stretch,
                                                row_gap: px(16.0),
                                                ..default()
                                            })
                                            .with_children(|cards| {
                                                let modes = [
                                                    (
                                                        MainMenuButtonAction::StartLaboratory,
                                                        lab_tag_str,
                                                        lab_title_str,
                                                        lab_desc_str,
                                                        lab_cta_str,
                                                        Color::srgb(0.44, 0.92, 0.64),
                                                    ),
                                                    (
                                                        MainMenuButtonAction::StartSandbox,
                                                        sbx_tag_str,
                                                        sbx_title_str,
                                                        sbx_desc_str,
                                                        sbx_cta_str,
                                                        Color::srgb(0.42, 0.82, 0.95),
                                                    ),
                                                ];

                                                for (action, tag, title, desc, cta, tag_color) in
                                                    modes
                                                {
                                                    cards
                                                        .spawn((
                                                            Button,
                                                            Hovered::default(),
                                                            action,
                                                            ThemedButton::default(),
                                                            Node {
                                                                width: percent(100.0),
                                                                padding: UiRect::all(px(20.0)),
                                                                border: UiRect::all(px(1.5)),
                                                                border_radius: BorderRadius::all(
                                                                    px(6.0),
                                                                ),
                                                                display: Display::Flex,
                                                                flex_direction:
                                                                    FlexDirection::Column,
                                                                justify_content:
                                                                    JustifyContent::SpaceBetween,
                                                                align_items: AlignItems::FlexStart,
                                                                row_gap: px(10.0),
                                                                ..default()
                                                            },
                                                            BackgroundColor(palette::BTN_NORMAL_BG),
                                                            BorderColor::all(
                                                                palette::BTN_NORMAL_BORDER,
                                                            ),
                                                        ))
                                                        .with_children(|card| {
                                                            card.spawn((
                                                                Pickable::IGNORE,
                                                                Node {
                                                                    padding: UiRect::axes(
                                                                        px(10.0),
                                                                        px(4.0),
                                                                    ),
                                                                    border_radius:
                                                                        BorderRadius::all(px(4.0)),
                                                                    ..default()
                                                                },
                                                                BackgroundColor(Color::srgba(
                                                                    0.04, 0.05, 0.08, 0.78,
                                                                )),
                                                            ))
                                                            .with_children(|pill| {
                                                                pill.spawn((
                                                                    Pickable::IGNORE,
                                                                    Text::new(tag),
                                                                    make_font(11.0),
                                                                    TextColor(tag_color),
                                                                ));
                                                            });

                                                            card.spawn((
                                                                Pickable::IGNORE,
                                                                MainMenuButtonLabel,
                                                                Text::new(title),
                                                                make_font(22.0),
                                                                TextColor(
                                                                    palette::TEXT_SILVER_BRIGHT,
                                                                ),
                                                                text_shadow_default(),
                                                            ));

                                                            card.spawn((
                                                                Pickable::IGNORE,
                                                                Text::new(desc),
                                                                make_font(13.5),
                                                                TextColor(palette::TEXT_MUTED),
                                                            ));

                                                            card.spawn((
                                                                Pickable::IGNORE,
                                                                Text::new(cta),
                                                                make_font(15.0),
                                                                TextColor(palette::TEXT_ACCENT),
                                                                text_shadow_default(),
                                                            ));
                                                        });
                                                }
                                            });
                                    });
                            });
                    });

                // RIGHT SIDE: Fixed-size (370x556) 3-Slot Character Showcase Panel aligned at 28px right edge
                action_root
                    .spawn(Node {
                        display: Display::Flex,
                        align_items: AlignItems::Center,
                        margin: UiRect::right(px(28.0)),
                        ..default()
                    })
                    .with_children(|right_wrap| {
                        right_wrap
                            .spawn(Node {
                                position_type: PositionType::Relative,
                                width: px(370.0),
                                min_width: px(370.0),
                                flex_shrink: 0.0,
                                height: px(556.0),
                                padding: UiRect::all(px(26.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            })
                            .with_children(|char_card| {
                                spawn_nine_slice_panel(char_card, &kit);

                                let chars_title = loc
                                    .as_ref()
                                    .map_or("CHARACTERS", |l| l.t("menu.main.characters_title"));
                                let edit_str = loc
                                    .as_ref()
                                    .map_or("Edit", |l| l.t("menu.main.edit_character"));
                                let new_char_str = loc
                                    .as_ref()
                                    .map_or("+ New Character", |l| l.t("menu.main.new_character"));
                                let del_str = loc
                                    .as_ref()
                                    .map_or("Delete", |l| l.t("menu.main.delete_character"));

                                let roster_ref = roster.as_deref();
                                let saved_count = roster_ref.map_or(0, |r| r.characters.len());
                                let active_idx = roster_ref.and_then(|r| r.active_index).unwrap_or(0);
                                let attrs = subrace.attributes();

                                // Top Group: Header + Divider + All 3 Fixed Character Slots
                                char_card
                                    .spawn((
                                        Node {
                                            width: percent(100.0),
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            align_items: AlignItems::Center,
                                            row_gap: px(12.0),
                                            ..default()
                                        },
                                        ZIndex(2),
                                    ))
                                    .with_children(|top_group| {
                                        top_group
                                            .spawn(Node {
                                                width: percent(100.0),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            })
                                            .with_children(|hdr| {
                                                hdr.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(chars_title.to_uppercase()),
                                                    make_font(14.0),
                                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                                ));
                                                hdr.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(format!(
                                                        "{} / {}",
                                                        saved_count,
                                                        crate::player::MAX_SAVED_CHARACTERS
                                                    )),
                                                    make_font(14.0),
                                                    TextColor(palette::TEXT_ACCENT),
                                                ));
                                            });

                                        spawn_divider_h(
                                            top_group,
                                            &kit,
                                            percent(100.0),
                                            UiRect::ZERO,
                                            Color::srgba(1.0, 1.0, 1.0, 0.85),
                                        );

                                        // Always show all 3 roster slots so panel height stays fixed
                                        top_group
                                            .spawn(Node {
                                                width: percent(100.0),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Column,
                                                row_gap: px(10.0),
                                                ..default()
                                            })
                                            .with_children(|list| {
                                                for idx in 0..crate::player::MAX_SAVED_CHARACTERS {
                                                    if let Some(saved) =
                                                        roster_ref.and_then(|r| r.characters.get(idx))
                                                    {
                                                        let is_active =
                                                            is_char_ready && idx == active_idx;
                                                        let s_icon = asset_server
                                                            .load(saved.origin.icon_asset_path());
                                                        let s_origin = saved
                                                            .origin
                                                            .display_name(loc.as_deref());
                                                        list.spawn((
                                                            Button,
                                                            Hovered::default(),
                                                            MainMenuButtonAction::SelectRosterSlot(
                                                                idx,
                                                            ),
                                                            Node {
                                                                width: percent(100.0),
                                                                height: px(72.0),
                                                                padding: UiRect::axes(
                                                                    px(12.0),
                                                                    px(8.0),
                                                                ),
                                                                border: UiRect::all(px(
                                                                    if is_active { 1.5 } else { 1.0 },
                                                                )),
                                                                border_radius: BorderRadius::all(
                                                                    px(2.0),
                                                                ),
                                                                display: Display::Flex,
                                                                flex_direction: FlexDirection::Row,
                                                                align_items: AlignItems::Center,
                                                                column_gap: px(12.0),
                                                                ..default()
                                                            },
                                                            BackgroundColor(if is_active {
                                                                palette::SLOT_SELECTED_BG
                                                            } else {
                                                                palette::PANEL_INNER_BG
                                                            }),
                                                            BorderColor::all(if is_active {
                                                                palette::CRIMSON_BORDER
                                                            } else {
                                                                palette::PANEL_BORDER_SUBTLE
                                                            }),
                                                        ))
                                                        .with_children(|slot| {
                                                            slot.spawn((
                                                                Pickable::IGNORE,
                                                                ImageNode {
                                                                    image: s_icon,
                                                                    image_mode:
                                                                        NodeImageMode::Stretch,
                                                                    ..default()
                                                                },
                                                                Node {
                                                                    width: px(44.0),
                                                                    height: px(44.0),
                                                                    flex_shrink: 0.0,
                                                                    ..default()
                                                                },
                                                            ));
                                                            slot.spawn(Node {
                                                                display: Display::Flex,
                                                                flex_direction:
                                                                    FlexDirection::Column,
                                                                row_gap: px(3.0),
                                                                ..default()
                                                            })
                                                            .with_children(|info| {
                                                                info.spawn((
                                                                    Pickable::IGNORE,
                                                                    Text::new(
                                                                        saved
                                                                            .appearance
                                                                            .name
                                                                            .clone(),
                                                                    ),
                                                                    make_font(16.0),
                                                                    TextColor(if is_active {
                                                                        palette::TEXT_SILVER_BRIGHT
                                                                    } else {
                                                                        palette::TEXT_PRIMARY
                                                                    }),
                                                                    text_shadow_default(),
                                                                ));
                                                                info.spawn((
                                                                    Pickable::IGNORE,
                                                                    Text::new(format!(
                                                                        "{}  ·  Lv. 1",
                                                                        s_origin
                                                                    )),
                                                                    make_font(12.0),
                                                                    TextColor(palette::TEXT_MUTED),
                                                                ));
                                                            });
                                                        });
                                                    } else {
                                                        // Empty Character Slot (clickable to create new character)
                                                        list.spawn((
                                                            Button,
                                                            Hovered::default(),
                                                            MainMenuButtonAction::SelectCharacter,
                                                            Node {
                                                                width: percent(100.0),
                                                                height: px(72.0),
                                                                padding: UiRect::axes(
                                                                    px(12.0),
                                                                    px(8.0),
                                                                ),
                                                                border: UiRect::all(px(1.0)),
                                                                border_radius: BorderRadius::all(
                                                                    px(2.0),
                                                                ),
                                                                display: Display::Flex,
                                                                flex_direction: FlexDirection::Row,
                                                                align_items: AlignItems::Center,
                                                                column_gap: px(12.0),
                                                                ..default()
                                                            },
                                                            BackgroundColor(Color::srgba(
                                                                0.032, 0.028, 0.038, 0.65,
                                                            )),
                                                            BorderColor::all(Color::srgba(
                                                                0.22, 0.24, 0.28, 0.45,
                                                            )),
                                                        ))
                                                        .with_children(|slot| {
                                                            slot.spawn((
                                                                Pickable::IGNORE,
                                                                Node {
                                                                    width: px(44.0),
                                                                    height: px(44.0),
                                                                    flex_shrink: 0.0,
                                                                    border: UiRect::all(px(1.0)),
                                                                    display: Display::Flex,
                                                                    justify_content:
                                                                        JustifyContent::Center,
                                                                    align_items:
                                                                        AlignItems::Center,
                                                                    ..default()
                                                                },
                                                                BackgroundColor(Color::srgba(
                                                                    0.02, 0.02, 0.025, 0.7,
                                                                )),
                                                                BorderColor::all(Color::srgba(
                                                                    0.24, 0.25, 0.29, 0.5,
                                                                )),
                                                            ))
                                                            .with_child((
                                                                Pickable::IGNORE,
                                                                Text::new("+"),
                                                                make_font(20.0),
                                                                TextColor(palette::TEXT_MUTED),
                                                            ));

                                                            slot.spawn(Node {
                                                                display: Display::Flex,
                                                                flex_direction:
                                                                    FlexDirection::Column,
                                                                row_gap: px(2.0),
                                                                ..default()
                                                            })
                                                            .with_children(|info| {
                                                                info.spawn((
                                                                    Pickable::IGNORE,
                                                                    Text::new(format!(
                                                                        "Empty Slot {}",
                                                                        idx + 1
                                                                    )),
                                                                    make_font(14.5),
                                                                    TextColor(palette::TEXT_MUTED),
                                                                ));
                                                                info.spawn((
                                                                    Pickable::IGNORE,
                                                                    Text::new(new_char_str),
                                                                    make_font(11.5),
                                                                    TextColor(Color::srgba(
                                                                        0.62, 0.30, 0.34, 0.78,
                                                                    )),
                                                                ));
                                                            });
                                                        });
                                                    }
                                                }
                                            });
                                    });

                                // Bottom Group: Attributes Summary + New Dark Fantasy Ribbon Buttons
                                char_card
                                    .spawn((
                                        Node {
                                            width: percent(100.0),
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: px(10.0),
                                            ..default()
                                        },
                                        ZIndex(2),
                                    ))
                                    .with_children(|bottom_group| {
                                        // Attribute Summary Row
                                        bottom_group
                                            .spawn(Node {
                                                width: percent(100.0),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceBetween,
                                                column_gap: px(8.0),
                                                ..default()
                                            })
                                            .with_children(|row| {
                                                let (hp_val, def_val, spd_val) = if is_char_ready {
                                                    (
                                                        format!("{}", attrs.max_health),
                                                        format!("{}", attrs.defense),
                                                        format!(
                                                            "{}%",
                                                            (attrs.move_speed_multiplier * 100.0)
                                                                .round()
                                                                as i32
                                                        ),
                                                    )
                                                } else {
                                                    (
                                                        "—".to_string(),
                                                        "—".to_string(),
                                                        "—".to_string(),
                                                    )
                                                };
                                                let pills = [
                                                    (
                                                        loc.as_ref()
                                                            .map_or("HP", |l| l.t("attr.health")),
                                                        hp_val,
                                                    ),
                                                    (
                                                        loc.as_ref()
                                                            .map_or("Def", |l| l.t("attr.defense")),
                                                        def_val,
                                                    ),
                                                    (
                                                        loc.as_ref().map_or("Spd", |l| {
                                                            l.t("attr.move_speed")
                                                        }),
                                                        spd_val,
                                                    ),
                                                ];

                                                for (k, v) in pills {
                                                    row.spawn((
                                                        Pickable::IGNORE,
                                                        Node {
                                                            flex_grow: 1.0,
                                                            padding: UiRect::axes(px(8.0), px(6.0)),
                                                            border: UiRect::all(px(1.0)),
                                                            border_radius: BorderRadius::all(
                                                                px(2.0),
                                                            ),
                                                            display: Display::Flex,
                                                            flex_direction: FlexDirection::Column,
                                                            align_items: AlignItems::Center,
                                                            row_gap: px(2.0),
                                                            ..default()
                                                        },
                                                        BackgroundColor(palette::PANEL_INNER_BG),
                                                        BorderColor::all(
                                                            palette::PANEL_BORDER_SUBTLE,
                                                        ),
                                                    ))
                                                    .with_children(|pill| {
                                                        pill.spawn((
                                                            Pickable::IGNORE,
                                                            Text::new(k),
                                                            make_font(11.0),
                                                            TextColor(palette::TEXT_MUTED),
                                                        ));
                                                        pill.spawn((
                                                            Pickable::IGNORE,
                                                            Text::new(v),
                                                            make_font(14.0),
                                                            TextColor(palette::TEXT_PRIMARY),
                                                        ));
                                                    });
                                                }
                                            });

                                        if is_char_ready {
                                            // [ Edit ] + [ Delete ]
                                            bottom_group
                                                .spawn(Node {
                                                    width: percent(100.0),
                                                    display: Display::Flex,
                                                    flex_direction: FlexDirection::Row,
                                                    column_gap: px(8.0),
                                                    ..default()
                                                })
                                                .with_children(|row| {
                                                    spawn_fantasy_button(
                                                        row,
                                                        MainMenuButtonAction::EditActiveCharacter,
                                                        edit_str,
                                                        make_font(14.5),
                                                        palette::TEXT_PRIMARY,
                                                        kit.button_idle.clone(),
                                                        kit.hover_frame.clone(),
                                                        Node {
                                                            position_type: PositionType::Relative,
                                                            flex_grow: 1.5,
                                                            height: px(46.0),
                                                            display: Display::Flex,
                                                            justify_content: JustifyContent::Center,
                                                            align_items: AlignItems::Center,
                                                            ..default()
                                                        },
                                                    );
                                                    spawn_fantasy_button(
                                                        row,
                                                        MainMenuButtonAction::DeleteActiveCharacter,
                                                        del_str,
                                                        make_font(14.0),
                                                        palette::TEXT_SILVER_BRIGHT,
                                                        kit.button_accent.clone(),
                                                        kit.hover_frame.clone(),
                                                        Node {
                                                            position_type: PositionType::Relative,
                                                            flex_grow: 1.0,
                                                            height: px(46.0),
                                                            display: Display::Flex,
                                                            justify_content: JustifyContent::Center,
                                                            align_items: AlignItems::Center,
                                                            ..default()
                                                        },
                                                    );
                                                });

                                            let new_btn_node = Node {
                                                position_type: PositionType::Relative,
                                                width: percent(100.0),
                                                height: px(46.0),
                                                display: Display::Flex,
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            };
                                            if saved_count < crate::player::MAX_SAVED_CHARACTERS {
                                                spawn_fantasy_button(
                                                    bottom_group,
                                                    MainMenuButtonAction::SelectCharacter,
                                                    new_char_str,
                                                    make_font(14.5),
                                                    palette::TEXT_SILVER_BRIGHT,
                                                    kit.button_accent.clone(),
                                                    kit.hover_frame.clone(),
                                                    new_btn_node,
                                                );
                                            } else {
                                                spawn_disabled_fantasy_button(
                                                    bottom_group,
                                                    new_char_str,
                                                    make_font(14.5),
                                                    kit.button_idle.clone(),
                                                    new_btn_node,
                                                );
                                            }
                                        } else {
                                            spawn_fantasy_button(
                                                bottom_group,
                                                MainMenuButtonAction::SelectCharacter,
                                                create_char_btn_str,
                                                make_font(16.0),
                                                palette::TEXT_SILVER_BRIGHT,
                                                kit.button_accent.clone(),
                                                kit.hover_frame.clone(),
                                                Node {
                                                    position_type: PositionType::Relative,
                                                    width: percent(100.0),
                                                    height: px(46.0),
                                                    display: Display::Flex,
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                            );
                                        }
                                    });
                            });
                    });
            });

            // Splash ESC Quit Confirmation Modal (hidden by default; shown when pressing ESC on Splash)
            root.spawn((
                MainMenuQuitModal,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(0.0),
                    bottom: px(0.0),
                    display: Display::None,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.58)),
                Visibility::Hidden,
                ZIndex(50),
            ))
            .with_children(|overlay| {
                overlay
                    .spawn(Node {
                        position_type: PositionType::Relative,
                        width: px(392.0),
                        padding: UiRect::all(px(30.0)),
                        display: Display::Flex,
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(14.0),
                        ..default()
                    })
                    .with_children(|card| {
                        spawn_nine_slice_panel(card, &kit);
                        card.spawn((
                            Pickable::IGNORE,
                            Text::new("Quit to Desktop?"),
                            make_font(22.0),
                            TextColor(palette::TEXT_SILVER_BRIGHT),
                            text_shadow_default(),
                            ZIndex(2),
                        ));
                        spawn_divider_h(
                            card,
                            &kit,
                            percent(100.0),
                            UiRect::ZERO,
                            Color::WHITE,
                        );
                        card.spawn((
                            Pickable::IGNORE,
                            Text::new("Are you sure you want to close Voxel Engine?"),
                            make_font(14.0),
                            TextColor(palette::TEXT_MUTED),
                            ZIndex(2),
                        ));
                        card.spawn((
                            Node {
                                width: percent(100.0),
                                margin: UiRect::top(px(8.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                column_gap: px(14.0),
                                ..default()
                            },
                            ZIndex(2),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                Button,
                                Hovered::default(),
                                MainMenuButtonAction::CancelQuit,
                                ThemedButton::default(),
                                Node {
                                    flex_grow: 1.0,
                                    height: px(44.0),
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(4.0)),
                                    display: Display::Flex,
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(palette::BTN_NORMAL_BG),
                                BorderColor::all(palette::BTN_NORMAL_BORDER),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Pickable::IGNORE,
                                    MainMenuButtonLabel,
                                    Text::new("Cancel"),
                                    make_font(15.0),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));
                            });

                            row.spawn((
                                Button,
                                Hovered::default(),
                                MainMenuButtonAction::ConfirmQuit,
                                ThemedButton::crimson(),
                                Node {
                                    flex_grow: 1.0,
                                    height: px(44.0),
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(3.0)),
                                    display: Display::Flex,
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(palette::CRIMSON_BG),
                                BorderColor::all(palette::CRIMSON_BORDER),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Pickable::IGNORE,
                                    MainMenuButtonLabel,
                                    Text::new("Quit"),
                                    make_font(15.0),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));
                            });
                        });
                    });
            });
        });
}

fn despawn_main_menu(mut commands: Commands, query: Query<Entity, With<MainMenuRoot>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

fn handle_main_menu_splash_inputs(
    time: Res<Time>,
    mut phase: ResMut<MainMenuPhase>,
    diorama: Option<Res<super::diorama::MenuDioramaState>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut quit_modal_q: Query<(&mut Node, &mut Visibility), With<MainMenuQuitModal>>,
    quit_btns_q: Query<(Entity, &Hovered, &MainMenuButtonAction), With<Button>>,
    mut commands: Commands,
) {
    if *phase != MainMenuPhase::Splash {
        return;
    }

    // Wait until the startup black curtain & Splash title fade-in are underway
    let ui_alpha = diorama.as_ref().map_or(1.0, |d| d.intro_ui_alpha);
    if time.elapsed_secs() < 0.45 || ui_alpha < 0.35 {
        return;
    }

    let modal_open = quit_modal_q
        .iter()
        .any(|(_, vis)| *vis == Visibility::Visible);

    // Pressing ESC on Splash toggles the "Quit to Desktop?" confirmation modal instead of entering ActionMenu!
    if keyboard.just_pressed(KeyCode::Escape) {
        let next_open = !modal_open;
        for (mut node, mut vis) in &mut quit_modal_q {
            node.display = if next_open {
                Display::Flex
            } else {
                Display::None
            };
            *vis = if next_open {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
        commands.trigger(UiSound::Click);
        return;
    }

    // While the Quit confirmation modal is open, handle only ConfirmQuit / CancelQuit clicks
    if modal_open {
        if mouse.just_pressed(MouseButton::Left) {
            for (entity, hovered, action) in &quit_btns_q {
                if !hovered.get() {
                    continue;
                }
                commands.entity(entity).remove::<Pressed>();
                match *action {
                    MainMenuButtonAction::ConfirmQuit => {
                        commands.write_message(bevy::app::AppExit::Success);
                        return;
                    }
                    MainMenuButtonAction::CancelQuit => {
                        for (mut node, mut vis) in &mut quit_modal_q {
                            node.display = Display::None;
                            *vis = Visibility::Hidden;
                        }
                        commands.trigger(UiSound::Click);
                        return;
                    }
                    _ => {}
                }
            }
        }
        return;
    }

    let key_pressed = keyboard
        .get_just_pressed()
        .any(|k| *k != KeyCode::Escape);
    let mouse_pressed = mouse.get_just_pressed().next().is_some();

    if key_pressed || mouse_pressed {
        *phase = MainMenuPhase::ActionMenu;
        commands.trigger(UiSound::Click);
    }
}

#[derive(SystemParam)]
struct WorldLaunchParams<'w, 's> {
    selected_world_mode: ResMut<'w, SelectedWorldMode>,
    terrain_generator: Option<ResMut<'w, TerrainGenerator>>,
    world_spawn: Option<ResMut<'w, WorldSpawnPoint>>,
    player_q: Query<'w, 's, (&'static mut Transform, &'static mut PlayerMotion), With<Player>>,
    camera_q: Query<'w, 's, &'static mut Transform, (With<PlayerCamera>, Without<Player>)>,
    world_session: Option<ResMut<'w, WorldSession>>,
    game_mode: Option<ResMut<'w, crate::player::GameMode>>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn handle_main_menu_action_buttons(
    buttons_query: Query<(Entity, &Hovered, &MainMenuButtonAction), With<Button>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut phase: ResMut<MainMenuPhase>,
    mut launch: WorldLaunchParams,
    mut next_state: ResMut<NextState<MenuState>>,
    mut menu_return_target: ResMut<MenuReturnTarget>,
    (mut roster, mut creator_mode, mut selected_subrace, mut selected_race, mut appearance, mut character_ready): (
        ResMut<crate::player::CharacterRoster>,
        ResMut<super::race_selection::CharacterCreatorMode>,
        Option<ResMut<SelectedSubrace>>,
        Option<ResMut<SelectedRace>>,
        Option<ResMut<crate::player::CharacterAppearance>>,
        Option<ResMut<CharacterReady>>,
    ),
    mut commands: Commands,
) {
    if *phase == MainMenuPhase::Splash {
        return;
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        *phase = match *phase {
            MainMenuPhase::NewGameModeSelect => MainMenuPhase::ActionMenu,
            MainMenuPhase::ActionMenu => MainMenuPhase::Splash,
            MainMenuPhase::Splash => MainMenuPhase::Splash,
        };
        for (entity, _, _) in &buttons_query {
            commands.entity(entity).remove::<Pressed>();
        }
        commands.trigger(UiSound::Click);
        return;
    }

    let left_clicked = mouse.just_pressed(MouseButton::Left);
    if !left_clicked {
        return;
    }

    for (clicked_entity, hovered, action) in &buttons_query {
        if hovered.get() {
            commands.entity(clicked_entity).remove::<Pressed>();
            match *action {
                MainMenuButtonAction::NewGame => {
                    if *phase == MainMenuPhase::Splash
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    *phase = if *phase == MainMenuPhase::NewGameModeSelect {
                        MainMenuPhase::ActionMenu
                    } else {
                        MainMenuPhase::NewGameModeSelect
                    };
                    commands.trigger(UiSound::Click);
                }
                MainMenuButtonAction::StartSandbox => {
                    if *phase != MainMenuPhase::NewGameModeSelect
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    *launch.selected_world_mode = SelectedWorldMode::Sandbox;

                    if let Some(ref mut terrain_gen) = launch.terrain_generator {
                        terrain_gen.laboratory_map = None;
                        crate::generation::set_active_lab_tint_map(false);
                        // Fresh random seed every time a new Sandbox world is created
                        let nanos = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map_or(0u64, |d| d.as_nanos() as u64);
                        let mut z = nanos.wrapping_add(0x9E37_79B9_7F4A_7C15);
                        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                        terrain_gen.seed = ((z ^ (z >> 31)) as u32).max(1);
                        terrain_gen.version = terrain_gen.version.wrapping_add(1);
                        let (sx, sz) = terrain_gen.find_safe_land_spawn(-10, 14);
                        let col = terrain_gen.sample_column(sx, sz);
                        let sy = (col.terrain_height.max(terrain_gen.sea_level) + 2) as f32
                            * VOXEL_SIZE;
                        let spawn_pos =
                            Vec3::new(sx as f32 * VOXEL_SIZE, sy, sz as f32 * VOXEL_SIZE);
                        if let Some(ref mut ws) = launch.world_spawn {
                            ws.0 = spawn_pos;
                        }
                        for (mut tf, mut motion) in &mut launch.player_q {
                            tf.translation = spawn_pos;
                            motion.velocity = Vec3::ZERO;
                        }
                        for mut cam_tf in &mut launch.camera_q {
                            cam_tf.translation = spawn_pos + Vec3::Y * PLAYER_EYE_HEIGHT;
                        }
                    }

                    if let (Some(sub), Some(race)) = (&selected_subrace, selected_race.as_mut()) {
                        race.0 = sub.0.rig_race();
                    }
                    if let Some(ref mut session) = launch.world_session {
                        session.is_active = true;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    menu_return_target.0 = MenuState::Pause;
                    next_state.set(MenuState::Loading);
                }
                MainMenuButtonAction::StartLaboratory => {
                    if *phase != MainMenuPhase::NewGameModeSelect
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    *launch.selected_world_mode = SelectedWorldMode::Laboratory;
                    if let Some(ref mut gm) = launch.game_mode {
                        **gm = crate::player::GameMode::Creative;
                    }

                    if let Some(ref mut terrain_gen) = launch.terrain_generator {
                        let lab = crate::generation::LaboratoryWorldMap::new();
                        let (sx, sz) = lab.spawn_world_xz();
                        terrain_gen.laboratory_map = Some(Arc::new(lab));
                        crate::generation::set_active_lab_tint_map(true);
                        terrain_gen.version = terrain_gen.version.wrapping_add(1);

                        let col = terrain_gen.sample_column(sx, sz);
                        let sy = (col.terrain_height.max(terrain_gen.sea_level) + 2) as f32
                            * VOXEL_SIZE;
                        let spawn_pos =
                            Vec3::new(sx as f32 * VOXEL_SIZE, sy, sz as f32 * VOXEL_SIZE);
                        if let Some(ref mut ws) = launch.world_spawn {
                            ws.0 = spawn_pos;
                        }
                        for (mut tf, mut motion) in &mut launch.player_q {
                            tf.translation = spawn_pos;
                            motion.velocity = Vec3::ZERO;
                        }
                        for mut cam_tf in &mut launch.camera_q {
                            cam_tf.translation = spawn_pos + Vec3::Y * PLAYER_EYE_HEIGHT;
                        }
                    }

                    if let (Some(sub), Some(race)) = (&selected_subrace, selected_race.as_mut()) {
                        race.0 = sub.0.rig_race();
                    }
                    if let Some(ref mut session) = launch.world_session {
                        session.is_active = true;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    menu_return_target.0 = MenuState::Pause;
                    next_state.set(MenuState::Loading);
                }
                MainMenuButtonAction::BackToActionMenu => {
                    if *phase != MainMenuPhase::NewGameModeSelect {
                        return;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    commands.trigger(UiSound::Click);
                }
                MainMenuButtonAction::SelectCharacter => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    commands.trigger(UiSound::Click);
                    *creator_mode = super::race_selection::CharacterCreatorMode::CreateNew;
                    let def_origin = CharacterSubrace::default();
                    if let Some(ref mut sub) = selected_subrace {
                        sub.0 = def_origin;
                    }
                    if let Some(ref mut race) = selected_race {
                        race.0 = def_origin.rig_race();
                    }
                    if let Some(ref mut app) = appearance {
                        let mut fresh = crate::player::CharacterAppearance::default();
                        fresh.apply_origin_defaults(def_origin);
                        *app.as_mut() = fresh;
                    }
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::RaceSelection);
                }
                MainMenuButtonAction::SelectRosterSlot(idx) => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    if let Some(saved) = roster.characters.get(idx).cloned() {
                        commands.trigger(UiSound::Click);
                        roster.active_index = Some(idx);
                        roster.save_to_disk();
                        if let Some(ref mut sub) = selected_subrace {
                            sub.0 = saved.origin;
                        }
                        if let Some(ref mut race) = selected_race {
                            race.0 = saved.origin.rig_race();
                        }
                        if let Some(ref mut app) = appearance {
                            *app.as_mut() = saved.appearance;
                        }
                        if let Some(ref mut ready) = character_ready {
                            ready.0 = true;
                        }
                    }
                }
                MainMenuButtonAction::EditActiveCharacter => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    if let Some(idx) = roster.active_index
                        && let Some(saved) = roster.characters.get(idx).cloned()
                    {
                        *phase = MainMenuPhase::ActionMenu;
                        commands.trigger(UiSound::Click);
                        *creator_mode =
                            super::race_selection::CharacterCreatorMode::EditExisting(idx);
                        if let Some(ref mut sub) = selected_subrace {
                            sub.0 = saved.origin;
                        }
                        if let Some(ref mut race) = selected_race {
                            race.0 = saved.origin.rig_race();
                        }
                        if let Some(ref mut app) = appearance {
                            *app.as_mut() = saved.appearance;
                        }
                        menu_return_target.0 = MenuState::MainMenu;
                        next_state.set(MenuState::RaceSelection);
                    }
                }
                MainMenuButtonAction::DeleteActiveCharacter => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    if let Some(idx) = roster.active_index {
                        commands.trigger(UiSound::Click);
                        roster.delete_character(idx);
                        if let Some(active) = roster.active().cloned() {
                            if let Some(ref mut sub) = selected_subrace {
                                sub.0 = active.origin;
                            }
                            if let Some(ref mut race) = selected_race {
                                race.0 = active.origin.rig_race();
                            }
                            if let Some(ref mut app) = appearance {
                                *app.as_mut() = active.appearance;
                            }
                            if let Some(ref mut ready) = character_ready {
                                ready.0 = true;
                            }
                        } else {
                            *phase = MainMenuPhase::ActionMenu;
                            if let Some(ref mut ready) = character_ready {
                                ready.0 = false;
                            }
                        }
                    }
                }
                MainMenuButtonAction::Settings => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::Settings);
                }
                MainMenuButtonAction::Controls => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::Controls);
                }
                MainMenuButtonAction::Screenshots => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::Screenshots);
                }
                MainMenuButtonAction::Quit | MainMenuButtonAction::ConfirmQuit => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    commands.write_message(bevy::app::AppExit::Success);
                }
                MainMenuButtonAction::CancelQuit => {}
            }
            return;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn refresh_main_menu_on_roster_change(
    mut commands: Commands,
    root_q: Query<Entity, With<MainMenuRoot>>,
    asset_server: Res<AssetServer>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<Localization>>,
    game_settings: Option<Res<GameSettings>>,
    phase: Res<MainMenuPhase>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<crate::player::CharacterAppearance>>,
    roster: Option<Res<crate::player::CharacterRoster>>,
    character_ready: Option<Res<CharacterReady>>,
) {
    if !roster.as_ref().is_some_and(|r| r.is_changed()) || *phase == MainMenuPhase::Splash {
        return;
    }
    for e in &root_q {
        commands.entity(e).despawn();
    }
    spawn_main_menu(
        commands,
        asset_server,
        app_font,
        loc,
        game_settings,
        phase,
        selected_subrace,
        appearance,
        roster,
        character_ready,
    );
}

fn update_main_menu_button_hover(
    mut themed_buttons_query: Query<
        (
            &Hovered,
            Has<Pressed>,
            &ThemedButton,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children,
        ),
        (With<Button>, Without<FantasyButtonStyle>),
    >,
    mut labels_query: Query<&mut TextColor, With<MainMenuButtonLabel>>,
) {
    for (hovered, is_pressed, style, mut bg, mut border, children) in &mut themed_buttons_query {
        let is_active = hovered.get() || is_pressed;
        let (bg_col, border_col) = style.colors(hovered.get(), is_pressed);
        bg.0 = bg_col;
        *border = BorderColor::all(border_col);

        for child in children.iter() {
            if let Ok(mut text_color) = labels_query.get_mut(child) {
                text_color.0 = if is_active {
                    palette::TEXT_SILVER_BRIGHT
                } else {
                    palette::TEXT_PRIMARY
                };
            }
        }
    }
}

fn animate_main_menu_splash(
    time: Res<Time>,
    phase: Res<MainMenuPhase>,
    diorama: Option<Res<super::diorama::MenuDioramaState>>,
    mut title_query: Query<
        (&mut TextColor, &mut TextShadow),
        (
            With<MainMenuSplashTitleText>,
            Without<MainMenuSplashVersionText>,
            Without<MainMenuPromptText>,
        ),
    >,
    mut divider_query: Query<&mut ImageNode, With<MainMenuSplashDivider>>,
    mut version_query: Query<
        (&mut TextColor, &mut TextShadow),
        (
            With<MainMenuSplashVersionText>,
            Without<MainMenuSplashTitleText>,
            Without<MainMenuPromptText>,
        ),
    >,
    mut prompt_query: Query<
        (&mut TextColor, &mut TextShadow),
        (
            With<MainMenuPromptText>,
            Without<MainMenuSplashTitleText>,
            Without<MainMenuSplashVersionText>,
        ),
    >,
) {
    if *phase != MainMenuPhase::Splash {
        return;
    }

    let ui_a = diorama.as_ref().map_or(1.0, |d| d.intro_ui_alpha);
    let t = time.elapsed_secs() * 3.5;
    let prompt_pulse = (0.35 + 0.65 * t.sin().abs()) * ui_a;

    for (mut color, mut shadow) in &mut title_query {
        color.0 = Color::srgba(0.93, 0.92, 0.90, ui_a);
        shadow.color = Color::srgba(0.0, 0.0, 0.0, 0.92 * ui_a);
    }
    for mut img in &mut divider_query {
        img.color = Color::srgba(1.0, 1.0, 1.0, 0.88 * ui_a);
    }
    for (mut color, mut shadow) in &mut version_query {
        color.0 = Color::srgba(0.84, 0.28, 0.32, 0.90 * ui_a);
        shadow.color = Color::srgba(0.0, 0.0, 0.0, 0.85 * ui_a);
    }
    for (mut color, mut shadow) in &mut prompt_query {
        color.0 = Color::srgba(0.96, 0.97, 1.0, prompt_pulse);
        shadow.color = Color::srgba(0.0, 0.0, 0.0, 0.95 * prompt_pulse);
    }
}

#[allow(clippy::type_complexity)]
fn sync_main_menu_phase(
    phase: Res<MainMenuPhase>,
    mut splash_query: Query<
        (&mut Node, &mut Visibility),
        (
            With<MainMenuSplashContainer>,
            Without<MainMenuActionContainer>,
            Without<MainMenuNewGameContainer>,
        ),
    >,
    mut action_query: Query<
        (&mut Node, &mut Visibility),
        (
            With<MainMenuActionContainer>,
            Without<MainMenuSplashContainer>,
            Without<MainMenuNewGameContainer>,
        ),
    >,
    mut new_game_query: Query<
        (&mut Node, &mut Visibility),
        (
            With<MainMenuNewGameContainer>,
            Without<MainMenuSplashContainer>,
            Without<MainMenuActionContainer>,
        ),
    >,
    mut nav_styles: Query<(&MainMenuButtonAction, &mut FantasyButtonStyle)>,
) {
    let is_splash = *phase == MainMenuPhase::Splash;
    let is_action = *phase != MainMenuPhase::Splash;
    let is_new_game = *phase == MainMenuPhase::NewGameModeSelect;

    for (action, mut style) in &mut nav_styles {
        style.active = is_new_game && matches!(action, MainMenuButtonAction::NewGame);
    }

    if !phase.is_changed() {
        return;
    }

    for (mut node, mut vis) in &mut splash_query {
        node.display = if is_splash {
            Display::Flex
        } else {
            Display::None
        };
        *vis = if is_splash {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for (mut node, mut vis) in &mut action_query {
        node.display = if is_action {
            Display::Flex
        } else {
            Display::None
        };
        *vis = if is_action {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for (mut node, mut vis) in &mut new_game_query {
        node.display = if is_new_game {
            Display::Flex
        } else {
            Display::None
        };
        *vis = if is_new_game {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
