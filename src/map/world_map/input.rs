use super::*;
use bevy::{
    input::{keyboard::KeyboardInput, mouse::AccumulatedMouseScroll},
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::Button,
    window::PrimaryWindow,
};

use crate::{
    core::Localization,
    menu::{CursorMode, MenuState, ThemedButton, theme::palette},
    player::{GameMode, Player, PlayerMotion},
    world::{VOXEL_SIZE, Voxel},
};

use super::super::cache::MapCache;

pub(super) fn handle_world_map_sidebar_buttons(
    mut buttons_query: Query<
        (
            &Hovered,
            Has<bevy::ui::Pressed>,
            &WorldMapAction,
            &ThemedButton,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (
            With<Button>,
            Without<WaypointIconPickerButton>,
            Without<WorldMapLayerKind>,
        ),
    >,
    mut picker_query: Query<
        (
            &Hovered,
            &WaypointIconPickerButton,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (
            With<Button>,
            Without<WorldMapAction>,
            Without<WorldMapLayerKind>,
        ),
    >,
    mut layer_query: Query<
        (&Hovered, &WorldMapLayerKind, &mut BackgroundColor),
        (
            With<Button>,
            Without<WorldMapAction>,
            Without<WaypointIconPickerButton>,
        ),
    >,
    mut layer_text_query: Query<(&LayerStateText, &mut Text, &mut TextColor)>,
    focus_query: Query<(&Hovered, &WaypointFocusButton), With<Button>>,
    rename_query: Query<(&Hovered, &WaypointRenameButton), With<Button>>,
    delete_query: Query<(&Hovered, &WaypointDeleteButton), With<Button>>,
    mouse: Res<ButtonInput<MouseButton>>,
    player_query: Query<&Transform, With<Player>>,
    loc: Option<Res<Localization>>,
    mut local_config: Option<ResMut<crate::core::config::LocalConfig>>,
    mut map_state: ResMut<WorldMapState>,
    mut waypoints: ResMut<WorldWaypoints>,
    mut layers: ResMut<WorldMapLayers>,
) {
    let clicked = mouse.just_pressed(MouseButton::Left);

    // 1. Primary action buttons
    for (hovered, is_pressed, action, theme, mut bg, mut border) in &mut buttons_query {
        let (next_bg, next_border_raw) = theme.colors(hovered.get(), is_pressed);
        let (target_bg, target_border) =
            if *action == WorldMapAction::CreateWaypoint && waypoints.placing_mode {
                (
                    Color::srgba(0.32, 0.26, 0.10, 0.92),
                    BorderColor::all(palette::TEXT_ACCENT),
                )
            } else if *action != WorldMapAction::CreateWaypoint {
                (next_bg, BorderColor::all(next_border_raw))
            } else {
                (next_bg, BorderColor::all(palette::ACCENT_LINE))
            };
        if bg.0 != target_bg {
            bg.0 = target_bg;
        }
        if *border != target_border {
            *border = target_border;
        }
        if hovered.get() && clicked {
            match action {
                WorldMapAction::CenterPlayer => {
                    if let Ok(t) = player_query.single() {
                        let p = t.translation;
                        map_state.center = Vec2::new(p.x / VOXEL_SIZE, p.z / VOXEL_SIZE);
                    }
                }
                WorldMapAction::CreateWaypoint => {
                    waypoints.placing_mode = !waypoints.placing_mode;
                }
            }
        }
    }

    // 2. Waypoint icon picker
    for (hovered, picker, mut bg, mut border) in &mut picker_query {
        if hovered.get() && clicked {
            waypoints.selected_kind = picker.0;
        }
        let is_sel = picker.0 == waypoints.selected_kind;
        let next_bg = if is_sel || hovered.get() {
            palette::BTN_HOVER_BG
        } else {
            palette::PANEL_INNER_BG
        };
        let next_border = BorderColor::all(if is_sel || hovered.get() {
            palette::ACCENT_LINE
        } else {
            palette::PANEL_BORDER_SUBTLE
        });
        if bg.0 != next_bg {
            bg.0 = next_bg;
        }
        if *border != next_border {
            *border = next_border;
        }
    }

    // 3. Waypoint rename, focus & delete
    if clicked {
        for (hovered, ren) in &rename_query {
            if hovered.get() {
                if waypoints.editing_id == Some(ren.0) {
                    waypoints.editing_id = None;
                } else {
                    waypoints.edit_cursor = waypoints
                        .waypoints
                        .iter()
                        .find(|w| w.id == ren.0)
                        .map_or(0, |w| w.name.chars().count());
                    waypoints.editing_id = Some(ren.0);
                }
                waypoints.ui_dirty = true;
                return;
            }
        }
        for (hovered, del) in &delete_query {
            if hovered.get() {
                waypoints.remove(del.0);
                return;
            }
        }
        for (hovered, focus) in &focus_query {
            if hovered.get() {
                map_state.center = Vec2::new(focus.x as f32, focus.z as f32);
                return;
            }
        }
    }

    // 4. Functional layer toggles
    let mut layer_changed = false;
    for (hovered, kind, mut bg) in &mut layer_query {
        bg.0 = if hovered.get() {
            palette::BTN_HOVER_BG
        } else {
            palette::PANEL_INNER_BG
        };
        if hovered.get() && clicked {
            match kind {
                WorldMapLayerKind::OverlayMode => {
                    layers.overlay_mode = layers.overlay_mode.next();
                }
                WorldMapLayerKind::PlayerMarker => {
                    layers.show_player_marker = !layers.show_player_marker
                }
                WorldMapLayerKind::Waypoints => layers.show_waypoints = !layers.show_waypoints,
                WorldMapLayerKind::ChunkGrid => layers.show_chunk_grid = !layers.show_chunk_grid,
                WorldMapLayerKind::DayNight => layers.follow_day_night = !layers.follow_day_night,
                WorldMapLayerKind::Elevation => layers.show_elevation = !layers.show_elevation,
            }
            layer_changed = true;
        }
    }

    if layer_changed {
        if let Some(ref mut cfg) = local_config {
            cfg.map_show_player_marker = layers.show_player_marker;
            cfg.map_show_waypoints = layers.show_waypoints;
            cfg.map_show_chunk_grid = layers.show_chunk_grid;
            cfg.map_follow_day_night = layers.follow_day_night;
            cfg.map_show_elevation = layers.show_elevation;
            cfg.save_debounced();
        }
        let on_str = loc.as_ref().map_or("ON", |l| l.t("map.state.on"));
        let off_str = loc.as_ref().map_or("OFF", |l| l.t("map.state.off"));
        for (tag, mut text, mut col) in &mut layer_text_query {
            if tag.0 == WorldMapLayerKind::OverlayMode {
                let label = loc.as_ref().map_or_else(
                    || layers.overlay_mode.fallback_label().to_string(),
                    |l| l.t(layers.overlay_mode.loc_key()).to_string(),
                );
                text.0 = label;
                col.0 = if layers.overlay_mode != MapOverlayMode::Terrain {
                    palette::TEXT_ACCENT
                } else {
                    palette::TEXT_MUTED
                };
                continue;
            }
            let enabled = match tag.0 {
                WorldMapLayerKind::OverlayMode => true,
                WorldMapLayerKind::PlayerMarker => layers.show_player_marker,
                WorldMapLayerKind::Waypoints => layers.show_waypoints,
                WorldMapLayerKind::ChunkGrid => layers.show_chunk_grid,
                WorldMapLayerKind::DayNight => layers.follow_day_night,
                WorldMapLayerKind::Elevation => layers.show_elevation,
            };
            text.0 = if enabled {
                on_str.to_string()
            } else {
                off_str.to_string()
            };
            col.0 = if enabled {
                palette::TEXT_ACCENT
            } else {
                palette::TEXT_MUTED
            };
        }
    }
}

pub(super) fn handle_context_menu_buttons(
    mut ctx_menu: ResMut<WorldMapContextMenu>,
    mut ctx_root_q: Query<&mut Node, With<MapContextMenuRoot>>,
    mut ctx_coords_q: Query<&mut Text, With<MapContextMenuCoordsText>>,
    mut ctx_buttons_q: Query<
        (
            &Hovered,
            Has<bevy::ui::Pressed>,
            &MapContextAction,
            &ThemedButton,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Button>,
    >,
    mouse: Res<ButtonInput<MouseButton>>,
    game_mode: Option<Res<GameMode>>,
    map_cache: Res<MapCache>,
    loc: Option<Res<Localization>>,
    mut waypoints: ResMut<WorldWaypoints>,
    mut player_q: Query<(&mut Transform, &mut PlayerMotion), With<Player>>,
    mut next_state: ResMut<NextState<MenuState>>,
) {
    let clicked = mouse.just_pressed(MouseButton::Left);

    if ctx_menu.open {
        let mut any_ctx_hovered = false;
        for (hovered, is_pressed, action, theme, mut bg, mut border) in &mut ctx_buttons_q {
            if hovered.get() {
                any_ctx_hovered = true;
            }
            let (next_bg, next_border_raw) = theme.colors(hovered.get(), is_pressed);
            let next_border = BorderColor::all(next_border_raw);
            if bg.0 != next_bg {
                bg.0 = next_bg;
            }
            if *border != next_border {
                *border = next_border;
            }

            if hovered.get() && clicked {
                match action {
                    MapContextAction::AddWaypoint => {
                        waypoints.add(loc.as_deref(), ctx_menu.world_x, ctx_menu.world_z);
                        ctx_menu.open = false;
                    }
                    MapContextAction::Teleport => {
                        if game_mode
                            .as_ref()
                            .is_some_and(|m| **m == GameMode::Creative)
                            && let Ok((mut tf, mut motion)) = player_q.single_mut()
                        {
                            let wx = ctx_menu.world_x;
                            let wz = ctx_menu.world_z;
                            let col = IVec2::new(wx >> 4, wz >> 4);
                            let lx = (wx & 15) as usize;
                            let lz = (wz & 15) as usize;
                            let target_y = map_cache
                                .get_chunk(col)
                                .map(|c| c.get(lx, lz))
                                .filter(|p| p.voxel != Voxel::Air)
                                .map_or(tf.translation.y, |p| (p.height as f32 + 2.0) * VOXEL_SIZE);

                            tf.translation = Vec3::new(
                                (wx as f32 + 0.5) * VOXEL_SIZE,
                                target_y,
                                (wz as f32 + 0.5) * VOXEL_SIZE,
                            );
                            motion.velocity = Vec3::ZERO;
                            ctx_menu.open = false;
                            next_state.set(MenuState::None);
                        }
                    }
                    MapContextAction::Cancel => {
                        ctx_menu.open = false;
                    }
                }
                break;
            }
        }

        if clicked && !any_ctx_hovered {
            ctx_menu.open = false;
        }
    }

    for mut node in &mut ctx_root_q {
        if ctx_menu.open {
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            let nl = px(ctx_menu.viewport_pos.x);
            let nt = px(ctx_menu.viewport_pos.y);
            if node.left != nl {
                node.left = nl;
            }
            if node.top != nt {
                node.top = nt;
            }
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }
    if ctx_menu.open {
        let coord_str = format!("X: {}   Z: {}", ctx_menu.world_x, ctx_menu.world_z);
        for mut txt in &mut ctx_coords_q {
            if txt.0 != coord_str {
                txt.0 = coord_str.clone();
            }
        }
    }
}

pub(super) fn handle_waypoint_rename_typing(
    mut key_events: MessageReader<KeyboardInput>,
    mut waypoints: ResMut<WorldWaypoints>,
    mut wp_labels: Query<(&WaypointLabelText, &mut Text)>,
) {
    let Some(edit_id) = waypoints.editing_id else {
        key_events.clear();
        return;
    };

    let mut changed = false;
    let mut stop_editing = false;
    let mut cursor = waypoints.edit_cursor;

    for ev in key_events.read() {
        let mut outcome = crate::menu::text_input::TextInputOutcome::Unchanged;
        if let Some(wp) = waypoints.waypoints.iter_mut().find(|w| w.id == edit_id) {
            outcome = crate::menu::text_input::apply_keyboard_input_with_cursor(
                ev,
                &mut wp.name,
                &mut cursor,
                20,
                false,
            );
        }
        match outcome {
            crate::menu::text_input::TextInputOutcome::Modified
            | crate::menu::text_input::TextInputOutcome::CursorMoved => changed = true,
            crate::menu::text_input::TextInputOutcome::Submitted
            | crate::menu::text_input::TextInputOutcome::Cancelled => stop_editing = true,
            crate::menu::text_input::TextInputOutcome::Unchanged => {}
        }
    }
    waypoints.edit_cursor = cursor;

    if stop_editing {
        if let Some(wp) = waypoints.waypoints.iter_mut().find(|w| w.id == edit_id)
            && wp.name.trim().is_empty()
        {
            wp.name = format!("Waypoint #{}", wp.id);
        }
        waypoints.editing_id = None;
        waypoints.ui_dirty = true;
    } else if changed && let Some(wp) = waypoints.waypoints.iter().find(|w| w.id == edit_id) {
        let (editing_title, _) = crate::menu::text_input::format_text_input_display(
            &wp.name,
            waypoints.edit_cursor,
            true,
            "",
        );
        for (lbl, mut txt) in &mut wp_labels {
            if lbl.id != edit_id {
                continue;
            }
            let target = if lbl.is_pin { &wp.name } else { &editing_title };
            if txt.0 != *target {
                txt.0 = target.clone();
            }
        }
    }
}

pub(super) fn cursor_to_map_coords(
    cursor: Vec2,
    win_scale: f32,
    vp_tf: &UiGlobalTransform,
    vp_node: &ComputedNode,
    map_state: &WorldMapState,
) -> Option<(Vec2, Vec2, i32, i32)> {
    let inv = vp_node.inverse_scale_factor();
    let ui_cursor = cursor * win_scale * inv;
    let vp_size = vp_node.size() * inv;
    let vp_pos = vp_tf.translation * inv - vp_size * 0.5;
    let in_x = ui_cursor.x - vp_pos.x;
    let in_y = ui_cursor.y - vp_pos.y;
    if in_x < 0.0 || in_x > vp_size.x || in_y < 0.0 || in_y > vp_size.y {
        return None;
    }

    let half_w = (WORLD_MAP_WIDTH as f32) * 0.5;
    let half_h = (WORLD_MAP_HEIGHT as f32) * 0.5;
    let tex_aspect = (WORLD_MAP_WIDTH as f32) / (WORLD_MAP_HEIGHT as f32);
    let vp_aspect = vp_size.x / vp_size.y.max(1.0);
    let aspect_scale_x = (vp_aspect / tex_aspect).clamp(0.25, 4.0);
    let safe_zoom = if map_state.zoom.is_finite() {
        map_state.zoom.max(0.02)
    } else {
        1.0
    };
    let zoom_x = safe_zoom / aspect_scale_x;

    let tex_x = in_x / (vp_size.x / WORLD_MAP_WIDTH as f32);
    let tex_y = in_y / (vp_size.y / WORLD_MAP_HEIGHT as f32);
    let wx = (map_state.center.x + (tex_x - half_w) / zoom_x).floor() as i32;
    let wz = (map_state.center.y + (tex_y - half_h) / safe_zoom).floor() as i32;
    Some((Vec2::new(in_x, in_y), vp_size, wx, wz))
}

pub(super) fn update_world_map_sidebar_collapse(
    time: Res<Time<Real>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    ui_scale: Option<Res<UiScale>>,
    asset_server: Option<Res<AssetServer>>,
    map_state: Res<WorldMapState>,
    waypoints: Res<WorldWaypoints>,
    mut state: ResMut<WorldMapSidebarState>,
    mut drawer_q: Query<(&mut Node, &mut Visibility), With<WorldMapSidebarDrawer>>,
    toggle_q: Query<&Hovered, With<WorldMapSidebarToggleBtn>>,
    mut toggle_icon_q: Query<
        &mut ImageNode,
        (
            With<WorldMapSidebarToggleIcon>,
            Without<WorldMapSidebarStripArrow>,
        ),
    >,
    mut strip_arrow_q: Query<
        &mut ImageNode,
        (
            With<WorldMapSidebarStripArrow>,
            Without<WorldMapSidebarToggleIcon>,
        ),
    >,
) {
    let scale = ui_scale.map_or(1.0, |s| s.0).max(0.01);
    let cursor = window
        .as_deref()
        .and_then(|w| w.cursor_position())
        .map(|p| p / scale);

    let (in_strip, in_drawer) = if let Some(c) = cursor {
        let in_body = c.y >= crate::menu::menu_bar::MENU_BAR_HEIGHT;
        (
            in_body && c.x <= MAP_SIDEBAR_COLLAPSED_WIDTH + 10.0,
            in_body && c.x <= MAP_SIDEBAR_EXPANDED_WIDTH + 10.0,
        )
    } else {
        (false, false)
    };

    let toggle_hovered = toggle_q.iter().any(|h| h.get());

    if !in_drawer || (!state.pinned_open && !state.hover_expanded && !in_strip) {
        state.suppress_hover_until_leave = false;
    }

    if mouse.just_pressed(MouseButton::Left)
        && !map_state.is_dragging
        && (toggle_hovered || (!state.pinned_open && !state.hover_expanded && in_strip))
    {
        if state.pinned_open {
            state.pinned_open = false;
            state.hover_expanded = false;
            state.suppress_hover_until_leave = true;
            state.collapse_grace = 0.0;
        } else {
            state.pinned_open = true;
            state.hover_expanded = true;
            state.suppress_hover_until_leave = false;
        }
    }

    let dt = time.delta_secs().min(0.1);
    if waypoints.editing_id.is_some() {
        state.hover_expanded = true;
        state.collapse_grace = 0.2;
    } else if !state.pinned_open {
        if !state.hover_expanded {
            if in_strip && !map_state.is_dragging && !state.suppress_hover_until_leave {
                state.hover_expanded = true;
                state.collapse_grace = 0.14;
            }
        } else if in_drawer {
            state.collapse_grace = 0.14;
        } else {
            state.collapse_grace -= dt;
            if state.collapse_grace <= 0.0 {
                state.hover_expanded = false;
            }
        }
    }

    let target = if state.pinned_open || state.hover_expanded {
        1.0
    } else {
        0.0
    };
    let alpha = 1.0 - (-16.0 * dt).exp();
    state.anim_t += (target - state.anim_t) * alpha;
    if (target - state.anim_t).abs() < 0.002 {
        state.anim_t = target;
    }

    let left_val = px(-MAP_SIDEBAR_HIDDEN_OFFSET * (1.0 - state.anim_t));
    let drawer_vis = if state.anim_t > 0.005 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for (mut node, mut vis) in &mut drawer_q {
        if node.left != left_val {
            node.left = left_val;
        }
        if *vis != drawer_vis {
            *vis = drawer_vis;
        }
    }

    let toggle_icon = if state.pinned_open || state.anim_t >= 0.5 {
        crate::menu::theme::UiIcon::ChevronLeft
    } else {
        crate::menu::theme::UiIcon::ChevronRight
    };
    let toggle_col = if state.pinned_open {
        palette::TEXT_ACCENT
    } else if toggle_hovered {
        palette::TEXT_SILVER_BRIGHT
    } else {
        palette::STONE_TEXT_MUTED
    };
    for mut img in &mut toggle_icon_q {
        if let Some(ref asv) = asset_server {
            let h = toggle_icon.load(asv);
            if img.image != h {
                img.image = h;
            }
        }
        if img.color != toggle_col {
            img.color = toggle_col;
        }
    }

    let strip_col = if in_strip {
        palette::TEXT_SILVER_BRIGHT
    } else {
        palette::STONE_TEXT_MUTED
    };
    for mut img in &mut strip_arrow_q {
        if img.color != strip_col {
            img.color = strip_col;
        }
    }
}

pub(super) fn handle_world_map_input(
    time: Res<Time<Real>>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    keyboard: Res<ButtonInput<KeyCode>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    player_query: Query<&Transform, With<Player>>,
    (loc, terrain_generator, sidebar_state, ui_scale): (
        Option<Res<Localization>>,
        Option<Res<crate::generation::TerrainGenerator>>,
        Res<WorldMapSidebarState>,
        Option<Res<UiScale>>,
    ),
    mut waypoints: ResMut<WorldWaypoints>,
    mut map_state: ResMut<WorldMapState>,
    mut ctx_menu: ResMut<WorldMapContextMenu>,
    mut cursor_mode: ResMut<CursorMode>,
    viewport_query: Query<(&UiGlobalTransform, &ComputedNode), With<WorldMapViewport>>,
    mut wp_list_query: Query<
        (&Hovered, &ComputedNode, &mut ScrollPosition),
        With<WorldMapWaypointListContainer>,
    >,
    (controls_bar_q, mut ctrl_btns, mut zoom_text_q): (
        Query<&Hovered, With<crate::menu::theme::CanvasControlsBar>>,
        Query<
            (
                &Hovered,
                &crate::menu::theme::CanvasControlBtn,
                &mut BackgroundColor,
            ),
            (
                With<Button>,
                Without<WorldMapAction>,
                Without<WaypointIconPickerButton>,
                Without<WorldMapLayerKind>,
            ),
        >,
        Query<&mut Text, With<crate::menu::theme::CanvasZoomText>>,
    ),
) {
    let Some(window) = window else {
        return;
    };

    let min_zoom = terrain_generator.as_deref().map_or(0.20, |g| {
        let (ww, wh) = g.active_world_dimensions();
        let fit_x = (WORLD_MAP_WIDTH as f32) / (ww * 1.06);
        let fit_z = (WORLD_MAP_HEIGHT as f32) / (wh * 1.06);
        fit_x.min(fit_z).clamp(0.05, 0.20)
    });

    // Unified Canvas Controls Bar: Zoom Out / Zoom In / Reset buttons
    let clicked = mouse_button.just_pressed(MouseButton::Left);
    let mut ctrl_hovered = false;
    for (hovered, btn, mut bg) in &mut ctrl_btns {
        if hovered.get() {
            ctrl_hovered = true;
            bg.0 = palette::BTN_HOVER_BG;
            if clicked {
                match btn.0 {
                    crate::menu::theme::CanvasControlAction::ZoomIn => {
                        map_state.zoom = (map_state.zoom * 1.15).clamp(min_zoom, 4.0);
                        ctx_menu.open = false;
                    }
                    crate::menu::theme::CanvasControlAction::ZoomOut => {
                        map_state.zoom = (map_state.zoom / 1.15).clamp(min_zoom, 4.0);
                        ctx_menu.open = false;
                    }
                    crate::menu::theme::CanvasControlAction::ResetView => {
                        if let Ok(player_transform) = player_query.single() {
                            let p = player_transform.translation;
                            map_state.center = Vec2::new(p.x / VOXEL_SIZE, p.z / VOXEL_SIZE);
                        }
                        map_state.zoom = 1.0;
                        ctx_menu.open = false;
                    }
                }
            }
        } else {
            bg.0 = Color::NONE;
        }
    }

    let win_scale = window.scale_factor();
    let cursor_pos = window.cursor_position();
    let ui_scale_val = ui_scale.map_or(1.0, |s| s.0).max(0.01);
    let sidebar_blocking = if let Some(raw_c) = cursor_pos {
        let c = raw_c / ui_scale_val;
        let in_top = c.y < crate::menu::menu_bar::MENU_BAR_HEIGHT;
        let blocked_x = if sidebar_state.anim_t > 0.05 {
            MAP_SIDEBAR_EXPANDED_WIDTH + 10.0
        } else {
            MAP_SIDEBAR_COLLAPSED_WIDTH + 10.0
        };
        in_top || c.x <= blocked_x
    } else {
        false
    };
    let bar_hovered = ctrl_hovered || controls_bar_q.iter().any(|h| h.get());
    let ui_blocking = sidebar_blocking || bar_hovered;

    // Placement Mode: LMB inside viewport (outside sidebar/controls) drops waypoint; RMB cancels
    if waypoints.placing_mode {
        ctx_menu.open = false;
        if mouse_button.just_pressed(MouseButton::Right) {
            waypoints.placing_mode = false;
            return;
        }
        if !ui_blocking
            && clicked
            && let (Some(cursor), Ok((vp_tf, vp_node))) = (cursor_pos, viewport_query.single())
            && let Some((_, _, wx, wz)) =
                cursor_to_map_coords(cursor, win_scale, vp_tf, vp_node, &map_state)
        {
            waypoints.add(loc.as_deref(), wx, wz);
            waypoints.placing_mode = false;
            return;
        }
    }

    // Scroll waypoints list when hovering over it (and consume scroll so map doesn't zoom)
    let mut scrolled_wp_list = false;
    if let Ok((hovered, list_node, mut scroll_pos)) = wp_list_query.single_mut()
        && hovered.get()
        && scroll.delta.y.abs() > 0.001
    {
        let inv = list_node.inverse_scale_factor();
        let max_scroll = ((list_node.content_size().y - list_node.size().y) * inv).max(0.0);
        let step = match scroll.unit {
            bevy::input::mouse::MouseScrollUnit::Line => 36.0,
            bevy::input::mouse::MouseScrollUnit::Pixel => 1.0,
        };
        scroll_pos.y = (scroll_pos.y - scroll.delta.y * step).clamp(0.0, max_scroll);
        scrolled_wp_list = true;
    }

    // Right-click inside viewport (outside sidebar/controls) opens context menu
    if !ui_blocking
        && mouse_button.just_pressed(MouseButton::Right)
        && let (Some(cursor), Ok((vp_tf, vp_node))) = (cursor_pos, viewport_query.single())
        && let Some((in_vp, vp_size, wx, wz)) =
            cursor_to_map_coords(cursor, win_scale, vp_tf, vp_node, &map_state)
    {
        ctx_menu.open = true;
        ctx_menu.viewport_pos = Vec2::new(
            in_vp.x.clamp(8.0, (vp_size.x - 230.0).max(8.0)),
            in_vp.y.clamp(8.0, (vp_size.y - 160.0).max(8.0)),
        );
        ctx_menu.world_x = wx;
        ctx_menu.world_z = wz;
        return;
    }

    // Pause keyboard panning/centering while renaming a waypoint
    if waypoints.editing_id.is_none() {
        if keyboard.just_pressed(KeyCode::Space)
            && let Ok(player_transform) = player_query.single()
        {
            let p = player_transform.translation;
            map_state.center = Vec2::new(p.x / VOXEL_SIZE, p.z / VOXEL_SIZE);
        }

        let mut pan_dir = Vec2::ZERO;
        if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
            pan_dir.x -= 1.0;
        }
        if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
            pan_dir.x += 1.0;
        }
        if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
            pan_dir.y -= 1.0;
        }
        if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
            pan_dir.y += 1.0;
        }
        let safe_zoom = if map_state.zoom.is_finite() {
            map_state.zoom.max(0.02)
        } else {
            1.0
        };
        if pan_dir != Vec2::ZERO {
            let pan_speed = 240.0 * time.delta_secs().min(0.1);
            map_state.center += pan_dir.normalize() * (pan_speed / safe_zoom);
            ctx_menu.open = false;
        }
    }

    // 3. Mouse Zoom (disabled while hovering sidebar/controls or scrolling waypoint list)
    let scroll_y = scroll.delta.y;
    if !scrolled_wp_list && !ui_blocking && scroll_y.abs() > 0.001 {
        let zoom_factor = if scroll_y > 0.0 { 1.15 } else { 1.0 / 1.15 };
        map_state.zoom = (map_state.zoom * zoom_factor).clamp(min_zoom, 4.0);
        ctx_menu.open = false;
    }

    // 4. Mouse Left Click Drag Pan (disabled while context menu, placement mode, or starting on sidebar/controls)
    if mouse_button.pressed(MouseButton::Left) && !ctx_menu.open && !waypoints.placing_mode {
        if let (Some(curr), Some(prev)) = (cursor_pos, map_state.last_cursor_screen_pos) {
            let (in_vp, vp_scale_y) = if let Ok((vp_transform, computed)) = viewport_query.single()
            {
                let inv = computed.inverse_scale_factor();
                let ui_cursor = curr * win_scale * inv;
                let logical_size = computed.size() * inv;
                let vp_center = vp_transform.translation * inv;
                let vp_pos = vp_center - logical_size * 0.5;
                let in_x = ui_cursor.x - vp_pos.x;
                let in_y = ui_cursor.y - vp_pos.y;
                let is_inside =
                    in_x >= 0.0 && in_x <= logical_size.x && in_y >= 0.0 && in_y <= logical_size.y;
                let sy = (computed.size().y / win_scale) / (WORLD_MAP_HEIGHT as f32);
                let safe_sy = if sy.is_finite() && sy > 0.01 { sy } else { 1.0 };
                (is_inside, safe_sy)
            } else {
                (curr.y >= 80.0, 1.0)
            };

            if (in_vp && !ui_blocking) || map_state.is_dragging {
                let screen_delta = curr - prev;
                let current_zoom = if map_state.zoom.is_finite() && map_state.zoom > 0.02 {
                    map_state.zoom
                } else {
                    1.0
                };
                let denom = vp_scale_y * current_zoom;
                if denom.abs() > 0.001 {
                    let world_delta = screen_delta / denom;
                    if world_delta.x.is_finite() && world_delta.y.is_finite() {
                        map_state.center -= world_delta;
                    }
                }
                map_state.is_dragging = true;
                *cursor_mode = CursorMode::Grabbing;
            }
        }
        if !map_state.center.x.is_finite() || !map_state.center.y.is_finite() {
            map_state.center = Vec2::ZERO;
        }
        map_state.last_cursor_screen_pos = cursor_pos;
    } else {
        map_state.is_dragging = false;
        map_state.last_cursor_screen_pos = cursor_pos;
    }

    let zoom_label = format!("{}%", (map_state.zoom * 100.0).round() as i32);
    for mut txt in &mut zoom_text_q {
        if txt.0 != zoom_label {
            txt.0 = zoom_label.clone();
        }
    }
}
