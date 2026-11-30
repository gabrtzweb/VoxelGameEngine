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
    generation::{AdventureSpawnChoice, AdventureWorldMap, AdventureWorldScale, TerrainGenerator},
    player::{
        CharacterReady, CharacterSubrace, PLAYER_EYE_HEIGHT, Player, PlayerCamera, PlayerMotion,
        SelectedRace, SelectedSubrace, WorldSpawnPoint,
    },
    world::{VOXEL_SIZE, WorldSession},
};

use super::{GameSettings, MenuReturnTarget, MenuState, ThemedButton, theme::palette};

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MainMenuPhase {
    #[default]
    Splash,
    ActionMenu,
    NewGameModeSelect,
    AdventureSetup,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectedWorldMode {
    Adventure,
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
pub struct MainMenuAdventureSetupContainer;

#[derive(Component)]
pub struct MainMenuPromptText;

#[derive(Component)]
pub struct MainMenuSplashTitleText;

#[derive(Component)]
pub struct MainMenuSplashVersionText;

#[derive(Component)]
pub struct MainMenuQuitModal;

#[derive(Component)]
struct AdventureSpawnOptionVisual(AdventureSpawnChoice);

#[derive(Component)]
struct AdventureScaleOptionVisual(AdventureWorldScale);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainMenuButtonAction {
    NewGame,
    StartAdventure,
    StartSandbox,
    StartLaboratory,
    SelectAdventureSpawn(AdventureSpawnChoice),
    SelectAdventureScale(AdventureWorldScale),
    ConfirmAdventure,
    BackToNewGameSelect,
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
            .init_resource::<AdventureSpawnChoice>()
            .init_resource::<AdventureWorldScale>()
            .add_systems(OnEnter(MenuState::MainMenu), spawn_main_menu)
            .add_systems(OnExit(MenuState::MainMenu), despawn_main_menu)
            .add_systems(
                Update,
                (
                    handle_main_menu_splash_inputs,
                    handle_main_menu_action_buttons,
                    refresh_main_menu_on_roster_change,
                    update_main_menu_button_hover,
                    sync_adventure_setup_selection,
                    animate_main_menu_splash,
                    sync_main_menu_phase,
                )
                    .chain()
                    .run_if(in_state(MenuState::MainMenu)),
            );
    }
}

fn spawn_main_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<Localization>>,
    _game_settings: Option<Res<GameSettings>>,
    phase: Res<MainMenuPhase>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<crate::player::CharacterAppearance>>,
    roster: Option<Res<crate::player::CharacterRoster>>,
    character_ready: Option<Res<CharacterReady>>,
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
    let adv_title_str = loc
        .as_ref()
        .map_or("Adventure Mode", |l| l.t("menu.main.mode.adventure.title"));
    let adv_tag_str = loc
        .as_ref()
        .map_or("PRE-SELECTED MAP", |l| l.t("menu.main.mode.adventure.tag"));
    let adv_desc_str = loc.as_ref().map_or(
        "A bounded, handcrafted world on a pre-selected map filled with curated details and landmarks.",
        |l| l.t("menu.main.mode.adventure.desc"),
    );
    let adv_cta_str = loc
        .as_ref()
        .map_or("Start Adventure  >", |l| l.t("menu.main.mode.adventure.cta"));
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
        "A compact circular world showcasing all 78 biomes side-by-side in radial slices for rapid inspection.",
        |l| l.t("menu.main.mode.laboratory.desc"),
    );
    let lab_cta_str = loc
        .as_ref()
        .map_or("Start Laboratory  >", |l| l.t("menu.main.mode.laboratory.cta"));
    let back_str = loc.as_ref().map_or("<  Back", |l| l.t("menu.main.back"));
    let adv_setup_title = loc
        .as_ref()
        .map_or("ADVENTURE WORLD SETUP", |l| l.t("menu.main.adventure.title"));
    let adv_setup_subtitle = loc.as_ref().map_or(
        "Choose your starting region on the Western Continent and world scale",
        |l| l.t("menu.main.adventure.subtitle"),
    );
    let adv_spawn_header = loc.as_ref().map_or(
        "STARTING REGION (WESTERN CONTINENT)",
        |l| l.t("menu.main.adventure.spawn_header"),
    );
    let adv_scale_header = loc
        .as_ref()
        .map_or("WORLD SCALE", |l| l.t("menu.main.adventure.scale_header"));
    let adv_scale_hint = loc.as_ref().map_or(
        "Mini fits inside max LOD view (64 chunks) for fast full-world testing.",
        |l| l.t("menu.main.adventure.scale_hint"),
    );
    let adv_confirm_str = loc
        .as_ref()
        .map_or("Start Adventure  >", |l| l.t("menu.main.adventure.confirm"));
    let adv_map_preview: Handle<Image> =
        asset_server.load("maps/adventure/map_preview.png");
    let settings_str = loc
        .as_ref()
        .map_or("Settings", |l| l.t("menu.main.settings"));
    let controls_str = loc
        .as_ref()
        .map_or("Controls", |l| l.t("menu.main.controls"));
    let quit_str = loc
        .as_ref()
        .map_or("Quit to Desktop", |l| l.t("menu.main.quit"));
    let create_hint_str = loc
        .as_ref()
        .map_or("Create a character first to play", |l| {
            l.t("menu.main.create_character_hint")
        });
    let no_char_str = loc
        .as_ref()
        .map_or("No Character", |l| l.t("menu.main.no_character"));
    let no_char_sub_str = loc
        .as_ref()
        .map_or("Choose your race and subrace to begin", |l| {
            l.t("menu.main.no_character_sub")
        });
    let create_char_btn_str = loc
        .as_ref()
        .map_or("Create Character  >", |l| l.t("menu.main.create_character"));

    let is_char_ready = character_ready.is_some_and(|r| r.0);
    let subrace = selected_subrace.map_or(CharacterSubrace::default(), |s| s.0);
    let player_name = appearance
        .as_ref()
        .map(|a| a.name.trim().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| {
            std::env::var("USERNAME")
                .or_else(|_| std::env::var("USER"))
                .unwrap_or_else(|_| "Adventurer".to_string())
        });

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
                            make_font(68.0),
                            TextColor(Color::srgba(1.0, 0.88, 0.42, 0.0)),
                            TextShadow {
                                offset: Vec2::new(3.0, 3.0),
                                color: Color::srgba(0.0, 0.0, 0.0, 0.0),
                            },
                        ));
                        hdr.spawn((
                            MainMenuSplashVersionText,
                            Text::new(version_str),
                            make_font(18.0),
                            TextColor(Color::srgba(0.85, 0.89, 0.96, 0.0)),
                            TextShadow {
                                offset: Vec2::new(1.5, 1.5),
                                color: Color::srgba(0.0, 0.0, 0.0, 0.0),
                            },
                        ));
                    });

                splash.spawn((
                    MainMenuPromptText,
                    Text::new(press_any_str),
                    make_font(26.0),
                    TextColor(Color::srgba(0.96, 0.97, 1.0, 0.0)),
                    TextShadow {
                        offset: Vec2::new(2.5, 2.5),
                        color: Color::srgba(0.0, 0.0, 0.0, 0.0),
                    },
                ));
            });

            // Action Menu Container (2-side layout: Left = Title & Buttons, Right = Character Panel)
            let action_display = if current_phase == MainMenuPhase::ActionMenu {
                Display::Flex
            } else {
                Display::None
            };
            let action_visibility = if current_phase == MainMenuPhase::ActionMenu {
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
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(percent(8.0), percent(8.0)),
                    ..default()
                },
                action_visibility,
                ZIndex(10),
            ))
            .with_children(|action_root| {
                // LEFT SIDE: Game Title + Navigation Buttons
                action_root
                    .spawn(Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexStart,
                        justify_content: JustifyContent::Center,
                        row_gap: px(14.0),
                        ..default()
                    })
                    .with_children(|left_col| {
                        // Title & Version
                        left_col
                            .spawn(Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::FlexStart,
                                row_gap: px(4.0),
                                margin: UiRect::bottom(px(22.0)),
                                ..default()
                            })
                            .with_children(|hdr| {
                                hdr.spawn((
                                    Pickable::IGNORE,
                                    Text::new(title_str),
                                    make_font(54.0),
                                    TextColor(Color::srgb(1.0, 0.88, 0.42)),
                                    TextShadow {
                                        offset: Vec2::new(3.0, 3.0),
                                        color: Color::srgba(0.0, 0.0, 0.0, 0.90),
                                    },
                                ));
                                hdr.spawn((
                                    Pickable::IGNORE,
                                    Text::new(version_str),
                                    make_font(15.0),
                                    TextColor(palette::TEXT_MUTED),
                                    text_shadow_default(),
                                ));
                            });

                        // Primary NEW GAME Button (locked until character is created/selected)
                        if is_char_ready {
                            left_col
                                .spawn((
                                    Button,
                                    Hovered::default(),
                                    MainMenuButtonAction::NewGame,
                                    ThemedButton::default(),
                                    Node {
                                        width: px(320.0),
                                        height: px(56.0),
                                        border: UiRect::all(px(2.0)),
                                        border_radius: BorderRadius::all(px(5.0)),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(palette::BTN_NORMAL_BG),
                                    BorderColor::all(palette::ACCENT_LINE),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        Pickable::IGNORE,
                                        MainMenuButtonLabel,
                                        Text::new(new_game_str.to_uppercase()),
                                        make_font(22.0),
                                        TextColor(palette::TEXT_ACCENT),
                                        text_shadow_default(),
                                    ));
                                });
                        } else {
                            // Locked New Game button + hint
                            left_col
                                .spawn(Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::FlexStart,
                                    row_gap: px(6.0),
                                    margin: UiRect::bottom(px(4.0)),
                                    ..default()
                                })
                                .with_children(|locked| {
                                    locked
                                        .spawn((
                                            MainMenuDisabledButton,
                                            Node {
                                                width: px(320.0),
                                                height: px(56.0),
                                                border: UiRect::all(px(1.5)),
                                                border_radius: BorderRadius::all(px(5.0)),
                                                display: Display::Flex,
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.07, 0.08, 0.11, 0.72)),
                                            BorderColor::all(Color::srgba(0.24, 0.27, 0.34, 0.55)),
                                        ))
                                        .with_children(|btn| {
                                            btn.spawn((
                                                Pickable::IGNORE,
                                                Text::new(new_game_str.to_uppercase()),
                                                make_font(22.0),
                                                TextColor(Color::srgba(0.50, 0.54, 0.62, 0.65)),
                                            ));
                                        });

                                    locked.spawn((
                                        Pickable::IGNORE,
                                        Text::new(create_hint_str),
                                        make_font(13.0),
                                        TextColor(palette::TEXT_ACCENT),
                                        text_shadow_default(),
                                    ));
                                });
                        }

                        // Secondary Buttons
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
                            left_col
                                .spawn((
                                    Button,
                                    Hovered::default(),
                                    action,
                                    ThemedButton::default(),
                                    Node {
                                        width: px(320.0),
                                        height: px(46.0),
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(5.0)),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(palette::BTN_NORMAL_BG),
                                    BorderColor::all(palette::BTN_NORMAL_BORDER),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        Pickable::IGNORE,
                                        MainMenuButtonLabel,
                                        Text::new(label),
                                        make_font(18.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                        text_shadow_default(),
                                    ));
                                });
                        }
                    });

                // RIGHT SIDE: Character Showcase Panel
                action_root
                    .spawn((
                        Node {
                            width: px(320.0),
                            padding: UiRect::all(px(22.0)),
                            border: UiRect::all(px(1.5)),
                            border_radius: BorderRadius::all(px(8.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(16.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.06, 0.07, 0.10, 0.86)),
                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                    ))
                    .with_children(|char_card| {
                        if is_char_ready {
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

                            // Header: CHARACTERS (X / 3)
                            char_card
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
                                        make_font(12.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                    hdr.spawn((
                                        Pickable::IGNORE,
                                        Text::new(format!(
                                            "{} / {}",
                                            saved_count.max(1),
                                            crate::player::MAX_SAVED_CHARACTERS
                                        )),
                                        make_font(12.0),
                                        TextColor(palette::TEXT_ACCENT),
                                    ));
                                });

                            // Saved Character Roster List (up to 3 clickable slots!)
                            if let Some(r) = roster_ref
                                && !r.characters.is_empty()
                            {
                                char_card
                                    .spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(8.0),
                                        ..default()
                                    })
                                    .with_children(|list| {
                                        for (idx, saved) in r.characters.iter().enumerate() {
                                            let is_active = idx == active_idx;
                                            let s_icon =
                                                asset_server.load(saved.origin.icon_asset_path());
                                            let s_origin =
                                                saved.origin.display_name(loc.as_deref());
                                            list.spawn((
                                                Button,
                                                Hovered::default(),
                                                MainMenuButtonAction::SelectRosterSlot(idx),
                                                Node {
                                                    width: percent(100.0),
                                                    padding: UiRect::axes(px(10.0), px(8.0)),
                                                    border: UiRect::all(px(if is_active {
                                                        2.0
                                                    } else {
                                                        1.2
                                                    })),
                                                    border_radius: BorderRadius::all(px(6.0)),
                                                    display: Display::Flex,
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: px(10.0),
                                                    ..default()
                                                },
                                                BackgroundColor(if is_active {
                                                    palette::BTN_HOVER_BG
                                                } else {
                                                    palette::PANEL_INNER_BG
                                                }),
                                                BorderColor::all(if is_active {
                                                    palette::ACCENT_LINE
                                                } else {
                                                    palette::PANEL_BORDER_SUBTLE
                                                }),
                                            ))
                                            .with_children(|slot| {
                                                slot.spawn((
                                                    Pickable::IGNORE,
                                                    ImageNode {
                                                        image: s_icon,
                                                        image_mode: NodeImageMode::Stretch,
                                                        ..default()
                                                    },
                                                    Node {
                                                        width: px(38.0),
                                                        height: px(38.0),
                                                        flex_shrink: 0.0,
                                                        ..default()
                                                    },
                                                ));
                                                slot.spawn(Node {
                                                    display: Display::Flex,
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: px(2.0),
                                                    ..default()
                                                })
                                                .with_children(|info| {
                                                    info.spawn((
                                                        Pickable::IGNORE,
                                                        Text::new(saved.appearance.name.clone()),
                                                        make_font(15.0),
                                                        TextColor(if is_active {
                                                            palette::TEXT_ACCENT
                                                        } else {
                                                            palette::TEXT_PRIMARY
                                                        }),
                                                        text_shadow_default(),
                                                    ));
                                                    info.spawn((
                                                        Pickable::IGNORE,
                                                        Text::new(format!(
                                                            "{}  •  Lv. 1",
                                                            s_origin
                                                        )),
                                                        make_font(11.5),
                                                        TextColor(palette::TEXT_MUTED),
                                                    ));
                                                });
                                            });
                                        }
                                    });
                            } else {
                                // Fallback if CharacterReady was set without roster entry
                                let sub_name = subrace.display_name(loc.as_deref());
                                char_card.spawn((
                                    Pickable::IGNORE,
                                    Text::new(format!("{} — {}", player_name, sub_name)),
                                    make_font(15.0),
                                    TextColor(palette::TEXT_ACCENT),
                                ));
                            }

                            // Compact Attribute Summary Row
                            char_card
                                .spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    column_gap: px(8.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    let pills = [
                                        (
                                            loc.as_ref().map_or("HP", |l| l.t("attr.health")),
                                            format!("{}", attrs.max_health),
                                        ),
                                        (
                                            loc.as_ref().map_or("Def", |l| l.t("attr.defense")),
                                            format!("{}", attrs.defense),
                                        ),
                                        (
                                            loc.as_ref().map_or("Spd", |l| l.t("attr.move_speed")),
                                            format!(
                                                "{}%",
                                                (attrs.move_speed_multiplier * 100.0).round()
                                                    as i32
                                            ),
                                        ),
                                    ];

                                    for (k, v) in pills {
                                        row.spawn((
                                            Pickable::IGNORE,
                                            Node {
                                                flex_grow: 1.0,
                                                padding: UiRect::axes(px(8.0), px(6.0)),
                                                border_radius: BorderRadius::all(px(4.0)),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Column,
                                                align_items: AlignItems::Center,
                                                row_gap: px(2.0),
                                                ..default()
                                            },
                                            BackgroundColor(palette::PANEL_INNER_BG),
                                        ))
                                        .with_children(
                                            |pill| {
                                                pill.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(k),
                                                    make_font(10.0),
                                                    TextColor(palette::TEXT_MUTED),
                                                ));
                                                pill.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(v),
                                                    make_font(13.0),
                                                    TextColor(palette::TEXT_PRIMARY),
                                                ));
                                            },
                                        );
                                    }
                                });

                            // Action Row: [ Edit ] + [ Delete ]
                            char_card
                                .spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    column_gap: px(8.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    row.spawn((
                                        Button,
                                        Hovered::default(),
                                        MainMenuButtonAction::EditActiveCharacter,
                                        ThemedButton::default(),
                                        Node {
                                            flex_grow: 1.6,
                                            height: px(38.0),
                                            border: UiRect::all(px(1.5)),
                                            border_radius: BorderRadius::all(px(5.0)),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(palette::BTN_NORMAL_BG),
                                        BorderColor::all(palette::BTN_NORMAL_BORDER),
                                    ))
                                    .with_children(|btn| {
                                        btn.spawn((
                                            Pickable::IGNORE,
                                            MainMenuButtonLabel,
                                            Text::new(edit_str),
                                            make_font(14.0),
                                            TextColor(palette::TEXT_PRIMARY),
                                            text_shadow_default(),
                                        ));
                                    });

                                    row.spawn((
                                        Button,
                                        Hovered::default(),
                                        MainMenuButtonAction::DeleteActiveCharacter,
                                        ThemedButton::default(),
                                        Node {
                                            flex_grow: 1.0,
                                            height: px(38.0),
                                            border: UiRect::all(px(1.5)),
                                            border_radius: BorderRadius::all(px(5.0)),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.22, 0.08, 0.09, 0.78)),
                                        BorderColor::all(Color::srgba(0.52, 0.22, 0.24, 0.75)),
                                    ))
                                    .with_children(|btn| {
                                        btn.spawn((
                                            Pickable::IGNORE,
                                            MainMenuButtonLabel,
                                            Text::new(del_str),
                                            make_font(13.5),
                                            TextColor(Color::srgb(0.96, 0.65, 0.65)),
                                            text_shadow_default(),
                                        ));
                                    });
                                });

                            // + New Character button (visible when fewer than 3 saved characters!)
                            if saved_count < crate::player::MAX_SAVED_CHARACTERS {
                                char_card
                                    .spawn((
                                        Button,
                                        Hovered::default(),
                                        MainMenuButtonAction::SelectCharacter,
                                        ThemedButton::default(),
                                        Node {
                                            width: percent(100.0),
                                            height: px(38.0),
                                            border: UiRect::all(px(1.5)),
                                            border_radius: BorderRadius::all(px(5.0)),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(palette::BTN_HOVER_BG),
                                        BorderColor::all(palette::ACCENT_LINE),
                                    ))
                                    .with_children(|btn| {
                                        btn.spawn((
                                            Pickable::IGNORE,
                                            MainMenuButtonLabel,
                                            Text::new(new_char_str),
                                            make_font(14.0),
                                            TextColor(palette::TEXT_ACCENT),
                                            text_shadow_default(),
                                        ));
                                    });
                            }
                        } else {
                            // Empty Portrait Slot
                            char_card
                                .spawn((
                                    Pickable::IGNORE,
                                    Node {
                                        width: px(84.0),
                                        height: px(84.0),
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(6.0)),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                    BackgroundColor(palette::PANEL_INNER_BG),
                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ))
                                .with_children(|empty| {
                                    empty.spawn((
                                        Pickable::IGNORE,
                                        Text::new("?"),
                                        make_font(34.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });

                            char_card
                                .spawn(Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: px(4.0),
                                    ..default()
                                })
                                .with_children(|txt| {
                                    txt.spawn((
                                        Pickable::IGNORE,
                                        Text::new(no_char_str),
                                        make_font(18.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                        text_shadow_default(),
                                    ));
                                    txt.spawn((
                                        Pickable::IGNORE,
                                        Text::new(no_char_sub_str),
                                        make_font(12.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });

                            // Prominent Create Character Button
                            char_card
                                .spawn((
                                    Button,
                                    Hovered::default(),
                                    MainMenuButtonAction::SelectCharacter,
                                    ThemedButton::default(),
                                    Node {
                                        width: percent(100.0),
                                        height: px(46.0),
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(5.0)),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(palette::BTN_HOVER_BG),
                                    BorderColor::all(palette::ACCENT_LINE),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        Pickable::IGNORE,
                                        MainMenuButtonLabel,
                                        Text::new(create_char_btn_str),
                                        make_font(16.0),
                                        TextColor(palette::TEXT_ACCENT),
                                        text_shadow_default(),
                                    ));
                                });
                        }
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
                    .spawn((
                        Node {
                            width: px(380.0),
                            padding: UiRect::all(px(28.0)),
                            border: UiRect::all(px(1.5)),
                            border_radius: BorderRadius::all(px(6.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(16.0),
                            ..default()
                        },
                        BackgroundColor(palette::PANEL_BG),
                        BorderColor::all(palette::ACCENT_LINE),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            Pickable::IGNORE,
                            Text::new("Quit to Desktop?"),
                            make_font(22.0),
                            TextColor(palette::TEXT_ACCENT),
                            text_shadow_default(),
                        ));
                        card.spawn((
                            Pickable::IGNORE,
                            Text::new("Are you sure you want to close Voxel Engine?"),
                            make_font(14.0),
                            TextColor(palette::TEXT_MUTED),
                        ));
                        card.spawn(Node {
                            width: percent(100.0),
                            margin: UiRect::top(px(8.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: px(14.0),
                            ..default()
                        })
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
                                BackgroundColor(Color::srgba(0.45, 0.14, 0.14, 0.90)),
                                BorderColor::all(Color::srgb(0.85, 0.32, 0.32)),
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

            // New Game Mode Selection Container (Adventure Mode vs Sandbox World)
            let new_game_display = if current_phase == MainMenuPhase::NewGameModeSelect {
                Display::Flex
            } else {
                Display::None
            };
            let new_game_visibility = if current_phase == MainMenuPhase::NewGameModeSelect {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };

            root.spawn((
                MainMenuNewGameContainer,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(0.0),
                    bottom: px(0.0),
                    display: new_game_display,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: px(28.0),
                    padding: UiRect::axes(percent(6.0), percent(6.0)),
                    ..default()
                },
                new_game_visibility,
                ZIndex(10),
            ))
            .with_children(|ng| {
                // Header
                ng.spawn(Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(6.0),
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn((
                        Pickable::IGNORE,
                        Text::new(new_game_title_str),
                        make_font(34.0),
                        TextColor(Color::srgb(1.0, 0.88, 0.42)),
                        TextShadow {
                            offset: Vec2::new(2.5, 2.5),
                            color: Color::srgba(0.0, 0.0, 0.0, 0.90),
                        },
                    ));
                    hdr.spawn((
                        Pickable::IGNORE,
                        Text::new(new_game_subtitle_str),
                        make_font(15.0),
                        TextColor(palette::TEXT_MUTED),
                        text_shadow_default(),
                    ));
                });

                // Three World Mode Cards Side-by-Side
                ng.spawn(Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Stretch,
                    justify_content: JustifyContent::Center,
                    column_gap: px(20.0),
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
                        (
                            MainMenuButtonAction::StartAdventure,
                            adv_tag_str,
                            adv_title_str,
                            adv_desc_str,
                            adv_cta_str,
                            Color::srgb(0.95, 0.78, 0.36),
                        ),
                    ];

                    for (action, tag, title, desc, cta, tag_color) in modes {
                        cards
                            .spawn((
                                Button,
                                Hovered::default(),
                                action,
                                ThemedButton::default(),
                                Node {
                                    width: px(310.0),
                                    min_height: px(224.0),
                                    padding: UiRect::all(px(24.0)),
                                    border: UiRect::all(px(2.0)),
                                    border_radius: BorderRadius::all(px(8.0)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::FlexStart,
                                    row_gap: px(14.0),
                                    ..default()
                                },
                                BackgroundColor(palette::BTN_NORMAL_BG),
                                BorderColor::all(palette::BTN_NORMAL_BORDER),
                            ))
                            .with_children(|card| {
                                // Tag pill
                                card.spawn((
                                    Pickable::IGNORE,
                                    Node {
                                        padding: UiRect::axes(px(10.0), px(4.0)),
                                        border_radius: BorderRadius::all(px(4.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.04, 0.05, 0.08, 0.78)),
                                ))
                                .with_children(|pill| {
                                    pill.spawn((
                                        Pickable::IGNORE,
                                        Text::new(tag),
                                        make_font(11.0),
                                        TextColor(tag_color),
                                    ));
                                });

                                // Mode Title (highlighted on hover via MainMenuButtonLabel)
                                card.spawn((
                                    Pickable::IGNORE,
                                    MainMenuButtonLabel,
                                    Text::new(title),
                                    make_font(24.0),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));

                                // Short Description
                                card.spawn((
                                    Pickable::IGNORE,
                                    Text::new(desc),
                                    make_font(14.0),
                                    TextColor(palette::TEXT_MUTED),
                                    Node {
                                        flex_grow: 1.0,
                                        ..default()
                                    },
                                ));

                                // Bottom CTA label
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

                // Back Button
                ng.spawn((
                    Button,
                    Hovered::default(),
                    MainMenuButtonAction::BackToActionMenu,
                    ThemedButton::default(),
                    Node {
                        width: px(220.0),
                        height: px(44.0),
                        border: UiRect::all(px(1.5)),
                        border_radius: BorderRadius::all(px(5.0)),
                        display: Display::Flex,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(palette::BTN_NORMAL_BG),
                    BorderColor::all(palette::BTN_NORMAL_BORDER),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Pickable::IGNORE,
                        MainMenuButtonLabel,
                        Text::new(back_str),
                        make_font(16.0),
                        TextColor(palette::TEXT_PRIMARY),
                        text_shadow_default(),
                    ));
                });
            });

            // Adventure Setup Container (Map Preview + 3 Starting Spawns + 3 World Scales)
            let adv_display = if current_phase == MainMenuPhase::AdventureSetup {
                Display::Flex
            } else {
                Display::None
            };
            let adv_visibility = if current_phase == MainMenuPhase::AdventureSetup {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };

            root.spawn((
                MainMenuAdventureSetupContainer,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(0.0),
                    bottom: px(0.0),
                    display: adv_display,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: px(20.0),
                    padding: UiRect::axes(percent(4.0), percent(4.0)),
                    ..default()
                },
                adv_visibility,
                ZIndex(10),
            ))
            .with_children(|setup| {
                // Header
                setup
                    .spawn(Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(4.0),
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Pickable::IGNORE,
                            Text::new(adv_setup_title),
                            make_font(30.0),
                            TextColor(Color::srgb(1.0, 0.88, 0.42)),
                            TextShadow {
                                offset: Vec2::new(2.5, 2.5),
                                color: Color::srgba(0.0, 0.0, 0.0, 0.90),
                            },
                        ));
                        hdr.spawn((
                            Pickable::IGNORE,
                            Text::new(adv_setup_subtitle),
                            make_font(14.0),
                            TextColor(palette::TEXT_MUTED),
                            text_shadow_default(),
                        ));
                    });

                // Main 2-Column Panel
                setup
                    .spawn((
                        Node {
                            padding: UiRect::all(px(20.0)),
                            border: UiRect::all(px(1.5)),
                            border_radius: BorderRadius::all(px(8.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::FlexStart,
                            column_gap: px(22.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.90)),
                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                    ))
                    .with_children(|panel| {
                        // LEFT COLUMN: Map Preview with 3 Interactive Pins + Scale Selector
                        panel
                            .spawn(Node {
                                width: px(540.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(14.0),
                                ..default()
                            })
                            .with_children(|left| {
                                // Framed World Map Preview (540 x 301 = exact 1024:571 ratio)
                                let map_w = 540.0;
                                let map_h = 301.0;
                                left.spawn((
                                    Node {
                                        width: px(map_w),
                                        height: px(map_h),
                                        border: UiRect::all(px(2.0)),
                                        border_radius: BorderRadius::all(px(6.0)),
                                        overflow: Overflow::clip(),
                                        position_type: PositionType::Relative,
                                        ..default()
                                    },
                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ))
                                .with_children(|map_box| {
                                    map_box.spawn((
                                        Pickable::IGNORE,
                                        ImageNode {
                                            image: adv_map_preview,
                                            image_mode: NodeImageMode::Stretch,
                                            ..default()
                                        },
                                        Node {
                                            width: percent(100.0),
                                            height: percent(100.0),
                                            ..default()
                                        },
                                    ));

                                    // 3 Interactive Spawn Pins on the Western Continent
                                    for (idx, choice) in
                                        AdventureSpawnChoice::ALL.into_iter().enumerate()
                                    {
                                        let (u, v) = choice.preview_uv();
                                        let pin_size = 26.0;
                                        let left_px = u * map_w - pin_size * 0.5;
                                        let top_px = v * map_h - pin_size * 0.5;
                                        map_box
                                            .spawn((
                                                Button,
                                                Hovered::default(),
                                                MainMenuButtonAction::SelectAdventureSpawn(choice),
                                                AdventureSpawnOptionVisual(choice),
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(left_px),
                                                    top: px(top_px),
                                                    width: px(pin_size),
                                                    height: px(pin_size),
                                                    border: UiRect::all(px(2.0)),
                                                    border_radius: BorderRadius::all(px(
                                                        pin_size * 0.5,
                                                    )),
                                                    display: Display::Flex,
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(
                                                    0.07, 0.08, 0.12, 0.92,
                                                )),
                                                BorderColor::all(palette::BTN_NORMAL_BORDER),
                                                ZIndex(5),
                                            ))
                                            .with_children(|pin| {
                                                pin.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(format!("{}", idx + 1)),
                                                    make_font(13.0),
                                                    TextColor(palette::TEXT_PRIMARY),
                                                    text_shadow_default(),
                                                ));
                                            });
                                    }
                                });

                                // World Scale Selector
                                left.spawn((
                                    Pickable::IGNORE,
                                    Text::new(adv_scale_header),
                                    make_font(12.0),
                                    TextColor(palette::TEXT_ACCENT),
                                ));

                                left.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    column_gap: px(8.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    for sc in AdventureWorldScale::ALL {
                                        let label = loc.as_ref().map_or(sc.fallback_label(), |l| {
                                            l.t(sc.loc_key())
                                        });
                                        row.spawn((
                                            Button,
                                            Hovered::default(),
                                            MainMenuButtonAction::SelectAdventureScale(sc),
                                            AdventureScaleOptionVisual(sc),
                                            Node {
                                                flex_grow: 1.0,
                                                height: px(38.0),
                                                padding: UiRect::horizontal(px(8.0)),
                                                border: UiRect::all(px(1.5)),
                                                border_radius: BorderRadius::all(px(5.0)),
                                                display: Display::Flex,
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(palette::BTN_NORMAL_BG),
                                            BorderColor::all(palette::BTN_NORMAL_BORDER),
                                        ))
                                        .with_children(|btn| {
                                            btn.spawn((
                                                Pickable::IGNORE,
                                                Text::new(label),
                                                make_font(12.5),
                                                TextColor(palette::TEXT_PRIMARY),
                                                text_shadow_default(),
                                            ));
                                        });
                                    }
                                });

                                left.spawn((
                                    Pickable::IGNORE,
                                    Text::new(adv_scale_hint),
                                    make_font(11.5),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });

                        // RIGHT COLUMN: 3 Starting Spawn Cards
                        panel
                            .spawn(Node {
                                width: px(360.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(10.0),
                                ..default()
                            })
                            .with_children(|right| {
                                right.spawn((
                                    Pickable::IGNORE,
                                    Text::new(adv_spawn_header),
                                    make_font(12.0),
                                    TextColor(palette::TEXT_ACCENT),
                                    Node {
                                        margin: UiRect::bottom(px(2.0)),
                                        ..default()
                                    },
                                ));

                                for choice in AdventureSpawnChoice::ALL {
                                    let title = loc
                                        .as_ref()
                                        .map_or(choice.fallback_title(), |l| l.t(choice.title_key()));
                                    let desc = loc
                                        .as_ref()
                                        .map_or(choice.fallback_desc(), |l| l.t(choice.desc_key()));

                                    right
                                        .spawn((
                                            Button,
                                            Hovered::default(),
                                            MainMenuButtonAction::SelectAdventureSpawn(choice),
                                            AdventureSpawnOptionVisual(choice),
                                            Node {
                                                width: percent(100.0),
                                                padding: UiRect::all(px(14.0)),
                                                border: UiRect::all(px(1.5)),
                                                border_radius: BorderRadius::all(px(6.0)),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Column,
                                                row_gap: px(5.0),
                                                ..default()
                                            },
                                            BackgroundColor(palette::BTN_NORMAL_BG),
                                            BorderColor::all(palette::BTN_NORMAL_BORDER),
                                        ))
                                        .with_children(|card| {
                                            card.spawn((
                                                Pickable::IGNORE,
                                                Text::new(title),
                                                make_font(16.0),
                                                TextColor(palette::TEXT_PRIMARY),
                                                text_shadow_default(),
                                            ));
                                            card.spawn((
                                                Pickable::IGNORE,
                                                Text::new(desc),
                                                make_font(12.5),
                                                TextColor(palette::TEXT_MUTED),
                                            ));
                                        });
                                }
                            });
                    });

                // Bottom Action Row (Back + Start Adventure)
                setup
                    .spawn(Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(16.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Button,
                            Hovered::default(),
                            MainMenuButtonAction::BackToNewGameSelect,
                            ThemedButton::default(),
                            Node {
                                width: px(200.0),
                                height: px(46.0),
                                border: UiRect::all(px(1.5)),
                                border_radius: BorderRadius::all(px(5.0)),
                                display: Display::Flex,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(palette::BTN_NORMAL_BG),
                            BorderColor::all(palette::BTN_NORMAL_BORDER),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Pickable::IGNORE,
                                MainMenuButtonLabel,
                                Text::new(back_str),
                                make_font(16.0),
                                TextColor(palette::TEXT_PRIMARY),
                                text_shadow_default(),
                            ));
                        });

                        row.spawn((
                            Button,
                            Hovered::default(),
                            MainMenuButtonAction::ConfirmAdventure,
                            ThemedButton::default(),
                            Node {
                                width: px(260.0),
                                height: px(46.0),
                                border: UiRect::all(px(2.0)),
                                border_radius: BorderRadius::all(px(5.0)),
                                display: Display::Flex,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(palette::BTN_HOVER_BG),
                            BorderColor::all(palette::ACCENT_LINE),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Pickable::IGNORE,
                                MainMenuButtonLabel,
                                Text::new(adv_confirm_str),
                                make_font(18.0),
                                TextColor(palette::TEXT_ACCENT),
                                text_shadow_default(),
                            ));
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
    selected_spawn: ResMut<'w, AdventureSpawnChoice>,
    selected_scale: ResMut<'w, AdventureWorldScale>,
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
            MainMenuPhase::AdventureSetup => MainMenuPhase::NewGameModeSelect,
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
                    if *phase != MainMenuPhase::ActionMenu
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    *phase = MainMenuPhase::NewGameModeSelect;
                    commands.trigger(UiSound::Click);
                }
                MainMenuButtonAction::StartAdventure => {
                    if *phase != MainMenuPhase::NewGameModeSelect
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    *launch.selected_world_mode = SelectedWorldMode::Adventure;
                    *phase = MainMenuPhase::AdventureSetup;
                    commands.trigger(UiSound::Click);
                }
                MainMenuButtonAction::SelectAdventureSpawn(choice) => {
                    if *phase != MainMenuPhase::AdventureSetup {
                        return;
                    }
                    if *launch.selected_spawn != choice {
                        *launch.selected_spawn = choice;
                        commands.trigger(UiSound::Click);
                    }
                }
                MainMenuButtonAction::SelectAdventureScale(scale) => {
                    if *phase != MainMenuPhase::AdventureSetup {
                        return;
                    }
                    if *launch.selected_scale != scale {
                        *launch.selected_scale = scale;
                        commands.trigger(UiSound::Click);
                    }
                }
                MainMenuButtonAction::ConfirmAdventure => {
                    if *phase != MainMenuPhase::AdventureSetup
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    *launch.selected_world_mode = SelectedWorldMode::Adventure;

                    // Load handcrafted Adventure World Map and teleport player to chosen starting region
                    if let Some(ref mut terrain_gen) = launch.terrain_generator {
                        match AdventureWorldMap::load_with_scale(*launch.selected_scale) {
                            Ok(map) => {
                                let (sx, sz) = map.spawn_world_xz(*launch.selected_spawn);
                                terrain_gen.adventure_map = Some(Arc::new(map));
                                terrain_gen.laboratory_map = None;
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
                            Err(err) => {
                                error!("Could not load Adventure World map: {err}");
                            }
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
                MainMenuButtonAction::StartSandbox => {
                    if *phase != MainMenuPhase::NewGameModeSelect
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    *launch.selected_world_mode = SelectedWorldMode::Sandbox;

                    if let Some(ref mut terrain_gen) = launch.terrain_generator {
                        terrain_gen.adventure_map = None;
                        terrain_gen.laboratory_map = None;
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
                        terrain_gen.adventure_map = None;
                        terrain_gen.laboratory_map = Some(Arc::new(lab));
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
                MainMenuButtonAction::BackToNewGameSelect => {
                    if *phase != MainMenuPhase::AdventureSetup {
                        return;
                    }
                    *phase = MainMenuPhase::NewGameModeSelect;
                    commands.trigger(UiSound::Click);
                }
                MainMenuButtonAction::BackToActionMenu => {
                    if *phase != MainMenuPhase::NewGameModeSelect {
                        return;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    commands.trigger(UiSound::Click);
                }
                MainMenuButtonAction::SelectCharacter => {
                    if *phase != MainMenuPhase::ActionMenu {
                        return;
                    }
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
                    if *phase != MainMenuPhase::ActionMenu {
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
                    if *phase != MainMenuPhase::ActionMenu {
                        return;
                    }
                    if let Some(idx) = roster.active_index
                        && let Some(saved) = roster.characters.get(idx).cloned()
                    {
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
                    if *phase != MainMenuPhase::ActionMenu {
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
                        } else if let Some(ref mut ready) = character_ready {
                            ready.0 = false;
                        }
                    }
                }
                MainMenuButtonAction::Settings => {
                    if *phase != MainMenuPhase::ActionMenu {
                        return;
                    }
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::Settings);
                }
                MainMenuButtonAction::Controls => {
                    if *phase != MainMenuPhase::ActionMenu {
                        return;
                    }
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::Controls);
                }
                MainMenuButtonAction::Screenshots => {
                    if *phase != MainMenuPhase::ActionMenu {
                        return;
                    }
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::Screenshots);
                }
                MainMenuButtonAction::Quit | MainMenuButtonAction::ConfirmQuit => {
                    if *phase != MainMenuPhase::ActionMenu {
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
    if !roster.as_ref().is_some_and(|r| r.is_changed()) || *phase != MainMenuPhase::ActionMenu {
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

fn sync_adventure_setup_selection(
    selected_spawn: Res<AdventureSpawnChoice>,
    selected_scale: Res<AdventureWorldScale>,
    mut spawn_q: Query<
        (
            &AdventureSpawnOptionVisual,
            &Hovered,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        Without<AdventureScaleOptionVisual>,
    >,
    mut scale_q: Query<
        (
            &AdventureScaleOptionVisual,
            &Hovered,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        Without<AdventureSpawnOptionVisual>,
    >,
) {
    for (opt, hovered, mut bg, mut border) in &mut spawn_q {
        let is_selected = opt.0 == *selected_spawn;
        if is_selected {
            bg.0 = Color::srgba(0.14, 0.16, 0.22, 0.96);
            *border = BorderColor::all(palette::ACCENT_LINE);
        } else if hovered.get() {
            bg.0 = palette::BTN_HOVER_BG;
            *border = BorderColor::all(palette::BTN_HOVER_BORDER);
        } else {
            bg.0 = palette::BTN_NORMAL_BG;
            *border = BorderColor::all(palette::BTN_NORMAL_BORDER);
        }
    }

    for (opt, hovered, mut bg, mut border) in &mut scale_q {
        let is_selected = opt.0 == *selected_scale;
        if is_selected {
            bg.0 = Color::srgba(0.14, 0.16, 0.22, 0.96);
            *border = BorderColor::all(palette::ACCENT_LINE);
        } else if hovered.get() {
            bg.0 = palette::BTN_HOVER_BG;
            *border = BorderColor::all(palette::BTN_HOVER_BORDER);
        } else {
            bg.0 = palette::BTN_NORMAL_BG;
            *border = BorderColor::all(palette::BTN_NORMAL_BORDER);
        }
    }
}

fn update_main_menu_button_hover(
    mut buttons_query: Query<
        (
            &Hovered,
            Has<Pressed>,
            &ThemedButton,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children,
        ),
        With<Button>,
    >,
    mut labels_query: Query<&mut TextColor, With<MainMenuButtonLabel>>,
) {
    for (hovered, is_pressed, style, mut bg, mut border, children) in &mut buttons_query {
        let is_active = hovered.get() || is_pressed;
        let (bg_col, border_col) = style.colors(hovered.get(), is_pressed);
        bg.0 = bg_col;
        *border = BorderColor::all(border_col);

        for child in children.iter() {
            if let Ok(mut text_color) = labels_query.get_mut(child) {
                if is_active {
                    text_color.0 = palette::TEXT_ACCENT;
                } else {
                    text_color.0 = palette::TEXT_PRIMARY;
                }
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
        color.0 = Color::srgba(1.0, 0.88, 0.42, ui_a);
        shadow.color = Color::srgba(0.0, 0.0, 0.0, 0.90 * ui_a);
    }
    for (mut color, mut shadow) in &mut version_query {
        color.0 = Color::srgba(0.85, 0.89, 0.96, 0.80 * ui_a);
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
            Without<MainMenuAdventureSetupContainer>,
        ),
    >,
    mut action_query: Query<
        (&mut Node, &mut Visibility),
        (
            With<MainMenuActionContainer>,
            Without<MainMenuSplashContainer>,
            Without<MainMenuNewGameContainer>,
            Without<MainMenuAdventureSetupContainer>,
        ),
    >,
    mut new_game_query: Query<
        (&mut Node, &mut Visibility),
        (
            With<MainMenuNewGameContainer>,
            Without<MainMenuSplashContainer>,
            Without<MainMenuActionContainer>,
            Without<MainMenuAdventureSetupContainer>,
        ),
    >,
    mut adv_setup_query: Query<
        (&mut Node, &mut Visibility),
        (
            With<MainMenuAdventureSetupContainer>,
            Without<MainMenuSplashContainer>,
            Without<MainMenuActionContainer>,
            Without<MainMenuNewGameContainer>,
        ),
    >,
) {
    if !phase.is_changed() {
        return;
    }

    let is_splash = *phase == MainMenuPhase::Splash;
    let is_action = *phase == MainMenuPhase::ActionMenu;
    let is_new_game = *phase == MainMenuPhase::NewGameModeSelect;
    let is_adv_setup = *phase == MainMenuPhase::AdventureSetup;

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

    for (mut node, mut vis) in &mut adv_setup_query {
        node.display = if is_adv_setup {
            Display::Flex
        } else {
            Display::None
        };
        *vis = if is_adv_setup {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
