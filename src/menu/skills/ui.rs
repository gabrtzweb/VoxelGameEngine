use super::*;
use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

use crate::{
    core::{AppFont, Localization, text_shadow_default},
    player::{CharacterSubrace, SelectedSubrace},
};

use super::super::{
    menu_bar::MENU_BAR_HEIGHT,
    theme::{
        DarkFantasyUiKit, palette, spawn_divider_h, spawn_left_docked_banner_overhang_bg,
        spawn_nine_slice_card,
    },
};

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_skills_menu(
    mut commands: Commands,
    active_tab: Res<SkillTreeTab>,
    mut sidebar_state: ResMut<SkillsSidebarState>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    player_inv: Option<Res<crate::player::PlayerInventory>>,
    vitals: Option<Res<crate::player::PlayerVitals>>,
    xp_state: Option<Res<crate::player::PlayerExperience>>,
    loc: Option<Res<Localization>>,
    asset_server: Res<AssetServer>,
    kit: Res<DarkFantasyUiKit>,
    app_font: Option<Res<AppFont>>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    appearance: Option<Res<crate::player::CharacterAppearance>>,
) {
    sidebar_state.hover_expanded = false;
    sidebar_state.suppress_hover_until_leave = false;
    sidebar_state.collapse_grace = 0.0;
    sidebar_state.anim_t = if sidebar_state.pinned_open { 1.0 } else { 0.0 };
    let initial_w = SIDEBAR_COLLAPSED_WIDTH
        + (SIDEBAR_EXPANDED_WIDTH - SIDEBAR_COLLAPSED_WIDTH) * sidebar_state.anim_t;

    let level = xp_state.as_ref().map_or(1, |x| x.level.max(1));
    let cur_xp = xp_state.as_ref().map_or(0, |x| x.xp);
    let xp_needed = xp_state.as_ref().map_or(100, |x| x.xp_to_next.max(1));
    let xp_pct = xp_state
        .as_ref()
        .map_or(0.0, |x| x.progress_fraction() * 100.0);
    let skill_points = xp_state.as_ref().map_or(0, |x| x.skill_points);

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

    let subrace = selected_subrace.map_or(CharacterSubrace::default(), |s| s.0);
    let subrace_name = subrace.display_name(loc.as_deref());
    let race_icon = asset_server.load(subrace.icon_asset_path());
    let attrs = subrace.attributes();
    let trait_keys = subrace.trait_keys();
    let player_name = appearance
        .as_ref()
        .map(|a| a.name.trim().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "Adventurer".to_string());
    let dimming_alpha = local_config.map_or(0.65, |s| s.background_dimming.alpha());
    let points_lbl = loc
        .as_ref()
        .map_or("Skill Points", |l| l.t("skills.points"));
    let tier_lbl = loc.as_ref().map_or("Tier", |l| l.t("skills.tier"));

    commands
        .spawn((
            SkillsMenuRoot,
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
            // Collapsible Left Column: Character & Race Sheet (Dark Fantasy banner + overhanging right ragged edge)
            root.spawn((
                SkillsSidebarPanel,
                Hovered::default(),
                Node {
                    position_type: PositionType::Relative,
                    width: px(initial_w),
                    min_width: px(initial_w),
                    flex_shrink: 0.0,
                    height: percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ZIndex(10),
            ))
            .with_children(|left_col| {
                spawn_left_docked_banner_overhang_bg(left_col, &kit);

                // Collapsed compact strip (visible when sidebar is collapsed)
                left_col
                    .spawn((
                        SkillsSidebarCollapsedStrip,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            top: px(0.0),
                            width: px(SIDEBAR_COLLAPSED_WIDTH),
                            bottom: px(0.0),
                            padding: UiRect::top(px(22.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(10.0),
                            ..default()
                        },
                        if sidebar_state.pinned_open {
                            Visibility::Hidden
                        } else {
                            Visibility::Visible
                        },
                        ZIndex(3),
                    ))
                    .with_children(|strip| {
                        strip.spawn((
                            ImageNode {
                                image: race_icon.clone(),
                                ..default()
                            },
                            Node {
                                width: px(32.0),
                                height: px(32.0),
                                flex_shrink: 0.0,
                                ..default()
                            },
                        ));
                        strip.spawn((
                            SkillsCollapsedLevelText,
                            Text::new(format!("Lv. {level}")),
                            make_font(12.0),
                            TextColor(palette::TEXT_PRIMARY),
                            text_shadow_default(),
                        ));
                        strip.spawn((
                            Node {
                                width: px(2.0),
                                height: px(28.0),
                                ..default()
                            },
                            BackgroundColor(palette::CRIMSON_BORDER),
                        ));
                    });

                // Clipped scrollable character sheet (fixed inner width prevents wrapping during slide animation)
                left_col
                    .spawn((
                        SkillsSidebarClip,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            top: px(0.0),
                            right: px(0.0),
                            bottom: px(0.0),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        if sidebar_state.pinned_open {
                            Visibility::Visible
                        } else {
                            Visibility::Hidden
                        },
                        ZIndex(2),
                    ))
                    .with_children(|clip| {
                        clip.spawn((
                            Node {
                                width: px(SIDEBAR_EXPANDED_WIDTH),
                                height: percent(100.0),
                                padding: UiRect::all(px(24.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(14.0),
                                overflow: Overflow::scroll_y(),
                                ..default()
                            },
                            ZIndex(2),
                        ))
                        .with_children(|sheet| {
                            // Player Name, Race Icon & Level Header
                            sheet
                                .spawn(Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(8.0),
                                    padding: UiRect::bottom(px(14.0)),
                                    border: UiRect::bottom(px(1.0)),
                                    ..default()
                                })
                                .insert(BorderColor::all(palette::PANEL_BORDER_SUBTLE))
                                .with_children(|hdr| {
                                    hdr.spawn(Node {
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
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
                                        .with_children(|id| {
                                            id.spawn((
                                                ImageNode {
                                                    image: race_icon,
                                                    ..default()
                                                },
                                                Node {
                                                    width: px(32.0),
                                                    height: px(32.0),
                                                    ..default()
                                                },
                                            ));
                                            id.spawn(Node {
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Column,
                                                row_gap: px(2.0),
                                                ..default()
                                            })
                                            .with_children(|col| {
                                                col.spawn((
                                                    Text::new(player_name),
                                                    make_font(16.0),
                                                    TextColor(palette::TEXT_PRIMARY),
                                                    text_shadow_default(),
                                                ));
                                                col.spawn((
                                                    Text::new(subrace_name.to_uppercase()),
                                                    make_font(11.0),
                                                    TextColor(palette::TEXT_ACCENT),
                                                ));
                                            });
                                        });

                                        row.spawn((
                                            SkillsLevelText,
                                            Text::new(format!("Lv. {level}")),
                                            make_font(14.0),
                                            TextColor(palette::TEXT_PRIMARY),
                                        ));
                                    });

                                    // XP Bar
                                    hdr.spawn((
                                        Node {
                                            width: percent(100.0),
                                            height: px(6.0),
                                            margin: UiRect::top(px(4.0)),
                                            border: UiRect::all(px(1.0)),
                                            ..default()
                                        },
                                        BackgroundColor(palette::SLOT_EMPTY_BG),
                                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                    ))
                                    .with_children(|bar| {
                                        bar.spawn((
                                            SkillsXpFill,
                                            Node {
                                                width: percent(xp_pct),
                                                height: percent(100.0),
                                                ..default()
                                            },
                                            BackgroundColor(palette::CRIMSON_BORDER),
                                        ));
                                    });

                                    hdr.spawn((
                                        SkillsXpText,
                                        Text::new(format!("{cur_xp} / {xp_needed} XP")),
                                        TextLayout::justify(Justify::Right),
                                        make_font(11.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });

                        spawn_divider_h(
                            sheet,
                            &kit,
                            Val::Percent(100.0),
                            UiRect::vertical(px(4.0)),
                            Color::WHITE,
                        );

                        // Core Attributes
                        sheet
                            .spawn(Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(6.0),
                                ..default()
                            })
                            .with_children(|attrs_node| {
                                attrs_node.spawn((
                                    Text::new(
                                        loc.as_ref()
                                            .map_or("ATTRIBUTES", |l| {
                                                l.t("menu.race_selection.attributes")
                                            })
                                            .to_uppercase(),
                                    ),
                                    make_font(12.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));

                                let cur_hp = vitals
                                    .as_ref()
                                    .map_or(attrs.max_health, |v| v.health.round() as u32);
                                let cur_stam = vitals
                                    .as_ref()
                                    .map_or(attrs.max_stamina, |v| v.stamina.round() as u32);
                                let inv_slots = player_inv
                                    .as_ref()
                                    .map_or(attrs.carry_slots as usize, |inv| inv.unlocked_slots);

                                let stats = [
                                    (
                                        loc.as_ref().map_or("Health", |l| l.t("attr.health")),
                                        format!("{} / {}", cur_hp, attrs.max_health),
                                    ),
                                    (
                                        loc.as_ref().map_or("Stamina", |l| l.t("attr.stamina")),
                                        format!("{} / {}", cur_stam, attrs.max_stamina),
                                    ),
                                    (
                                        loc.as_ref().map_or("Defense", |l| l.t("attr.defense")),
                                        format!("{}", attrs.defense),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Move Speed", |l| l.t("attr.move_speed")),
                                        format!(
                                            "{}%",
                                            (attrs.move_speed_multiplier * 100.0).round() as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Jump Height", |l| l.t("attr.jump_height")),
                                        format!("{:.2}b", attrs.jump_height_blocks),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Step Noise", |l| l.t("attr.footstep_noise")),
                                        format!(
                                            "{}%",
                                            (attrs.footstep_noise_multiplier * 100.0).round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Swim Speed", |l| l.t("attr.swim_speed")),
                                        format!(
                                            "{}%",
                                            (attrs.swim_speed_multiplier * 100.0).round() as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Mining Speed", |l| l.t("attr.mining_speed")),
                                        format!(
                                            "{}%",
                                            (attrs.mining_speed_multiplier * 100.0).round() as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Mining Reach", |l| l.t("attr.reach_bonus")),
                                        format!("+{:.2}b", attrs.reach_bonus_blocks),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Cave Vision", |l| l.t("attr.cave_vision")),
                                        format!(
                                            "+{}%",
                                            (attrs.cave_vision_bonus * 100.0).round() as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref().map_or("Fall Resistance", |l| {
                                            l.t("attr.fall_resistance")
                                        }),
                                        format!(
                                            "+{}%",
                                            (attrs.fall_damage_reduction * 100.0).round() as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref().map_or("Knockback Res.", |l| {
                                            l.t("attr.knockback_res")
                                        }),
                                        format!(
                                            "+{}%",
                                            (attrs.knockback_resistance * 100.0).round() as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Cold Resistance", |l| l.t("attr.cold_res")),
                                        format!(
                                            "+{}%",
                                            (attrs.cold_resistance * 100.0).round() as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Heat Resistance", |l| l.t("attr.heat_res")),
                                        format!(
                                            "+{}%",
                                            (attrs.heat_resistance * 100.0).round() as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref().map_or("XP Gain", |l| l.t("attr.xp_gain")),
                                        format!(
                                            "+{}%",
                                            ((attrs.xp_gain_multiplier - 1.0) * 100.0).round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref().map_or("Inventory Slots", |l| {
                                            l.t("attr.inventory_slots")
                                        }),
                                        format!("{} / 36", inv_slots),
                                    ),
                                ];

                                for (k, v) in stats {
                                    attrs_node
                                        .spawn((
                                            Node {
                                                width: percent(100.0),
                                                height: px(28.0),
                                                padding: UiRect::horizontal(px(10.0)),
                                                border: UiRect::all(px(1.0)),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(palette::PANEL_INNER_BG),
                                            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                        ))
                                        .with_children(|row| {
                                            row.spawn((
                                                Text::new(k),
                                                make_font(13.0),
                                                TextColor(palette::TEXT_MUTED),
                                            ));
                                            row.spawn((
                                                Text::new(v),
                                                make_font(13.0),
                                                TextColor(palette::TEXT_PRIMARY),
                                            ));
                                        });
                                }
                            });

                        // Racial Traits
                        sheet
                            .spawn(Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(8.0),
                                margin: UiRect::top(px(6.0)),
                                ..default()
                            })
                            .with_children(|tr| {
                                tr.spawn((
                                    Text::new(
                                        loc.as_ref()
                                            .map_or("RACIAL TRAITS", |l| {
                                                l.t("menu.race_selection.traits")
                                            })
                                            .to_uppercase(),
                                    ),
                                    make_font(12.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));

                                for (title_key, desc_key) in trait_keys {
                                    let title = loc.as_ref().map_or(title_key, |l| l.t(title_key));
                                    let desc = loc.as_ref().map_or(desc_key, |l| l.t(desc_key));
                                    tr.spawn(Node {
                                        width: percent(100.0),
                                        padding: UiRect::all(px(12.0)),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(4.0),
                                        ..default()
                                    })
                                    .with_children(|card| {
                                        spawn_nine_slice_card(card, &kit);
                                        card.spawn((
                                            Text::new(title),
                                            make_font(14.0),
                                            TextColor(palette::TEXT_ACCENT),
                                            ZIndex(2),
                                        ));
                                        card.spawn((
                                            Text::new(desc),
                                            make_font(12.0),
                                            TextColor(palette::TEXT_MUTED),
                                            ZIndex(2),
                                        ));
                                    });
                                }
                            });
                        });
                    });

                // Edge toggle handle button (hover expands temporarily; click pins open/closed)
                left_col
                    .spawn((
                        Button,
                        Hovered::default(),
                        SkillsSidebarToggleBtn,
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(-16.0),
                            top: percent(46.0),
                            width: px(24.0),
                            height: px(76.0),
                            border: UiRect::all(px(1.5)),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(palette::BTN_NORMAL_BG),
                        BorderColor::all(palette::PANEL_BORDER),
                        ZIndex(25),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            SkillsSidebarToggleLabel,
                            Text::new(if sidebar_state.pinned_open {
                                "«"
                            } else {
                                "»"
                            }),
                            make_font(16.0),
                            TextColor(palette::TEXT_SILVER_BRIGHT),
                            text_shadow_default(),
                        ));
                    });
            });

            // Right Main Panel: Skill Trees
            root.spawn((
                Node {
                    flex_grow: 1.0,
                    height: percent(100.0),
                    padding: UiRect::new(px(42.0), px(28.0), px(28.0), px(28.0)),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(22.0),
                    ..default()
                },
                BackgroundColor(palette::DRAWER_COL2_BG),
                ZIndex(1),
            ))
            .with_children(|main| {
                // Sub-tabs bar + Skill Points counter
                main.spawn(Node {
                    width: percent(100.0),
                    height: px(44.0),
                    border: UiRect::bottom(px(1.0)),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .insert(BorderColor::all(palette::PANEL_BORDER_SUBTLE))
                .with_children(|header| {
                    header
                        .spawn(Node {
                            height: percent(100.0),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(36.0),
                            ..default()
                        })
                        .with_children(|tabs| {
                            for tab in SkillTreeTab::ALL {
                                let is_active = tab == *active_tab;
                                let tab_text = loc
                                    .as_ref()
                                    .map_or(tab.fallback_label(), |l| l.t(tab.loc_key()));
                                tabs.spawn((
                                    Button,
                                    Hovered::default(),
                                    SkillTabButton(tab),
                                    Node {
                                        height: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                    BackgroundColor(Color::NONE),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        SkillTabLabel,
                                        Text::new(tab_text),
                                        make_font(14.0),
                                        TextColor(if is_active {
                                            palette::TEXT_ACCENT
                                        } else {
                                            palette::TEXT_MUTED
                                        }),
                                        text_shadow_default(),
                                    ));
                                    btn.spawn((
                                        SkillTabUnderline,
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(0.0),
                                            right: px(0.0),
                                            bottom: px(0.0),
                                            height: px(2.5),
                                            ..default()
                                        },
                                        BackgroundColor(palette::CRIMSON_BORDER),
                                        if is_active {
                                            Visibility::Visible
                                        } else {
                                            Visibility::Hidden
                                        },
                                    ));
                                });
                            }
                        });

                    header.spawn((
                        SkillsPointsText,
                        Text::new(format!("{points_lbl}: {skill_points}")),
                        make_font(14.0),
                        TextColor(palette::TEXT_ACCENT),
                        text_shadow_default(),
                    ));
                });

                // Skill Nodes Grid per Tab
                for tab in SkillTreeTab::ALL {
                    main.spawn((
                        SkillTreeSection(tab),
                        Node {
                            width: percent(100.0),
                            display: if tab == *active_tab {
                                Display::Flex
                            } else {
                                Display::None
                            },
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: px(16.0),
                            row_gap: px(16.0),
                            ..default()
                        },
                    ))
                    .with_children(|grid| {
                        for skill in tab.skills_for(subrace) {
                            let icon_handle = asset_server.load(skill.icon_path());
                            let title = loc.as_ref().map_or(skill.id, |l| l.t(skill.name_key));
                            let desc = loc.as_ref().map_or("", |l| l.t(skill.desc_key));

                            grid.spawn(Node {
                                width: px(310.0),
                                padding: UiRect::all(px(14.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::FlexStart,
                                column_gap: px(12.0),
                                ..default()
                            })
                            .with_children(|card| {
                                spawn_nine_slice_card(card, &kit);
                                // Dedicated 16x16 Skill Icon scaled crisply to 40x40
                                card.spawn((
                                    ImageNode {
                                        image: icon_handle,
                                        image_mode: NodeImageMode::Stretch,
                                        ..default()
                                    },
                                    Node {
                                        width: px(40.0),
                                        height: px(40.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                    ZIndex(2),
                                ));

                                card.spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(6.0),
                                        ..default()
                                    },
                                    ZIndex(2),
                                ))
                                .with_children(|info| {
                                    info.spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|top| {
                                        top.spawn((
                                            Text::new(title),
                                            make_font(14.0),
                                            TextColor(palette::TEXT_PRIMARY),
                                            text_shadow_default(),
                                        ));
                                        top.spawn((
                                            Text::new(format!("{tier_lbl} {}  -  0/3", skill.tier)),
                                            make_font(11.0),
                                            TextColor(palette::TEXT_ACCENT),
                                        ));
                                    });

                                    info.spawn((
                                        Text::new(desc),
                                        make_font(12.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });
                            });
                        }
                    });
                }
            });
        });
}
