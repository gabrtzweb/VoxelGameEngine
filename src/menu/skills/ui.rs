use super::*;
use bevy::{
    picking::{Pickable, hover::Hovered},
    prelude::*,
    ui::UiTransform,
    ui_widgets::Button,
};

use crate::{
    core::{
        AppFont, ControlSettings, InputAction, InputPromptAtlas, Localization, text_shadow_default,
    },
    player::{CharacterSubrace, SelectedSubrace},
};

use super::super::{
    menu_bar::MENU_BAR_HEIGHT,
    theme::{
        CanvasControlsConfig, DarkFantasyUiKit, UiIcon, palette, spawn_canvas_controls_bar,
        spawn_divider_h, spawn_left_docked_stone_sidebar_bg, spawn_nine_slice_card,
    },
};

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_skills_menu(
    mut commands: Commands,
    mut canvas_state: ResMut<SkillsCanvasState>,
    mut sidebar_state: ResMut<SkillsSidebarState>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    player_inv: Option<Res<crate::player::PlayerInventory>>,
    vitals: Option<Res<crate::player::PlayerVitals>>,
    xp_state: Option<Res<crate::player::PlayerExperience>>,
    loc: Option<Res<Localization>>,
    asset_server: Res<AssetServer>,
    kit: Res<DarkFantasyUiKit>,
    app_font: Option<Res<AppFont>>,
    appearance: Option<Res<crate::player::CharacterAppearance>>,
    input_prompts: Option<Res<InputPromptAtlas>>,
    controls: Option<Res<ControlSettings>>,
) {
    sidebar_state.hover_expanded = false;
    sidebar_state.suppress_hover_until_leave = false;
    sidebar_state.collapse_grace = 0.0;
    sidebar_state.anim_t = if sidebar_state.pinned_open { 1.0 } else { 0.0 };
    let initial_left = -SIDEBAR_HIDDEN_OFFSET * (1.0 - sidebar_state.anim_t);

    canvas_state.dragging = false;
    canvas_state.last_cursor = None;
    canvas_state.hovered_skill = None;
    canvas_state.last_displayed_skill = None;

    let level = xp_state.as_ref().map_or(1, |x| x.level.max(1));
    let cur_xp = xp_state.as_ref().map_or(0, |x| x.xp);
    let xp_needed = xp_state.as_ref().map_or(100, |x| x.xp_to_next.max(1));
    let xp_pct = xp_state
        .as_ref()
        .map_or(0.0, |x| x.progress_fraction() * 100.0);
    let skill_points = xp_state.as_ref().map_or(0, |x| x.skill_points);
    let xp_bonuses = xp_state.as_deref().map(|x| x.bonuses).unwrap_or_default();
    let reset_lbl = loc
        .as_ref()
        .map_or("Reset Skills", |l| l.t("skills.reset_btn"));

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
    let points_lbl = loc
        .as_ref()
        .map_or("Skill Points", |l| l.t("skills.points"));
    let init_cost = loc
        .as_ref()
        .map_or("Cost: 1 Skill Point", |l| l.t("skills.cost_one"));
    let cost_display = if init_cost == "skills.cost_one" {
        "Cost: 1 Skill Point"
    } else {
        init_cost
    };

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
                overflow: Overflow::clip(),
                ..default()
            },
            // Opaque dark obsidian backdrop matching WorldMapRoot
            BackgroundColor(palette::PANEL_INNER_BG),
            ZIndex(300),
        ))
        .with_children(|root| {
            // 1. Full-Screen Interactive Constellation Canvas Viewport
            root.spawn((
                SkillsCanvasViewport,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(0.0),
                    bottom: px(0.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.028, 0.024, 0.036)),
                ZIndex(1),
            ))
            .with_children(|viewport| {
                // World space container transformed by pan & zoom
                viewport
                    .spawn((
                        SkillsCanvasWorld,
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(50.0),
                            top: percent(50.0),
                            width: px(0.0),
                            height: px(0.0),
                            ..default()
                        },
                        UiTransform {
                            translation: Val2::px(canvas_state.pan.x, canvas_state.pan.y),
                            scale: Vec2::splat(canvas_state.zoom),
                            ..default()
                        },
                    ))
                    .with_children(|world| {
                        // Subtle starfield dust (deterministic LCG)
                        let mut seed: u32 = 0x5A3E_91C7;
                        let mut next_u32 = || {
                            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                            seed
                        };
                        for _ in 0..58 {
                            let sx = ((next_u32() % 1560) as f32) - 780.0;
                            let sy = ((next_u32() % 1080) as f32) - 540.0;
                            let sz = if next_u32() % 4 == 0 { 3.0 } else { 2.0 };
                            let alpha = 0.08 + ((next_u32() % 15) as f32) * 0.01;
                            let col = if next_u32() % 6 == 0 {
                                Color::srgba(0.86, 0.28, 0.34, alpha * 0.85)
                            } else {
                                Color::srgba(0.82, 0.85, 0.94, alpha)
                            };
                            world.spawn((
                                Pickable::IGNORE,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(sx),
                                    top: px(sy),
                                    width: px(sz),
                                    height: px(sz),
                                    ..default()
                                },
                                BackgroundColor(col),
                                ZIndex(0),
                            ));
                        }

                        // Two concentric orbital guide rings
                        for radius in [145.0_f32, 310.0_f32] {
                            world.spawn((
                                Pickable::IGNORE,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(-radius),
                                    top: px(-radius),
                                    width: px(radius * 2.0),
                                    height: px(radius * 2.0),
                                    border: UiRect::all(px(1.0)),
                                    border_radius: BorderRadius::MAX,
                                    ..default()
                                },
                                BackgroundColor(Color::NONE),
                                BorderColor::all(Color::srgba(0.55, 0.58, 0.68, 0.14)),
                                ZIndex(0),
                            ));
                        }

                        // Edges, branch headings, and 30 diamond skill nodes across all 5 branches
                        for tab in SkillTreeTab::ALL {
                            let (positions, edges, label_pos) = constellation_node_offsets(tab);
                            let branch_col = tab.branch_color();
                            let edge_col = branch_col.with_alpha(0.32);

                            for &(from_opt, to_idx) in edges {
                                let p0 = from_opt.map_or(Vec2::ZERO, |i| positions[i]);
                                let p1 = positions[to_idx];
                                let delta = p1 - p0;
                                let len = delta.length();
                                let mid = (p0 + p1) * 0.5;
                                let angle = delta.y.atan2(delta.x);

                                world.spawn((
                                    Pickable::IGNORE,
                                    SkillEdgeLine {
                                        branch: tab,
                                        from: from_opt,
                                        to: to_idx,
                                    },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(mid.x - len * 0.5),
                                        top: px(mid.y - 1.0),
                                        width: px(len),
                                        height: px(2.0),
                                        ..default()
                                    },
                                    UiTransform::from_rotation(Rot2::radians(angle)),
                                    BackgroundColor(edge_col),
                                    ZIndex(1),
                                ));
                            }

                            let branch_lbl = loc
                                .as_ref()
                                .map_or(tab.fallback_label(), |l| l.t(tab.loc_key()));
                            world
                                .spawn((
                                    Pickable::IGNORE,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(label_pos.x - 90.0),
                                        top: px(label_pos.y - 15.0),
                                        width: px(180.0),
                                        height: px(30.0),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    ZIndex(2),
                                ))
                                .with_children(|lbl| {
                                    lbl.spawn((
                                        Pickable::IGNORE,
                                        Text::new(branch_lbl.to_uppercase()),
                                        TextLayout::justify(Justify::Center),
                                        make_heading_font(15.0),
                                        TextColor(branch_col),
                                        text_shadow_default(),
                                    ));
                                });

                            let skills = tab.skills_for(subrace);
                            for (idx, skill) in skills.iter().enumerate() {
                                let p = positions[idx];
                                let icon_handle = asset_server.load(skill.icon_path());
                                let is_coming_soon = matches!(
                                    crate::player::skill_availability(skill.id),
                                    crate::player::SkillAvailability::ComingSoon { .. }
                                );
                                let cur_rank =
                                    xp_state.as_deref().map_or(0, |x| x.skill_rank(skill.id));
                                let init_bg = if is_coming_soon {
                                    Color::srgba(0.035, 0.032, 0.042, 0.85)
                                } else if cur_rank > 0 {
                                    branch_col.with_alpha(0.18)
                                } else {
                                    Color::srgba(0.065, 0.058, 0.082, 0.98)
                                };
                                let init_border = if is_coming_soon {
                                    Color::srgba(0.28, 0.28, 0.34, 0.35)
                                } else if cur_rank > 0 {
                                    branch_col.with_alpha(0.92)
                                } else {
                                    branch_col.with_alpha(0.45)
                                };
                                let init_icon_color = if is_coming_soon {
                                    Color::srgba(0.38, 0.38, 0.42, 0.38)
                                } else {
                                    Color::WHITE
                                };
                                let pill_text = if is_coming_soon {
                                    "—".to_string()
                                } else {
                                    format!("{cur_rank}/{}", crate::player::MAX_SKILL_RANK)
                                };

                                world
                                    .spawn((
                                        Button,
                                        Hovered::default(),
                                        SkillNodeButton {
                                            branch: tab,
                                            index: idx,
                                        },
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(p.x - 29.0),
                                            top: px(p.y - 29.0),
                                            width: px(58.0),
                                            height: px(58.0),
                                            display: Display::Flex,
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            ..default()
                                        },
                                        BackgroundColor(Color::NONE),
                                        ZIndex(5),
                                    ))
                                    .with_children(|node| {
                                        // Rotated diamond border card
                                        node.spawn((
                                            Pickable::IGNORE,
                                            SkillNodeDiamondFrame,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                width: px(44.0),
                                                height: px(44.0),
                                                border: UiRect::all(px(2.0)),
                                                ..default()
                                            },
                                            UiTransform::from_rotation(Rot2::radians(
                                                std::f32::consts::FRAC_PI_4,
                                            )),
                                            BackgroundColor(init_bg),
                                            BorderColor::all(init_border),
                                            ZIndex(0),
                                        ));

                                        // Unrotated skill icon
                                        node.spawn((
                                            Pickable::IGNORE,
                                            SkillNodeIcon,
                                            ImageNode {
                                                image: icon_handle,
                                                image_mode: NodeImageMode::Stretch,
                                                color: init_icon_color,
                                                ..default()
                                            },
                                            Node {
                                                width: px(30.0),
                                                height: px(30.0),
                                                ..default()
                                            },
                                            ZIndex(2),
                                        ));

                                        // Compact rank pill ("0/3" or "—")
                                        node.spawn((
                                            Pickable::IGNORE,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                bottom: px(-7.0),
                                                padding: UiRect::axes(px(5.0), px(1.0)),
                                                border: UiRect::all(px(1.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.04, 0.036, 0.05, 0.95)),
                                            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                            ZIndex(3),
                                        ))
                                        .with_children(
                                            |pill| {
                                                pill.spawn((
                                                    Pickable::IGNORE,
                                                    SkillNodeRankText {
                                                        branch: tab,
                                                        index: idx,
                                                    },
                                                    Text::new(pill_text),
                                                    make_font(10.0),
                                                    TextColor(if cur_rank > 0 {
                                                        palette::TEXT_SILVER_BRIGHT
                                                    } else {
                                                        palette::TEXT_MUTED
                                                    }),
                                                ));
                                            },
                                        );
                                    });
                            }
                        }

                        // Center Origin Medallion (Subrace icon + live Skill Points)
                        world
                            .spawn((
                                Pickable::IGNORE,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(-43.0),
                                    top: px(-43.0),
                                    width: px(86.0),
                                    height: px(86.0),
                                    border: UiRect::all(px(2.0)),
                                    border_radius: BorderRadius::MAX,
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.07, 0.055, 0.085, 0.98)),
                                BorderColor::all(palette::CRIMSON_BORDER),
                                ZIndex(4),
                            ))
                            .with_children(|med| {
                                med.spawn((
                                    Pickable::IGNORE,
                                    ImageNode {
                                        image: race_icon.clone(),
                                        image_mode: NodeImageMode::Stretch,
                                        ..default()
                                    },
                                    Node {
                                        width: px(48.0),
                                        height: px(48.0),
                                        ..default()
                                    },
                                ));
                            });

                        world
                            .spawn((
                                Pickable::IGNORE,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(-95.0),
                                    top: px(50.0),
                                    width: px(190.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: px(6.0),
                                    ..default()
                                },
                                ZIndex(4),
                            ))
                            .with_children(|pts| {
                                pts.spawn((
                                    Pickable::IGNORE,
                                    SkillsPointsText,
                                    Text::new(format!("{points_lbl}: {skill_points}")),
                                    TextLayout::justify(Justify::Center),
                                    make_font(13.0),
                                    TextColor(palette::TEXT_ACCENT),
                                    text_shadow_default(),
                                ));
                                pts.spawn((
                                    Button,
                                    Hovered::default(),
                                    SkillsResetButton,
                                    Node {
                                        padding: UiRect::axes(px(10.0), px(3.0)),
                                        border: UiRect::all(px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.07, 0.06, 0.09, 0.90)),
                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ))
                                .with_children(|rb| {
                                    rb.spawn((
                                        Pickable::IGNORE,
                                        Text::new(reset_lbl),
                                        make_font(10.5),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });
                            });
                    });
            });

            // 2. Stationary Collapsed Strip on the left edge (aged parchment!)
            root.spawn((
                SkillsSidebarCollapsedStrip,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    bottom: px(0.0),
                    width: px(SIDEBAR_COLLAPSED_WIDTH),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::top(px(22.0)),
                    row_gap: px(10.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ZIndex(9),
            ))
            .with_children(|strip| {
                spawn_left_docked_stone_sidebar_bg(strip, &kit);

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
                    ZIndex(2),
                ));
                strip.spawn((
                    SkillsCollapsedLevelText,
                    Text::new(format!("Lv. {level}")),
                    make_font(12.0),
                    TextColor(palette::TEXT_SILVER_BRIGHT),
                    text_shadow_default(),
                    ZIndex(2),
                ));
                strip.spawn((
                    Node {
                        width: px(2.0),
                        height: px(22.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(palette::CRIMSON_BORDER),
                    ZIndex(2),
                ));

                strip.spawn((
                    SkillsSidebarStripArrow,
                    Pickable::IGNORE,
                    ImageNode {
                        image: UiIcon::ChevronRight.load(&asset_server),
                        color: palette::STONE_TEXT_MUTED,
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(6.0),
                        top: percent(48.0),
                        width: px(16.0),
                        height: px(16.0),
                        ..default()
                    },
                    ZIndex(3),
                ));
            });

            // 3. Zero-reflow Sliding Full Overlay Drawer (aged parchment!)
            root.spawn((
                SkillsSidebarDrawer,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(initial_left),
                    top: px(0.0),
                    bottom: px(0.0),
                    width: px(SIDEBAR_EXPANDED_WIDTH),
                    min_width: px(SIDEBAR_EXPANDED_WIDTH),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                if sidebar_state.pinned_open {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                },
                ZIndex(14),
            ))
            .with_children(|left_col| {
                spawn_left_docked_stone_sidebar_bg(left_col, &kit);

                left_col
                    .spawn((
                        Node {
                            width: px(SIDEBAR_EXPANDED_WIDTH),
                            min_width: px(SIDEBAR_EXPANDED_WIDTH),
                            flex_shrink: 0.0,
                            height: percent(100.0),
                            padding: UiRect::new(px(24.0), px(30.0), px(24.0), px(24.0)),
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
                            .insert(BorderColor::all(palette::STONE_DIVIDER))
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
                                        .with_children(
                                            |col| {
                                                col.spawn((
                                                    Text::new(player_name),
                                                    make_font(16.0),
                                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                                    text_shadow_default(),
                                                ));
                                                col.spawn((
                                                    Text::new(subrace_name.to_uppercase()),
                                                    make_font(11.0),
                                                    TextColor(palette::TEXT_ACCENT),
                                                    text_shadow_default(),
                                                ));
                                            },
                                        );
                                    });

                                    row.spawn((
                                        SkillsLevelText,
                                        Text::new(format!("Lv. {level}")),
                                        make_font(14.0),
                                        TextColor(palette::TEXT_SILVER_BRIGHT),
                                        text_shadow_default(),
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
                                    BackgroundColor(palette::STONE_CARD_BG),
                                    BorderColor::all(palette::STONE_DIVIDER),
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
                                    TextColor(palette::STONE_TEXT_MUTED),
                                    text_shadow_default(),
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
                                    TextColor(palette::STONE_TEXT_MUTED),
                                    text_shadow_default(),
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

                                let eff_max_hp =
                                    ((attrs.max_health as f32 + xp_bonuses.max_health_flat)
                                        * xp_bonuses.max_health_mult)
                                        .round() as u32;
                                let eff_max_stam = (attrs.max_stamina as f32
                                    + xp_bonuses.max_stamina_flat)
                                    .round()
                                    as u32;
                                let eff_def =
                                    (attrs.defense as f32 + xp_bonuses.defense_flat).round() as u32;
                                let stats = [
                                    (
                                        loc.as_ref().map_or("Health", |l| l.t("attr.health")),
                                        format!("{} / {}", cur_hp, eff_max_hp),
                                    ),
                                    (
                                        loc.as_ref().map_or("Stamina", |l| l.t("attr.stamina")),
                                        format!("{} / {}", cur_stam, eff_max_stam),
                                    ),
                                    (
                                        loc.as_ref().map_or("Defense", |l| l.t("attr.defense")),
                                        format!("{}", eff_def),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Move Speed", |l| l.t("attr.move_speed")),
                                        format!(
                                            "{}%",
                                            (attrs.move_speed_multiplier
                                                * xp_bonuses.move_speed_mult
                                                * 100.0)
                                                .round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Jump Height", |l| l.t("attr.jump_height")),
                                        format!(
                                            "{:.2}b",
                                            attrs.jump_height_blocks + xp_bonuses.jump_height_bonus
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Step Noise", |l| l.t("attr.footstep_noise")),
                                        format!(
                                            "{}%",
                                            (attrs.footstep_noise_multiplier
                                                * xp_bonuses.footstep_noise_mult
                                                * 100.0)
                                                .round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Swim Speed", |l| l.t("attr.swim_speed")),
                                        format!(
                                            "{}%",
                                            (attrs.swim_speed_multiplier
                                                * xp_bonuses.swim_speed_mult
                                                * 100.0)
                                                .round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Mining Speed", |l| l.t("attr.mining_speed")),
                                        format!(
                                            "{}%",
                                            (attrs.mining_speed_multiplier
                                                * xp_bonuses.mining_speed_mult
                                                * 100.0)
                                                .round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Mining Reach", |l| l.t("attr.reach_bonus")),
                                        format!(
                                            "+{:.2}b",
                                            attrs.reach_bonus_blocks
                                                + xp_bonuses.reach_bonus_blocks
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Cave Vision", |l| l.t("attr.cave_vision")),
                                        format!(
                                            "+{}%",
                                            ((attrs.cave_vision_bonus
                                                + xp_bonuses.cave_vision_bonus)
                                                * 100.0)
                                                .round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref().map_or("Fall Resistance", |l| {
                                            l.t("attr.fall_resistance")
                                        }),
                                        format!(
                                            "+{}%",
                                            ((attrs.fall_damage_reduction
                                                + xp_bonuses.fall_damage_reduction)
                                                .clamp(0.0, 0.90)
                                                * 100.0)
                                                .round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref().map_or("Knockback Res.", |l| {
                                            l.t("attr.knockback_res")
                                        }),
                                        format!(
                                            "+{}%",
                                            ((attrs.knockback_resistance
                                                + xp_bonuses.knockback_resistance)
                                                .clamp(0.0, 0.85)
                                                * 100.0)
                                                .round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Cold Resistance", |l| l.t("attr.cold_res")),
                                        format!(
                                            "+{}%",
                                            ((attrs.cold_resistance + xp_bonuses.cold_resistance)
                                                .clamp(0.0, 0.90)
                                                * 100.0)
                                                .round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref()
                                            .map_or("Heat Resistance", |l| l.t("attr.heat_res")),
                                        format!(
                                            "+{}%",
                                            ((attrs.heat_resistance + xp_bonuses.heat_resistance)
                                                .clamp(0.0, 0.90)
                                                * 100.0)
                                                .round()
                                                as i32
                                        ),
                                    ),
                                    (
                                        loc.as_ref().map_or("XP Gain", |l| l.t("attr.xp_gain")),
                                        format!(
                                            "+{}%",
                                            ((attrs.xp_gain_multiplier * xp_bonuses.xp_gain_mult
                                                - 1.0)
                                                * 100.0)
                                                .round()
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
                                    TextColor(palette::STONE_TEXT_MUTED),
                                    text_shadow_default(),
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

                // Subtle borderless toggle/pin chevron on the drawer's inner right edge
                left_col
                    .spawn((
                        Button,
                        Hovered::default(),
                        SkillsSidebarToggleBtn,
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(6.0),
                            top: percent(47.0),
                            width: px(24.0),
                            height: px(48.0),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        ZIndex(20),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            SkillsSidebarToggleIcon,
                            Pickable::IGNORE,
                            ImageNode {
                                image: if sidebar_state.pinned_open {
                                    UiIcon::ChevronLeft.load(&asset_server)
                                } else {
                                    UiIcon::ChevronRight.load(&asset_server)
                                },
                                color: if sidebar_state.pinned_open {
                                    palette::TEXT_ACCENT
                                } else {
                                    palette::STONE_TEXT_MUTED
                                },
                                ..default()
                            },
                            Node {
                                width: px(16.0),
                                height: px(16.0),
                                ..default()
                            },
                        ));
                    });
            });

            // 4. Unified Bottom-Right Canvas Controls Bar
            spawn_canvas_controls_bar(
                root,
                &asset_server,
                input_prompts.as_deref(),
                controls.as_deref(),
                loc.as_deref(),
                &make_font,
                CanvasControlsConfig {
                    show_rmb_actions: false,
                    close_action: InputAction::Skills,
                    initial_zoom: canvas_state.zoom,
                },
            );

            // 5. Floating Cursor-Following Skill Tooltip (matching Journal's hover tooltip)
            root.spawn((
                SkillTooltipBox,
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    max_width: px(310.0),
                    padding: UiRect::all(px(12.0)),
                    border: UiRect::all(px(1.5)),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.055, 0.050, 0.072, 0.96)),
                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                GlobalZIndex(900),
                Visibility::Hidden,
            ))
            .with_children(|tip| {
                tip.spawn((
                    Pickable::IGNORE,
                    Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(10.0),
                        ..default()
                    },
                ))
                .with_children(|hdr| {
                    hdr.spawn((
                        SkillTooltipIcon,
                        Pickable::IGNORE,
                        ImageNode::default(),
                        Node {
                            width: px(32.0),
                            height: px(32.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));

                    hdr.spawn((
                        Pickable::IGNORE,
                        Node {
                            flex_grow: 1.0,
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(2.0),
                            ..default()
                        },
                    ))
                    .with_children(|titles| {
                        titles.spawn((
                            SkillTooltipTitle,
                            Pickable::IGNORE,
                            Text::new(""),
                            make_font(14.5),
                            TextColor(palette::TEXT_SILVER_BRIGHT),
                            text_shadow_default(),
                        ));
                        titles.spawn((
                            SkillTooltipMeta,
                            Pickable::IGNORE,
                            Text::new(""),
                            make_font(11.0),
                            TextColor(palette::TEXT_ACCENT),
                        ));
                    });
                });

                tip.spawn((
                    Pickable::IGNORE,
                    Node {
                        width: percent(100.0),
                        height: px(1.0),
                        ..default()
                    },
                    BackgroundColor(palette::PANEL_BORDER_SUBTLE),
                ));

                tip.spawn((
                    SkillTooltipDesc,
                    Pickable::IGNORE,
                    Text::new(""),
                    make_font(12.5),
                    TextColor(palette::TEXT_PRIMARY),
                ));

                tip.spawn((
                    Pickable::IGNORE,
                    Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(6.0),
                        ..default()
                    },
                ))
                .with_children(|foot| {
                    foot.spawn((
                        SkillTooltipFootIcon,
                        Pickable::IGNORE,
                        ImageNode {
                            image: UiIcon::Lock.load(&asset_server),
                            color: palette::TEXT_MUTED,
                            ..default()
                        },
                        Node {
                            width: px(12.0),
                            height: px(12.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));
                    foot.spawn((
                        SkillTooltipFootText,
                        Pickable::IGNORE,
                        Text::new(cost_display),
                        make_font(11.5),
                        TextColor(palette::TEXT_MUTED),
                    ));
                });
            });
        });
}
