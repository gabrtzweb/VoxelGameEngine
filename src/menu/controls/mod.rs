pub mod interactions;
pub mod ui;
use interactions::*;
use ui::*;
use bevy::prelude::*;

use crate::{
    core::InputAction,
    menu::MenuState,
};


#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlsTab {
    #[default]
    Movement,
    Gameplay,
    Interfaces,
    MouseCamera,
}

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlsDetailOpen(pub bool);

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebindState(pub Option<InputAction>);

#[derive(Component)]
pub struct ControlsMenuRoot;

#[derive(Component)]
pub struct ControlsMenuCard;

#[derive(Component)]
pub(super) struct ControlsDetailPanel;

#[derive(Component)]
pub(super) struct MovementSection;

#[derive(Component)]
pub(super) struct GameplaySection;

#[derive(Component)]
pub(super) struct InterfacesSection;

#[derive(Component)]
pub(super) struct MouseCameraSection;

#[derive(Component)]
pub(super) struct ControlsTabButton(pub(super) ControlsTab);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlsAction {
    SwitchTab(ControlsTab),
    StartRebind(InputAction),
    ResetDefaults,
    Back,

    DecSensitivity,
    IncSensitivity,
    ToggleInvertY,
}

#[derive(Component)]
pub(super) struct ActionBindingLabel(pub(super) InputAction);

#[derive(Component)]
pub(super) struct ActionBindingButton(#[allow(dead_code)] InputAction);

#[derive(Component)]
pub(super) struct MouseSensitivityLabel;

#[derive(Component)]
pub(super) struct InvertYLabel;

pub struct ControlsMenuPlugin;

impl Plugin for ControlsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ControlsTab>()
            .init_resource::<ControlsDetailOpen>()
            .init_resource::<RebindState>()
            .add_systems(OnEnter(MenuState::Controls), spawn_controls_menu)
            .add_systems(OnExit(MenuState::Controls), despawn_controls_menu)
            .add_systems(
                Update,
                (
                    handle_controls_buttons,
                    capture_rebind_input,
                    update_controls_tab_view,
                    update_action_binding_labels,
                )
                    .chain()
                    .run_if(in_state(MenuState::Controls)),
            );
    }
}


pub(super) fn despawn_controls_menu(mut commands: Commands, query: Query<Entity, With<ControlsMenuRoot>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}


