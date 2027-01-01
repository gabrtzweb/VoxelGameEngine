use super::*;

use bevy::{picking::hover::Hovered, prelude::*};

use crate::{
    core::{AppFont, Localization, text_shadow_default},
    environment::{EnvironmentState, weather::WeatherManager},
    gameplay::BlockIcons,
    generation::BiomeType,
    world::Voxel,
};

use super::super::{
    menu_bar::MENU_BAR_HEIGHT,
    theme::{
        DarkFantasyUiKit, UiIcon, palette, spawn_divider_h, spawn_left_docked_stone_sidebar_bg,
        spawn_ui_icon,
    },
};

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_journal_menu(
    mut commands: Commands,
    active_tab: Res<JournalTab>,
    mut journal_view: ResMut<JournalView>,
    stats_scope: Res<JournalStatsScope>,
    progress: Res<JournalProgress>,
    map_cache: Option<Res<crate::map::cache::MapCache>>,
    env_state: Option<Res<EnvironmentState>>,
    weather: Option<Res<WeatherManager>>,
    loc: Option<Res<Localization>>,
    block_icons: Option<Res<BlockIcons>>,
    asset_server: Res<AssetServer>,
    kit: Res<DarkFantasyUiKit>,
    app_font: Option<Res<AppFont>>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    selected_subrace: Option<Res<crate::player::SelectedSubrace>>,
    mob_cache: Option<Res<crate::entities::MobMaterialCache>>,
) {
    *journal_view = JournalView::Hub;
    let font_handle = app_font.as_ref().map(|f| f.source());
    let heading_handle = app_font.as_ref().map(|f| f.heading());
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

    let t = |key: &str, fallback: &str| -> String {
        loc.as_ref()
            .map_or_else(|| fallback.to_string(), |l| l.t(key).to_string())
    };

    let dimming_alpha = local_config
        .as_ref()
        .map_or(0.65, |s| s.background_dimming.alpha());
    let show_undiscovered = local_config
        .as_ref()
        .is_some_and(|s| s.show_undiscovered_compendium);

    let day_num = env_state.as_ref().map_or(1, |e| e.day_count);
    let season_str = t(season_loc_key(day_num), "Spring").to_uppercase();
    let day_lbl = t("journal.day", "Day");
    let time_of_day = env_state.as_ref().map_or(0.25, |e| e.time_of_day);
    let (hour, minute) = crate::environment::time::clock_hour_minute(time_of_day);
    let time_str = format!("{hour:02}:{minute:02}");
    let time_icon = asset_server.load(crate::environment::time::time_icon_for_hour(hour));
    let weather_type = weather
        .as_ref()
        .map_or(crate::environment::weather::WeatherType::Clear, |w| {
            w.current
        });
    let weather_debug = format!("{weather_type:?}");
    let weather_str = t(weather_loc_key(&weather_debug), &weather_debug);
    let weather_icon = asset_server.load(weather_type.icon_path());

    let search_placeholder = t("journal.search.placeholder", "Search compendium...");
    let _entry_lbl = t("journal.entry", "Entry");
    let _undiscovered_lbl = t("journal.undiscovered", "Undiscovered");
    let discovered_lbl = t("journal.discovered", "Discovered");
    let empty_catalog_lbl = t(
        "journal.empty_catalog",
        "No entries discovered yet. Collect or place items in your inventory to record them here.",
    );

    // Precompute compact discovery counters for the 6 Hub cards
    let bestiary_discovered = 1 + progress.discovered_mobs.len();
    let bestiary_total = crate::player::CharacterSubrace::ALL.len()
        + crate::entities::AnimalKind::ALL.len()
        + crate::entities::EnemySubrace::ALL.len();
    let biomes_discovered = progress.discovered_biomes.len();
    let biomes_total = BiomeType::ALL.len();

    let count_tabs = |tabs: &[JournalTab]| -> (usize, usize) {
        let mut disc = 0usize;
        let mut total = 0usize;
        for v in Voxel::ALL {
            if v == Voxel::Air || v.is_secondary_light_variant() {
                continue;
            }
            if tabs.iter().any(|&tb| voxel_matches_journal_tab(tb, v)) {
                total += 1;
                if progress.discovered_voxels.contains(&v) {
                    disc += 1;
                }
            }
        }
        (disc, total)
    };
    let (blocks_disc, blocks_total) = count_tabs(JournalHubCategory::Blocks.tabs());
    let (items_disc, items_total) = count_tabs(JournalHubCategory::Items.tabs());
    let time_played_str = format_duration(progress.world_stats.time_played_secs);

    let idle_frame = asset_server.load("textures/interfaces/journal/card_frame_idle.png");
    let compendium_entries_count = progress.discovered_biomes.len()
        + progress.discovered_voxels.len()
        + progress.discovered_mobs.len()
        + 1;

    commands
        .spawn((
            JournalMenuRoot,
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
            ZIndex(300),
        ))
        .with_children(|root| {
            // Left Fixed Stone Sidebar (non-collapsible, top-aligned so Detail nav fits below Compendium)
            root.spawn((
                Node {
                    position_type: PositionType::Relative,
                    width: px(palette::DRAWER_COL1_WIDTH),
                    min_width: px(palette::DRAWER_COL1_WIDTH),
                    flex_shrink: 0.0,
                    height: percent(100.0),
                    padding: UiRect::new(px(20.0), px(20.0), px(20.0), px(20.0)),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::FlexStart,
                    row_gap: px(4.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ZIndex(10),
            ))
            .with_children(|sidebar| {
                spawn_left_docked_stone_sidebar_bg(sidebar, &kit);

                // 1. Live World Almanac Card (dynamic time-of-day / weather background)
                sidebar
                    .spawn((
                        Node {
                            position_type: PositionType::Relative,
                            width: percent(100.0),
                            height: px(138.0),
                            border: UiRect::all(px(1.5)),
                            overflow: Overflow::clip(),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            padding: UiRect::all(px(14.0)),
                            ..default()
                        },
                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                        ZIndex(2),
                    ))
                    .with_children(|almanac| {
                        almanac.spawn((
                            JournalAlmanacBg,
                            bevy::picking::Pickable::IGNORE,
                            ImageNode {
                                image: asset_server.load(almanac_bg_path(hour, weather_type)),
                                image_mode: NodeImageMode::Stretch,
                                ..default()
                            },
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0.0),
                                top: px(0.0),
                                right: px(0.0),
                                bottom: px(0.0),
                                ..default()
                            },
                            ZIndex(0),
                        ));

                        almanac.spawn((
                            Text::new(t("journal.hub.almanac", "ALMANAC").to_uppercase()),
                            make_font(11.0),
                            TextColor(palette::TEXT_MUTED),
                            text_shadow_default(),
                            ZIndex(2),
                        ));

                        almanac
                            .spawn((
                                Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(8.0),
                                    ..default()
                                },
                                ZIndex(2),
                            ))
                            .with_children(|rows| {
                                rows.spawn(Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|r1| {
                                    r1.spawn((
                                        JournalSeasonText,
                                        Text::new(season_str),
                                        make_font(14.0),
                                        TextColor(palette::TEXT_ACCENT),
                                        text_shadow_default(),
                                    ));
                                    r1.spawn((
                                        JournalDayText,
                                        Text::new(format!("{day_lbl} {day_num}")),
                                        make_font(13.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                        text_shadow_default(),
                                    ));
                                });

                                rows.spawn(Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|r2| {
                                    r2.spawn(Node {
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: px(6.0),
                                        ..default()
                                    })
                                    .with_children(|time_row| {
                                        time_row.spawn((
                                            JournalTimeIcon,
                                            ImageNode {
                                                image: time_icon,
                                                ..default()
                                            },
                                            Node {
                                                width: px(18.0),
                                                height: px(18.0),
                                                ..default()
                                            },
                                        ));
                                        time_row.spawn((
                                            JournalTimeText,
                                            Text::new(time_str),
                                            make_font(15.0),
                                            TextColor(palette::TEXT_SILVER_BRIGHT),
                                            text_shadow_default(),
                                        ));
                                    });

                                    r2.spawn(Node {
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: px(6.0),
                                        ..default()
                                    })
                                    .with_children(|weather_row| {
                                        weather_row.spawn((
                                            JournalWeatherIcon,
                                            ImageNode {
                                                image: weather_icon,
                                                ..default()
                                            },
                                            Node {
                                                width: px(18.0),
                                                height: px(18.0),
                                                ..default()
                                            },
                                        ));
                                        weather_row.spawn((
                                            JournalWeatherText,
                                            Text::new(weather_str),
                                            make_font(13.0),
                                            TextColor(palette::TEXT_PRIMARY),
                                            text_shadow_default(),
                                        ));
                                    });
                                });
                            });
                    });

                spawn_divider_h(
                    sidebar,
                    &kit,
                    Val::Percent(100.0),
                    UiRect::vertical(px(12.0)),
                    Color::WHITE,
                );

                // 2. Clickable Statistics Banner Card (candlelit ledger & oil lamp background)
                sidebar
                    .spawn((
                        Button,
                        Hovered::default(),
                        JournalStatsSidebarBtn,
                        Node {
                            position_type: PositionType::Relative,
                            width: percent(100.0),
                            height: px(126.0),
                            border: UiRect::all(px(1.5)),
                            overflow: Overflow::clip(),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            padding: UiRect::all(px(14.0)),
                            ..default()
                        },
                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                        ZIndex(2),
                    ))
                    .with_children(|stats| {
                        stats.spawn((
                            bevy::picking::Pickable::IGNORE,
                            ImageNode {
                                image: asset_server
                                    .load("textures/interfaces/journal/sidebar_stats_bg.png"),
                                image_mode: NodeImageMode::Stretch,
                                ..default()
                            },
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0.0),
                                top: px(0.0),
                                right: px(0.0),
                                bottom: px(0.0),
                                ..default()
                            },
                            ZIndex(0),
                        ));

                        stats
                            .spawn((
                                bevy::picking::Pickable::IGNORE,
                                Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                ZIndex(2),
                            ))
                            .with_children(|top| {
                                top.spawn((
                                    Text::new(t("journal.hub.statistics", "STATISTICS").to_uppercase()),
                                    make_heading_font(18.0),
                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                    text_shadow_default(),
                                ));
                                spawn_ui_icon(
                                    top,
                                    &asset_server,
                                    UiIcon::ChevronRight,
                                    16.0,
                                    palette::TEXT_ACCENT,
                                );
                            });

                        stats
                            .spawn((
                                bevy::picking::Pickable::IGNORE,
                                Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(4.0),
                                    ..default()
                                },
                                ZIndex(2),
                            ))
                            .with_children(|metrics| {
                                metrics.spawn((
                                    Text::new(format!(
                                        "{}: {}",
                                        t("journal.stats.time_played", "Time Played"),
                                        time_played_str
                                    )),
                                    make_font(12.5),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));
                                metrics.spawn((
                                    Text::new(format!(
                                        "{}: {}",
                                        t("journal.stats.compendium_entries", "Compendium Entries"),
                                        compendium_entries_count
                                    )),
                                    make_font(12.0),
                                    TextColor(palette::TEXT_MUTED),
                                    text_shadow_default(),
                                ));
                            });
                    });

                // 3. Compact Compendium Progress Summary (dark sepia-inked frame for high contrast on parchment)
                sidebar
                    .spawn((
                        Node {
                            width: percent(100.0),
                            margin: UiRect::top(px(14.0)),
                            padding: UiRect::all(px(14.0)),
                            border: UiRect::all(px(1.5)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(10.0),
                            ..default()
                        },
                        BackgroundColor(palette::STONE_CARD_BG),
                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                        ZIndex(2),
                    ))
                    .with_children(|sum| {
                        sum.spawn((
                            Text::new(t("journal.compendium", "COMPENDIUM").to_uppercase()),
                            make_font(11.0),
                            TextColor(palette::TEXT_MUTED),
                        ));
                        let summary_rows = [
                            (
                                t("journal.hub.bestiary", "Bestiary"),
                                bestiary_discovered,
                                bestiary_total,
                            ),
                            (
                                t("journal.hub.locations", "Locations"),
                                biomes_discovered,
                                biomes_total,
                            ),
                            (t("journal.hub.blocks", "Blocks"), blocks_disc, blocks_total),
                            (t("journal.hub.items", "Items"), items_disc, items_total),
                        ];
                        for (lbl, disc, tot) in summary_rows {
                            let frac = (disc as f32 / tot.max(1) as f32).clamp(0.0, 1.0) * 100.0;
                            sum.spawn(Node {
                                width: percent(100.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(4.0),
                                ..default()
                            })
                            .with_children(|r| {
                                r.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                })
                                .with_children(|top| {
                                    top.spawn((
                                        Text::new(lbl),
                                        make_font(12.5),
                                        TextColor(palette::TEXT_PRIMARY),
                                    ));
                                    top.spawn((
                                        Text::new(format!("{disc} / {tot}")),
                                        make_font(12.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });
                                r.spawn((
                                    Node {
                                        width: percent(100.0),
                                        height: px(4.0),
                                        border: UiRect::all(px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_EMPTY_BG),
                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ))
                                .with_children(|bar| {
                                    bar.spawn((
                                        Node {
                                            width: percent(frac),
                                            height: percent(100.0),
                                            ..default()
                                        },
                                        BackgroundColor(palette::CRIMSON_BORDER),
                                    ));
                                });
                            });
                        }
                    });

                // 4. Detail Navigation Card (visible only in Detail view, directly beneath Compendium)
                sidebar
                    .spawn((
                        JournalDetailSubHeader,
                        Node {
                            width: percent(100.0),
                            margin: UiRect::top(px(14.0)),
                            display: Display::None,
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                        ZIndex(2),
                    ))
                    .with_children(|subhdr| {
                        spawn_divider_h(
                            subhdr,
                            &kit,
                            Val::Percent(100.0),
                            UiRect::bottom(px(12.0)),
                            Color::WHITE,
                        );

                        subhdr
                            .spawn((
                                Node {
                                    width: percent(100.0),
                                    padding: UiRect::all(px(12.0)),
                                    border: UiRect::all(px(1.5)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(10.0),
                                    ..default()
                                },
                                BackgroundColor(palette::STONE_CARD_BG),
                                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                            ))
                            .with_children(|card| {
                                card.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: px(8.0),
                                    ..default()
                                })
                                .with_children(|title_row| {
                                    title_row
                                        .spawn((
                                            Button,
                                            Hovered::default(),
                                            JournalBackButton,
                                            Node {
                                                width: px(28.0),
                                                height: px(28.0),
                                                flex_shrink: 0.0,
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::NONE),
                                        ))
                                        .with_children(|btn| {
                                            spawn_ui_icon(
                                                btn,
                                                &asset_server,
                                                UiIcon::ArrowLeft,
                                                16.0,
                                                palette::TEXT_ACCENT,
                                            );
                                        });

                                    title_row.spawn((
                                        JournalDetailTitle,
                                        Text::new(""),
                                        make_heading_font(19.0),
                                        TextColor(palette::TEXT_SILVER_BRIGHT),
                                        text_shadow_default(),
                                    ));
                                });

                                card.spawn((
                                    Node {
                                        width: percent(100.0),
                                        height: px(1.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                    BackgroundColor(palette::PANEL_BORDER_SUBTLE),
                                ));

                                for cat in [
                                    JournalHubCategory::Bestiary,
                                    JournalHubCategory::Locations,
                                    JournalHubCategory::Blocks,
                                    JournalHubCategory::Items,
                                ] {
                                    card.spawn((
                                        JournalSubTabRow(cat),
                                        Node {
                                            width: percent(100.0),
                                            display: Display::None,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: px(4.0),
                                            ..default()
                                        },
                                    ))
                                    .with_children(|tabs| {
                                        for &tab in cat.tabs() {
                                            let is_active = tab == *active_tab;
                                            let lbl = t(tab.loc_key(), tab.fallback_label());
                                            tabs.spawn((
                                                Button,
                                                Hovered::default(),
                                                JournalNavButton(tab),
                                                Node {
                                                    position_type: PositionType::Relative,
                                                    width: percent(100.0),
                                                    height: px(30.0),
                                                    padding: UiRect::new(
                                                        px(12.0),
                                                        px(8.0),
                                                        px(0.0),
                                                        px(0.0),
                                                    ),
                                                    display: Display::Flex,
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(Color::NONE),
                                            ))
                                            .with_children(|tb| {
                                                tb.spawn((
                                                    JournalSubTabUnderline,
                                                    bevy::picking::Pickable::IGNORE,
                                                    Node {
                                                        position_type: PositionType::Absolute,
                                                        left: px(0.0),
                                                        top: px(4.0),
                                                        bottom: px(4.0),
                                                        width: px(2.5),
                                                        ..default()
                                                    },
                                                    BackgroundColor(palette::CRIMSON_BORDER),
                                                    if is_active {
                                                        Visibility::Visible
                                                    } else {
                                                        Visibility::Hidden
                                                    },
                                                ));
                                                tb.spawn((
                                                    JournalSubTabLabel,
                                                    bevy::picking::Pickable::IGNORE,
                                                    Text::new(lbl.to_uppercase()),
                                                    make_font(12.5),
                                                    TextColor(if is_active {
                                                        palette::TEXT_ACCENT
                                                    } else {
                                                        palette::TEXT_MUTED
                                                    }),
                                                    text_shadow_default(),
                                                ));
                                            });
                                        }
                                    });
                                }
                            });
                    });
            });

            // Right Main Stage: switches cleanly between 4-Card Voxel Hub and Detail View
            root.spawn((
                Node {
                    flex_grow: 1.0,
                    height: percent(100.0),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ZIndex(1),
            ))
            .with_children(|stage| {
                // 1. Centered 4-Card Valor Mortis Voxel Hub
                stage
                    .spawn((
                        JournalHubContainer,
                        Node {
                            width: percent(100.0),
                            height: percent(100.0),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            padding: UiRect::new(px(48.0), px(36.0), px(12.0), px(12.0)),
                            row_gap: px(20.0),
                            ..default()
                        },
                        ZIndex(10),
                    ))
                    .with_children(|hub| {
                        hub.spawn(Node {
                            width: percent(100.0),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: px(26.0),
                            ..default()
                        })
                        .with_children(|row| {
                            let spawn_clickable_card =
                                |parent: &mut ChildSpawnerCommands,
                                 cat: JournalHubCategory,
                                 bg_path: &'static str,
                                 sub_text: String| {
                                    let (title_key, fallback) = cat.title_key();
                                    let title_str = t(title_key, fallback).to_uppercase();
                                    let bg_handle = asset_server.load(bg_path);
                                    parent
                                        .spawn((
                                            Button,
                                            Hovered::default(),
                                            JournalHubCard(cat),
                                            Node {
                                                position_type: PositionType::Relative,
                                                width: px(268.0),
                                                max_height: px(490.0),
                                                flex_shrink: 1.0,
                                                aspect_ratio: Some(280.0 / 512.0),
                                                display: Display::Flex,
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::NONE),
                                        ))
                                        .with_children(|card| {
                                            card.spawn((
                                                JournalHubCardBg,
                                                bevy::picking::Pickable::IGNORE,
                                                ImageNode {
                                                    image: bg_handle,
                                                    image_mode: NodeImageMode::Stretch,
                                                    color: Color::srgba(0.84, 0.84, 0.88, 1.0),
                                                    ..default()
                                                },
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(0.0),
                                                    top: px(0.0),
                                                    right: px(0.0),
                                                    bottom: px(0.0),
                                                    ..default()
                                                },
                                                ZIndex(0),
                                            ));
                                            card.spawn((
                                                JournalHubCardFrame,
                                                bevy::picking::Pickable::IGNORE,
                                                ImageNode {
                                                    image: idle_frame.clone(),
                                                    image_mode: NodeImageMode::Stretch,
                                                    ..default()
                                                },
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(0.0),
                                                    top: px(0.0),
                                                    right: px(0.0),
                                                    bottom: px(0.0),
                                                    ..default()
                                                },
                                                ZIndex(1),
                                            ));
                                            card.spawn((
                                                JournalHubCardTitle,
                                                bevy::picking::Pickable::IGNORE,
                                                Text::new(title_str),
                                                TextLayout::justify(Justify::Center),
                                                make_heading_font(24.0),
                                                TextColor(palette::TEXT_PRIMARY),
                                                text_shadow_default(),
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(16.0),
                                                    right: px(16.0),
                                                    bottom: px(84.0),
                                                    ..default()
                                                },
                                                ZIndex(2),
                                            ));
                                            card.spawn((
                                                bevy::picking::Pickable::IGNORE,
                                                Text::new(sub_text),
                                                TextLayout::justify(Justify::Center),
                                                make_font(12.5),
                                                TextColor(palette::TEXT_MUTED),
                                                text_shadow_default(),
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(16.0),
                                                    right: px(16.0),
                                                    bottom: px(40.0),
                                                    ..default()
                                                },
                                                ZIndex(2),
                                            ));
                                        });
                                };

                            spawn_clickable_card(
                                row,
                                JournalHubCategory::Bestiary,
                                "textures/interfaces/journal/card_bg_bestiary.png",
                                format!("{bestiary_discovered} / {bestiary_total}"),
                            );
                            spawn_clickable_card(
                                row,
                                JournalHubCategory::Locations,
                                "textures/interfaces/journal/card_bg_locations.png",
                                format!("{biomes_discovered} / {biomes_total}"),
                            );
                            spawn_clickable_card(
                                row,
                                JournalHubCategory::Blocks,
                                "textures/interfaces/journal/card_bg_blocks.png",
                                format!("{blocks_disc} / {blocks_total}"),
                            );
                            spawn_clickable_card(
                                row,
                                JournalHubCategory::Items,
                                "textures/interfaces/journal/card_bg_items.png",
                                format!("{items_disc} / {items_total}"),
                            );
                        });
                    });

                // 2. Detail Container inside Right Stage (Top Sub-Header + Scrollable Content)
                stage
                    .spawn((
                        JournalDetailContainer,
                        Node {
                            width: percent(100.0),
                            height: percent(100.0),
                            display: Display::None,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Stretch,
                            ..default()
                        },
                        ZIndex(10),
                    ))
                    .with_children(|detail| {
                        // Full-width scrollable body row (sub-header now spans edge-to-edge at top of root)
                        detail
                            .spawn((
                                Node {
                                    flex_grow: 1.0,
                                    min_height: px(0.0),
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Stretch,
                                    ..default()
                                },
                                ZIndex(1),
                            ))
                            .with_children(|right_wrap| {
                                // Scrollable Journal Content Area
                                right_wrap
                                    .spawn((
                                        JournalScrollArea,
                                        ScrollPosition::default(),
                                        Node {
                                            flex_grow: 1.0,
                                            height: percent(100.0),
                                            padding: UiRect::new(px(48.0), px(24.0), px(28.0), px(32.0)),
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Column,
                                            overflow: Overflow::scroll_y(),
                                            ..default()
                                        },
                                    ))
                                    .with_children(|main| {
                        // 1. Locations (Biomes, Regions, Structures)
                        main.spawn((
                            JournalSection(JournalHubCategory::Locations),
                            Node {
                                width: percent(100.0),
                                display: if active_tab.hub_category()
                                    == JournalHubCategory::Locations
                                {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                flex_direction: FlexDirection::Column,
                                row_gap: px(20.0),
                                padding: UiRect::bottom(px(32.0)),
                                ..default()
                            },
                        ))
                        .with_children(|sec| {
                            sec.spawn(Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(4.0),
                                ..default()
                            })
                            .with_children(|hdr| {
                                hdr.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|top| {
                                    top.spawn((
                                        Text::new(
                                            t("journal.hub.locations", "LOCATIONS").to_uppercase(),
                                        ),
                                        make_font(18.0),
                                        TextColor(palette::TEXT_ACCENT),
                                        text_shadow_default(),
                                    ));
                                    top.spawn((
                                        Text::new(format!(
                                            "{discovered_lbl}: {} / {}",
                                            progress.discovered_biomes.len(),
                                            BiomeType::ALL.len()
                                        )),
                                        make_font(13.0),
                                        TextColor(palette::TEXT_ACCENT),
                                    ));
                                });
                                hdr.spawn((
                                    Text::new(t(
                                        "journal.biomes.subtitle",
                                        "Biomes, regions, and notable structures across the world.",
                                    )),
                                    make_font(13.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });

                            spawn_journal_search_bar(
                                sec,
                                &asset_server,
                                JournalHubCategory::Locations,
                                &search_placeholder,
                                &make_font,
                            );

                            let mut any_biome = false;
                            for cat_key in BIOME_CATEGORY_ORDER {
                                let cat_biomes: Vec<BiomeType> = BiomeType::ALL
                                    .iter()
                                    .copied()
                                    .filter(|b| {
                                        b.category_key() == cat_key
                                            && (show_undiscovered
                                                || progress.discovered_biomes.contains(b))
                                    })
                                    .collect();
                                if cat_biomes.is_empty() {
                                    continue;
                                }
                                any_biome = true;
                                let cat_total = BiomeType::ALL
                                    .iter()
                                    .filter(|b| b.category_key() == cat_key)
                                    .count();
                                let cat_discovered = BiomeType::ALL
                                    .iter()
                                    .filter(|b| {
                                        b.category_key() == cat_key
                                            && progress.discovered_biomes.contains(b)
                                    })
                                    .count();
                                let cat_title = t(cat_key, cat_key);
                                let mut cat_entity = Entity::PLACEHOLDER;
                                sec.spawn((
                                    JournalCategoryContainer {
                                        hub: JournalHubCategory::Locations,
                                        subtab: JournalTab::LocationsBiomes,
                                    },
                                    Node {
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(10.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|group| {
                                    cat_entity = group.target_entity();
                                    group
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: px(8.0),
                                            ..default()
                                        })
                                        .with_children(|chdr| {
                                            chdr.spawn((
                                                Text::new(cat_title.to_uppercase()),
                                                make_font(12.0),
                                                TextColor(palette::TEXT_MUTED),
                                            ));
                                            chdr.spawn((
                                                Text::new(format!(
                                                    "({cat_discovered} / {cat_total})"
                                                )),
                                                make_font(11.5),
                                                TextColor(Color::srgba(0.62, 0.66, 0.74, 0.55)),
                                            ));
                                        });

                                    group
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Row,
                                            flex_wrap: FlexWrap::Wrap,
                                            column_gap: px(12.0),
                                            row_gap: px(12.0),
                                            ..default()
                                        })
                                        .with_children(|grid| {
                                            for biome in cat_biomes {
                                                let is_discovered =
                                                    progress.discovered_biomes.contains(&biome);
                                                let biome_name =
                                                    t(biome.translation_key(), biome.name());
                                                let norm_name =
                                                    normalize_journal_search(&biome_name);
                                                let icon_handle =
                                                    asset_server.load(biome.icon_asset_path());
                                                let card_bg = if is_discovered {
                                                    palette::PANEL_INNER_BG
                                                } else {
                                                    Color::srgba(0.08, 0.09, 0.12, 0.52)
                                                };
                                                let card_border = if is_discovered {
                                                    palette::PANEL_BORDER_SUBTLE
                                                } else {
                                                    Color::srgba(0.32, 0.35, 0.42, 0.32)
                                                };
                                                let icon_tint = if is_discovered {
                                                    Color::WHITE
                                                } else {
                                                    Color::srgba(0.65, 0.68, 0.75, 0.50)
                                                };
                                                let text_col = if is_discovered {
                                                    palette::TEXT_PRIMARY
                                                } else {
                                                    Color::srgba(0.62, 0.66, 0.74, 0.58)
                                                };

                                                let tip_text =
                                                    tooltips::format_journal_biome_tooltip(
                                                        biome,
                                                        is_discovered,
                                                        loc.as_deref(),
                                                    );

                                                grid.spawn((
                                                    Hovered::default(),
                                                    JournalSearchableCard {
                                                        hub: JournalHubCategory::Locations,
                                                        subtab: JournalTab::LocationsBiomes,
                                                        norm_name,
                                                        cat_entity,
                                                    },
                                                    JournalCardTooltip {
                                                        text: tip_text,
                                                        base_border: card_border,
                                                    },
                                                    Node {
                                                        width: px(235.0),
                                                        padding: UiRect::axes(px(12.0), px(10.0)),
                                                        border: UiRect::all(px(1.5)),
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: px(12.0),
                                                        ..default()
                                                    },
                                                    BackgroundColor(card_bg),
                                                    BorderColor::all(card_border),
                                                ))
                                                .with_children(|card| {
                                                    card.spawn((
                                                        bevy::picking::Pickable::IGNORE,
                                                        ImageNode {
                                                            image: icon_handle,
                                                            color: icon_tint,
                                                            image_mode: NodeImageMode::Stretch,
                                                            ..default()
                                                        },
                                                        Node {
                                                            width: px(36.0),
                                                            height: px(36.0),
                                                            flex_shrink: 0.0,
                                                            ..default()
                                                        },
                                                    ));

                                                    card.spawn((
                                                        bevy::picking::Pickable::IGNORE,
                                                        Text::new(biome_name),
                                                        make_font(13.0),
                                                        TextColor(text_col),
                                                        text_shadow_default(),
                                                    ));
                                                });
                                            }
                                        });
                                });
                            }

                            if !any_biome {
                                sec.spawn((
                                    JournalCategoryContainer {
                                        hub: JournalHubCategory::Locations,
                                        subtab: JournalTab::LocationsBiomes,
                                    },
                                    Node {
                                        width: percent(100.0),
                                        padding: UiRect::all(px(24.0)),
                                        border: UiRect::all(px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::PANEL_INNER_BG),
                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ))
                                .with_children(|empty| {
                                    empty.spawn((
                                        Text::new(empty_catalog_lbl.clone()),
                                        make_font(13.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });
                            }

                            // Regions placeholder group
                            sec.spawn((
                                JournalCategoryContainer {
                                    hub: JournalHubCategory::Locations,
                                    subtab: JournalTab::LocationsRegions,
                                },
                                Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(8.0),
                                    ..default()
                                },
                            ))
                            .with_children(|grp| {
                                grp.spawn((
                                    Text::new(
                                        t("journal.subtab.regions", "Regions").to_uppercase(),
                                    ),
                                    make_font(12.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                                grp.spawn((
                                    Node {
                                        width: percent(100.0),
                                        padding: UiRect::axes(px(16.0), px(14.0)),
                                        border: UiRect::all(px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.45)),
                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ))
                                .with_children(|box_node| {
                                    box_node.spawn((
                                        Text::new(t(
                                            "journal.locations.regions_empty",
                                            "Major named regions discovered during your adventure will be recorded here.",
                                        )),
                                        make_font(12.5),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });
                            });

                            // Structures placeholder group
                            sec.spawn((
                                JournalCategoryContainer {
                                    hub: JournalHubCategory::Locations,
                                    subtab: JournalTab::LocationsStructures,
                                },
                                Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(8.0),
                                    ..default()
                                },
                            ))
                            .with_children(|grp| {
                                grp.spawn((
                                    Text::new(
                                        t("journal.subtab.structures", "Structures").to_uppercase(),
                                    ),
                                    make_font(12.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                                grp.spawn((
                                    Node {
                                        width: percent(100.0),
                                        padding: UiRect::axes(px(16.0), px(14.0)),
                                        border: UiRect::all(px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.45)),
                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ))
                                .with_children(|box_node| {
                                    box_node.spawn((
                                        Text::new(t(
                                            "journal.locations.structures_empty",
                                            "Notable ruins, camps, towers, and landmarks found in the world will be recorded here.",
                                        )),
                                        make_font(12.5),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });
                            });
                        });

                        // 2. Bestiary & Races (Peoples, Wildlife, Hostile Creatures)
                        let active_subrace = selected_subrace
                            .as_deref()
                            .map_or(crate::player::CharacterSubrace::default(), |s| s.0);
                        let native_peoples_lbl = t(
                            "journal.bestiary.cat.native_peoples",
                            "Native Peoples",
                        );
                        let visible_races: Vec<crate::player::CharacterSubrace> =
                            crate::player::CharacterSubrace::ALL
                                .into_iter()
                                .filter(|&s| s == active_subrace || show_undiscovered)
                                .collect();
                        main.spawn((
                            JournalSection(JournalHubCategory::Bestiary),
                            Node {
                                width: percent(100.0),
                                display: if active_tab.hub_category()
                                    == JournalHubCategory::Bestiary
                                {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                flex_direction: FlexDirection::Column,
                                row_gap: px(20.0),
                                padding: UiRect::bottom(px(32.0)),
                                ..default()
                            },
                        ))
                        .with_children(|sec| {
                            sec.spawn(Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(4.0),
                                ..default()
                            })
                            .with_children(|hdr| {
                                hdr.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|top| {
                                    top.spawn((
                                        Text::new(
                                            t("journal.hub.bestiary", "BESTIARY").to_uppercase(),
                                        ),
                                        make_font(18.0),
                                        TextColor(palette::TEXT_ACCENT),
                                        text_shadow_default(),
                                    ));
                                    let bestiary_discovered = 1 + progress.discovered_mobs.len();
                                    let bestiary_total = crate::player::CharacterSubrace::ALL.len()
                                        + crate::entities::AnimalKind::ALL.len()
                                        + crate::entities::EnemySubrace::ALL.len();
                                    top.spawn((
                                        Text::new(format!(
                                            "{discovered_lbl}: {bestiary_discovered} / {bestiary_total}"
                                        )),
                                        make_font(13.0),
                                        TextColor(palette::TEXT_ACCENT),
                                    ));
                                });
                                hdr.spawn((
                                    Text::new(t(
                                        "journal.bestiary.subtitle",
                                        "Playable peoples and creatures encountered across the world are recorded here.",
                                    )),
                                    make_font(13.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });

                            // Search bar inside Bestiary & Races
                            spawn_journal_search_bar(
                                sec,
                                &asset_server,
                                JournalHubCategory::Bestiary,
                                &search_placeholder,
                                &make_font,
                            );

                            // Future Story Characters placeholder group (Peoples subtab)
                            sec.spawn((
                                JournalCategoryContainer {
                                    hub: JournalHubCategory::Bestiary,
                                    subtab: JournalTab::BestiaryPeoples,
                                },
                                Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(8.0),
                                    ..default()
                                },
                            ))
                            .with_children(|grp| {
                                grp.spawn((
                                    Text::new(
                                        t("journal.bestiary.cat.characters", "Story Characters")
                                            .to_uppercase(),
                                    ),
                                    make_font(12.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                                grp.spawn((
                                    Node {
                                        width: percent(100.0),
                                        padding: UiRect::axes(px(16.0), px(14.0)),
                                        border: UiRect::all(px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.45)),
                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ))
                                .with_children(|box_node| {
                                    box_node.spawn((
                                        Text::new(t(
                                            "journal.bestiary.characters_empty",
                                            "Notable characters met during your journey will be recorded here.",
                                        )),
                                        make_font(12.5),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });
                            });

                            // Category: Native Peoples
                            let mut bestiary_cat_entity = Entity::PLACEHOLDER;
                            sec.spawn((
                                JournalCategoryContainer {
                                    hub: JournalHubCategory::Bestiary,
                                    subtab: JournalTab::BestiaryPeoples,
                                },
                                Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(10.0),
                                    ..default()
                                },
                            ))
                            .with_children(|cat_box| {
                                bestiary_cat_entity = cat_box.target_entity();
                                cat_box
                                    .spawn(Node {
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: px(8.0),
                                        ..default()
                                    })
                                    .with_children(|chdr| {
                                        chdr.spawn((
                                            Text::new(native_peoples_lbl.to_uppercase()),
                                            make_font(12.0),
                                            TextColor(palette::TEXT_MUTED),
                                        ));
                                        chdr.spawn((
                                            Text::new(format!(
                                                "(1 / {})",
                                                crate::player::CharacterSubrace::ALL.len()
                                            )),
                                            make_font(11.5),
                                            TextColor(Color::srgba(0.62, 0.66, 0.74, 0.55)),
                                        ));
                                    });

                                cat_box
                                    .spawn(Node {
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        flex_wrap: FlexWrap::Wrap,
                                        align_items: AlignItems::FlexStart,
                                        column_gap: px(12.0),
                                        row_gap: px(12.0),
                                        ..default()
                                    })
                                    .with_children(|grid| {
                                        for subrace in visible_races {
                                            let is_discovered = subrace == active_subrace;
                                            let name_str =
                                                subrace.display_name(loc.as_deref()).to_string();
                                            let norm_name = normalize_journal_search(&name_str);
                                            let icon_handle: Handle<Image> =
                                                asset_server.load(subrace.icon_asset_path());
                                            let tip_text =
                                                tooltips::format_journal_subrace_tooltip(
                                                    subrace,
                                                    is_discovered,
                                                    loc.as_deref(),
                                                );

                                            let card_bg = if is_discovered {
                                                palette::PANEL_INNER_BG
                                            } else {
                                                Color::srgba(0.08, 0.09, 0.12, 0.52)
                                            };
                                            let card_border = if is_discovered {
                                                palette::PANEL_BORDER_SUBTLE
                                            } else {
                                                Color::srgba(0.32, 0.35, 0.42, 0.32)
                                            };
                                            let icon_tint = if is_discovered {
                                                Color::WHITE
                                            } else {
                                                Color::srgba(0.65, 0.68, 0.75, 0.50)
                                            };
                                            let text_col = if is_discovered {
                                                palette::TEXT_PRIMARY
                                            } else {
                                                Color::srgba(0.62, 0.66, 0.74, 0.58)
                                            };

                                            grid.spawn((
                                                Hovered::default(),
                                                JournalSearchableCard {
                                                    hub: JournalHubCategory::Bestiary,
                                                    subtab: JournalTab::BestiaryPeoples,
                                                    norm_name,
                                                    cat_entity: bestiary_cat_entity,
                                                },
                                                JournalCardTooltip {
                                                    text: tip_text,
                                                    base_border: card_border,
                                                },
                                                Node {
                                                    width: px(235.0),
                                                    padding: UiRect::axes(px(12.0), px(10.0)),
                                                    border: UiRect::all(px(1.5)),
                                                    display: Display::Flex,
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: px(12.0),
                                                    ..default()
                                                },
                                                BackgroundColor(card_bg),
                                                BorderColor::all(card_border),
                                            ))
                                            .with_children(|card| {
                                                card.spawn((
                                                    bevy::picking::Pickable::IGNORE,
                                                    ImageNode {
                                                        image: icon_handle,
                                                        color: icon_tint,
                                                        image_mode: NodeImageMode::Stretch,
                                                        ..default()
                                                    },
                                                    Node {
                                                        width: px(36.0),
                                                        height: px(36.0),
                                                        flex_shrink: 0.0,
                                                        ..default()
                                                    },
                                                ));
                                                card.spawn((
                                                    bevy::picking::Pickable::IGNORE,
                                                    Text::new(name_str),
                                                    make_font(13.0),
                                                    TextColor(text_col),
                                                    text_shadow_default(),
                                                ));
                                            });
                                        }
                                    });
                            });

                            // Wildlife & Hostile Creatures Bestiary groups
                            let mob_groups: [(&str, JournalTab, Vec<crate::entities::MobKind>); 2] = [
                                (
                                    loc.as_deref().map_or("WILDLIFE & ANIMALS", |l| {
                                        l.t("journal.bestiary.wildlife")
                                    }),
                                    JournalTab::BestiaryWildlife,
                                    crate::entities::AnimalKind::ALL
                                        .iter()
                                        .copied()
                                        .map(crate::entities::MobKind::Animal)
                                        .collect(),
                                ),
                                (
                                    loc.as_deref().map_or("HOSTILE CREATURES", |l| {
                                        l.t("journal.bestiary.hostile")
                                    }),
                                    JournalTab::BestiaryCreatures,
                                    crate::entities::EnemySubrace::ALL
                                        .iter()
                                        .copied()
                                        .map(crate::entities::MobKind::Enemy)
                                        .collect(),
                                ),
                            ];

                            for (group_title, group_subtab, kinds) in mob_groups {
                                let discovered_in_group = kinds
                                    .iter()
                                    .filter(|k| progress.discovered_mobs.contains(k.id()))
                                    .count();
                                let visible_kinds: Vec<crate::entities::MobKind> = if show_undiscovered
                                {
                                    kinds.clone()
                                } else {
                                    kinds
                                        .iter()
                                        .copied()
                                        .filter(|k| progress.discovered_mobs.contains(k.id()))
                                        .collect()
                                };
                                if visible_kinds.is_empty() {
                                    continue;
                                }

                                let mut mob_cat_entity = Entity::PLACEHOLDER;
                                sec.spawn((
                                    JournalCategoryContainer {
                                        hub: JournalHubCategory::Bestiary,
                                        subtab: group_subtab,
                                    },
                                    Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(10.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|cat_box| {
                                    mob_cat_entity = cat_box.target_entity();
                                    cat_box
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: px(8.0),
                                            ..default()
                                        })
                                        .with_children(|chdr| {
                                            chdr.spawn((
                                                Text::new(group_title),
                                                make_font(12.0),
                                                TextColor(palette::TEXT_MUTED),
                                            ));
                                            chdr.spawn((
                                                Text::new(format!(
                                                    "({discovered_in_group} / {})",
                                                    kinds.len()
                                                )),
                                                make_font(11.5),
                                                TextColor(Color::srgba(0.62, 0.66, 0.74, 0.55)),
                                            ));
                                        });

                                    cat_box
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Row,
                                            flex_wrap: FlexWrap::Wrap,
                                            align_items: AlignItems::FlexStart,
                                            column_gap: px(12.0),
                                            row_gap: px(12.0),
                                            ..default()
                                        })
                                        .with_children(|grid| {
                                            for kind in visible_kinds {
                                                let is_disc =
                                                    progress.discovered_mobs.contains(kind.id());
                                                let m_name =
                                                    kind.display_name(loc.as_deref()).to_string();
                                                let norm_name = normalize_journal_search(&m_name);
                                                let tip_text =
                                                    tooltips::format_journal_mob_tooltip(
                                                        kind,
                                                        is_disc,
                                                        loc.as_deref(),
                                                    );

                                                let card_bg = if is_disc {
                                                    palette::PANEL_INNER_BG
                                                } else {
                                                    Color::srgba(0.08, 0.09, 0.12, 0.52)
                                                };
                                                let card_border = if is_disc {
                                                    palette::PANEL_BORDER_SUBTLE
                                                } else {
                                                    Color::srgba(0.32, 0.35, 0.42, 0.32)
                                                };
                                                let text_col = if is_disc {
                                                    palette::TEXT_PRIMARY
                                                } else {
                                                    Color::srgba(0.62, 0.66, 0.74, 0.58)
                                                };
                                                let icon_handle: Handle<Image> = mob_cache
                                                    .as_ref()
                                                    .and_then(|c| c.get_portrait(kind, 0, false))
                                                    .unwrap_or_default();
                                                let icon_tint = if is_disc {
                                                    Color::WHITE
                                                } else {
                                                    Color::srgba(0.32, 0.34, 0.40, 0.65)
                                                };

                                                grid.spawn((
                                                    Hovered::default(),
                                                    JournalSearchableCard {
                                                        hub: JournalHubCategory::Bestiary,
                                                        subtab: group_subtab,
                                                        norm_name,
                                                        cat_entity: mob_cat_entity,
                                                    },
                                                    JournalCardTooltip {
                                                        text: tip_text,
                                                        base_border: card_border,
                                                    },
                                                    Node {
                                                        width: px(235.0),
                                                        padding: UiRect::axes(px(12.0), px(10.0)),
                                                        border: UiRect::all(px(1.5)),
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: px(10.0),
                                                        ..default()
                                                    },
                                                    BackgroundColor(card_bg),
                                                    BorderColor::all(card_border),
                                                ))
                                                .with_children(|card| {
                                                    card.spawn((
                                                        bevy::picking::Pickable::IGNORE,
                                                        ImageNode {
                                                            image: icon_handle,
                                                            color: icon_tint,
                                                            image_mode: NodeImageMode::Stretch,
                                                            ..default()
                                                        },
                                                        Node {
                                                            width: px(36.0),
                                                            height: px(36.0),
                                                            flex_shrink: 0.0,
                                                            ..default()
                                                        },
                                                    ));
                                                    card.spawn((
                                                        bevy::picking::Pickable::IGNORE,
                                                        Text::new(m_name),
                                                        make_font(13.0),
                                                        TextColor(text_col),
                                                        text_shadow_default(),
                                                    ));
                                                });
                                            }
                                        });
                                });
                            }
                        });

                        // 3. Live Discovered Catalogs: Blocks & Items (one section each, filtered by sub-tabs)
                        let catalog_hubs = [
                            (
                                JournalHubCategory::Blocks,
                                "journal.hub.blocks",
                                "BLOCKS",
                                "journal.blocks.subtitle",
                                "Rocks, soils, nature, flora, and decorative blocks discovered so far.",
                            ),
                            (
                                JournalHubCategory::Items,
                                "journal.hub.items",
                                "ITEMS",
                                "journal.items.subtitle",
                                "Equipment, tools, food, agriculture, and materials discovered so far.",
                            ),
                        ];

                        for (hub, title_key, title_fb, sub_key, sub_fallback) in catalog_hubs {
                            let hub_title = t(title_key, title_fb);
                            let leaf_tabs = hub.leaf_tabs();
                            let discovered_count = progress
                                .discovered_voxels
                                .iter()
                                .copied()
                                .filter(|&v| {
                                    !v.is_secondary_light_variant()
                                        && leaf_tabs
                                            .iter()
                                            .any(|&lt| voxel_matches_journal_tab(lt, v))
                                })
                                .count();

                            let mut visible_voxels: Vec<Voxel> = if show_undiscovered {
                                Voxel::ALL
                                    .iter()
                                    .copied()
                                    .filter(|&v| {
                                        v != Voxel::Air
                                            && !v.is_secondary_light_variant()
                                            && leaf_tabs
                                                .iter()
                                                .any(|&lt| voxel_matches_journal_tab(lt, v))
                                    })
                                    .collect()
                            } else {
                                progress
                                    .discovered_voxels
                                    .iter()
                                    .copied()
                                    .filter(|&v| {
                                        !v.is_secondary_light_variant()
                                            && leaf_tabs
                                                .iter()
                                                .any(|&lt| voxel_matches_journal_tab(lt, v))
                                    })
                                    .collect()
                            };
                            visible_voxels.sort_by_key(|v| *v as u16);

                            let total_in_hub = Voxel::ALL
                                .iter()
                                .copied()
                                .filter(|&v| {
                                    v != Voxel::Air
                                        && !v.is_secondary_light_variant()
                                        && leaf_tabs
                                            .iter()
                                            .any(|&lt| voxel_matches_journal_tab(lt, v))
                                })
                                .count();

                            main.spawn((
                                JournalSection(hub),
                                Node {
                                    width: percent(100.0),
                                    display: if active_tab.hub_category() == hub {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    },
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(16.0),
                                    padding: UiRect::bottom(px(32.0)),
                                    ..default()
                                },
                            ))
                            .with_children(|sec| {
                                sec.spawn(Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(4.0),
                                    ..default()
                                })
                                .with_children(|hdr| {
                                    hdr.spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|top| {
                                        top.spawn((
                                            Text::new(hub_title.to_uppercase()),
                                            make_font(18.0),
                                            TextColor(palette::TEXT_ACCENT),
                                            text_shadow_default(),
                                        ));
                                        top.spawn((
                                            Text::new(format!(
                                                "{discovered_lbl}: {discovered_count} / {total_in_hub}"
                                            )),
                                            make_font(13.0),
                                            TextColor(palette::TEXT_ACCENT),
                                        ));
                                    });
                                    hdr.spawn((
                                        Text::new(t(sub_key, sub_fallback)),
                                        make_font(13.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });

                                spawn_journal_search_bar(
                                    sec,
                                    &asset_server,
                                    hub,
                                    &search_placeholder,
                                    &make_font,
                                );

                                if visible_voxels.is_empty() {
                                    sec.spawn((
                                        Node {
                                            width: percent(100.0),
                                            padding: UiRect::all(px(24.0)),
                                            border: UiRect::all(px(1.0)),
                                            ..default()
                                        },
                                        BackgroundColor(palette::PANEL_INNER_BG),
                                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                    ))
                                    .with_children(|empty| {
                                        empty.spawn((
                                            Text::new(empty_catalog_lbl.clone()),
                                            make_font(13.0),
                                            TextColor(palette::TEXT_MUTED),
                                        ));
                                    });
                                } else {
                                    for &leaf_tab in leaf_tabs {
                                        for &(cat_key, cat_fallback) in
                                            journal_subcategories_for(leaf_tab)
                                        {
                                            let cat_voxels: Vec<Voxel> = visible_voxels
                                                .iter()
                                                .copied()
                                                .filter(|&v| {
                                                    voxel_journal_subcategory(leaf_tab, v)
                                                        == Some(cat_key)
                                                })
                                                .collect();
                                            if cat_voxels.is_empty() {
                                                continue;
                                            }

                                            let cat_total = Voxel::ALL
                                                .iter()
                                                .copied()
                                                .filter(|&v| {
                                                    v != Voxel::Air
                                                        && !v.is_secondary_light_variant()
                                                        && voxel_journal_subcategory(leaf_tab, v)
                                                            == Some(cat_key)
                                                })
                                                .count();
                                            let cat_discovered = progress
                                                .discovered_voxels
                                                .iter()
                                                .copied()
                                                .filter(|&v| {
                                                    !v.is_secondary_light_variant()
                                                        && voxel_journal_subcategory(leaf_tab, v)
                                                            == Some(cat_key)
                                                })
                                                .count();

                                            let mut vox_cat_entity = Entity::PLACEHOLDER;
                                            sec.spawn((
                                                JournalCategoryContainer {
                                                    hub,
                                                    subtab: leaf_tab,
                                                },
                                                Node {
                                                    display: Display::Flex,
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: px(10.0),
                                                    ..default()
                                                },
                                            ))
                                            .with_children(|group| {
                                                vox_cat_entity = group.target_entity();
                                                group
                                                    .spawn(Node {
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: px(8.0),
                                                        ..default()
                                                    })
                                                    .with_children(|chdr| {
                                                        chdr.spawn((
                                                            Text::new(
                                                                t(cat_key, cat_fallback)
                                                                    .to_uppercase(),
                                                            ),
                                                            make_font(12.0),
                                                            TextColor(palette::TEXT_MUTED),
                                                        ));
                                                        chdr.spawn((
                                                            Text::new(format!(
                                                                "({cat_discovered} / {cat_total})"
                                                            )),
                                                            make_font(11.5),
                                                            TextColor(Color::srgba(
                                                                0.62, 0.66, 0.74, 0.55,
                                                            )),
                                                        ));
                                                    });

                                                group
                                                    .spawn(Node {
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Row,
                                                        flex_wrap: FlexWrap::Wrap,
                                                        align_items: AlignItems::FlexStart,
                                                        column_gap: px(12.0),
                                                        row_gap: px(12.0),
                                                        ..default()
                                                    })
                                                    .with_children(|grid| {
                                                        for voxel in cat_voxels {
                                                            let is_discovered = progress
                                                                .discovered_voxels
                                                                .contains(&voxel);
                                                            let name = loc.as_ref().map_or_else(
                                                                || voxel.label().to_string(),
                                                                |l| l.t_block(voxel).to_string(),
                                                            );
                                                            let icon_img = block_icons
                                                                .as_ref()
                                                                .map(|b| b.get(voxel));
                                                            let tip_text =
                                                                tooltips::format_journal_voxel_tooltip(
                                                                    voxel,
                                                                    is_discovered,
                                                                    loc.as_deref(),
                                                                );
                                                            let card_bg = if is_discovered {
                                                                palette::PANEL_INNER_BG
                                                            } else {
                                                                Color::srgba(0.08, 0.09, 0.12, 0.52)
                                                            };
                                                            let card_border = if is_discovered {
                                                                palette::PANEL_BORDER_SUBTLE
                                                            } else {
                                                                Color::srgba(0.32, 0.35, 0.42, 0.32)
                                                            };
                                                            let icon_tint = if is_discovered {
                                                                Color::WHITE
                                                            } else {
                                                                Color::srgba(0.65, 0.68, 0.75, 0.50)
                                                            };
                                                            let text_col = if is_discovered {
                                                                palette::TEXT_PRIMARY
                                                            } else {
                                                                Color::srgba(0.62, 0.66, 0.74, 0.58)
                                                            };

                                                            let norm_name =
                                                                normalize_journal_search(&name);

                                                            grid.spawn((
                                                                Hovered::default(),
                                                                JournalSearchableCard {
                                                                    hub,
                                                                    subtab: leaf_tab,
                                                                    norm_name,
                                                                    cat_entity: vox_cat_entity,
                                                                },
                                                                JournalCardTooltip {
                                                                    text: tip_text,
                                                                    base_border: card_border,
                                                                },
                                                                Node {
                                                                    width: px(235.0),
                                                                    padding: UiRect::axes(
                                                                        px(12.0),
                                                                        px(10.0),
                                                                    ),
                                                                    border: UiRect::all(px(1.5)),
                                                                    display: Display::Flex,
                                                                    flex_direction:
                                                                        FlexDirection::Row,
                                                                    align_items: AlignItems::Center,
                                                                    column_gap: px(12.0),
                                                                    ..default()
                                                                },
                                                                BackgroundColor(card_bg),
                                                                BorderColor::all(card_border),
                                                            ))
                                                            .with_children(|card| {
                                                                if let Some(handle) = icon_img {
                                                                    card.spawn((
                                                                        bevy::picking::Pickable::IGNORE,
                                                                        ImageNode {
                                                                            image: handle,
                                                                            color: icon_tint,
                                                                            image_mode: NodeImageMode::Stretch,
                                                                            ..default()
                                                                        },
                                                                        Node {
                                                                            width: px(36.0),
                                                                            height: px(36.0),
                                                                            flex_shrink: 0.0,
                                                                            ..default()
                                                                        },
                                                                    ));
                                                                }
                                                                card.spawn((
                                                                    bevy::picking::Pickable::IGNORE,
                                                                    Text::new(name),
                                                                    make_font(13.0),
                                                                    TextColor(text_col),
                                                                    text_shadow_default(),
                                                                ));
                                                            });
                                                        }
                                                    });
                                            });
                                        }
                                    }
                                }
                            });
                        }

                        // 4. Live Statistics (4 categorized groups, no search bar needed)
                        main.spawn((
                            JournalSection(JournalHubCategory::Statistics),
                            Node {
                                width: percent(100.0),
                                display: if *active_tab == JournalTab::Statistics {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                flex_direction: FlexDirection::Column,
                                row_gap: px(20.0),
                                padding: UiRect::bottom(px(32.0)),
                                ..default()
                            },
                        ))
                        .with_children(|sec| {
                            sec.spawn(Node {
                                width: percent(100.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::FlexStart,
                                column_gap: px(16.0),
                                ..default()
                            })
                            .with_children(|hdr_row| {
                                hdr_row
                                    .spawn(Node {
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(4.0),
                                        ..default()
                                    })
                                    .with_children(|hdr| {
                                        hdr.spawn((
                                            Text::new(
                                                t("journal.tab.statistics", "Statistics")
                                                    .to_uppercase(),
                                            ),
                                            make_font(18.0),
                                            TextColor(palette::TEXT_ACCENT),
                                            text_shadow_default(),
                                        ));
                                        hdr.spawn((
                                            Text::new(t(
                                                "journal.statistics.subtitle",
                                                "Live records of your exploration, gathering, building, and survival milestones.",
                                            )),
                                            make_font(13.0),
                                            TextColor(palette::TEXT_MUTED),
                                        ));
                                    });

                                hdr_row
                                    .spawn((
                                        Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: px(4.0),
                                            padding: UiRect::all(px(3.0)),
                                            border: UiRect::all(px(1.0)),
                                            flex_shrink: 0.0,
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.85)),
                                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                    ))
                                    .with_children(|toggle| {
                                        for (scope, key, fb) in [
                                            (
                                                JournalStatsScope::ThisWorld,
                                                "journal.stats.scope_world",
                                                "This World",
                                            ),
                                            (
                                                JournalStatsScope::CharacterTotal,
                                                "journal.stats.scope_character",
                                                "Character Total",
                                            ),
                                        ] {
                                            let is_active = *stats_scope == scope;
                                            toggle
                                                .spawn((
                                                    Button,
                                                    Hovered::default(),
                                                    JournalStatsScopeBtn(scope),
                                                    Node {
                                                        padding: UiRect::axes(px(12.0), px(6.0)),
                                                        border: UiRect::all(px(1.0)),
                                                        display: Display::Flex,
                                                        align_items: AlignItems::Center,
                                                        justify_content: JustifyContent::Center,
                                                        ..default()
                                                    },
                                                    BackgroundColor(if is_active {
                                                        palette::SLOT_SELECTED_BG
                                                    } else {
                                                        Color::NONE
                                                    }),
                                                    BorderColor::all(if is_active {
                                                        palette::CRIMSON_BORDER
                                                    } else {
                                                        Color::NONE
                                                    }),
                                                ))
                                                .with_children(|btn| {
                                                    btn.spawn((
                                                        bevy::picking::Pickable::IGNORE,
                                                        Text::new(t(key, fb).to_uppercase()),
                                                        make_font(11.5),
                                                        TextColor(if is_active {
                                                            palette::TEXT_SILVER_BRIGHT
                                                        } else {
                                                            palette::TEXT_MUTED
                                                        }),
                                                    ));
                                                });
                                        }
                                    });
                            });

                            let ws = &progress.world_stats;
                            let cs = &progress.character_stats;
                            let world_days = ws.days_survived.max(day_num as u64);
                            let char_days = cs.days_survived.max(day_num as u64);
                            let biomes_str = format!(
                                "{} / {}",
                                progress.discovered_biomes.len(),
                                BiomeType::ALL.len()
                            );
                            let chunks_str = format!(
                                "{}",
                                map_cache.as_ref().map_or(0, |c| c.explored_chunk_count())
                            );
                            let comp_str = format!(
                                "{}",
                                progress.discovered_biomes.len()
                                    + progress.discovered_voxels.len()
                                    + progress.discovered_mobs.len()
                                    + 1
                            );

                            let stat_groups: [(&str, &str, Vec<(&str, String, String, String)>); 4] = [
                                (
                                    "journal.stats.cat.exploration",
                                    "Exploration & World",
                                    vec![
                                        (
                                            "time_played",
                                            t("journal.stats.time_played", "Time Played"),
                                            format_duration(ws.time_played_secs),
                                            format_duration(cs.time_played_secs),
                                        ),
                                        (
                                            "days_survived",
                                            t("journal.stats.days_survived", "Days Survived"),
                                            format!("{world_days}"),
                                            format!("{char_days}"),
                                        ),
                                        (
                                            "biomes_discovered",
                                            t("journal.stats.biomes_discovered", "Biomes Discovered"),
                                            biomes_str.clone(),
                                            biomes_str,
                                        ),
                                        (
                                            "distance_traveled",
                                            t("journal.stats.distance_traveled", "Distance Walked"),
                                            format_distance(ws.distance_traveled),
                                            format_distance(cs.distance_traveled),
                                        ),
                                        (
                                            "distance_swum",
                                            t("journal.stats.distance_swum", "Distance Swum"),
                                            format_distance(ws.distance_swum),
                                            format_distance(cs.distance_swum),
                                        ),
                                        (
                                            "jumps_performed",
                                            t("journal.stats.jumps_performed", "Jumps Performed"),
                                            format!("{}", ws.jumps_performed),
                                            format!("{}", cs.jumps_performed),
                                        ),
                                        (
                                            "highest_altitude",
                                            t("journal.stats.highest_altitude", "Highest Altitude"),
                                            ws.max_altitude
                                                .map_or("--".to_string(), |y| format!("{y} m")),
                                            cs.max_altitude
                                                .map_or("--".to_string(), |y| format!("{y} m")),
                                        ),
                                        (
                                            "deepest_depth",
                                            t("journal.stats.deepest_depth", "Deepest Depth"),
                                            ws.min_altitude
                                                .map_or("--".to_string(), |y| format!("{y} m")),
                                            cs.min_altitude
                                                .map_or("--".to_string(), |y| format!("{y} m")),
                                        ),
                                        (
                                            "chunks_explored",
                                            t("journal.stats.chunks_explored", "Chunks Explored"),
                                            chunks_str.clone(),
                                            chunks_str,
                                        ),
                                    ],
                                ),
                                (
                                    "journal.stats.cat.building",
                                    "Building & Gathering",
                                    vec![
                                        (
                                            "blocks_placed",
                                            t("journal.stats.blocks_placed", "Blocks Placed"),
                                            format!("{}", ws.blocks_placed),
                                            format!("{}", cs.blocks_placed),
                                        ),
                                        (
                                            "blocks_broken",
                                            t("journal.stats.blocks_broken", "Blocks Broken"),
                                            format!("{}", ws.blocks_broken),
                                            format!("{}", cs.blocks_broken),
                                        ),
                                        (
                                            "ores_mined",
                                            t("journal.stats.ores_mined", "Ores & Gems Mined"),
                                            format!("{}", ws.ores_mined),
                                            format!("{}", cs.ores_mined),
                                        ),
                                        (
                                            "timber_chopped",
                                            t("journal.stats.timber_chopped", "Timber Chopped"),
                                            format!("{}", ws.timber_chopped),
                                            format!("{}", cs.timber_chopped),
                                        ),
                                        (
                                            "crops_harvested",
                                            t("journal.stats.crops_harvested", "Crops Harvested"),
                                            format!("{}", ws.crops_harvested),
                                            format!("{}", cs.crops_harvested),
                                        ),
                                        (
                                            "items_dropped",
                                            t("journal.stats.items_dropped", "Items Dropped"),
                                            format!("{}", ws.items_dropped),
                                            format!("{}", cs.items_dropped),
                                        ),
                                    ],
                                ),
                                (
                                    "journal.stats.cat.combat",
                                    "Combat & Survival",
                                    vec![
                                        (
                                            "creatures_defeated",
                                            t("journal.stats.creatures_defeated", "Creatures Defeated"),
                                            "0".to_string(),
                                            "0".to_string(),
                                        ),
                                        (
                                            "creatures_tamed",
                                            t("journal.stats.creatures_tamed", "Creatures Tamed"),
                                            "0".to_string(),
                                            "0".to_string(),
                                        ),
                                        (
                                            "bosses_defeated",
                                            t("journal.stats.bosses_defeated", "Bosses Defeated"),
                                            "0".to_string(),
                                            "0".to_string(),
                                        ),
                                        (
                                            "deaths",
                                            t("journal.stats.deaths", "Deaths"),
                                            format!("{}", ws.deaths),
                                            format!("{}", cs.deaths),
                                        ),
                                        (
                                            "damage_dealt",
                                            t("journal.stats.damage_dealt", "Damage Dealt"),
                                            "0".to_string(),
                                            "0".to_string(),
                                        ),
                                        (
                                            "damage_taken",
                                            t("journal.stats.damage_taken", "Damage Taken"),
                                            format!("{}", ws.damage_taken.round() as u64),
                                            format!("{}", cs.damage_taken.round() as u64),
                                        ),
                                    ],
                                ),
                                (
                                    "journal.stats.cat.progression",
                                    "Progression & Crafting",
                                    vec![
                                        (
                                            "quests_completed",
                                            t("journal.stats.quests_completed", "Quests Completed"),
                                            "0".to_string(),
                                            "0".to_string(),
                                        ),
                                        (
                                            "items_crafted",
                                            t("journal.stats.items_crafted", "Items Crafted"),
                                            "0".to_string(),
                                            "0".to_string(),
                                        ),
                                        (
                                            "consumables_used",
                                            t("journal.stats.consumables_used", "Consumables Used"),
                                            "0".to_string(),
                                            "0".to_string(),
                                        ),
                                        (
                                            "gold_earned",
                                            t("journal.stats.gold_earned", "Gold Earned"),
                                            "0".to_string(),
                                            "0".to_string(),
                                        ),
                                        (
                                            "skill_points_spent",
                                            t(
                                                "journal.stats.skill_points_spent",
                                                "Skill Points Spent",
                                            ),
                                            "0".to_string(),
                                            "0".to_string(),
                                        ),
                                        (
                                            "compendium_entries",
                                            t(
                                                "journal.stats.compendium_entries",
                                                "Compendium Entries",
                                            ),
                                            comp_str.clone(),
                                            comp_str,
                                        ),
                                    ],
                                ),
                            ];

                            for (cat_key, cat_fallback, stats) in stat_groups {
                                sec.spawn(Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(10.0),
                                    ..default()
                                })
                                .with_children(|group| {
                                    group.spawn((
                                        Text::new(t(cat_key, cat_fallback).to_uppercase()),
                                        make_font(12.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));

                                    group
                                        .spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Row,
                                            flex_wrap: FlexWrap::Wrap,
                                            column_gap: px(12.0),
                                            row_gap: px(12.0),
                                            ..default()
                                        })
                                        .with_children(|grid| {
                                            for (icon_id, label, world_val, character_val) in stats {
                                                let initial_val = match *stats_scope {
                                                    JournalStatsScope::ThisWorld => {
                                                        world_val.clone()
                                                    }
                                                    JournalStatsScope::CharacterTotal => {
                                                        character_val.clone()
                                                    }
                                                };
                                                let icon_handle = asset_server.load(format!(
                                                    "textures/interfaces/icons/stats/stat_{icon_id}.png"
                                                ));
                                                grid.spawn((
                                                    Node {
                                                        width: px(235.0),
                                                        padding: UiRect::axes(px(12.0), px(10.0)),
                                                        border: UiRect::all(px(1.5)),
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: px(12.0),
                                                        ..default()
                                                    },
                                                    BackgroundColor(palette::PANEL_INNER_BG),
                                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                                ))
                                                .with_children(|card| {
                                                    card.spawn((
                                                        ImageNode {
                                                            image: icon_handle,
                                                            image_mode: NodeImageMode::Stretch,
                                                            ..default()
                                                        },
                                                        Node {
                                                            width: px(32.0),
                                                            height: px(32.0),
                                                            flex_shrink: 0.0,
                                                            ..default()
                                                        },
                                                    ));

                                                    card.spawn(Node {
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Column,
                                                        row_gap: px(3.0),
                                                        ..default()
                                                    })
                                                    .with_children(|txt| {
                                                        txt.spawn((
                                                            Text::new(label),
                                                            make_font(11.0),
                                                            TextColor(palette::TEXT_MUTED),
                                                        ));
                                                        txt.spawn((
                                                            JournalStatValue {
                                                                world_val,
                                                                character_val,
                                                            },
                                                            Text::new(initial_val),
                                                            make_font(17.0),
                                                            TextColor(palette::TEXT_PRIMARY),
                                                            text_shadow_default(),
                                                        ));
                                                    });
                                                });
                                            }
                                        });
                                });
                            }
                        });
                    });

                // Right-Edge Scrollbar Track & Draggable Thumb
                right_wrap
                    .spawn((
                        JournalScrollbarTrack,
                        Hovered::default(),
                        Node {
                            width: px(16.0),
                            min_width: px(16.0),
                            flex_shrink: 0.0,
                            height: percent(100.0),
                            padding: UiRect::axes(px(4.0), px(12.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.55)),
                        Visibility::Hidden,
                    ))
                    .with_children(|track| {
                        track.spawn((
                            JournalScrollbarThumb,
                            Hovered::default(),
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(4.0),
                                right: px(4.0),
                                top: px(12.0),
                                height: px(60.0),
                                ..default()
                            },
                            BackgroundColor(palette::ACCENT_LINE),
                        ));
                    });
                    });
            });
            });

            // Floating Dark Fantasy hover tooltip for all Journal Compendium cards
            root.spawn((
                JournalTooltipBox,
                bevy::picking::Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    max_width: px(320.0),
                    padding: UiRect::axes(px(10.0), px(7.0)),
                    border: UiRect::all(px(1.5)),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.07, 0.12, 0.96)),
                BorderColor::all(Color::srgba(0.38, 0.42, 0.58, 0.90)),
                GlobalZIndex(900),
                Visibility::Hidden,
            ))
            .with_children(|tip| {
                tip.spawn((
                    JournalTooltipText,
                    bevy::picking::Pickable::IGNORE,
                    Text::new(""),
                    make_font(13.5),
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                    text_shadow_default(),
                ));
            });
        });
}
