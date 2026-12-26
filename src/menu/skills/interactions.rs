use super::*;
use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

use super::super::theme::palette;

pub(super) fn handle_skill_tab_clicks(
    query: Query<(&Hovered, &SkillTabButton), With<Button>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut active_tab: ResMut<SkillTreeTab>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    for (hovered, tab_btn) in &query {
        if hovered.get() {
            *active_tab = tab_btn.0;
        }
    }
}

pub(super) fn update_skill_tab_view(
    active_tab: Res<SkillTreeTab>,
    tabs_query: Query<(&SkillTabButton, &Hovered, &Children)>,
    mut labels_query: Query<&mut TextColor, With<SkillTabLabel>>,
    mut underlines_query: Query<&mut Visibility, With<SkillTabUnderline>>,
    mut sections_query: Query<(&SkillTreeSection, &mut Node)>,
) {
    for (tab_btn, hovered, children) in &tabs_query {
        let is_active = tab_btn.0 == *active_tab;
        for child in children.iter() {
            if let Ok(mut color) = labels_query.get_mut(child) {
                let next_color = if is_active {
                    palette::TEXT_ACCENT
                } else if hovered.get() {
                    palette::TEXT_PRIMARY
                } else {
                    palette::TEXT_MUTED
                };
                if color.0 != next_color {
                    color.0 = next_color;
                }
            }
            if let Ok(mut vis) = underlines_query.get_mut(child) {
                let next_vis = if is_active {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if *vis != next_vis {
                    *vis = next_vis;
                }
            }
        }
    }

    if !active_tab.is_changed() {
        return;
    }

    for (sec, mut node) in &mut sections_query {
        let next_display = if sec.0 == *active_tab {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != next_display {
            node.display = next_display;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_skills_sidebar_collapse(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut state: ResMut<SkillsSidebarState>,
    mut panel_q: Query<(&Hovered, &mut Node), With<SkillsSidebarPanel>>,
    mut toggle_q: Query<
        (&Hovered, &mut BackgroundColor, &mut BorderColor),
        (With<SkillsSidebarToggleBtn>, Without<SkillsSidebarPanel>),
    >,
    mut toggle_label_q: Query<&mut Text, With<SkillsSidebarToggleLabel>>,
    mut clip_q: Query<
        &mut Visibility,
        (
            With<SkillsSidebarClip>,
            Without<SkillsSidebarCollapsedStrip>,
        ),
    >,
    mut strip_q: Query<
        &mut Visibility,
        (
            With<SkillsSidebarCollapsedStrip>,
            Without<SkillsSidebarClip>,
        ),
    >,
) {
    let panel_hovered = panel_q.iter().any(|(h, _)| h.get());
    let toggle_hovered = toggle_q.iter().any(|(h, _, _)| h.get());
    let any_hover = panel_hovered || toggle_hovered;

    if !any_hover {
        state.suppress_hover_until_leave = false;
    }

    if toggle_hovered && mouse.just_pressed(MouseButton::Left) {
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

    if !state.pinned_open {
        if any_hover && !state.suppress_hover_until_leave {
            state.hover_expanded = true;
            state.collapse_grace = 0.14;
        } else if state.hover_expanded {
            state.collapse_grace -= time.delta_secs();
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
    let alpha = 1.0 - (-12.0 * time.delta_secs()).exp();
    state.anim_t += (target - state.anim_t) * alpha;
    if (target - state.anim_t).abs() < 0.002 {
        state.anim_t = target;
    }

    let w = SIDEBAR_COLLAPSED_WIDTH + (SIDEBAR_EXPANDED_WIDTH - SIDEBAR_COLLAPSED_WIDTH) * state.anim_t;
    for (_, mut node) in &mut panel_q {
        node.width = px(w);
        node.min_width = px(w);
    }

    let clip_vis = if state.anim_t > 0.05 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut vis in &mut clip_q {
        if *vis != clip_vis {
            *vis = clip_vis;
        }
    }

    let strip_vis = if state.anim_t < 0.30 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut vis in &mut strip_q {
        if *vis != strip_vis {
            *vis = strip_vis;
        }
    }

    let (next_bg, next_border) = if state.pinned_open || toggle_hovered {
        (palette::BTN_ACTIVE_BG, palette::BTN_ACTIVE_BORDER)
    } else {
        (palette::BTN_NORMAL_BG, palette::PANEL_BORDER)
    };
    for (_, mut bg, mut border) in &mut toggle_q {
        if bg.0 != next_bg {
            bg.0 = next_bg;
        }
        let target_border = BorderColor::all(next_border);
        if *border != target_border {
            *border = target_border;
        }
    }

    let arrow = if state.pinned_open || state.anim_t >= 0.5 {
        "«"
    } else {
        "»"
    };
    for mut text in &mut toggle_label_q {
        if text.0 != arrow {
            text.0 = arrow.to_string();
        }
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn sync_skills_experience_ui(
    xp_state: Option<Res<crate::player::PlayerExperience>>,
    loc: Option<Res<crate::core::Localization>>,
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
