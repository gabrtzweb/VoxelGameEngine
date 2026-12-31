use super::*;

use bevy::{
    picking::{Pickable, hover::Hovered},
    prelude::*,
    ui_widgets::Button,
};

use crate::{
    core::{AppFont, Localization, text_shadow_default},
    player::{CharacterReady, CharacterSubrace, SelectedSubrace},
};

use super::super::{
    ThemedButton,
    theme::{
        DarkFantasyUiKit, FantasyButtonStyle, FantasyButtonText, palette, spawn_banner_header,
        spawn_divider_h, spawn_divider_h_tagged, spawn_divider_v, spawn_expandable_banner_bg,
        spawn_fantasy_ribbon_bg, spawn_nine_slice_panel,
    },
};

pub(super) fn spawn_text_nav_button(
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

pub(super) fn spawn_disabled_text_nav_button(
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

pub(super) fn spawn_fantasy_button(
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
            spawn_fantasy_ribbon_bg(
                btn,
                idle_tex,
                BorderRect::axes(24.0, 12.0),
                Color::WHITE,
                true,
            );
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

pub(super) fn spawn_disabled_fantasy_button(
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

pub(super) fn spawn_main_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    kit: Res<DarkFantasyUiKit>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<Localization>>,
    phase: Res<MainMenuPhase>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    _appearance: Option<Res<crate::player::CharacterAppearance>>,
    roster: Option<Res<crate::player::CharacterRoster>>,
    character_ready: Option<Res<CharacterReady>>,
    mut saves_list: Option<ResMut<MainMenuSavesList>>,
) {
    let loaded_saves = crate::world::saves::list_campaign_saves();
    if let Some(ref mut list) = saves_list {
        list.0 = loaded_saves.clone();
    }
    let font_handle = app_font.as_ref().map(|f| f.source());
    let heading_handle = app_font.as_ref().map(|f| f.heading());

    let make_heading_font = |size: f32| {
        let mut tf = TextFont {
            font_size: FontSize::Px(size),
            ..default()
        };
        if let Some(ref font) = heading_handle {
            tf.font = font.clone();
        }
        tf
    };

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
        .map_or("Alpha 0.4.0", |l| l.t("menu.main.version"));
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
    let campaign_title_str = loc
        .as_ref()
        .map_or("Campaign Mode", |l| l.t("menu.main.mode.campaign.title"));
    let campaign_cta_str = loc
        .as_ref()
        .map_or("Start Adventure  >", |l| l.t("menu.main.mode.campaign.cta"));
    let campaign_desc_str = loc.as_ref().map_or(
        "Explore a handcrafted 3-continent world with declarative regions, mountain spines, reefs, and planned landmarks.",
        |l| l.t("menu.main.mode.campaign.desc"),
    );
    let lab_title_str = loc
        .as_ref()
        .map_or("Laboratory", |l| l.t("menu.main.mode.laboratory.title"));
    let lab_desc_str = loc.as_ref().map_or(
        "A compact circular world showcasing all 26 biomes side-by-side in radial slices for rapid inspection.",
        |l| l.t("menu.main.mode.laboratory.desc"),
    );
    let lab_cta_str = loc.as_ref().map_or("Biome Laboratory  >", |l| {
        l.t("menu.main.mode.laboratory.cta")
    });
    let display_cta_str = loc
        .as_ref()
        .map_or("Display World  >", |l| l.t("menu.main.mode.display.cta"));
    let display_desc_str = loc.as_ref().map_or(
        "A flat showcase gallery displaying every block, liquid, crop, and 3D model side-by-side for visual testing.",
        |l| l.t("menu.main.mode.display.desc"),
    );
    let settings_str = loc
        .as_ref()
        .map_or("Settings & Options", |l| l.t("menu.pause.settings"));
    let controls_str = loc
        .as_ref()
        .map_or("Controls & Keybinds", |l| l.t("menu.pause.controls"));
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
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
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
                            make_heading_font(76.0),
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
                            make_heading_font(20.0),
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
                    make_heading_font(24.0),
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
            let is_load_save_open = current_phase == MainMenuPhase::LoadSaveSelect;
            let load_save_display = if is_load_save_open {
                Display::Flex
            } else {
                Display::None
            };
            let load_save_visibility = if is_load_save_open {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            let has_saves = !loaded_saves.is_empty();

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
                                    heading_handle.as_ref(),
                                );

                                // 1. Continue (loads most recent campaign save)
                                let continue_str = loc
                                    .as_ref()
                                    .map_or("Continue", |l| l.t("menu.main.continue"));
                                if is_char_ready && has_saves {
                                    spawn_text_nav_button(
                                        left_col,
                                        MainMenuButtonAction::Continue,
                                        continue_str,
                                        make_font(19.0),
                                        &kit,
                                        false,
                                    );
                                } else {
                                    spawn_disabled_text_nav_button(
                                        left_col,
                                        continue_str,
                                        make_font(19.0),
                                    );
                                }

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

                                // 3. Load Save (opens cascading save-slot selector)
                                let load_save_str = loc
                                    .as_ref()
                                    .map_or("Load Save", |l| l.t("menu.main.load_save"));
                                if is_char_ready && has_saves {
                                    spawn_text_nav_button(
                                        left_col,
                                        MainMenuButtonAction::LoadSaveMenu,
                                        load_save_str,
                                        make_font(19.0),
                                        &kit,
                                        false,
                                    );
                                } else {
                                    spawn_disabled_text_nav_button(
                                        left_col,
                                        load_save_str,
                                        make_font(19.0),
                                    );
                                }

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
                                        width: px(540.0),
                                        height: percent(100.0),
                                        padding: UiRect::new(
                                            px(24.0),
                                            px(48.0),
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
                                                row_gap: px(18.0),
                                                ..default()
                                            })
                                            .with_children(|sections| {
                                                // --- Section 1: Campaign Mode ---
                                                sections
                                                    .spawn(Node {
                                                        width: percent(100.0),
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Column,
                                                        align_items: AlignItems::Stretch,
                                                        row_gap: px(10.0),
                                                        ..default()
                                                    })
                                                    .with_children(|campaign| {
                                                        campaign.spawn((
                                                            Pickable::IGNORE,
                                                            Text::new(campaign_title_str),
                                                            make_font(22.0),
                                                            TextColor(palette::TEXT_SILVER_BRIGHT),
                                                            text_shadow_default(),
                                                        ));

                                                        spawn_fantasy_button(
                                                            campaign,
                                                            MainMenuButtonAction::StartAdventure,
                                                            campaign_cta_str,
                                                            make_font(16.5),
                                                            palette::TEXT_SILVER_BRIGHT,
                                                            kit.button_accent.clone(),
                                                            kit.hover_frame.clone(),
                                                            Node {
                                                                width: percent(100.0),
                                                                height: px(48.0),
                                                                display: Display::Flex,
                                                                justify_content:
                                                                    JustifyContent::Center,
                                                                align_items: AlignItems::Center,
                                                                ..default()
                                                            },
                                                        );

                                                        campaign.spawn((
                                                            Pickable::IGNORE,
                                                            Text::new(campaign_desc_str),
                                                            make_font(14.0),
                                                            TextColor(palette::TEXT_MUTED),
                                                        ));
                                                    });

                                                spawn_divider_h(
                                                    sections,
                                                    &kit,
                                                    percent(100.0),
                                                    UiRect::vertical(px(6.0)),
                                                    Color::WHITE,
                                                );

                                                // --- Section 2: Laboratory ---
                                                sections
                                                    .spawn(Node {
                                                        width: percent(100.0),
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Column,
                                                        align_items: AlignItems::Stretch,
                                                        row_gap: px(16.0),
                                                        ..default()
                                                    })
                                                    .with_children(|lab| {
                                                        lab.spawn((
                                                            Pickable::IGNORE,
                                                            Text::new(lab_title_str),
                                                            make_font(22.0),
                                                            TextColor(palette::TEXT_SILVER_BRIGHT),
                                                            text_shadow_default(),
                                                        ));

                                                        // Laboratory Item 1: Biome Laboratory
                                                        lab.spawn(Node {
                                                            width: percent(100.0),
                                                            display: Display::Flex,
                                                            flex_direction: FlexDirection::Column,
                                                            align_items: AlignItems::Stretch,
                                                            row_gap: px(8.0),
                                                            ..default()
                                                        })
                                                        .with_children(|item| {
                                                            spawn_fantasy_button(
                                                                item,
                                                                MainMenuButtonAction::StartLaboratory,
                                                                lab_cta_str,
                                                                make_font(16.0),
                                                                palette::TEXT_SILVER_BRIGHT,
                                                                kit.button_idle.clone(),
                                                                kit.hover_frame.clone(),
                                                                Node {
                                                                    width: percent(100.0),
                                                                    height: px(46.0),
                                                                    display: Display::Flex,
                                                                    justify_content:
                                                                        JustifyContent::Center,
                                                                    align_items: AlignItems::Center,
                                                                    ..default()
                                                                },
                                                            );

                                                            item.spawn((
                                                                Pickable::IGNORE,
                                                                Text::new(lab_desc_str),
                                                                make_font(14.0),
                                                                TextColor(palette::TEXT_MUTED),
                                                            ));
                                                        });

                                                        // Laboratory Item 2: Display World
                                                        lab.spawn(Node {
                                                            width: percent(100.0),
                                                            display: Display::Flex,
                                                            flex_direction: FlexDirection::Column,
                                                            align_items: AlignItems::Stretch,
                                                            row_gap: px(8.0),
                                                            ..default()
                                                        })
                                                        .with_children(|item| {
                                                            spawn_fantasy_button(
                                                                item,
                                                                MainMenuButtonAction::StartBlockLaboratory,
                                                                display_cta_str,
                                                                make_font(16.0),
                                                                palette::TEXT_SILVER_BRIGHT,
                                                                kit.button_idle.clone(),
                                                                kit.hover_frame.clone(),
                                                                Node {
                                                                    width: percent(100.0),
                                                                    height: px(46.0),
                                                                    display: Display::Flex,
                                                                    justify_content:
                                                                        JustifyContent::Center,
                                                                    align_items: AlignItems::Center,
                                                                    ..default()
                                                                },
                                                            );

                                                            item.spawn((
                                                                Pickable::IGNORE,
                                                                Text::new(display_desc_str),
                                                                make_font(14.0),
                                                                TextColor(palette::TEXT_MUTED),
                                                            ));
                                                        });
                                                    });
                                            });
                                    });
                            });

                        // Column 2 (Alt): Cascading Campaign Save-Slot Selector
                        left_strip
                            .spawn((
                                MainMenuLoadSaveContainer,
                                Node {
                                    height: percent(100.0),
                                    display: load_save_display,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Stretch,
                                    ..default()
                                },
                                load_save_visibility,
                                ZIndex(2),
                            ))
                            .with_children(|ls_outer| {
                                spawn_divider_v(
                                    ls_outer,
                                    &kit,
                                    percent(88.0),
                                    UiRect::horizontal(px(4.0)),
                                    Color::WHITE,
                                );

                                ls_outer
                                    .spawn(Node {
                                        width: px(540.0),
                                        height: percent(100.0),
                                        padding: UiRect::new(
                                            px(24.0),
                                            px(48.0),
                                            px(88.0),
                                            px(44.0),
                                        ),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::FlexStart,
                                        align_items: AlignItems::Stretch,
                                        row_gap: px(14.0),
                                        ..default()
                                    })
                                    .with_children(|ls_col| {
                                        let title_str = loc.as_ref().map_or("Load Save", |l| {
                                            l.t("menu.saves.title_load")
                                        });
                                        let host_lbl = loc
                                            .as_ref()
                                            .map_or("Host", |l| l.t("menu.saves.host"));
                                        let auto_lbl = loc
                                            .as_ref()
                                            .map_or("AUTO", |l| l.t("menu.saves.auto_badge"));
                                        let empty_str = loc.as_ref().map_or(
                                            "No campaign saves yet.",
                                            |l| l.t("menu.saves.empty"),
                                        );
                                        let max_total = crate::world::MAX_MANUAL_SAVES
                                            + crate::world::MAX_AUTO_SAVES;

                                        ls_col
                                            .spawn(Node {
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Baseline,
                                                ..default()
                                            })
                                            .with_children(|hdr| {
                                                hdr.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(title_str),
                                                    make_font(24.0),
                                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                                    text_shadow_default(),
                                                ));
                                                hdr.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(format!(
                                                        "{} / {}",
                                                        loaded_saves.len(),
                                                        max_total
                                                    )),
                                                    make_font(13.0),
                                                    TextColor(palette::TEXT_MUTED),
                                                ));
                                            });

                                        spawn_divider_h(
                                            ls_col,
                                            &kit,
                                            percent(100.0),
                                            UiRect::ZERO,
                                            Color::WHITE,
                                        );

                                        ls_col
                                            .spawn(Node {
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
                                                        Pickable::IGNORE,
                                                        Text::new(empty_str),
                                                        make_font(14.0),
                                                        TextColor(palette::TEXT_MUTED),
                                                    ));
                                                }
                                                for save in &loaded_saves {
                                                    let (hh, mm) = crate::environment::time::clock_hour_minute(save.time_of_day);
                                                    let sub_line = format!(
                                                        "Day {} · {:02}:{:02}  •  {}: {}  •  {}",
                                                        save.day_count,
                                                        hh,
                                                        mm,
                                                        host_lbl,
                                                        if save.host_character_name.is_empty() {
                                                            "Adventurer"
                                                        } else {
                                                            &save.host_character_name
                                                        },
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
                                                            ThemedButton::subtle(),
                                                            MainMenuButtonAction::LoadSaveSlot(
                                                                save.slot_id.clone(),
                                                            ),
                                                            Node {
                                                                flex_grow: 1.0,
                                                                padding: UiRect::axes(
                                                                    px(14.0),
                                                                    px(10.0),
                                                                ),
                                                                border: UiRect::all(px(1.5)),
                                                                display: Display::Flex,
                                                                flex_direction:
                                                                    FlexDirection::Column,
                                                                row_gap: px(3.0),
                                                                ..default()
                                                            },
                                                            BackgroundColor(
                                                                palette::PANEL_INNER_BG,
                                                            ),
                                                            BorderColor::all(
                                                                palette::PANEL_BORDER_SUBTLE,
                                                            ),
                                                        ))
                                                        .with_children(|card| {
                                                            card.spawn((
                                                                Pickable::IGNORE,
                                                                Node {
                                                                    display: Display::Flex,
                                                                    flex_direction:
                                                                        FlexDirection::Row,
                                                                    align_items: AlignItems::Center,
                                                                    column_gap: px(8.0),
                                                                    ..default()
                                                                },
                                                            ))
                                                            .with_children(|top| {
                                                                top.spawn((
                                                                    Pickable::IGNORE,
                                                                    Text::new(save.name.clone()),
                                                                    make_font(15.5),
                                                                    TextColor(
                                                                        palette::TEXT_SILVER_BRIGHT,
                                                                    ),
                                                                    text_shadow_default(),
                                                                ));
                                                                if save.is_autosave {
                                                                    top.spawn((
                                                                        Pickable::IGNORE,
                                                                        Node {
                                                                            padding: UiRect::axes(
                                                                                px(6.0),
                                                                                px(1.0),
                                                                            ),
                                                                            border: UiRect::all(px(
                                                                                1.0,
                                                                            )),
                                                                            ..default()
                                                                        },
                                                                        BackgroundColor(
                                                                            Color::srgba(
                                                                                0.48, 0.10, 0.13,
                                                                                0.85,
                                                                            ),
                                                                        ),
                                                                        BorderColor::all(
                                                                            palette::CRIMSON_BORDER,
                                                                        ),
                                                                    ))
                                                                    .with_children(|b| {
                                                                        b.spawn((
                                                                            Pickable::IGNORE,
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
                                                                Pickable::IGNORE,
                                                                Text::new(sub_line),
                                                                make_font(11.5),
                                                                TextColor(palette::TEXT_MUTED),
                                                            ));
                                                        });

                                                        row.spawn((
                                                            Button,
                                                            Hovered::default(),
                                                            ThemedButton {
                                                                normal_bg: palette::PANEL_INNER_BG,
                                                                normal_border: palette::PANEL_BORDER_SUBTLE,
                                                                hover_bg: palette::CRIMSON_BG_HOVER,
                                                                hover_border: palette::CRIMSON_BORDER,
                                                                pressed_bg: palette::BTN_PRESSED_BG,
                                                            },
                                                            MainMenuButtonAction::DeleteSaveSlot(
                                                                save.slot_id.clone(),
                                                            ),
                                                            Node {
                                                                width: px(40.0),
                                                                flex_shrink: 0.0,
                                                                border: UiRect::all(px(1.5)),
                                                                display: Display::Flex,
                                                                align_items: AlignItems::Center,
                                                                justify_content:
                                                                    JustifyContent::Center,
                                                                ..default()
                                                            },
                                                            BackgroundColor(
                                                                palette::PANEL_INNER_BG,
                                                            ),
                                                            BorderColor::all(
                                                                palette::PANEL_BORDER_SUBTLE,
                                                            ),
                                                        ))
                                                        .with_children(|del| {
                                                            crate::menu::theme::spawn_ui_icon(
                                                                del,
                                                                &asset_server,
                                                                crate::menu::theme::UiIcon::Trash,
                                                                15.0,
                                                                palette::TEXT_ACCENT,
                                                            );
                                                        });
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
                                let active_idx =
                                    roster_ref.and_then(|r| r.active_index).unwrap_or(0);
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
                                                    make_heading_font(14.0),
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
                                                    if let Some(saved) = roster_ref
                                                        .and_then(|r| r.characters.get(idx))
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
                                                                    if is_active {
                                                                        1.5
                                                                    } else {
                                                                        1.0
                                                                    },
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
                                                                let lv_lbl = loc
                                                                    .as_ref()
                                                                    .map_or("Lv.", |l| {
                                                                        l.t("menu.main.char_level")
                                                                    });
                                                                info.spawn((
                                                                    Pickable::IGNORE,
                                                                    Text::new(format!(
                                                                        "{}  ·  {} {}",
                                                                        s_origin,
                                                                        lv_lbl,
                                                                        saved
                                                                            .progression
                                                                            .level
                                                                            .max(1)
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
                                                                    align_items: AlignItems::Center,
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
                                                                    Text::new(
                                                                        loc.as_ref()
                                                                            .map_or(
                                                                                "Empty Slot {n}",
                                                                                |l| {
                                                                                    l.t("menu.main.empty_slot")
                                                                                },
                                                                            )
                                                                            .replace(
                                                                                "{n}",
                                                                                &(idx + 1)
                                                                                    .to_string(),
                                                                            ),
                                                                    ),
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
                                                            border_radius: BorderRadius::all(px(
                                                                2.0,
                                                            )),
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
                            Text::new(loc.as_ref().map_or("Quit to Desktop?", |l| {
                                l.t("menu.main.quit_confirm_title")
                            })),
                            make_font(22.0),
                            TextColor(palette::TEXT_SILVER_BRIGHT),
                            text_shadow_default(),
                            ZIndex(2),
                        ));
                        spawn_divider_h(card, &kit, percent(100.0), UiRect::ZERO, Color::WHITE);
                        card.spawn((
                            Pickable::IGNORE,
                            Text::new(loc.as_ref().map_or(
                                "Are you sure you want to close Voxel Engine?",
                                |l| l.t("menu.main.quit_confirm_body"),
                            )),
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
                                    Text::new(loc.as_ref().map_or("Cancel", |l| {
                                        l.t("menu.main.quit_cancel")
                                    })),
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
                                    Text::new(loc.as_ref().map_or("Quit", |l| {
                                        l.t("menu.main.quit_confirm")
                                    })),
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
