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

