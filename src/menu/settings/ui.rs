use super::*;
use bevy::prelude::*;
use bevy::{picking::hover::Hovered, ui_widgets::Button};

use crate::{
    audio::AudioSettings,
    core::{AppFont, LocalConfig, Localization, text_shadow_default},
    world::ChunkStreamingSettings,
};

use super::super::{MenuReturnTarget, MenuState, ScreenMode};

pub(super) fn spawn_settings_menu(
    mut commands: Commands,
    chunk_settings: Res<ChunkStreamingSettings>,
    local_config: Res<LocalConfig>,
    audio_settings: Res<AudioSettings>,
    output_devices: Option<Res<crate::audio::AudioOutputDevices>>,
    settings_tab: Res<SettingsTab>,
    detail_open: Res<SettingsDetailOpen>,
    loc: Res<Localization>,
    app_font: Option<Res<AppFont>>,
    kit: Res<crate::menu::theme::DarkFantasyUiKit>,
    menu_return_target: Res<MenuReturnTarget>,
    monitor_query: Query<&bevy::window::Monitor, With<bevy::window::PrimaryMonitor>>,
) {
    let primary_monitor = monitor_query.iter().next();
    let render_dist = chunk_settings.render_distance;
    let lod_dist = chunk_settings.lod_render_distance;
    let sim_dist = chunk_settings.simulation_distance;
    let fov = local_config.fov_degrees as i32;
    let fog_enabled = local_config.fog_enabled;
    let atmospheric_fog_enabled = local_config.atmospheric_fog_enabled;
    let font_handle = app_font.as_ref().map(|f| f.source());
    let heading_handle = app_font.as_ref().map(|f| f.heading());

    use crate::menu::{menu_bar::MENU_BAR_HEIGHT, theme::palette};

    let mut header_font = TextFont {
        font_size: FontSize::Px(13.0),
        ..default()
    };
    if let Some(ref font) = font_handle {
        header_font.font = font.clone();
    }

    let is_from_main_menu = menu_return_target.0 == MenuState::MainMenu;
    let top_offset = if is_from_main_menu {
        0.0
    } else {
        MENU_BAR_HEIGHT
    };
    let left_offset = if is_from_main_menu {
        0.0
    } else {
        palette::DRAWER_COL1_WIDTH
    };

    let dimming_alpha = local_config.background_dimming.alpha();
    let mut root_cmds = commands.spawn((
        SettingsMenuRoot,
        Node {
            position_type: PositionType::Absolute,
            left: px(left_offset),
            top: px(top_offset),
            right: px(0.0),
            bottom: px(0.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::Stretch,
            ..default()
        },
        BackgroundColor(if is_from_main_menu {
            Color::NONE
        } else {
            Color::srgba(0.0, 0.0, 0.0, dimming_alpha)
        }),
        ZIndex(300),
    ));
    if !is_from_main_menu {
        root_cmds.insert(crate::menu::MenuBackdrop);
    }
    root_cmds.with_children(|backdrop| {
            if is_from_main_menu {
                // Live 3D Campfire Diorama shines through with a subtle dark scrim
                backdrop.spawn((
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
            }

            backdrop
                .spawn((
                    SettingsMenuCard,
                    ZIndex(10),
                    Node {
                        position_type: PositionType::Relative,
                        height: percent(100.0),
                        margin: if is_from_main_menu {
                            UiRect::left(px(54.0))
                        } else {
                            UiRect::ZERO
                        },
                        padding: if is_from_main_menu {
                            UiRect::ZERO
                        } else {
                            UiRect::right(px(32.0))
                        },
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Stretch,
                        ..default()
                    },
                ))
                .with_children(|drawers| {
                    if is_from_main_menu {
                        crate::menu::theme::spawn_expandable_banner_bg(drawers, &kit);
                    } else {
                        crate::menu::theme::spawn_left_docked_banner_bg(drawers, &kit, true);
                        crate::menu::theme::spawn_divider_v(
                            drawers,
                            &kit,
                            percent(92.0),
                            UiRect::horizontal(px(2.0)),
                            Color::WHITE,
                        );
                    }

                    // Column 2: Witcher 3 Banner Column
                    let banner_col_node = if is_from_main_menu {
                        Node {
                            width: px(384.0),
                            min_width: px(384.0),
                            flex_shrink: 0.0,
                            height: percent(100.0),
                            padding: UiRect::new(px(34.0), px(34.0), px(88.0), px(44.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::FlexStart,
                            align_items: AlignItems::Center,
                            row_gap: px(6.0),
                            ..default()
                        }
                    } else {
                        Node {
                            width: px(palette::DRAWER_COL2_WIDTH),
                            min_width: px(palette::DRAWER_COL2_WIDTH),
                            flex_shrink: 0.0,
                            height: percent(100.0),
                            padding: UiRect::vertical(px(28.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::FlexStart,
                            align_items: AlignItems::Center,
                            row_gap: px(4.0),
                            ..default()
                        }
                    };
                    drawers
                        .spawn((
                            banner_col_node,
                            BackgroundColor(Color::NONE),
                            BorderColor::all(Color::NONE),
                            ZIndex(2),
                        ))
                        .with_children(|cat_col| {
                            if is_from_main_menu {
                                crate::menu::theme::spawn_banner_header(
                                    cat_col,
                                    &kit,
                                    Some(&loc),
                                    heading_handle.as_ref(),
                                );

                                let mut nav_font = TextFont {
                                    font_size: FontSize::Px(19.0),
                                    ..default()
                                };
                                if let Some(ref font) = font_handle {
                                    nav_font.font = font.clone();
                                }

                                let spawn_banner_nav =
                                    |col: &mut ChildSpawnerCommands,
                                     action: SettingsAction,
                                     label: String,
                                     tab_marker: Option<SettingsTab>,
                                     idle_col: Color| {
                                        let mut ec = col.spawn((
                                            Button,
                                            Hovered::default(),
                                            action,
                                            crate::menu::theme::FantasyButtonStyle {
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
                                        ));
                                        if let Some(t) = tab_marker {
                                            ec.insert(TabButton(t));
                                        }
                                        ec.with_children(|btn| {
                                            crate::menu::theme::spawn_fantasy_ribbon_bg(
                                                btn,
                                                kit.hover_frame.clone(),
                                                BorderRect::axes(24.0, 12.0),
                                                Color::WHITE,
                                                false,
                                            );
                                            btn.spawn((
                                                bevy::picking::Pickable::IGNORE,
                                                crate::menu::theme::FantasyButtonText,
                                                Text::new(label),
                                                nav_font.clone(),
                                                TextColor(idle_col),
                                                text_shadow_default(),
                                                ZIndex(2),
                                            ));
                                        });
                                    };

                                spawn_banner_nav(
                                    cat_col,
                                    SettingsAction::Back,
                                    format!("<  {}", loc.t("menu.settings.back")),
                                    None,
                                    palette::TEXT_MUTED,
                                );

                                for (key, tab) in [
                                    ("menu.settings.tab_world", SettingsTab::World),
                                    ("menu.settings.tab_graphics", SettingsTab::Graphics),
                                    ("menu.settings.tab_shaders", SettingsTab::Shaders),
                                    ("menu.settings.tab_camera", SettingsTab::Camera),
                                    ("menu.settings.tab_audio", SettingsTab::Audio),
                                    (
                                        "menu.settings.tab_accessibility",
                                        SettingsTab::Accessibility,
                                    ),
                                ] {
                                    spawn_banner_nav(
                                        cat_col,
                                        SettingsAction::SwitchTab(tab),
                                        loc.t(key).to_string(),
                                        Some(tab),
                                        palette::TEXT_NAV_IDLE,
                                    );
                                }

                                cat_col.spawn(Node {
                                    flex_grow: 1.0,
                                    ..default()
                                });

                                let mut diorama_font = TextFont {
                                    font_size: FontSize::Px(14.0),
                                    ..default()
                                };
                                if let Some(ref font) = font_handle {
                                    diorama_font.font = font.clone();
                                }
                                cat_col
                                    .spawn((
                                        Button,
                                        Hovered::default(),
                                        SettingsAction::EditDiorama,
                                        crate::menu::theme::FantasyButtonStyle {
                                            idle_tex: None,
                                            hover_tex: kit.hover_frame.clone(),
                                            active: false,
                                            idle_text: palette::TEXT_MUTED,
                                            hover_text: palette::TEXT_SILVER_BRIGHT,
                                            pressed_text: palette::TEXT_ACCENT,
                                        },
                                        Node {
                                            position_type: PositionType::Relative,
                                            width: px(296.0),
                                            height: px(46.0),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                    ))
                                    .with_children(|btn| {
                                        crate::menu::theme::spawn_fantasy_ribbon_bg(
                                            btn,
                                            kit.hover_frame.clone(),
                                            BorderRect::axes(24.0, 12.0),
                                            Color::WHITE,
                                            false,
                                        );
                                        btn.spawn((
                                            bevy::picking::Pickable::IGNORE,
                                            crate::menu::theme::FantasyButtonText,
                                            Text::new(loc.t("menu.settings.edit_diorama")),
                                            diorama_font,
                                            TextColor(palette::TEXT_MUTED),
                                            text_shadow_default(),
                                            ZIndex(2),
                                        ));
                                    });
                            } else {
                                let mut nav_font = TextFont {
                                    font_size: FontSize::Px(16.0),
                                    ..default()
                                };
                                if let Some(ref font) = font_handle {
                                    nav_font.font = font.clone();
                                }
                                for (key, tab) in [
                                    ("menu.settings.tab_world", SettingsTab::World),
                                    ("menu.settings.tab_graphics", SettingsTab::Graphics),
                                    ("menu.settings.tab_shaders", SettingsTab::Shaders),
                                    ("menu.settings.tab_camera", SettingsTab::Camera),
                                    ("menu.settings.tab_audio", SettingsTab::Audio),
                                    (
                                        "menu.settings.tab_accessibility",
                                        SettingsTab::Accessibility,
                                    ),
                                ] {
                                    cat_col
                                        .spawn((
                                            Button,
                                            Hovered::default(),
                                            SettingsAction::SwitchTab(tab),
                                            TabButton(tab),
                                            crate::menu::theme::FantasyButtonStyle {
                                                idle_tex: None,
                                                hover_tex: kit.hover_frame.clone(),
                                                active: false,
                                                idle_text: palette::TEXT_PRIMARY,
                                                hover_text: palette::TEXT_SILVER_BRIGHT,
                                                pressed_text: palette::TEXT_ACCENT,
                                            },
                                            Node {
                                                position_type: PositionType::Relative,
                                                width: px(palette::DRAWER_COL2_WIDTH - 28.0),
                                                height: px(46.0),
                                                padding: UiRect::horizontal(px(16.0)),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                        ))
                                        .with_children(|btn| {
                                            crate::menu::theme::spawn_fantasy_ribbon_bg(
                                                btn,
                                                kit.hover_frame.clone(),
                                                BorderRect::axes(24.0, 12.0),
                                                Color::WHITE,
                                                false,
                                            );
                                            btn.spawn((
                                                bevy::picking::Pickable::IGNORE,
                                                crate::menu::theme::FantasyButtonText,
                                                Text::new(loc.t(key)),
                                                nav_font.clone(),
                                                TextColor(palette::TEXT_PRIMARY),
                                                text_shadow_default(),
                                                ZIndex(2),
                                            ));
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
                                        });
                                }
                            }
                        });

                    // Column 3: Expandable Banner Cascade Panel (Vertical Divider + Options)
                    drawers
                        .spawn((
                            SettingsDetailPanel,
                            Node {
                                height: percent(100.0),
                                display: if detail_open.0 {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Stretch,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            BorderColor::all(Color::NONE),
                            ZIndex(2),
                        ))
                        .with_children(|panel_outer| {
                            crate::menu::theme::spawn_divider_v(
                                panel_outer,
                                &kit,
                                percent(92.0),
                                UiRect::horizontal(px(4.0)),
                                Color::WHITE,
                            );
                            let scroll_node = if is_from_main_menu {
                                Node {
                                    width: px(540.0),
                                    height: percent(100.0),
                                    padding: UiRect::new(px(16.0), px(48.0), px(56.0), px(40.0)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Stretch,
                                    row_gap: px(12.0),
                                    overflow: Overflow::scroll_y(),
                                    ..default()
                                }
                            } else {
                                Node {
                                    width: px(palette::DRAWER_COL3_WIDTH),
                                    height: percent(100.0),
                                    padding: UiRect::new(px(16.0), px(20.0), px(28.0), px(28.0)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Stretch,
                                    row_gap: px(12.0),
                                    overflow: Overflow::scroll_y(),
                                    ..default()
                                }
                            };
                            panel_outer.spawn(scroll_node).with_children(|card| {
                                // Accessibility & UI Settings Container
                                card.spawn((
                                    SettingsSection(SettingsTab::Accessibility),
                                    Node {
                                        width: percent(100.0),
                                        display: if *settings_tab == SettingsTab::Accessibility {
                                            Display::Flex
                                        } else {
                                            Display::None
                                        },
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(10.0),
                                        align_items: AlignItems::Stretch,
                                        ..default()
                                    },
                                ))
                                .with_children(|col_acc| {
                                    spawn_stepper_row(
                                        col_acc,
                                        loc.t("menu.settings.language"),
                                        loc.active_locale.display_name().to_string(),
                                        SettingsAction::DecLanguage,
                                        SettingsAction::IncLanguage,
                                        LanguageLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_stepper_row(
                                        col_acc,
                                        loc.t("menu.settings.menu_blur"),
                                        format_blur(local_config.menu_blur_intensity, &loc),
                                        SettingsAction::DecMenuBlur,
                                        SettingsAction::IncMenuBlur,
                                        MenuBlurLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_stepper_row(
                                        col_acc,
                                        loc.t("menu.settings.background_dimming"),
                                        format_dimming(local_config.background_dimming, &loc),
                                        SettingsAction::DecBackgroundDimming,
                                        SettingsAction::IncBackgroundDimming,
                                        BackgroundDimmingLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_stepper_row(
                                        col_acc,
                                        loc.t("menu.settings.fps_hud"),
                                        format_fps_hud(local_config.fps_hud_mode, &loc),
                                        SettingsAction::DecFpsHud,
                                        SettingsAction::IncFpsHud,
                                        FpsHudLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_toggle_button(
                                        col_acc,
                                        SettingsAction::ToggleScreenshotMode,
                                        format!(
                                            "{}: {}",
                                            loc.t("menu.settings.screenshot_mode"),
                                            match local_config.screenshot_mode {
                                                crate::core::ScreenshotMode::Clean => {
                                                    loc.t("screenshot.mode.clean")
                                                }
                                                crate::core::ScreenshotMode::Full => {
                                                    loc.t("screenshot.mode.full")
                                                }
                                            }
                                        ),
                                        ScreenshotModeLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_toggle_button(
                                        col_acc,
                                        SettingsAction::ToggleHighContrastCrosshair,
                                        format!(
                                            "{}: {}",
                                            loc.t("menu.settings.high_contrast_crosshair"),
                                            if local_config.high_contrast_crosshair {
                                                loc.t("common.enabled")
                                            } else {
                                                loc.t("common.disabled")
                                            }
                                        ),
                                        HighContrastCrosshairLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_toggle_button(
                                        col_acc,
                                        SettingsAction::ToggleDynamicCrosshair,
                                        format!(
                                            "{}: {}",
                                            loc.t("menu.settings.dynamic_crosshair"),
                                            if local_config.dynamic_crosshair {
                                                loc.t("common.enabled")
                                            } else {
                                                loc.t("common.disabled")
                                            }
                                        ),
                                        DynamicCrosshairLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_toggle_button(
                                        col_acc,
                                        SettingsAction::ToggleMainHand,
                                        format!(
                                            "{}: {}",
                                            loc.t("menu.settings.main_hand"),
                                            if local_config.left_handed {
                                                loc.t("menu.settings.hand_left")
                                            } else {
                                                loc.t("menu.settings.hand_right")
                                            }
                                        ),
                                        MainHandLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );
                                });

                                // Graphics & Display Settings Container (Display options at top)
                                card.spawn((
                                    SettingsSection(SettingsTab::Graphics),
                                    Node {
                                        width: percent(100.0),
                                        display: if *settings_tab == SettingsTab::Graphics {
                                            Display::Flex
                                        } else {
                                            Display::None
                                        },
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(16.0),
                                        align_items: AlignItems::Stretch,
                                        ..default()
                                    },
                                ))
                                .with_children(|columns| {
                                    // Top Block: Display Settings
                                    columns
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: px(10.0),
                                            width: percent(100.0),
                                            ..default()
                                        })
                                        .with_children(|col_disp| {
                                            let current_screen_mode =
                                                local_config.screen_mode_enum();
                                            spawn_stepper_row(
                                                col_disp,
                                                loc.t("menu.settings.screen_mode"),
                                                format_screen_mode(current_screen_mode, &loc),
                                                SettingsAction::DecScreenMode,
                                                SettingsAction::IncScreenMode,
                                                ScreenModeLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Conditional Fullscreen Resolution (shown only in Exclusive Fullscreen)
                                            col_disp
                                                .spawn((
                                                    FullscreenResolutionRow,
                                                    Node {
                                                        width: percent(100.0),
                                                        display: if current_screen_mode
                                                            == ScreenMode::ExclusiveFullscreen
                                                        {
                                                            Display::Flex
                                                        } else {
                                                            Display::None
                                                        },
                                                        ..default()
                                                    },
                                                ))
                                                .with_children(|wrap| {
                                                    spawn_stepper_row(
                                                        wrap,
                                                        loc.t(
                                                            "menu.settings.fullscreen_resolution",
                                                        ),
                                                        format_fullscreen_resolution(
                                                            local_config.fullscreen_resolution,
                                                            primary_monitor,
                                                            &loc,
                                                        ),
                                                        SettingsAction::DecFullscreenRes,
                                                        SettingsAction::IncFullscreenRes,
                                                        FullscreenResolutionLabel,
                                                        font_handle.as_ref(),
                                                        &kit,
                                                    );
                                                });

                                            // Conditional Borderless Mouse Lock (shown only in Borderless mode)
                                            col_disp
                                                .spawn((
                                                    BorderlessMouseLockRow,
                                                    Node {
                                                        width: percent(100.0),
                                                        display: if current_screen_mode
                                                            == ScreenMode::BorderlessFullscreen
                                                        {
                                                            Display::Flex
                                                        } else {
                                                            Display::None
                                                        },
                                                        ..default()
                                                    },
                                                ))
                                                .with_children(|wrap| {
                                                    spawn_toggle_button(
                                                        wrap,
                                                        SettingsAction::ToggleMouseLockBorderless,
                                                        format!(
                                                        "{}: {}",
                                                        loc.t(
                                                            "menu.settings.mouse_lock_borderless"
                                                        ),
                                                        if local_config.mouse_lock_borderless {
                                                            loc.t("common.enabled")
                                                        } else {
                                                            loc.t("common.disabled")
                                                        }
                                                    ),
                                                        MouseLockBorderlessLabel,
                                                        font_handle.as_ref(),
                                                        &kit,
                                                    );
                                                });

                                            spawn_stepper_row(
                                                col_disp,
                                                loc.t("menu.settings.target_fps"),
                                                format_target_fps(local_config.target_fps, &loc),
                                                SettingsAction::DecTargetFps,
                                                SettingsAction::IncTargetFps,
                                                TargetFpsLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            spawn_toggle_button(
                                                col_disp,
                                                SettingsAction::ToggleVsync,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.vsync"),
                                                    if local_config.vsync_enabled {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                VsyncLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            spawn_toggle_button(
                                                col_disp,
                                                SettingsAction::ToggleDynamicFps,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.dynamic_fps"),
                                                    if local_config.dynamic_fps_enabled {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                DynamicFpsLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );
                                        });

                                    // Graphics Quality & Fidelity
                                    columns
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: px(10.0),
                                            width: percent(100.0),
                                            ..default()
                                        })
                                        .with_children(|col_left| {
                                            // Render Scale Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.render_scale"),
                                                crate::core::config::format_render_scale(
                                                    local_config.render_scale,
                                                ),
                                                SettingsAction::DecRenderScale,
                                                SettingsAction::IncRenderScale,
                                                RenderScaleLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Anti-Aliasing Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.anti_aliasing"),
                                                format_anti_aliasing(
                                                    local_config.anti_aliasing,
                                                    &loc,
                                                ),
                                                SettingsAction::DecAntiAliasing,
                                                SettingsAction::IncAntiAliasing,
                                                AntiAliasingLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Shadow Quality Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.shadows"),
                                                format_shadows(local_config.shadow_quality, &loc),
                                                SettingsAction::DecShadowQuality,
                                                SettingsAction::IncShadowQuality,
                                                ShadowQualityLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Cloud Quality Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.clouds"),
                                                format_clouds(local_config.cloud_quality, &loc),
                                                SettingsAction::DecCloudQuality,
                                                SettingsAction::IncCloudQuality,
                                                CloudQualityLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Leaves Style Stepper (Blocky / Fancy / Hybrid)
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.leaves_style"),
                                                format_leaves_style(
                                                    local_config.leaves_style,
                                                    &loc,
                                                ),
                                                SettingsAction::DecLeavesStyle,
                                                SettingsAction::IncLeavesStyle,
                                                LeavesStyleLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Cloud Distance Stepper (16..=128 chunks)
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.cloud_distance"),
                                                loc.t_fmt(
                                                    "common.chunks",
                                                    &[&local_config
                                                        .cloud_render_distance
                                                        .to_string()],
                                                ),
                                                SettingsAction::DecCloudDistance,
                                                SettingsAction::IncCloudDistance,
                                                CloudDistanceLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );
                                        });

                                    // Right Column: Atmosphere & Foliage Shaders
                                    columns
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: px(10.0),
                                            width: percent(100.0),
                                            ..default()
                                        })
                                        .with_children(|col_right| {
                                            // God Rays Toggle Button
                                            spawn_toggle_button(
                                                col_right,
                                                SettingsAction::ToggleGodRays,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.god_rays"),
                                                    if local_config.god_rays_enabled {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                GodRaysLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Chunk Border Fog Toggle Button
                                            spawn_toggle_button(
                                                col_right,
                                                SettingsAction::ToggleFog,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.fog"),
                                                    if fog_enabled {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                FogLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Atmospheric Fog Toggle Button
                                            spawn_toggle_button(
                                                col_right,
                                                SettingsAction::ToggleAtmosphericFog,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.atmospheric_fog"),
                                                    if atmospheric_fog_enabled {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                AtmosphericFogLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Transmission Toggle Button
                                            spawn_toggle_button(
                                                col_right,
                                                SettingsAction::ToggleTransmission,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.transmission"),
                                                    if local_config.transmission_enabled {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                TransmissionLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Connected Textures Toggle
                                            spawn_toggle_button(
                                                col_right,
                                                SettingsAction::ToggleConnectedTextures,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.connected_textures"),
                                                    if local_config.connected_textures {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                ConnectedTexturesLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );
                                        });
                                });

                                // World & Simulation Settings Container
                                card.spawn((
                                    SettingsSection(SettingsTab::World),
                                    Node {
                                        width: percent(100.0),
                                        display: if *settings_tab == SettingsTab::World {
                                            Display::Flex
                                        } else {
                                            Display::None
                                        },
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(16.0),
                                        align_items: AlignItems::Stretch,
                                        ..default()
                                    },
                                ))
                                .with_children(|columns| {
                                    // Left Column: Streaming & Chunks
                                    columns
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: px(10.0),
                                            width: percent(100.0),
                                            ..default()
                                        })
                                        .with_children(|col_left| {
                                            // Render Distance Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.render_distance"),
                                                loc.t_fmt(
                                                    "common.chunks",
                                                    &[&render_dist.to_string()],
                                                ),
                                                SettingsAction::DecRenderDistance,
                                                SettingsAction::IncRenderDistance,
                                                RenderDistanceLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // LOD Distance Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.lod_distance"),
                                                if lod_dist == 0 {
                                                    loc.t("common.disabled").to_string()
                                                } else {
                                                    loc.t_fmt(
                                                        "common.chunks",
                                                        &[&lod_dist.to_string()],
                                                    )
                                                },
                                                SettingsAction::DecLodDistance,
                                                SettingsAction::IncLodDistance,
                                                LodDistanceLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Simulation Distance Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.sim_distance"),
                                                loc.t_fmt(
                                                    "common.chunks",
                                                    &[&sim_dist.to_string()],
                                                ),
                                                SettingsAction::DecSimulationDistance,
                                                SettingsAction::IncSimulationDistance,
                                                SimulationDistanceLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Mesh Upload Budget Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.mesh_uploads"),
                                                loc.t_fmt(
                                                    "common.chunks",
                                                    &[&local_config.mesh_upload_budget.to_string()],
                                                ),
                                                SettingsAction::DecMeshUploadBudget,
                                                SettingsAction::IncMeshUploadBudget,
                                                MeshUploadBudgetLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );
                                        });

                                    // Right Column: Camera & Environment Flow
                                    // World Time & Pause Behavior
                                    columns
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: px(10.0),
                                            width: percent(100.0),
                                            ..default()
                                        })
                                        .with_children(|col_world_extra| {
                                            // Menu Pause Behavior Stepper
                                            spawn_stepper_row(
                                                col_world_extra,
                                                loc.t("menu.settings.menu_pause"),
                                                format_menu_pause(
                                                    local_config.menu_pause_mode,
                                                    &loc,
                                                ),
                                                SettingsAction::DecMenuPause,
                                                SettingsAction::IncMenuPause,
                                                MenuPauseLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Auto-Save Interval Stepper (placeholder)
                                            spawn_stepper_row(
                                                col_world_extra,
                                                loc.t("menu.settings.auto_save"),
                                                format_auto_save(
                                                    local_config.auto_save_minutes,
                                                    &loc,
                                                ),
                                                SettingsAction::DecAutoSave,
                                                SettingsAction::IncAutoSave,
                                                AutoSaveLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );
                                        });
                                });

                                // Camera Settings Container
                                card.spawn((
                                    SettingsSection(SettingsTab::Camera),
                                    Node {
                                        width: percent(100.0),
                                        display: if *settings_tab == SettingsTab::Camera {
                                            Display::Flex
                                        } else {
                                            Display::None
                                        },
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(10.0),
                                        align_items: AlignItems::Stretch,
                                        ..default()
                                    },
                                ))
                                .with_children(|col_cam| {
                                    // Field of View Stepper
                                    spawn_stepper_row(
                                        col_cam,
                                        loc.t("menu.settings.fov"),
                                        format!("{fov}°"),
                                        SettingsAction::DecFov,
                                        SettingsAction::IncFov,
                                        FovLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    // Dynamic FOV / Reduced Motion Toggle Button
                                    spawn_toggle_button(
                                        col_cam,
                                        SettingsAction::ToggleDynamicFov,
                                        format!(
                                            "{}: {}",
                                            loc.t("menu.settings.fov_effects"),
                                            if local_config.dynamic_fov_enabled {
                                                loc.t("common.normal")
                                            } else {
                                                loc.t("common.reduced")
                                            }
                                        ),
                                        DynamicFovLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    // View Bobbing Toggle Button
                                    spawn_toggle_button(
                                        col_cam,
                                        SettingsAction::ToggleViewBobbing,
                                        format!(
                                            "{}: {}",
                                            loc.t("menu.settings.view_bobbing"),
                                            if local_config.view_bobbing {
                                                loc.t("common.enabled")
                                            } else {
                                                loc.t("common.disabled")
                                            }
                                        ),
                                        ViewBobbingLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    // Screen & Portrait Effects Intensity Stepper
                                    spawn_stepper_row(
                                        col_cam,
                                        loc.t("menu.settings.screen_effects"),
                                        loc.t(local_config.screen_effects.loc_key()).to_string(),
                                        SettingsAction::DecScreenEffects,
                                        SettingsAction::IncScreenEffects,
                                        ScreenEffectsLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    // Camera Smoothing Stepper
                                    spawn_stepper_row(
                                        col_cam,
                                        loc.t("menu.settings.camera_smoothing"),
                                        format_camera_smoothing(
                                            local_config.camera_smoothing,
                                            &loc,
                                        ),
                                        SettingsAction::DecCameraSmoothing,
                                        SettingsAction::IncCameraSmoothing,
                                        CameraSmoothingLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    // Third-Person Distance Stepper
                                    spawn_stepper_row(
                                        col_cam,
                                        loc.t("menu.settings.third_person_dist"),
                                        format!("{:.1}m", local_config.third_person_distance),
                                        SettingsAction::DecThirdPersonDist,
                                        SettingsAction::IncThirdPersonDist,
                                        ThirdPersonDistLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    // Third-Person Style Toggle (Centered vs Over-the-Shoulder)
                                    spawn_toggle_button(
                                        col_cam,
                                        SettingsAction::ToggleThirdPersonShoulder,
                                        format!(
                                            "{}: {}",
                                            loc.t("menu.settings.third_person_style"),
                                            if local_config.third_person_over_shoulder {
                                                loc.t("menu.settings.third_person_shoulder")
                                            } else {
                                                loc.t("menu.settings.third_person_centered")
                                            }
                                        ),
                                        ThirdPersonShoulderLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    // Third-Person Free 360° Orbit Toggle
                                    spawn_toggle_button(
                                        col_cam,
                                        SettingsAction::ToggleThirdPersonFreeOrbit,
                                        format!(
                                            "{}: {}",
                                            loc.t("menu.settings.third_person_free_orbit"),
                                            if local_config.third_person_free_orbit {
                                                loc.t("common.enabled")
                                            } else {
                                                loc.t("common.disabled")
                                            }
                                        ),
                                        ThirdPersonFreeOrbitLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    // Depth Blur (Subtle Auto-Focus DOF) Toggle
                                    spawn_toggle_button(
                                        col_cam,
                                        SettingsAction::ToggleDepthBlur,
                                        format!(
                                            "{}: {}",
                                            loc.t("menu.settings.depth_blur"),
                                            if local_config.depth_blur {
                                                loc.t("common.enabled")
                                            } else {
                                                loc.t("common.disabled")
                                            }
                                        ),
                                        DepthBlurLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    // Camera Vignette Stepper
                                    spawn_stepper_row(
                                        col_cam,
                                        loc.t("menu.settings.vignette"),
                                        format_vignette(local_config.vignette, &loc),
                                        SettingsAction::DecVignette,
                                        SettingsAction::IncVignette,
                                        VignetteLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    // Chromatic Aberration Stepper
                                    spawn_stepper_row(
                                        col_cam,
                                        loc.t("menu.settings.chromatic_aberration"),
                                        format_chromatic_aberration(
                                            local_config.chromatic_aberration,
                                            &loc,
                                        ),
                                        SettingsAction::DecChromaticAberration,
                                        SettingsAction::IncChromaticAberration,
                                        ChromaticAberrationLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );
                                });

                                // Shaders & Visual FX Settings Container
                                card.spawn((
                                    SettingsSection(SettingsTab::Shaders),
                                    Node {
                                        width: percent(100.0),
                                        display: if *settings_tab == SettingsTab::Shaders {
                                            Display::Flex
                                        } else {
                                            Display::None
                                        },
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(16.0),
                                        align_items: AlignItems::Stretch,
                                        ..default()
                                    },
                                ))
                                .with_children(|columns| {
                                    // Left Column: Materials & Lighting
                                    columns
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: px(10.0),
                                            width: percent(100.0),
                                            ..default()
                                        })
                                        .with_children(|col_left| {
                                            // Coated Textures Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.coated_textures"),
                                                format_coated_textures(
                                                    local_config.coated_textures,
                                                    &loc,
                                                ),
                                                SettingsAction::DecCoatedTextures,
                                                SettingsAction::IncCoatedTextures,
                                                CoatedTexturesLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Hybrid PBR Materials Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.hybrid_pbr"),
                                                format_hybrid_pbr(local_config.hybrid_pbr, &loc),
                                                SettingsAction::DecHybridPbr,
                                                SettingsAction::IncHybridPbr,
                                                HybridPbrLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Painterly Mode (Experimental Kuwahara) Toggle
                                            spawn_toggle_button(
                                                col_left,
                                                SettingsAction::TogglePainterlyMode,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.painterly_mode"),
                                                    if local_config.painterly_enabled {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                PainterlyModeLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Pixelated Shadows Toggle
                                            spawn_toggle_button(
                                                col_left,
                                                SettingsAction::TogglePixelatedShadows,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.pixelated_shadows"),
                                                    if local_config.pixelated_shadows {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                PixelatedShadowsLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // HDR Bloom & Glow Stepper
                                            spawn_stepper_row(
                                                col_left,
                                                loc.t("menu.settings.hdr_bloom"),
                                                format_bloom_mode(local_config.bloom_mode, &loc),
                                                SettingsAction::DecBloomMode,
                                                SettingsAction::IncBloomMode,
                                                HdrBloomLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Water Reflections (SSR vs Sky Only) Toggle
                                            spawn_toggle_button(
                                                col_left,
                                                SettingsAction::ToggleWaterReflections,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.water_reflections"),
                                                    if local_config.water_reflections_ssr {
                                                        loc.t("menu.settings.water_refl.ssr")
                                                    } else {
                                                        loc.t("menu.settings.water_refl.sky")
                                                    }
                                                ),
                                                WaterReflectionsLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Cloud Shadows Toggle
                                            spawn_toggle_button(
                                                col_left,
                                                SettingsAction::ToggleCloudShadows,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.cloud_shadows"),
                                                    if local_config.cloud_shadows {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                CloudShadowsLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Foliage Translucency (SSS) Toggle
                                            spawn_toggle_button(
                                                col_left,
                                                SettingsAction::ToggleFoliageSss,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.foliage_sss"),
                                                    if local_config.foliage_sss {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                FoliageSssLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Aurora Borealis Toggle
                                            spawn_toggle_button(
                                                col_left,
                                                SettingsAction::ToggleAuroraBorealis,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.aurora_borealis"),
                                                    if local_config.aurora_borealis {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                AuroraBorealisLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Rain Puddles Toggle
                                            spawn_toggle_button(
                                                col_left,
                                                SettingsAction::ToggleRainPuddles,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.rain_puddles"),
                                                    if local_config.rain_puddles {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                RainPuddlesLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );
                                        });

                                    // Right Column: Dynamic Motion & Foliage
                                    columns
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: px(10.0),
                                            width: percent(100.0),
                                            ..default()
                                        })
                                        .with_children(|col_right| {
                                            // Waving Foliage & Leaves Toggle
                                            spawn_toggle_button(
                                                col_right,
                                                SettingsAction::ToggleWavingFoliage,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.waving_foliage"),
                                                    if local_config.waving_foliage {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                WavingFoliageLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Internal Leaf Culling Toggle (Optional Optimization)
                                            spawn_toggle_button(
                                                col_right,
                                                SettingsAction::ToggleLeafCulling,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.leaf_culling"),
                                                    if local_config.leaf_culling {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                LeafCullingLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Dynamic Handheld Lighting Toggle
                                            spawn_toggle_button(
                                                col_right,
                                                SettingsAction::ToggleDynamicLighting,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.dynamic_lighting"),
                                                    if local_config.dynamic_lighting {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                DynamicLightingLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Procedural Grass Toggle Button (moved from Graphics to Shaders & FX)
                                            spawn_toggle_button(
                                                col_right,
                                                SettingsAction::ToggleProceduralGrass,
                                                format!(
                                                    "{}: {}",
                                                    loc.t("menu.settings.procedural_grass"),
                                                    if local_config.grass_enabled {
                                                        loc.t("common.enabled")
                                                    } else {
                                                        loc.t("common.disabled")
                                                    }
                                                ),
                                                ProceduralGrassLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );

                                            // Grass Density Stepper (moved from Graphics to Shaders & FX)
                                            spawn_stepper_row(
                                                col_right,
                                                loc.t("menu.settings.grass_density"),
                                                format_grass_density(
                                                    local_config.grass_density,
                                                    &loc,
                                                ),
                                                SettingsAction::DecGrassDensity,
                                                SettingsAction::IncGrassDensity,
                                                GrassDensityLabel,
                                                font_handle.as_ref(),
                                                &kit,
                                            );
                                        });
                                });

                                // Audio Settings Container (full width so steppers align cleanly to right edge)
                                card.spawn((
                                    SettingsSection(SettingsTab::Audio),
                                    Node {
                                        width: percent(100.0),
                                        display: if *settings_tab == SettingsTab::Audio {
                                            Display::Flex
                                        } else {
                                            Display::None
                                        },
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Stretch,
                                        row_gap: px(10.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|col_audio| {
                                    let output_default_lbl =
                                        loc.t("menu.settings.audio_output_default");
                                    let output_display = output_devices.as_deref().map_or_else(
                                        || output_default_lbl.to_string(),
                                        |d| d.display_label(output_default_lbl),
                                    );
                                    spawn_stepper_row(
                                        col_audio,
                                        loc.t("menu.settings.audio_output"),
                                        output_display,
                                        SettingsAction::PrevAudioOutput,
                                        SettingsAction::NextAudioOutput,
                                        AudioOutputLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_stepper_row(
                                        col_audio,
                                        loc.t("menu.settings.master_vol"),
                                        crate::core::config::format_volume(
                                            audio_settings.master_volume,
                                        ),
                                        SettingsAction::DecMasterVol,
                                        SettingsAction::IncMasterVol,
                                        MasterVolLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_stepper_row(
                                        col_audio,
                                        loc.t("menu.settings.music_vol"),
                                        crate::core::config::format_volume(
                                            audio_settings.music_volume,
                                        ),
                                        SettingsAction::DecMusicVol,
                                        SettingsAction::IncMusicVol,
                                        MusicVolLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_stepper_row(
                                        col_audio,
                                        loc.t("menu.settings.weather_vol"),
                                        crate::core::config::format_volume(
                                            audio_settings.weather_volume,
                                        ),
                                        SettingsAction::DecWeatherVol,
                                        SettingsAction::IncWeatherVol,
                                        WeatherVolLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_stepper_row(
                                        col_audio,
                                        loc.t("menu.settings.sfx_vol"),
                                        crate::core::config::format_volume(
                                            audio_settings.sfx_volume,
                                        ),
                                        SettingsAction::DecSfxVol,
                                        SettingsAction::IncSfxVol,
                                        SfxVolLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_stepper_row(
                                        col_audio,
                                        loc.t("menu.settings.ambient_vol"),
                                        crate::core::config::format_volume(
                                            audio_settings.ambient_volume,
                                        ),
                                        SettingsAction::DecAmbientVol,
                                        SettingsAction::IncAmbientVol,
                                        AmbientVolLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_stepper_row(
                                        col_audio,
                                        loc.t("menu.settings.ui_vol"),
                                        crate::core::config::format_volume(local_config.ui_volume),
                                        SettingsAction::DecUiVol,
                                        SettingsAction::IncUiVol,
                                        UiVolLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );

                                    spawn_toggle_button(
                                        col_audio,
                                        SettingsAction::ToggleMuteUnfocus,
                                        format!(
                                            "{}: {}",
                                            loc.t("menu.settings.mute_on_unfocus"),
                                            if local_config.mute_on_unfocus {
                                                loc.t("common.enabled")
                                            } else {
                                                loc.t("common.disabled")
                                            }
                                        ),
                                        MuteUnfocusLabel,
                                        font_handle.as_ref(),
                                        &kit,
                                    );
                                });
                            });
                        });
                });
        });
}

pub(super) fn spawn_stepper_row<T: Component>(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    initial_val: String,
    dec_action: SettingsAction,
    inc_action: SettingsAction,
    marker: T,
    font_handle: Option<&crate::core::FontSource>,
    kit: &crate::menu::theme::DarkFantasyUiKit,
) {
    use crate::menu::theme::{
        FantasyButtonStyle, FantasyButtonText, palette, spawn_fantasy_ribbon_bg,
    };

    let mut title_font = TextFont {
        font_size: FontSize::Px(15.0),
        ..default()
    };
    let mut btn_font = TextFont {
        font_size: FontSize::Px(15.0),
        ..default()
    };
    let mut val_font = TextFont {
        font_size: FontSize::Px(15.0),
        ..default()
    };
    if let Some(font) = font_handle {
        title_font.font = font.clone();
        btn_font.font = font.clone();
        val_font.font = font.clone();
    }

    parent
        .spawn(Node {
            width: percent(100.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(6.0), px(3.0)),
            ..default()
        })
        .with_children(|row| {
            // Label on left
            row.spawn((
                Text::new(title),
                title_font,
                TextColor(palette::TEXT_PRIMARY),
                text_shadow_default(),
            ));

            // Controls on right: [-] Value [+]
            row.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(6.0),
                ..default()
            })
            .with_children(|controls| {
                // Decrement button
                controls
                    .spawn((
                        Button,
                        Hovered::default(),
                        dec_action,
                        FantasyButtonStyle {
                            idle_tex: Some(kit.button_square_idle.clone()),
                            hover_tex: kit.button_square_hover.clone(),
                            active: false,
                            idle_text: palette::TEXT_PRIMARY,
                            hover_text: palette::TEXT_SILVER_BRIGHT,
                            pressed_text: palette::TEXT_ACCENT,
                        },
                        Node {
                            position_type: PositionType::Relative,
                            width: px(36.0),
                            height: px(36.0),
                            display: Display::Flex,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ))
                    .with_children(|btn| {
                        spawn_fantasy_ribbon_bg(
                            btn,
                            kit.button_square_idle.clone(),
                            BorderRect::all(12.0),
                            Color::WHITE,
                            true,
                        );
                        btn.spawn((
                            bevy::picking::Pickable::IGNORE,
                            FantasyButtonText,
                            Text::new("-"),
                            btn_font.clone(),
                            TextColor(palette::TEXT_PRIMARY),
                            text_shadow_default(),
                            ZIndex(2),
                        ));
                    });

                // Value Text
                controls.spawn((
                    marker,
                    Text::new(initial_val),
                    val_font,
                    TextColor(palette::TEXT_SILVER_BRIGHT),
                    text_shadow_default(),
                    Node {
                        width: px(125.0),
                        display: Display::Flex,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ));

                // Increment button
                controls
                    .spawn((
                        Button,
                        Hovered::default(),
                        inc_action,
                        FantasyButtonStyle {
                            idle_tex: Some(kit.button_square_idle.clone()),
                            hover_tex: kit.button_square_hover.clone(),
                            active: false,
                            idle_text: palette::TEXT_PRIMARY,
                            hover_text: palette::TEXT_SILVER_BRIGHT,
                            pressed_text: palette::TEXT_ACCENT,
                        },
                        Node {
                            position_type: PositionType::Relative,
                            width: px(36.0),
                            height: px(36.0),
                            display: Display::Flex,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ))
                    .with_children(|btn| {
                        spawn_fantasy_ribbon_bg(
                            btn,
                            kit.button_square_idle.clone(),
                            BorderRect::all(12.0),
                            Color::WHITE,
                            true,
                        );
                        btn.spawn((
                            bevy::picking::Pickable::IGNORE,
                            FantasyButtonText,
                            Text::new("+"),
                            btn_font,
                            TextColor(palette::TEXT_PRIMARY),
                            text_shadow_default(),
                            ZIndex(2),
                        ));
                    });
            });
        });
}

pub(super) fn spawn_toggle_button<T: Component>(
    parent: &mut ChildSpawnerCommands,
    action: SettingsAction,
    label: String,
    marker: T,
    font_handle: Option<&crate::core::FontSource>,
    kit: &crate::menu::theme::DarkFantasyUiKit,
) {
    use crate::menu::theme::{
        FantasyButtonStyle, FantasyButtonText, palette, spawn_fantasy_ribbon_bg,
    };

    let mut btn_font = TextFont {
        font_size: FontSize::Px(14.5),
        ..default()
    };
    if let Some(font) = font_handle {
        btn_font.font = font.clone();
    }

    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            FantasyButtonStyle {
                idle_tex: Some(kit.button_idle.clone()),
                hover_tex: kit.hover_frame.clone(),
                active: false,
                idle_text: palette::TEXT_PRIMARY,
                hover_text: palette::TEXT_SILVER_BRIGHT,
                pressed_text: palette::TEXT_ACCENT,
            },
            Node {
                position_type: PositionType::Relative,
                width: percent(100.0),
                height: px(44.0),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|btn| {
            spawn_fantasy_ribbon_bg(
                btn,
                kit.button_idle.clone(),
                BorderRect::axes(24.0, 12.0),
                Color::WHITE,
                true,
            );
            btn.spawn((
                bevy::picking::Pickable::IGNORE,
                FantasyButtonText,
                marker,
                Text::new(label),
                btn_font,
                TextColor(palette::TEXT_PRIMARY),
                text_shadow_default(),
                ZIndex(2),
            ));
        });
}
