use super::*;
use bevy::prelude::*;
use bevy::{picking::hover::Hovered, ui::Pressed, ui_widgets::Button};

use crate::{
    core::{
        ControlSettings, InputBinding, LocalConfig, Localization,
    },
    menu::{MenuReturnTarget, MenuState},
};


pub(super) fn handle_controls_buttons(
    mut buttons_query: Query<
        (
            &Hovered,
            Has<Pressed>,
            &ControlsAction,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Button>,
    >,
    mouse: Res<ButtonInput<MouseButton>>,
    menu_return_target: Res<MenuReturnTarget>,
    mut next_state: ResMut<NextState<MenuState>>,
    mut active_tab: ResMut<ControlsTab>,
    mut detail_open: ResMut<ControlsDetailOpen>,
    mut rebind_state: ResMut<RebindState>,
    mut controls: ResMut<ControlSettings>,
    mut local_config: ResMut<LocalConfig>,
) {
    if rebind_state.0.is_some() {
        return;
    }

    let left_clicked = mouse.just_pressed(MouseButton::Left);

    for (hovered, _is_pressed, action, _bg, _border) in &mut buttons_query {
        if hovered.get() && left_clicked {
            match action {
                ControlsAction::SwitchTab(tab) => {
                    if detail_open.0 && *active_tab == *tab {
                        detail_open.0 = false;
                    } else {
                        *active_tab = *tab;
                        detail_open.0 = true;
                    }
                    rebind_state.0 = None;
                }
                ControlsAction::StartRebind(act) => {
                    rebind_state.0 = Some(*act);
                }
                ControlsAction::ResetDefaults => {
                    controls.reset_to_defaults();
                    local_config.update_from_control_settings(&controls);
                    local_config.save_debounced();
                    rebind_state.0 = None;
                }
                ControlsAction::Back => {
                    rebind_state.0 = None;
                    next_state.set(menu_return_target.0);
                }
                ControlsAction::DecSensitivity => {
                    controls.mouse_sensitivity =
                        ((controls.mouse_sensitivity * 10.0).round() - 1.0) / 10.0;
                    controls.mouse_sensitivity = controls.mouse_sensitivity.clamp(0.2, 3.0);
                    local_config.update_from_control_settings(&controls);
                    local_config.save_debounced();
                }
                ControlsAction::IncSensitivity => {
                    controls.mouse_sensitivity =
                        ((controls.mouse_sensitivity * 10.0).round() + 1.0) / 10.0;
                    controls.mouse_sensitivity = controls.mouse_sensitivity.clamp(0.2, 3.0);
                    local_config.update_from_control_settings(&controls);
                    local_config.save_debounced();
                }
                ControlsAction::ToggleInvertY => {
                    controls.invert_mouse_y = !controls.invert_mouse_y;
                    local_config.update_from_control_settings(&controls);
                    local_config.save_debounced();
                }
            }
        }
    }
}

/// Listens for any pressed keyboard key or mouse button while in rebind mode.
pub(super) fn capture_rebind_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut rebind_state: ResMut<RebindState>,
    mut controls: ResMut<ControlSettings>,
    mut local_config: ResMut<LocalConfig>,
) {
    if rebind_state.is_changed() {
        return;
    }

    let Some(action) = rebind_state.0 else {
        return;
    };

    // Escape cancels rebind without altering the key
    if keyboard.just_pressed(KeyCode::Escape) {
        rebind_state.0 = None;
        return;
    }

    // Check keyboard keys
    for key in keyboard.get_just_pressed() {
        if *key == KeyCode::Escape {
            continue;
        }
        controls.set_binding(action, InputBinding::Key(*key));
        local_config.update_from_control_settings(&controls);
        local_config.save_debounced();
        rebind_state.0 = None;
        return;
    }

    // Check mouse buttons
    if let Some(m) = mouse.get_just_pressed().next() {
        controls.set_binding(action, InputBinding::Mouse(*m));
        local_config.update_from_control_settings(&controls);
        local_config.save_debounced();
        rebind_state.0 = None;
    }
}

pub(super) fn update_controls_tab_view(
    active_tab: Res<ControlsTab>,
    detail_open: Res<ControlsDetailOpen>,
    mut tab_buttons_query: Query<(
        &ControlsTabButton,
        &mut crate::menu::theme::FantasyButtonStyle,
    )>,
    mut detail_panel_query: Query<
        &mut Node,
        (
            With<ControlsDetailPanel>,
            Without<MovementSection>,
            Without<GameplaySection>,
            Without<InterfacesSection>,
            Without<MouseCameraSection>,
        ),
    >,
    mut movement_query: Query<
        &mut Node,
        (
            With<MovementSection>,
            Without<GameplaySection>,
            Without<InterfacesSection>,
            Without<MouseCameraSection>,
            Without<ControlsDetailPanel>,
        ),
    >,
    mut gameplay_query: Query<
        &mut Node,
        (
            With<GameplaySection>,
            Without<MovementSection>,
            Without<InterfacesSection>,
            Without<MouseCameraSection>,
            Without<ControlsDetailPanel>,
        ),
    >,
    mut interfaces_query: Query<
        &mut Node,
        (
            With<InterfacesSection>,
            Without<MovementSection>,
            Without<GameplaySection>,
            Without<MouseCameraSection>,
            Without<ControlsDetailPanel>,
        ),
    >,
    mut mouse_camera_query: Query<
        &mut Node,
        (
            With<MouseCameraSection>,
            Without<MovementSection>,
            Without<GameplaySection>,
            Without<InterfacesSection>,
            Without<ControlsDetailPanel>,
        ),
    >,
) {
    if !active_tab.is_changed() && !detail_open.is_changed() {
        return;
    }

    for (tab_btn, mut fantasy) in &mut tab_buttons_query {
        let next = detail_open.0 && tab_btn.0 == *active_tab;
        if fantasy.active != next {
            fantasy.active = next;
        }
    }

    for mut n in &mut detail_panel_query {
        n.display = if detail_open.0 {
            Display::Flex
        } else {
            Display::None
        };
    }

    for mut n in &mut movement_query {
        n.display = if *active_tab == ControlsTab::Movement {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut n in &mut gameplay_query {
        n.display = if *active_tab == ControlsTab::Gameplay {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut n in &mut interfaces_query {
        n.display = if *active_tab == ControlsTab::Interfaces {
            Display::Flex
        } else {
            Display::None
        };
    }
    for mut n in &mut mouse_camera_query {
        n.display = if *active_tab == ControlsTab::MouseCamera {
            Display::Flex
        } else {
            Display::None
        };
    }
}

pub(super) fn update_action_binding_labels(
    controls: Res<ControlSettings>,
    rebind_state: Res<RebindState>,
    loc: Res<Localization>,
    mut label_query: Query<(&ActionBindingLabel, &mut Text, &mut TextColor)>,
    mut sens_query: Query<
        &mut Text,
        (
            With<MouseSensitivityLabel>,
            Without<ActionBindingLabel>,
            Without<InvertYLabel>,
        ),
    >,
    mut invert_query: Query<
        (&mut Text, &mut TextColor),
        (
            With<InvertYLabel>,
            Without<ActionBindingLabel>,
            Without<MouseSensitivityLabel>,
        ),
    >,
) {
    if !controls.is_changed() && !rebind_state.is_changed() && !loc.is_changed() {
        return;
    }

    for (lbl, mut text, mut color) in &mut label_query {
        let action = lbl.0;
        let is_rebinding = rebind_state.0 == Some(action);
        let has_conflict = controls.has_conflict(action);
        let binding = controls.get_binding(action);

        if is_rebinding {
            text.0 = format!("> {} <", loc.t("menu.controls.press_key"));
            color.0 = Color::srgb(1.0, 0.90, 0.30);
        } else {
            let name = binding.display_name(Some(&loc));
            if has_conflict {
                text.0 = format!("{name} (!)");
                color.0 = Color::srgb(1.0, 0.40, 0.35);
            } else {
                text.0 = name;
                color.0 = Color::srgb(0.85, 0.90, 0.96);
            }
        }
    }

    for mut text in &mut sens_query {
        text.0 = format!("{:.1}x", controls.mouse_sensitivity);
    }

    for (mut text, mut color) in &mut invert_query {
        text.0 = if controls.invert_mouse_y {
            loc.t("common.enabled").to_string()
        } else {
            loc.t("common.disabled").to_string()
        };
        color.0 = if controls.invert_mouse_y {
            Color::srgb(0.4, 0.9, 0.5)
        } else {
            Color::srgb(0.8, 0.8, 0.8)
        };
    }
}

