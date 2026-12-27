use super::*;
use bevy::{
    picking::{Pickable, hover::Hovered},
    prelude::*,
    text::FontSize,
    ui::UiTransform,
    ui_widgets::Button,
};

use crate::{
    core::{
        AppFont, ControlSettings, InputAction, InputPromptAtlas, Localization, text_shadow_default,
    },
    menu::{
        ThemedButton,
        menu_bar::MENU_BAR_HEIGHT,
        theme::{
            CanvasControlsConfig, DarkFantasyUiKit, UiIcon, palette, spawn_canvas_controls_bar,
            spawn_left_docked_stone_sidebar_bg, spawn_nine_slice_card, spawn_ui_icon,
        },
    },
    player::{GameMode, Player},
    world::VOXEL_SIZE,
};

pub(super) fn spawn_world_map_ui(
    mut commands: Commands,
    mut map_state: ResMut<WorldMapState>,
    mut waypoints: ResMut<WorldWaypoints>,
    mut ctx_menu: ResMut<WorldMapContextMenu>,
    mut sidebar_state: ResMut<WorldMapSidebarState>,
    layers: Res<WorldMapLayers>,
    game_mode: Option<Res<GameMode>>,
    player_query: Query<&Transform, With<Player>>,
    asset_server: Res<AssetServer>,
    kit: Res<DarkFantasyUiKit>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<Localization>>,
    input_prompts: Option<Res<InputPromptAtlas>>,
    controls: Option<Res<ControlSettings>>,
) {
    sidebar_state.hover_expanded = false;
    sidebar_state.suppress_hover_until_leave = false;
    sidebar_state.collapse_grace = 0.0;
    sidebar_state.anim_t = if sidebar_state.pinned_open { 1.0 } else { 0.0 };
    let initial_left = -MAP_SIDEBAR_HIDDEN_OFFSET * (1.0 - sidebar_state.anim_t);
    let font_handle = app_font.as_ref().map(|f| f.source()).unwrap_or_default();
    let make_font = |size: f32| TextFont {
        font: font_handle.clone(),
        font_size: FontSize::Px(size),
        ..default()
    };
    let t = |key: &str, fallback: &str| -> String {
        loc.as_ref()
            .map_or_else(|| fallback.to_string(), |l| l.t(key).to_string())
    };

    if let Ok(player_transform) = player_query.single() {
        let p = player_transform.translation;
        map_state.center = Vec2::new(p.x / VOXEL_SIZE, p.z / VOXEL_SIZE);
    }
    map_state.last_drawn_center = Vec2::splat(999_999.0);
    waypoints.ui_dirty = true;
    waypoints.placing_mode = false;
    ctx_menu.open = false;

    let is_creative = game_mode
        .as_ref()
        .is_some_and(|m| **m == GameMode::Creative);
    let on_str = t("map.state.on", "ON");
    let off_str = t("map.state.off", "OFF");

    commands
        .spawn((
            WorldMapRoot,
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
            BackgroundColor(palette::PANEL_INNER_BG),
            ZIndex(250),
        ))
        .with_children(|root| {
            // Left / Main Interactive Full-Height World Map Viewport
            root.spawn((
                WorldMapFrame,
                WorldMapViewport,
                Node {
                    flex_grow: 1.0,
                    height: percent(100.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                ZIndex(5),
            ))
            .with_children(|viewport| {
                // Terrain Render Texture
                viewport.spawn((
                    Pickable::IGNORE,
                    ImageNode {
                        image: map_state.terrain_image.clone(),
                        image_mode: NodeImageMode::Stretch,
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(0.0),
                        width: percent(100.0),
                        height: percent(100.0),
                        ..default()
                    },
                    ZIndex(1),
                ));

                // Waypoint Pins Container (populated dynamically by rebuild_waypoint_ui_if_dirty)
                viewport.spawn((
                    WorldMapWaypointPinsContainer,
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(0.0),
                        width: percent(100.0),
                        height: percent(100.0),
                        ..default()
                    },
                    ZIndex(20),
                ));

                // Player Directional Red Marker
                let half_m = WORLD_MARKER_SIZE / 2.0;
                viewport.spawn((
                    WorldMapPlayerMarker,
                    Pickable::IGNORE,
                    ImageNode {
                        image: map_state.marker_image.clone(),
                        image_mode: NodeImageMode::Stretch,
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(WORLD_MARKER_SIZE),
                        height: px(WORLD_MARKER_SIZE),
                        left: percent(50.0),
                        top: percent(50.0),
                        margin: UiRect {
                            left: px(-half_m),
                            top: px(-half_m),
                            ..default()
                        },
                        ..default()
                    },
                    UiTransform::IDENTITY,
                    Visibility::Visible,
                    ZIndex(30),
                ));

                // Cursor-following Waypoint Placement Ghost Pin
                let ghost_size = 26.0;
                viewport.spawn((
                    WorldMapPlacementGhost,
                    Pickable::IGNORE,
                    ImageNode {
                        image: asset_server.load(waypoints.selected_kind.icon_path()),
                        image_mode: NodeImageMode::Stretch,
                        color: Color::srgba(1.0, 1.0, 1.0, 0.90),
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(ghost_size),
                        height: px(ghost_size),
                        left: px(0.0),
                        top: px(0.0),
                        margin: UiRect {
                            left: px(-ghost_size * 0.5),
                            top: px(-ghost_size * 0.5),
                            ..default()
                        },
                        ..default()
                    },
                    Visibility::Hidden,
                    ZIndex(55),
                ));

                // Floating Right-Click Context Menu
                viewport
                    .spawn((
                        MapContextMenuRoot,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            top: px(0.0),
                            width: px(220.0),
                            padding: UiRect::all(px(10.0)),
                            display: Display::None,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(5.0),
                            ..default()
                        },
                        ZIndex(60),
                    ))
                    .with_children(|ctx| {
                        spawn_nine_slice_card(ctx, &kit);
                        ctx.spawn((
                            MapContextMenuCoordsText,
                            Pickable::IGNORE,
                            Text::new("X: 0  Z: 0"),
                            make_font(12.0),
                            TextColor(palette::TEXT_MUTED),
                            Node {
                                margin: UiRect::axes(px(6.0), px(2.0)),
                                ..default()
                            },
                            ZIndex(2),
                        ));

                        let ctx_actions: Vec<(MapContextAction, String, Color)> = if is_creative {
                            vec![
                                (
                                    MapContextAction::AddWaypoint,
                                    t("map.ctx.add_waypoint", "+ Add Waypoint Here"),
                                    palette::TEXT_ACCENT,
                                ),
                                (
                                    MapContextAction::Teleport,
                                    t("map.ctx.teleport", "Teleport Here (Creative)"),
                                    Color::srgb(0.45, 0.88, 0.98),
                                ),
                                (
                                    MapContextAction::Cancel,
                                    t("map.ctx.cancel", "Cancel"),
                                    palette::TEXT_MUTED,
                                ),
                            ]
                        } else {
                            vec![
                                (
                                    MapContextAction::AddWaypoint,
                                    t("map.ctx.add_waypoint", "+ Add Waypoint Here"),
                                    palette::TEXT_ACCENT,
                                ),
                                (
                                    MapContextAction::Cancel,
                                    t("map.ctx.cancel", "Cancel"),
                                    palette::TEXT_MUTED,
                                ),
                            ]
                        };

                        for (act, label, col) in ctx_actions {
                            let theme = ThemedButton::subtle();
                            ctx.spawn((
                                Button,
                                Hovered::default(),
                                act,
                                theme,
                                Node {
                                    width: percent(100.0),
                                    height: px(32.0),
                                    padding: UiRect::horizontal(px(10.0)),
                                    border: UiRect::all(px(1.0)),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::FlexStart,
                                    ..default()
                                },
                                BackgroundColor(theme.normal_bg),
                                BorderColor::all(theme.normal_border),
                                ZIndex(2),
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    Pickable::IGNORE,
                                    Text::new(label),
                                    make_font(13.0),
                                    TextColor(col),
                                    text_shadow_default(),
                                ));
                            });
                        }
                    });
            });

            // Unified bottom-right canvas controls bar (Kenney input prompts + zoom/reset controls)
            spawn_canvas_controls_bar(
                root,
                &asset_server,
                input_prompts.as_deref(),
                controls.as_deref(),
                loc.as_deref(),
                &make_font,
                CanvasControlsConfig {
                    show_rmb_actions: true,
                    close_action: InputAction::WorldMap,
                    initial_zoom: map_state.zoom,
                },
            );

            // Stationary Left Collapsed Strip (aged weathered parchment matching Skills/Journal/Quests)
            root.spawn((
                WorldMapSidebarCollapsedStrip,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    bottom: px(0.0),
                    width: px(MAP_SIDEBAR_COLLAPSED_WIDTH),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::top(px(22.0)),
                    row_gap: px(12.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ZIndex(9),
            ))
            .with_children(|strip| {
                spawn_left_docked_stone_sidebar_bg(strip, &kit);

                strip.spawn((
                    Pickable::IGNORE,
                    ImageNode {
                        image: UiIcon::Globe.load(&asset_server),
                        color: palette::TEXT_SILVER_BRIGHT,
                        ..default()
                    },
                    Node {
                        width: px(24.0),
                        height: px(24.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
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
                    WorldMapSidebarStripArrow,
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

            // Zero-reflow Sliding Full Overlay Map Sidebar (Left-Docked, weathered parchment deckled edge)
            root.spawn((
                WorldMapSidebarDrawer,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(initial_left),
                    top: px(0.0),
                    bottom: px(0.0),
                    width: px(MAP_SIDEBAR_EXPANDED_WIDTH),
                    min_width: px(MAP_SIDEBAR_EXPANDED_WIDTH),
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
            .with_children(|drawer| {
                spawn_left_docked_stone_sidebar_bg(drawer, &kit);

                drawer
                    .spawn((
                        Node {
                            width: px(MAP_SIDEBAR_EXPANDED_WIDTH),
                            min_width: px(MAP_SIDEBAR_EXPANDED_WIDTH),
                            flex_shrink: 0.0,
                            height: percent(100.0),
                            padding: UiRect::new(px(20.0), px(30.0), px(20.0), px(20.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(14.0),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        ZIndex(2),
                    ))
                    .with_children(|sidebar| {
                        // Quick Actions
                        sidebar
                            .spawn((
                                Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(8.0),
                                    ..default()
                                },
                                ZIndex(2),
                            ))
                            .with_children(|actions| {
                                actions.spawn((
                                    Text::new(t("map.tools", "MAP TOOLS").to_uppercase()),
                                    make_font(12.0),
                                    TextColor(palette::STONE_TEXT_MUTED),
                                    text_shadow_default(),
                                ));

                                let btn_theme = ThemedButton::subtle();

                                actions
                                    .spawn((
                                        Button,
                                        Hovered::default(),
                                        WorldMapAction::CreateWaypoint,
                                        btn_theme,
                                        BackgroundColor(btn_theme.normal_bg),
                                        BorderColor::all(palette::ACCENT_LINE),
                                        Node {
                                            width: percent(100.0),
                                            height: px(36.0),
                                            border: UiRect::all(px(1.5)),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                    ))
                                    .with_children(|btn| {
                                        btn.spawn((
                                            Pickable::IGNORE,
                                            Text::new(t("map.new_waypoint", "+ New Waypoint")),
                                            make_font(14.0),
                                            TextColor(palette::TEXT_ACCENT),
                                            text_shadow_default(),
                                        ));
                                    });

                                actions
                                    .spawn((
                                        Button,
                                        Hovered::default(),
                                        WorldMapAction::CenterPlayer,
                                        btn_theme,
                                        BackgroundColor(btn_theme.normal_bg),
                                        BorderColor::all(btn_theme.normal_border),
                                        Node {
                                            width: percent(100.0),
                                            height: px(34.0),
                                            border: UiRect::all(px(1.5)),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                    ))
                                    .with_children(|btn| {
                                        btn.spawn((
                                            Pickable::IGNORE,
                                            Text::new(t("map.center_player", "Center on Player")),
                                            make_font(13.0),
                                            TextColor(palette::TEXT_PRIMARY),
                                            text_shadow_default(),
                                        ));
                                    });
                            });

                        // Waypoint Icon Picker Row (7 icon types)
                        sidebar
                            .spawn((
                                Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(6.0),
                                    ..default()
                                },
                                ZIndex(2),
                            ))
                            .with_children(|picker_sec| {
                                picker_sec.spawn((
                                    Text::new(
                                        t("map.waypoint_icon", "WAYPOINT ICON").to_uppercase(),
                                    ),
                                    make_font(11.0),
                                    TextColor(palette::STONE_TEXT_MUTED),
                                    text_shadow_default(),
                                ));

                                picker_sec
                                    .spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|row| {
                                        for kind in WaypointKind::ALL {
                                            let is_sel = kind == waypoints.selected_kind;
                                            let icon = asset_server.load(kind.icon_path());
                                            row.spawn((
                                                Button,
                                                Hovered::default(),
                                                WaypointIconPickerButton(kind),
                                                Node {
                                                    width: px(34.0),
                                                    height: px(34.0),
                                                    border: UiRect::all(px(1.5)),
                                                    display: Display::Flex,
                                                    align_items: AlignItems::Center,
                                                    justify_content: JustifyContent::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(if is_sel {
                                                    palette::BTN_HOVER_BG
                                                } else {
                                                    palette::PANEL_INNER_BG
                                                }),
                                                BorderColor::all(if is_sel {
                                                    palette::ACCENT_LINE
                                                } else {
                                                    palette::PANEL_BORDER_SUBTLE
                                                }),
                                            ))
                                            .with_children(|btn| {
                                                btn.spawn((
                                                    Pickable::IGNORE,
                                                    ImageNode {
                                                        image: icon,
                                                        image_mode: NodeImageMode::Stretch,
                                                        ..default()
                                                    },
                                                    Node {
                                                        width: px(20.0),
                                                        height: px(20.0),
                                                        ..default()
                                                    },
                                                ));
                                            });
                                        }
                                    });
                            });

                        // Waypoints List (dynamic & scrollable)
                        sidebar
                            .spawn((
                                Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(6.0),
                                    flex_grow: 1.0,
                                    min_height: px(120.0),
                                    max_height: px(280.0),
                                    ..default()
                                },
                                ZIndex(2),
                            ))
                            .with_children(|wps| {
                                wps.spawn((
                                    Text::new(t("map.waypoints", "WAYPOINTS").to_uppercase()),
                                    make_font(11.0),
                                    TextColor(palette::STONE_TEXT_MUTED),
                                    text_shadow_default(),
                                ));

                                wps.spawn((
                                    WorldMapWaypointListContainer,
                                    Hovered::default(),
                                    ScrollPosition::default(),
                                    Node {
                                        width: percent(100.0),
                                        flex_grow: 1.0,
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(5.0),
                                        overflow: Overflow::scroll_y(),
                                        ..default()
                                    },
                                ));
                            });

                        // Spacer pushing Layers & Coordinates to the bottom of the sidebar
                        sidebar.spawn(Node {
                            flex_grow: 1.0,
                            ..default()
                        });

                        // Functional Map Layers & Filters (docked above coordinates box)
                        sidebar
                            .spawn((
                                Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(6.0),
                                    ..default()
                                },
                                ZIndex(2),
                            ))
                            .with_children(|layer_sec| {
                                layer_sec.spawn((
                                    Text::new(t("map.layers", "LAYERS & FILTERS").to_uppercase()),
                                    make_font(11.0),
                                    TextColor(palette::STONE_TEXT_MUTED),
                                    text_shadow_default(),
                                ));

                                {
                                    let overlay_label = t(
                                        layers.overlay_mode.loc_key(),
                                        layers.overlay_mode.fallback_label(),
                                    );
                                    let overlay_active =
                                        layers.overlay_mode != MapOverlayMode::Terrain;
                                    layer_sec
                                        .spawn((
                                            Button,
                                            Hovered::default(),
                                            WorldMapLayerKind::OverlayMode,
                                            Node {
                                                width: percent(100.0),
                                                height: px(32.0),
                                                padding: UiRect::horizontal(px(10.0)),
                                                border: UiRect::all(px(1.5)),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(palette::PANEL_INNER_BG),
                                            BorderColor::all(palette::ACCENT_LINE),
                                        ))
                                        .with_children(|row| {
                                            row.spawn((
                                                Pickable::IGNORE,
                                                Text::new(t("map.layer.overlay", "Atlas Overlay")),
                                                make_font(12.0),
                                                TextColor(palette::TEXT_PRIMARY),
                                            ));
                                            row.spawn((
                                                Pickable::IGNORE,
                                                LayerStateText(WorldMapLayerKind::OverlayMode),
                                                Text::new(overlay_label),
                                                make_font(11.0),
                                                TextColor(if overlay_active {
                                                    palette::TEXT_ACCENT
                                                } else {
                                                    palette::TEXT_MUTED
                                                }),
                                            ));
                                        });
                                }

                                let layer_defs = [
                                    (
                                        WorldMapLayerKind::PlayerMarker,
                                        t("map.layer.player_marker", "Player Marker"),
                                        layers.show_player_marker,
                                    ),
                                    (
                                        WorldMapLayerKind::Waypoints,
                                        t("map.layer.waypoints", "Waypoints"),
                                        layers.show_waypoints,
                                    ),
                                    (
                                        WorldMapLayerKind::ChunkGrid,
                                        t("map.layer.chunk_grid", "Chunk Grid (16x16)"),
                                        layers.show_chunk_grid,
                                    ),
                                    (
                                        WorldMapLayerKind::DayNight,
                                        t("map.layer.day_night", "Day / Night Lighting"),
                                        layers.follow_day_night,
                                    ),
                                    (
                                        WorldMapLayerKind::Elevation,
                                        t("map.layer.elevation", "Elevation Contours"),
                                        layers.show_elevation,
                                    ),
                                ];

                                for (kind, name, enabled) in layer_defs {
                                    layer_sec
                                        .spawn((
                                            Button,
                                            Hovered::default(),
                                            kind,
                                            Node {
                                                width: percent(100.0),
                                                height: px(30.0),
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
                                                Pickable::IGNORE,
                                                Text::new(name),
                                                make_font(12.0),
                                                TextColor(palette::TEXT_PRIMARY),
                                            ));
                                            row.spawn((
                                                Pickable::IGNORE,
                                                LayerStateText(kind),
                                                Text::new(if enabled {
                                                    on_str.clone()
                                                } else {
                                                    off_str.clone()
                                                }),
                                                make_font(11.0),
                                                TextColor(if enabled {
                                                    palette::TEXT_ACCENT
                                                } else {
                                                    palette::TEXT_MUTED
                                                }),
                                            ));
                                        });
                                }
                            });

                        sidebar
                            .spawn((
                                Node {
                                    width: percent(100.0),
                                    height: px(96.0),
                                    flex_shrink: 0.0,
                                    padding: UiRect::all(px(12.0)),
                                    border: UiRect::all(px(1.0)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(6.0),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_INNER_BG),
                                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ZIndex(2),
                            ))
                            .with_children(|coords| {
                                coords.spawn((
                                    WorldMapInfoText,
                                    Text::new("Player: X: 0 Y: 0 Z: 0"),
                                    make_font(13.0),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));
                                coords.spawn((
                                    WorldMapCursorText,
                                    Text::new("Cursor: X: 0 Z: 0 | Zoom: 1.00x"),
                                    make_font(12.0),
                                    TextColor(palette::TEXT_MUTED),
                                    text_shadow_default(),
                                ));
                            });
                    });

                // Subtle borderless toggle/pin chevron on the drawer's inner right edge
                drawer
                    .spawn((
                        Button,
                        Hovered::default(),
                        WorldMapSidebarToggleBtn,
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
                            WorldMapSidebarToggleIcon,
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
        });
}

#[derive(Component)]
pub(super) struct WaypointLabelText {
    pub(super) id: u32,
    pub(super) is_pin: bool,
}

pub(super) fn rebuild_waypoint_ui_if_dirty(
    mut commands: Commands,
    mut waypoints: ResMut<WorldWaypoints>,
    asset_server: Res<AssetServer>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<Localization>>,
    pins_q: Query<(Entity, Option<&Children>), With<WorldMapWaypointPinsContainer>>,
    list_q: Query<(Entity, Option<&Children>), With<WorldMapWaypointListContainer>>,
) {
    if !waypoints.ui_dirty {
        return;
    }
    waypoints.ui_dirty = false;

    let font_handle = app_font.as_ref().map(|f| f.source()).unwrap_or_default();
    let make_font = |size: f32| TextFont {
        font: font_handle.clone(),
        font_size: FontSize::Px(size),
        ..default()
    };

    // 1. Rebuild pins on the map viewport
    let half_pin = WAYPOINT_PIN_SIZE * 0.5;
    for (container, children) in &pins_q {
        if let Some(children) = children {
            for child in children.iter() {
                commands.entity(child).despawn();
            }
        }
        commands.entity(container).with_children(|pins| {
            for wp in &waypoints.waypoints {
                let icon = asset_server.load(wp.kind.icon_path());
                pins.spawn((
                    WorldMapWaypointPin {
                        world_x: wp.x,
                        world_z: wp.z,
                    },
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(50.0),
                        top: percent(50.0),
                        margin: UiRect {
                            left: px(-half_pin),
                            top: px(-half_pin),
                            ..default()
                        },
                        display: Display::Flex,
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(2.0),
                        ..default()
                    },
                    Visibility::Hidden,
                ))
                .with_children(|pin| {
                    pin.spawn((
                        Pickable::IGNORE,
                        ImageNode {
                            image: icon,
                            image_mode: NodeImageMode::Stretch,
                            ..default()
                        },
                        Node {
                            width: px(WAYPOINT_PIN_SIZE),
                            height: px(WAYPOINT_PIN_SIZE),
                            ..default()
                        },
                    ));
                    pin.spawn((
                        Pickable::IGNORE,
                        WaypointLabelText {
                            id: wp.id,
                            is_pin: true,
                        },
                        Text::new(wp.name.clone()),
                        make_font(10.0),
                        TextColor(palette::TEXT_PRIMARY),
                        text_shadow_default(),
                    ));
                });
            }
        });
    }

    // 2. Rebuild waypoint list in the sidebar
    let empty_text = loc
        .as_ref()
        .map_or("No waypoints yet. Right-click the map to add one.", |l| {
            l.t("map.no_waypoints")
        });

    for (container, children) in &list_q {
        if let Some(children) = children {
            for child in children.iter() {
                commands.entity(child).despawn();
            }
        }
        commands.entity(container).with_children(|list| {
            if waypoints.waypoints.is_empty() {
                list.spawn((
                    Text::new(empty_text),
                    make_font(11.0),
                    TextColor(palette::STONE_TEXT_MUTED),
                    text_shadow_default(),
                ));
                return;
            }

            for wp in &waypoints.waypoints {
                let icon = asset_server.load(wp.kind.icon_path());
                let is_editing = waypoints.editing_id == Some(wp.id);
                let display_title = if is_editing {
                    format!("{}_", wp.name)
                } else {
                    wp.name.clone()
                };

                list.spawn((
                    Node {
                        width: percent(100.0),
                        flex_shrink: 0.0,
                        padding: UiRect::axes(px(8.0), px(6.0)),
                        border: UiRect::all(px(1.0)),
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: px(6.0),
                        ..default()
                    },
                    BackgroundColor(if is_editing {
                        palette::BTN_HOVER_BG
                    } else {
                        palette::PANEL_INNER_BG
                    }),
                    BorderColor::all(if is_editing {
                        palette::ACCENT_LINE
                    } else {
                        palette::PANEL_BORDER_SUBTLE
                    }),
                ))
                .with_children(|row| {
                    row.spawn((
                        Button,
                        Hovered::default(),
                        WaypointFocusButton { x: wp.x, z: wp.z },
                        Node {
                            flex_grow: 1.0,
                            display: Display::Flex,
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: px(6.0),
                            ..default()
                        },
                    ))
                    .with_children(|focus| {
                        focus
                            .spawn(Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: px(6.0),
                                ..default()
                            })
                            .with_children(|left| {
                                left.spawn((
                                    Pickable::IGNORE,
                                    ImageNode {
                                        image: icon,
                                        image_mode: NodeImageMode::Stretch,
                                        ..default()
                                    },
                                    Node {
                                        width: px(16.0),
                                        height: px(16.0),
                                        ..default()
                                    },
                                ));
                                left.spawn((
                                    Pickable::IGNORE,
                                    WaypointLabelText {
                                        id: wp.id,
                                        is_pin: false,
                                    },
                                    Text::new(display_title),
                                    make_font(12.0),
                                    TextColor(if is_editing {
                                        palette::TEXT_ACCENT
                                    } else {
                                        palette::TEXT_PRIMARY
                                    }),
                                ));
                            });

                        focus.spawn((
                            Pickable::IGNORE,
                            Text::new(format!("{}, {}", wp.x, wp.z)),
                            make_font(11.0),
                            TextColor(palette::TEXT_MUTED),
                        ));
                    });

                    // Rename button
                    row.spawn((
                        Button,
                        Hovered::default(),
                        WaypointRenameButton(wp.id),
                        Node {
                            width: px(20.0),
                            height: px(20.0),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(if is_editing {
                            palette::ACCENT_LINE
                        } else {
                            Color::srgba(0.18, 0.22, 0.30, 0.75)
                        }),
                    ))
                    .with_children(|ren| {
                        spawn_ui_icon(
                            ren,
                            &asset_server,
                            UiIcon::Edit,
                            12.0,
                            if is_editing {
                                Color::srgb(0.08, 0.08, 0.10)
                            } else {
                                palette::TEXT_PRIMARY
                            },
                        );
                    });

                    // Delete button
                    row.spawn((
                        Button,
                        Hovered::default(),
                        WaypointDeleteButton(wp.id),
                        Node {
                            width: px(20.0),
                            height: px(20.0),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.28, 0.12, 0.14, 0.70)),
                    ))
                    .with_children(|del| {
                        spawn_ui_icon(
                            del,
                            &asset_server,
                            UiIcon::Trash,
                            12.0,
                            Color::srgb(0.96, 0.65, 0.65),
                        );
                    });
                });
            }
        });
    }
}
