use super::*;
use bevy::{
    input::mouse::AccumulatedMouseScroll, picking::hover::Hovered, prelude::*, ui::UiTransform,
    ui_widgets::Button, window::PrimaryWindow,
};

use crate::{
    core::Localization,
    menu::CursorMode,
    player::{CharacterSubrace, SelectedSubrace},
};

use super::super::theme::{
    CanvasControlAction, CanvasControlBtn, CanvasControlsBar, CanvasZoomText, UiIcon, palette,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_skills_canvas_navigation(
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    sidebar_state: Res<SkillsSidebarState>,
    mut canvas_state: ResMut<SkillsCanvasState>,
    mut cursor_mode: ResMut<CursorMode>,
    controls_bar_q: Query<&Hovered, With<CanvasControlsBar>>,
    mut ctrl_btns: Query<(&Hovered, &CanvasControlBtn, &mut BackgroundColor), With<Button>>,
    node_hover_q: Query<&Hovered, With<SkillNodeButton>>,
    mut world_q: Query<&mut UiTransform, With<SkillsCanvasWorld>>,
    mut zoom_text_q: Query<&mut Text, With<CanvasZoomText>>,
) {
    let scale = ui_scale.map_or(1.0, |s| s.0).max(0.01);
    let cursor = windows
        .single()
        .ok()
        .and_then(|w| w.cursor_position())
        .map(|p| p / scale);

    let sidebar_blocking = if let Some(c) = cursor {
        let in_top = c.y < crate::menu::menu_bar::MENU_BAR_HEIGHT;
        let blocked_x = if sidebar_state.anim_t > 0.05 {
            SIDEBAR_EXPANDED_WIDTH + 10.0
        } else {
            SIDEBAR_COLLAPSED_WIDTH + 10.0
        };
        in_top || c.x <= blocked_x
    } else {
        false
    };

    if keyboard.just_pressed(KeyCode::Space) {
        canvas_state.pan = CANVAS_DEFAULT_PAN;
        canvas_state.zoom = CANVAS_DEFAULT_ZOOM;
    }

    let clicked = mouse.just_pressed(MouseButton::Left);
    let mut ctrl_hovered = false;
    for (hovered, btn, mut bg) in &mut ctrl_btns {
        if hovered.get() {
            ctrl_hovered = true;
            bg.0 = palette::BTN_HOVER_BG;
            if clicked {
                match btn.0 {
                    CanvasControlAction::ZoomIn => {
                        canvas_state.zoom =
                            (canvas_state.zoom * 1.15).clamp(CANVAS_MIN_ZOOM, CANVAS_MAX_ZOOM);
                    }
                    CanvasControlAction::ZoomOut => {
                        canvas_state.zoom =
                            (canvas_state.zoom / 1.15).clamp(CANVAS_MIN_ZOOM, CANVAS_MAX_ZOOM);
                    }
                    CanvasControlAction::ResetView => {
                        canvas_state.pan = CANVAS_DEFAULT_PAN;
                        canvas_state.zoom = CANVAS_DEFAULT_ZOOM;
                    }
                }
            }
        } else {
            bg.0 = Color::NONE;
        }
    }

    let bar_hovered = ctrl_hovered || controls_bar_q.iter().any(|h| h.get());
    let ui_blocking = sidebar_blocking || bar_hovered;
    let node_hovered = node_hover_q.iter().any(|h| h.get());

    if !ui_blocking && scroll.delta.y.abs() > 0.001 {
        let factor = if scroll.delta.y > 0.0 {
            1.12
        } else {
            1.0 / 1.12
        };
        canvas_state.zoom = (canvas_state.zoom * factor).clamp(CANVAS_MIN_ZOOM, CANVAS_MAX_ZOOM);
    }

    if mouse.pressed(MouseButton::Left) {
        if let (Some(curr), Some(prev)) = (cursor, canvas_state.last_cursor) {
            if canvas_state.dragging {
                canvas_state.pan += curr - prev;
                canvas_state.pan.x = canvas_state.pan.x.clamp(-640.0, 640.0);
                canvas_state.pan.y = canvas_state.pan.y.clamp(-460.0, 460.0);
                *cursor_mode = CursorMode::Grabbing;
            } else if !ui_blocking && !node_hovered && clicked {
                canvas_state.dragging = true;
                *cursor_mode = CursorMode::Grabbing;
            }
        }
        canvas_state.last_cursor = cursor;
    } else {
        canvas_state.dragging = false;
        canvas_state.last_cursor = cursor;
    }

    for mut tf in &mut world_q {
        tf.translation = Val2::px(canvas_state.pan.x, canvas_state.pan.y);
        tf.scale = Vec2::splat(canvas_state.zoom);
    }

    let zoom_label = format!("{}%", (canvas_state.zoom * 100.0).round() as i32);
    for mut txt in &mut zoom_text_q {
        if txt.0 != zoom_label {
            txt.0 = zoom_label.clone();
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn handle_skill_node_selection_and_detail(
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    loc: Option<Res<Localization>>,
    asset_server: Option<Res<AssetServer>>,
    sidebar_state: Res<SkillsSidebarState>,
    mut canvas_state: ResMut<SkillsCanvasState>,
    nodes_q: Query<(&Hovered, &SkillNodeButton, &Children), With<Button>>,
    mut frames_q: Query<(&mut BackgroundColor, &mut BorderColor), With<SkillNodeDiamondFrame>>,
    mut tip_box_q: Query<
        (&mut Node, &mut Visibility, &mut BorderColor, &ComputedNode),
        (With<SkillTooltipBox>, Without<SkillNodeDiamondFrame>),
    >,
    mut tip_icon_q: Query<&mut ImageNode, With<SkillTooltipIcon>>,
    (mut tip_title_q, mut tip_meta_q, mut tip_desc_q): (
        Query<
            &mut Text,
            (
                With<SkillTooltipTitle>,
                Without<SkillTooltipMeta>,
                Without<SkillTooltipDesc>,
            ),
        >,
        Query<
            (&mut Text, &mut TextColor),
            (
                With<SkillTooltipMeta>,
                Without<SkillTooltipTitle>,
                Without<SkillTooltipDesc>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<SkillTooltipDesc>,
                Without<SkillTooltipTitle>,
                Without<SkillTooltipMeta>,
            ),
        >,
    ),
) {
    let scale = ui_scale.map_or(1.0, |s| s.0).max(0.01);
    let win = windows.single().ok();
    let cursor = win.and_then(|w| w.cursor_position()).map(|p| p / scale);

    let sidebar_blocking = if let Some(c) = cursor {
        let in_top = c.y < crate::menu::menu_bar::MENU_BAR_HEIGHT;
        let blocked_x = if sidebar_state.anim_t > 0.05 {
            SIDEBAR_EXPANDED_WIDTH + 10.0
        } else {
            SIDEBAR_COLLAPSED_WIDTH + 10.0
        };
        in_top || c.x <= blocked_x
    } else {
        false
    };

    let allow_hover = !sidebar_blocking && !canvas_state.dragging;
    let mut new_hovered = None;

    for (hovered, node, children) in &nodes_q {
        let is_hov = allow_hover && hovered.get();
        if is_hov {
            new_hovered = Some((node.branch, node.index));
        }
        let branch_col = node.branch.branch_color();

        let (bg_col, border_col) = if is_hov {
            (
                Color::srgba(0.14, 0.11, 0.17, 0.98),
                palette::SILVER_BORDER_BRIGHT,
            )
        } else {
            (
                Color::srgba(0.065, 0.058, 0.082, 0.98),
                branch_col.with_alpha(0.55),
            )
        };

        for child in children.iter() {
            if let Ok((mut bg, mut border)) = frames_q.get_mut(child) {
                if bg.0 != bg_col {
                    bg.0 = bg_col;
                }
                let next_border = BorderColor::all(border_col);
                if *border != next_border {
                    *border = next_border;
                }
            }
        }
    }

    canvas_state.hovered_skill = new_hovered;
    let Ok((mut box_node, mut box_vis, mut box_border, tip_computed)) = tip_box_q.single_mut()
    else {
        return;
    };

    let (Some((branch, idx)), Some(c), Some(window)) = (new_hovered, cursor, win) else {
        if *box_vis != Visibility::Hidden {
            *box_vis = Visibility::Hidden;
        }
        return;
    };

    if canvas_state.last_displayed_skill != Some((branch, idx)) {
        canvas_state.last_displayed_skill = Some((branch, idx));

        let subrace = selected_subrace.map_or(CharacterSubrace::default(), |s| s.0);
        let skills = branch.skills_for(subrace);
        let skill = skills[idx.min(5)];

        let branch_lbl = loc
            .as_ref()
            .map_or(branch.fallback_label(), |l| l.t(branch.loc_key()));
        let tier_lbl = loc.as_ref().map_or("Tier", |l| l.t("skills.tier"));
        let title = loc.as_ref().map_or(skill.id, |l| l.t(skill.name_key));
        let desc = loc.as_ref().map_or("", |l| l.t(skill.desc_key));
        let meta = format!(
            "{}  ·  {} {}  ·  0/3",
            branch_lbl.to_uppercase(),
            tier_lbl,
            skill.tier
        );
        let branch_col = branch.branch_color();

        let next_border = BorderColor::all(branch_col.with_alpha(0.85));
        if *box_border != next_border {
            *box_border = next_border;
        }
        if let Some(ref asv) = asset_server {
            let icon_h = asv.load(skill.icon_path());
            for mut img in &mut tip_icon_q {
                if img.image != icon_h {
                    img.image = icon_h.clone();
                }
            }
        }
        for mut t in &mut tip_title_q {
            if t.0 != title {
                t.0 = title.to_string();
            }
        }
        for (mut t, mut col) in &mut tip_meta_q {
            if t.0 != meta {
                t.0 = meta.clone();
            }
            if col.0 != branch_col {
                col.0 = branch_col;
            }
        }
        for mut t in &mut tip_desc_q {
            if t.0 != desc {
                t.0 = desc.to_string();
            }
        }
    }

    let view_w = window.width() / scale;
    let view_h = window.height() / scale;
    let local_y = c.y - crate::menu::menu_bar::MENU_BAR_HEIGHT;

    let tip_inv = tip_computed.inverse_scale_factor();
    let tip_w = (tip_computed.size().x * tip_inv).max(200.0);
    let tip_h = (tip_computed.size().y * tip_inv).max(80.0);

    let mut left = c.x + 16.0;
    if left + tip_w > view_w - 12.0 {
        left = (c.x - tip_w - 14.0).max(8.0);
    }
    let max_top = (view_h - crate::menu::menu_bar::MENU_BAR_HEIGHT - tip_h - 12.0).max(8.0);
    let top = (local_y - 12.0).clamp(8.0, max_top);

    let next_left = px(left);
    let next_top = px(top);
    if box_node.left != next_left {
        box_node.left = next_left;
    }
    if box_node.top != next_top {
        box_node.top = next_top;
    }
    if *box_vis != Visibility::Visible {
        *box_vis = Visibility::Visible;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_skills_sidebar_collapse(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    asset_server: Option<Res<AssetServer>>,
    canvas_state: Res<SkillsCanvasState>,
    mut state: ResMut<SkillsSidebarState>,
    mut drawer_q: Query<(&mut Node, &mut Visibility), With<SkillsSidebarDrawer>>,
    toggle_q: Query<&Hovered, With<SkillsSidebarToggleBtn>>,
    mut toggle_icon_q: Query<
        &mut ImageNode,
        (
            With<SkillsSidebarToggleIcon>,
            Without<SkillsSidebarStripArrow>,
        ),
    >,
    mut strip_arrow_q: Query<
        &mut ImageNode,
        (
            With<SkillsSidebarStripArrow>,
            Without<SkillsSidebarToggleIcon>,
        ),
    >,
) {
    let cursor = windows
        .single()
        .ok()
        .and_then(|w| w.cursor_position())
        .map(|p| {
            let scale = ui_scale.map_or(1.0, |s| s.0).max(0.01);
            p / scale
        });

    let (in_strip, in_drawer) = if let Some(c) = cursor {
        let in_body = c.y >= crate::menu::menu_bar::MENU_BAR_HEIGHT;
        (
            in_body && c.x <= SIDEBAR_COLLAPSED_WIDTH + 10.0,
            in_body && c.x <= SIDEBAR_EXPANDED_WIDTH + 10.0,
        )
    } else {
        (false, false)
    };

    let toggle_hovered = toggle_q.iter().any(|h| h.get());

    if !in_drawer || (!state.pinned_open && !state.hover_expanded && !in_strip) {
        state.suppress_hover_until_leave = false;
    }

    if mouse.just_pressed(MouseButton::Left)
        && !canvas_state.dragging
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

    let dt = time.delta_secs();
    if !state.pinned_open {
        if !state.hover_expanded {
            if in_strip && !canvas_state.dragging && !state.suppress_hover_until_leave {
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

    let left_val = px(-SIDEBAR_HIDDEN_OFFSET * (1.0 - state.anim_t));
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
        UiIcon::ChevronLeft
    } else {
        UiIcon::ChevronRight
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

#[allow(clippy::type_complexity)]
pub(super) fn sync_skills_experience_ui(
    xp_state: Option<Res<crate::player::PlayerExperience>>,
    loc: Option<Res<Localization>>,
    mut level_q: Query<
        &mut Text,
        (
            With<SkillsLevelText>,
            Without<SkillsCollapsedLevelText>,
            Without<SkillsXpText>,
            Without<SkillsPointsText>,
        ),
    >,
    mut collapsed_level_q: Query<
        &mut Text,
        (
            With<SkillsCollapsedLevelText>,
            Without<SkillsLevelText>,
            Without<SkillsXpText>,
            Without<SkillsPointsText>,
        ),
    >,
    mut xp_text_q: Query<
        &mut Text,
        (
            With<SkillsXpText>,
            Without<SkillsLevelText>,
            Without<SkillsCollapsedLevelText>,
            Without<SkillsPointsText>,
        ),
    >,
    mut points_q: Query<
        &mut Text,
        (
            With<SkillsPointsText>,
            Without<SkillsLevelText>,
            Without<SkillsCollapsedLevelText>,
            Without<SkillsXpText>,
        ),
    >,
    mut xp_fill_q: Query<&mut Node, With<SkillsXpFill>>,
) {
    let Some(xp) = xp_state else {
        return;
    };
    if !xp.is_changed() {
        return;
    }

    let lvl_str = format!("Lv. {}", xp.level.max(1));
    for mut t in &mut level_q {
        if t.0 != lvl_str {
            t.0 = lvl_str.clone();
        }
    }
    for mut t in &mut collapsed_level_q {
        if t.0 != lvl_str {
            t.0 = lvl_str.clone();
        }
    }

    let xp_str = format!("{} / {} XP", xp.xp, xp.xp_to_next.max(1));
    for mut t in &mut xp_text_q {
        if t.0 != xp_str {
            t.0 = xp_str.clone();
        }
    }

    let points_lbl = loc
        .as_ref()
        .map_or("Skill Points", |l| l.t("skills.points"));
    let pts_str = format!("{points_lbl}: {}", xp.skill_points);
    for mut t in &mut points_q {
        if t.0 != pts_str {
            t.0 = pts_str.clone();
        }
    }

    let pct = xp.progress_fraction() * 100.0;
    for mut node in &mut xp_fill_q {
        node.width = percent(pct);
    }
}
