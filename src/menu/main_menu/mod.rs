pub mod interactions;
pub mod ui;
use interactions::*;
use ui::*;

use bevy::prelude::*;

use super::MenuState;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MainMenuPhase {
    #[default]
    Splash,
    ActionMenu,
    NewGameModeSelect,
    LoadSaveSelect,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct MainMenuSavesList(pub Vec<crate::world::CampaignSaveMeta>);

#[derive(Component)]
pub struct MainMenuRoot;

#[derive(Component)]
pub struct MainMenuSplashContainer;

#[derive(Component)]
pub struct MainMenuActionContainer;

#[derive(Component)]
pub struct MainMenuNewGameContainer;

#[derive(Component)]
pub struct MainMenuLoadSaveContainer;

#[derive(Component)]
pub struct MainMenuPromptText;

#[derive(Component)]
pub struct MainMenuSplashTitleText;

#[derive(Component)]
pub struct MainMenuSplashVersionText;

#[derive(Component, Clone, Copy)]
pub struct MainMenuSplashDivider;

#[derive(Component)]
pub struct MainMenuQuitModal;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub enum MainMenuButtonAction {
    Continue,
    NewGame,
    LoadSaveMenu,
    LoadSaveSlot(String),
    DeleteSaveSlot(String),
    StartAdventure,
    StartLaboratory,
    StartBlockLaboratory,
    SelectCharacter,
    SelectRosterSlot(usize),
    EditActiveCharacter,
    DeleteActiveCharacter,
    Settings,
    Controls,
    Screenshots,
    Quit,
    ConfirmQuit,
    CancelQuit,
}

#[derive(Component)]
pub struct MainMenuButtonLabel;

#[derive(Component)]
pub(super) struct MainMenuDisabledButton;

pub struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MainMenuPhase>()
            .init_resource::<MainMenuSavesList>()
            .add_systems(OnEnter(MenuState::MainMenu), spawn_main_menu)
            .add_systems(OnExit(MenuState::MainMenu), despawn_main_menu)
            .add_systems(
                Update,
                (
                    handle_main_menu_splash_inputs,
                    handle_main_menu_action_buttons,
                    refresh_main_menu_on_roster_change,
                    update_main_menu_button_hover,
                    animate_main_menu_splash,
                    sync_main_menu_phase,
                )
                    .chain()
                    .run_if(in_state(MenuState::MainMenu)),
            );
    }
}

pub(super) fn despawn_main_menu(mut commands: Commands, query: Query<Entity, With<MainMenuRoot>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
