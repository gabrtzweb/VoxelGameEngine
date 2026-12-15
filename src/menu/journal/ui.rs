use super::*;

use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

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
        DarkFantasyUiKit, palette, spawn_divider_h, spawn_left_docked_banner_overhang_bg,
        spawn_nine_slice_card,
    },
};

pub(super) fn spawn_journal_menu(
    mut commands: Commands,
    active_tab: Res<JournalTab>,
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
) {
    let font_handle = app_font.as_ref().map(|f| f.source());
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

    let compendium_header = t("journal.compendium", "COMPENDIUM");
    let search_placeholder = t("journal.search.placeholder", "Search compendium...");
    let _entry_lbl = t("journal.entry", "Entry");
    let _undiscovered_lbl = t("journal.undiscovered", "Undiscovered");
    let discovered_lbl = t("journal.discovered", "Discovered");
    let empty_catalog_lbl = t(
        "journal.empty_catalog",
        "No entries discovered yet. Collect or place items in your inventory to record them here.",
    );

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
            // Left Column: Almanac + Compendium Header + Sub-tabs + Statistics (Dark Fantasy banner + right ragged edge)
            root.spawn((
                Node {
                    position_type: PositionType::Relative,
                    width: px(palette::DRAWER_COL1_WIDTH),
                    min_width: px(palette::DRAWER_COL1_WIDTH),
                    flex_shrink: 0.0,
                    height: percent(100.0),
                    padding: UiRect::vertical(px(20.0)),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ZIndex(10),
            ))
            .with_children(|nav| {
                spawn_left_docked_banner_overhang_bg(nav, &kit);

                // Compact World Almanac Card at top
                nav.spawn((
                    Node {
                        margin: UiRect::new(px(18.0), px(18.0), px(0.0), px(16.0)),
                        padding: UiRect::all(px(12.0)),
                        display: Display::Flex,
                        flex_direction: FlexDirection::Column,
                        row_gap: px(8.0),
                        ..default()
                    },
                    ZIndex(2),
                ))
                .with_children(|almanac| {
                    spawn_nine_slice_card(almanac, &kit);
                    almanac
                        .spawn((
                            Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            ZIndex(2),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                JournalSeasonText,
                                Text::new(season_str),
                                make_font(13.0),
                                TextColor(palette::TEXT_ACCENT),
                                text_shadow_default(),
                            ));
                            row.spawn((
                                JournalDayText,
                                Text::new(format!("{day_lbl} {day_num}")),
                                make_font(13.0),
                                TextColor(palette::TEXT_MUTED),
                            ));
                        });

                    almanac
                        .spawn((
                            Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            ZIndex(2),
                        ))
                        .with_children(|row| {
                            row.spawn(Node {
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
                                    make_font(13.0),
                                    TextColor(palette::TEXT_PRIMARY),
                                ));
                            });

                            row.spawn(Node {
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
                                ));
                            });
                        });
                });

                // COMPENDIUM section header
                nav.spawn((
                    Text::new(compendium_header.to_uppercase()),
                    make_font(11.0),
                    TextColor(palette::TEXT_MUTED),
                    Node {
                        margin: UiRect::new(px(26.0), px(22.0), px(4.0), px(6.0)),
                        ..default()
                    },
                    ZIndex(2),
                ));

                for tab in JournalTab::COMPENDIUM_TABS {
                    let lbl = t(tab.loc_key(), tab.fallback_label());
                    spawn_nav_item(
                        nav,
                        &kit,
                        tab,
                        tab == *active_tab,
                        &lbl,
                        make_font(15.0),
                        make_font(14.0),
                    );
                }

                // Ornate horizontal divider before Statistics
                spawn_divider_h(
                    nav,
                    &kit,
                    px(palette::DRAWER_COL1_WIDTH - 48.0),
                    UiRect::new(px(24.0), px(24.0), px(8.0), px(6.0)),
                    Color::WHITE,
                );

                let stats_lbl = t(
                    JournalTab::Statistics.loc_key(),
                    JournalTab::Statistics.fallback_label(),
                );
                spawn_nav_item(
                    nav,
                    &kit,
                    JournalTab::Statistics,
                    *active_tab == JournalTab::Statistics,
                    &stats_lbl,
                    make_font(15.0),
                    make_font(14.0),
                );
            });

            // Right Main Panel Wrapper (Scrollable content + Right-edge Scrollbar)
            root.spawn((
                Node {
                    flex_grow: 1.0,
                    height: percent(100.0),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Stretch,
                    ..default()
                },
                BackgroundColor(palette::DRAWER_COL2_BG),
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
                            padding: UiRect::new(px(50.0), px(20.0), px(32.0), px(32.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                    ))
                    .with_children(|main| {
                        // 1. Biomes & Regions (44 biomes grouped by climate, visited biomes highlighted)
                        main.spawn((
                            JournalSection(JournalTab::Biomes),
                            Node {
                                width: percent(100.0),
                                display: if *active_tab == JournalTab::Biomes {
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
                                            t("journal.tab.biomes", "Biomes & Regions")
                                                .to_uppercase(),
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
                                        "78 distinct surface and aquatic climates across the world.",
                                    )),
                                    make_font(13.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });

                            spawn_journal_search_bar(
                                sec,
                                JournalTab::Biomes,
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
                                    JournalCategoryContainer(JournalTab::Biomes),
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

                                                grid.spawn((
                                                    JournalSearchableCard {
                                                        tab: JournalTab::Biomes,
                                                        norm_name,
                                                        cat_entity,
                                                    },
                                                    Node {
                                                        width: px(235.0),
                                                        padding: UiRect::axes(px(12.0), px(10.0)),
                                                        border: UiRect::all(px(1.5)),
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        justify_content:
                                                            JustifyContent::SpaceBetween,
                                                        column_gap: px(8.0),
                                                        ..default()
                                                    },
                                                    BackgroundColor(card_bg),
                                                    BorderColor::all(card_border),
                                                ))
                                                .with_children(|card| {
                                                    card.spawn(Node {
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: px(12.0),
                                                        ..default()
                                                    })
                                                    .with_children(|left| {
                                                        left.spawn((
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

                                                        left.spawn((
                                                            Text::new(biome_name),
                                                            make_font(13.0),
                                                            TextColor(text_col),
                                                            text_shadow_default(),
                                                        ));
                                                    });

                                                    card.spawn((
                                                        Text::new("+"),
                                                        make_font(11.0),
                                                        TextColor(SUBTLE_EXPAND_COLOR),
                                                    ));
                                                });
                                            }
                                        });
                                });
                            }

                            if !any_biome {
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
                            }
                        });

                        // 2. Bestiary & Races (categorized, standardized 36x36 cards with click-to-expand descriptions)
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
                            JournalSection(JournalTab::Bestiary),
                            Node {
                                width: percent(100.0),
                                display: if *active_tab == JournalTab::Bestiary {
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
                                            t("journal.tab.bestiary", "Bestiary & Races")
                                                .to_uppercase(),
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
                                JournalTab::Bestiary,
                                &search_placeholder,
                                &make_font,
                            );

                            // Category: Native Peoples
                            let mut bestiary_cat_entity = Entity::PLACEHOLDER;
                            sec.spawn((
                                JournalCategoryContainer(JournalTab::Bestiary),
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
                                            let parent_race = subrace.parent_race();
                                            let race_label = t(
                                                match parent_race {
                                                    crate::player::CharacterRace::Human => {
                                                        "menu.race.human"
                                                    }
                                                    crate::player::CharacterRace::Elf => {
                                                        "menu.race.elf"
                                                    }
                                                    crate::player::CharacterRace::Dwarf => {
                                                        "menu.race.dwarf"
                                                    }
                                                },
                                                match parent_race {
                                                    crate::player::CharacterRace::Human => "Human",
                                                    crate::player::CharacterRace::Elf => "Elf",
                                                    crate::player::CharacterRace::Dwarf => "Dwarf",
                                                },
                                            );
                                            let name_str =
                                                subrace.display_name(loc.as_deref()).to_string();
                                            let norm_name = normalize_journal_search(&name_str);
                                            let desc_str = t(subrace.desc_key(), "");
                                            let icon_handle: Handle<Image> =
                                                asset_server.load(subrace.icon_asset_path());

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

                                            let mut indicator_entity = Entity::PLACEHOLDER;
                                            let mut desc_entity = Entity::PLACEHOLDER;

                                            let card_entity = grid
                                                .spawn((
                                                    Button,
                                                    Hovered::default(),
                                                    JournalSearchableCard {
                                                        tab: JournalTab::Bestiary,
                                                        norm_name,
                                                        cat_entity: bestiary_cat_entity,
                                                    },
                                                    Node {
                                                        width: px(235.0),
                                                        padding: UiRect::axes(px(12.0), px(10.0)),
                                                        border: UiRect::all(px(1.5)),
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Column,
                                                        row_gap: px(8.0),
                                                        ..default()
                                                    },
                                                    BackgroundColor(card_bg),
                                                    BorderColor::all(card_border),
                                                ))
                                                .with_children(|card| {
                                                    // Standardized compact header row (36x36 icon + name + expand indicator)
                                                    card.spawn(Node {
                                                        width: percent(100.0),
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        justify_content:
                                                            JustifyContent::SpaceBetween,
                                                        column_gap: px(8.0),
                                                        ..default()
                                                    })
                                                    .with_children(|row| {
                                                        row.spawn(Node {
                                                            display: Display::Flex,
                                                            flex_direction: FlexDirection::Row,
                                                            align_items: AlignItems::Center,
                                                            column_gap: px(12.0),
                                                            ..default()
                                                        })
                                                        .with_children(|left| {
                                                            left.spawn((
                                                                ImageNode {
                                                                    image: icon_handle,
                                                                    color: icon_tint,
                                                                    image_mode:
                                                                        NodeImageMode::Stretch,
                                                                    ..default()
                                                                },
                                                                Node {
                                                                    width: px(36.0),
                                                                    height: px(36.0),
                                                                    flex_shrink: 0.0,
                                                                    ..default()
                                                                },
                                                            ));
                                                            left.spawn((
                                                                Text::new(name_str),
                                                                make_font(13.0),
                                                                TextColor(text_col),
                                                                text_shadow_default(),
                                                            ));
                                                        });

                                                        indicator_entity = row
                                                            .spawn((
                                                                CompendiumExpandIndicator,
                                                                Text::new("+"),
                                                                make_font(11.0),
                                                                TextColor(SUBTLE_EXPAND_COLOR),
                                                            ))
                                                            .id();
                                                    });

                                                    // Expandable description panel (fixed uniform height, hidden until clicked!)
                                                    desc_entity = card
                                                        .spawn((
                                                            CompendiumExpandDesc,
                                                            Node {
                                                                width: percent(100.0),
                                                                height: px(112.0),
                                                                display: Display::None,
                                                                flex_direction:
                                                                    FlexDirection::Column,
                                                                row_gap: px(4.0),
                                                                padding: UiRect::top(px(6.0)),
                                                                border: UiRect::top(px(1.0)),
                                                                overflow: Overflow::clip(),
                                                                ..default()
                                                            },
                                                            BorderColor::all(
                                                                palette::PANEL_BORDER_SUBTLE,
                                                            ),
                                                        ))
                                                        .with_children(|d| {
                                                            d.spawn((
                                                                Text::new(race_label),
                                                                make_font(11.0),
                                                                TextColor(palette::TEXT_ACCENT),
                                                            ));
                                                            d.spawn((
                                                                Text::new(desc_str),
                                                                make_font(11.5),
                                                                TextColor(Color::srgba(
                                                                    0.78,
                                                                    0.82,
                                                                    0.88,
                                                                    if is_discovered {
                                                                        0.95
                                                                    } else {
                                                                        0.65
                                                                    },
                                                                )),
                                                            ));
                                                        })
                                                        .id();
                                                })
                                                .id();

                                            grid.commands().entity(card_entity).insert(
                                                CompendiumExpandCard {
                                                    desc_entity,
                                                    indicator_entity,
                                                },
                                            );
                                        }
                                    });
                            });

                            // Wildlife & Hostile Creatures Bestiary groups
                            let mob_groups: [(&str, Vec<crate::entities::MobKind>); 2] = [
                                (
                                    loc.as_deref().map_or("WILDLIFE & ANIMALS", |l| {
                                        l.t("journal.bestiary.wildlife")
                                    }),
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
                                    crate::entities::EnemySubrace::ALL
                                        .iter()
                                        .copied()
                                        .map(crate::entities::MobKind::Enemy)
                                        .collect(),
                                ),
                            ];

                            for (group_title, kinds) in mob_groups {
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
                                    JournalCategoryContainer(JournalTab::Bestiary),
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
                                                let spec = kind.spec();
                                                let disp_lbl = match spec.disposition {
                                                    crate::entities::MobDisposition::Passive => {
                                                        t("journal.disposition.passive", "Passive")
                                                    }
                                                    crate::entities::MobDisposition::Skittish => {
                                                        t("journal.disposition.skittish", "Skittish")
                                                    }
                                                    crate::entities::MobDisposition::Neutral => {
                                                        t("journal.disposition.neutral", "Neutral")
                                                    }
                                                    crate::entities::MobDisposition::Hostile => {
                                                        t("journal.disposition.hostile", "Hostile")
                                                    }
                                                };
                                                let stats_text = if spec.attack_damage > 0.0 {
                                                    format!(
                                                        "{disp_lbl}  -  HP {:.0}  -  ATK {:.0}",
                                                        spec.max_health, spec.attack_damage
                                                    )
                                                } else {
                                                    format!(
                                                        "{disp_lbl}  -  HP {:.0}",
                                                        spec.max_health
                                                    )
                                                };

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
                                                let icon_handle: Handle<Image> =
                                                    asset_server.load(kind.icon_asset_path());
                                                let icon_tint = if is_disc {
                                                    Color::WHITE
                                                } else {
                                                    Color::srgba(0.32, 0.34, 0.40, 0.65)
                                                };

                                                let mut indicator_entity = Entity::PLACEHOLDER;
                                                let mut desc_entity = Entity::PLACEHOLDER;

                                                let card_entity = grid
                                                    .spawn((
                                                        Button,
                                                        Hovered::default(),
                                                        JournalSearchableCard {
                                                            tab: JournalTab::Bestiary,
                                                            norm_name,
                                                            cat_entity: mob_cat_entity,
                                                        },
                                                        Node {
                                                            width: px(235.0),
                                                            padding: UiRect::axes(
                                                                px(12.0),
                                                                px(10.0),
                                                            ),
                                                            border: UiRect::all(px(1.5)),
                                                            display: Display::Flex,
                                                            flex_direction: FlexDirection::Column,
                                                            row_gap: px(8.0),
                                                            ..default()
                                                        },
                                                        BackgroundColor(card_bg),
                                                        BorderColor::all(card_border),
                                                    ))
                                                    .with_children(|card| {
                                                        card.spawn(Node {
                                                            width: percent(100.0),
                                                            display: Display::Flex,
                                                            flex_direction: FlexDirection::Row,
                                                            align_items: AlignItems::Center,
                                                            justify_content:
                                                                JustifyContent::SpaceBetween,
                                                            column_gap: px(8.0),
                                                            ..default()
                                                        })
                                                        .with_children(|row| {
                                                            row.spawn(Node {
                                                                display: Display::Flex,
                                                                flex_direction: FlexDirection::Row,
                                                                align_items: AlignItems::Center,
                                                                column_gap: px(10.0),
                                                                ..default()
                                                            })
                                                            .with_children(|left| {
                                                                left.spawn((
                                                                    ImageNode {
                                                                        image: icon_handle,
                                                                        color: icon_tint,
                                                                        image_mode:
                                                                            NodeImageMode::Stretch,
                                                                        ..default()
                                                                    },
                                                                    Node {
                                                                        width: px(36.0),
                                                                        height: px(36.0),
                                                                        flex_shrink: 0.0,
                                                                        ..default()
                                                                    },
                                                                ));
                                                                left.spawn((
                                                                    Text::new(m_name),
                                                                    make_font(13.0),
                                                                    TextColor(text_col),
                                                                    text_shadow_default(),
                                                                ));
                                                            });

                                                            indicator_entity = row
                                                                .spawn((
                                                                    CompendiumExpandIndicator,
                                                                    Text::new("+"),
                                                                    make_font(11.0),
                                                                    TextColor(SUBTLE_EXPAND_COLOR),
                                                                ))
                                                                .id();
                                                        });

                                                        desc_entity = card
                                                            .spawn((
                                                                CompendiumExpandDesc,
                                                                Node {
                                                                    width: percent(100.0),
                                                                    display: Display::None,
                                                                    flex_direction:
                                                                        FlexDirection::Column,
                                                                    row_gap: px(4.0),
                                                                    padding: UiRect::top(px(6.0)),
                                                                    border: UiRect::top(px(1.0)),
                                                                    ..default()
                                                                },
                                                                BorderColor::all(
                                                                    palette::PANEL_BORDER_SUBTLE,
                                                                ),
                                                            ))
                                                            .with_children(|d| {
                                                                d.spawn((
                                                                    Text::new(stats_text),
                                                                    make_font(11.5),
                                                                    TextColor(palette::TEXT_ACCENT),
                                                                ));
                                                            })
                                                            .id();
                                                    })
                                                    .id();

                                                grid.commands().entity(card_entity).insert(
                                                    CompendiumExpandCard {
                                                        desc_entity,
                                                        indicator_entity,
                                                    },
                                                );
                                            }
                                        });
                                });
                            }
                        });

                        // 3. Live Discovered Catalogs: Flora, Agriculture, Blocks, Decorations, Items
                        let catalog_tabs = [
                            (
                                JournalTab::Flora,
                                "journal.flora.subtitle",
                                "Wild flora, flowers, mushrooms, aquatic plants, and organic nests discovered so far.",
                            ),
                            (
                                JournalTab::Agriculture,
                                "journal.agriculture.subtitle",
                                "Crops, seeds, ingredients, foods, and drinks discovered so far.",
                            ),
                            (
                                JournalTab::Blocks,
                                "journal.blocks.subtitle",
                                "Rocks, soils, ores, gems, timber, ice, and liquids discovered so far.",
                            ),
                            (
                                JournalTab::Decorations,
                                "journal.decorations.subtitle",
                                "Lighting, containers, furniture, and crafted building blocks discovered so far.",
                            ),
                            (
                                JournalTab::Items,
                                "journal.items.subtitle",
                                "Tools, buckets, rings, necklaces, crafting materials, and world drops discovered so far.",
                            ),
                        ];

                        for (tab, sub_key, sub_fallback) in catalog_tabs {
                            let tab_title = t(tab.loc_key(), tab.fallback_label());
                            let discovered_count = progress
                                .discovered_voxels
                                .iter()
                                .copied()
                                .filter(|&v| {
                                    !v.is_secondary_light_variant()
                                        && voxel_matches_journal_tab(tab, v)
                                })
                                .count();

                            let mut visible_voxels: Vec<Voxel> = if show_undiscovered {
                                Voxel::ALL
                                    .iter()
                                    .copied()
                                    .filter(|&v| {
                                        v != Voxel::Air
                                            && !v.is_secondary_light_variant()
                                            && voxel_matches_journal_tab(tab, v)
                                    })
                                    .collect()
                            } else {
                                progress
                                    .discovered_voxels
                                    .iter()
                                    .copied()
                                    .filter(|&v| {
                                        !v.is_secondary_light_variant()
                                        && voxel_matches_journal_tab(tab, v)
                                    })
                                    .collect()
                            };
                            visible_voxels.sort_by_key(|v| *v as u16);

                            let total_in_tab = Voxel::ALL
                                .iter()
                                .copied()
                                .filter(|&v| {
                                    v != Voxel::Air
                                        && !v.is_secondary_light_variant()
                                        && voxel_matches_journal_tab(tab, v)
                                })
                                .count();

                            main.spawn((
                                JournalSection(tab),
                                Node {
                                    width: percent(100.0),
                                    display: if *active_tab == tab {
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
                                            Text::new(tab_title.to_uppercase()),
                                            make_font(18.0),
                                            TextColor(palette::TEXT_ACCENT),
                                            text_shadow_default(),
                                        ));
                                        top.spawn((
                                            Text::new(format!(
                                                "{discovered_lbl}: {discovered_count} / {total_in_tab}"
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
                                    tab,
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
                                    for &(cat_key, cat_fallback) in journal_subcategories_for(tab) {
                                        let cat_voxels: Vec<Voxel> = visible_voxels
                                            .iter()
                                            .copied()
                                            .filter(|&v| {
                                                voxel_journal_subcategory(tab, v) == Some(cat_key)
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
                                                    && voxel_matches_journal_tab(tab, v)
                                                    && voxel_journal_subcategory(tab, v)
                                                        == Some(cat_key)
                                            })
                                            .count();
                                        let cat_discovered = progress
                                            .discovered_voxels
                                            .iter()
                                            .copied()
                                            .filter(|&v| {
                                                !v.is_secondary_light_variant()
                                                    && voxel_matches_journal_tab(tab, v)
                                                    && voxel_journal_subcategory(tab, v)
                                                        == Some(cat_key)
                                            })
                                            .count();

                                        let mut vox_cat_entity = Entity::PLACEHOLDER;
                                        sec.spawn((
                                            JournalCategoryContainer(tab),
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
                                                            t(cat_key, cat_fallback).to_uppercase(),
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
                                                        let consumable_details =
                                                            crate::gameplay::format_consumable_journal_details(
                                                                voxel,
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

                                                        if let Some(details_str) = consumable_details {
                                                            let mut indicator_entity =
                                                                Entity::PLACEHOLDER;
                                                            let mut desc_entity =
                                                                Entity::PLACEHOLDER;

                                                            let card_entity = grid
                                                                .spawn((
                                                                    Button,
                                                                    Hovered::default(),
                                                                    JournalSearchableCard {
                                                                        tab,
                                                                        norm_name,
                                                                        cat_entity: vox_cat_entity,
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
                                                                            FlexDirection::Column,
                                                                        row_gap: px(8.0),
                                                                        ..default()
                                                                    },
                                                                    BackgroundColor(card_bg),
                                                                    BorderColor::all(card_border),
                                                                ))
                                                                .with_children(|card| {
                                                                    card.spawn(Node {
                                                                        width: percent(100.0),
                                                                        display: Display::Flex,
                                                                        flex_direction:
                                                                            FlexDirection::Row,
                                                                        align_items:
                                                                            AlignItems::Center,
                                                                        justify_content:
                                                                            JustifyContent::SpaceBetween,
                                                                        column_gap: px(8.0),
                                                                        ..default()
                                                                    })
                                                                    .with_children(|row| {
                                                                        row.spawn(Node {
                                                                            display: Display::Flex,
                                                                            flex_direction:
                                                                                FlexDirection::Row,
                                                                            align_items:
                                                                                AlignItems::Center,
                                                                            column_gap: px(12.0),
                                                                            ..default()
                                                                        })
                                                                        .with_children(|left| {
                                                                            if let Some(handle) =
                                                                                icon_img
                                                                            {
                                                                                left.spawn((
                                                                                    ImageNode {
                                                                                        image: handle,
                                                                                        color: icon_tint,
                                                                                        image_mode:
                                                                                            NodeImageMode::Stretch,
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
                                                                            left.spawn((
                                                                                Text::new(name),
                                                                                make_font(13.0),
                                                                                TextColor(text_col),
                                                                                text_shadow_default(),
                                                                            ));
                                                                        });

                                                                        indicator_entity = row
                                                                            .spawn((
                                                                                CompendiumExpandIndicator,
                                                                                Text::new("+"),
                                                                                make_font(11.0),
                                                                                TextColor(
                                                                                    SUBTLE_EXPAND_COLOR,
                                                                                ),
                                                                            ))
                                                                            .id();
                                                                    });

                                                                    desc_entity = card
                                                                        .spawn((
                                                                            CompendiumExpandDesc,
                                                                            Node {
                                                                                width: percent(100.0),
                                                                                display:
                                                                                    Display::None,
                                                                                flex_direction:
                                                                                    FlexDirection::Column,
                                                                                row_gap: px(4.0),
                                                                                padding:
                                                                                    UiRect::top(px(
                                                                                        6.0,
                                                                                    )),
                                                                                border: UiRect::top(
                                                                                    px(1.0),
                                                                                ),
                                                                                ..default()
                                                                            },
                                                                            BorderColor::all(
                                                                                palette::PANEL_BORDER_SUBTLE,
                                                                            ),
                                                                        ))
                                                                        .with_children(|d| {
                                                                            d.spawn((
                                                                                Text::new(
                                                                                    details_str,
                                                                                ),
                                                                                make_font(11.2),
                                                                                TextColor(Color::srgba(
                                                                                    0.82,
                                                                                    0.88,
                                                                                    0.94,
                                                                                    if is_discovered
                                                                                    {
                                                                                        0.95
                                                                                    } else {
                                                                                        0.68
                                                                                    },
                                                                                )),
                                                                            ));
                                                                        })
                                                                        .id();
                                                                })
                                                                .id();

                                                            grid.commands()
                                                                .entity(card_entity)
                                                                .insert(CompendiumExpandCard {
                                                                    desc_entity,
                                                                    indicator_entity,
                                                                });
                                                        } else {
                                                            grid.spawn((
                                                                JournalSearchableCard {
                                                                    tab,
                                                                    norm_name,
                                                                    cat_entity: vox_cat_entity,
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
                                                                    justify_content:
                                                                        JustifyContent::SpaceBetween,
                                                                    column_gap: px(8.0),
                                                                    ..default()
                                                                },
                                                                BackgroundColor(card_bg),
                                                                BorderColor::all(card_border),
                                                            ))
                                                            .with_children(|card| {
                                                                card.spawn(Node {
                                                                    display: Display::Flex,
                                                                    flex_direction:
                                                                        FlexDirection::Row,
                                                                    align_items: AlignItems::Center,
                                                                    column_gap: px(12.0),
                                                                    ..default()
                                                                })
                                                                .with_children(|left| {
                                                                    if let Some(handle) = icon_img {
                                                                        left.spawn((
                                                                            ImageNode {
                                                                                image: handle,
                                                                                color: icon_tint,
                                                                                image_mode:
                                                                                    NodeImageMode::Stretch,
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
                                                                    left.spawn((
                                                                        Text::new(name),
                                                                        make_font(13.0),
                                                                        TextColor(text_col),
                                                                        text_shadow_default(),
                                                                    ));
                                                                });

                                                                card.spawn((
                                                                    Text::new("+"),
                                                                    make_font(11.0),
                                                                    TextColor(SUBTLE_EXPAND_COLOR),
                                                                ));
                                                            });
                                                        }
                                                    }
                                                });
                                        });
                                    }
                                }
                            });
                        }

                        // 4. Live Statistics (4 categorized groups, no search bar needed)
                        main.spawn((
                            JournalSection(JournalTab::Statistics),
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
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(4.0),
                                ..default()
                            })
                            .with_children(|hdr| {
                                hdr.spawn((
                                    Text::new(
                                        t("journal.tab.statistics", "Statistics").to_uppercase(),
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

                            let stat_groups: [(&str, &str, Vec<(&str, String, String)>); 4] = [
                                (
                                    "journal.stats.cat.exploration",
                                    "Exploration & World",
                                    vec![
                                        (
                                            "time_played",
                                            t("journal.stats.time_played", "Time Played"),
                                            format_duration(progress.time_played_secs),
                                        ),
                                        (
                                            "days_survived",
                                            t("journal.stats.days_survived", "Days Survived"),
                                            format!("{day_num}"),
                                        ),
                                        (
                                            "biomes_discovered",
                                            t("journal.stats.biomes_discovered", "Biomes Discovered"),
                                            format!(
                                                "{} / {}",
                                                progress.discovered_biomes.len(),
                                                BiomeType::ALL.len()
                                            ),
                                        ),
                                        (
                                            "distance_traveled",
                                            t("journal.stats.distance_traveled", "Distance Walked"),
                                            format_distance(progress.distance_traveled),
                                        ),
                                        (
                                            "distance_swum",
                                            t("journal.stats.distance_swum", "Distance Swum"),
                                            format_distance(progress.distance_swum),
                                        ),
                                        (
                                            "jumps_performed",
                                            t("journal.stats.jumps_performed", "Jumps Performed"),
                                            format!("{}", progress.jumps_performed),
                                        ),
                                        (
                                            "highest_altitude",
                                            t("journal.stats.highest_altitude", "Highest Altitude"),
                                            progress
                                                .max_altitude
                                                .map_or("--".to_string(), |y| format!("{y} m")),
                                        ),
                                        (
                                            "deepest_depth",
                                            t("journal.stats.deepest_depth", "Deepest Depth"),
                                            progress
                                                .min_altitude
                                                .map_or("--".to_string(), |y| format!("{y} m")),
                                        ),
                                        (
                                            "chunks_explored",
                                            t("journal.stats.chunks_explored", "Chunks Explored"),
                                            format!(
                                                "{}",
                                                map_cache
                                                    .as_ref()
                                                    .map_or(0, |c| c.explored_chunk_count())
                                            ),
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
                                            format!("{}", progress.blocks_placed),
                                        ),
                                        (
                                            "blocks_broken",
                                            t("journal.stats.blocks_broken", "Blocks Broken"),
                                            format!("{}", progress.blocks_broken),
                                        ),
                                        (
                                            "ores_mined",
                                            t("journal.stats.ores_mined", "Ores & Gems Mined"),
                                            format!("{}", progress.ores_mined),
                                        ),
                                        (
                                            "timber_chopped",
                                            t("journal.stats.timber_chopped", "Timber Chopped"),
                                            format!("{}", progress.timber_chopped),
                                        ),
                                        (
                                            "crops_harvested",
                                            t("journal.stats.crops_harvested", "Crops Harvested"),
                                            format!("{}", progress.crops_harvested),
                                        ),
                                        (
                                            "items_dropped",
                                            t("journal.stats.items_dropped", "Items Dropped"),
                                            format!("{}", progress.items_dropped),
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
                                        ),
                                        (
                                            "creatures_tamed",
                                            t("journal.stats.creatures_tamed", "Creatures Tamed"),
                                            "0".to_string(),
                                        ),
                                        (
                                            "bosses_defeated",
                                            t("journal.stats.bosses_defeated", "Bosses Defeated"),
                                            "0".to_string(),
                                        ),
                                        (
                                            "deaths",
                                            t("journal.stats.deaths", "Deaths"),
                                            format!("{}", progress.deaths),
                                        ),
                                        (
                                            "damage_dealt",
                                            t("journal.stats.damage_dealt", "Damage Dealt"),
                                            "0".to_string(),
                                        ),
                                        (
                                            "damage_taken",
                                            t("journal.stats.damage_taken", "Damage Taken"),
                                            format!("{}", progress.damage_taken.round() as u64),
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
                                        ),
                                        (
                                            "items_crafted",
                                            t("journal.stats.items_crafted", "Items Crafted"),
                                            "0".to_string(),
                                        ),
                                        (
                                            "consumables_used",
                                            t("journal.stats.consumables_used", "Consumables Used"),
                                            "0".to_string(),
                                        ),
                                        (
                                            "gold_earned",
                                            t("journal.stats.gold_earned", "Gold Earned"),
                                            "0".to_string(),
                                        ),
                                        (
                                            "skill_points_spent",
                                            t(
                                                "journal.stats.skill_points_spent",
                                                "Skill Points Spent",
                                            ),
                                            "0".to_string(),
                                        ),
                                        (
                                            "compendium_entries",
                                            t(
                                                "journal.stats.compendium_entries",
                                                "Compendium Entries",
                                            ),
                                            format!(
                                                "{}",
                                                progress.discovered_biomes.len()
                                                    + progress.discovered_voxels.len()
                                                    + progress.discovered_mobs.len()
                                                    + 1
                                            ),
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
                                            for (icon_id, label, val) in stats {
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
                                                            width: px(34.0),
                                                            height: px(34.0),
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
                                                            Text::new(val),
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
}
