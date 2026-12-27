pub mod interactions;
pub mod ui;
use bevy::prelude::*;
use interactions::*;
use ui::*;

use crate::player::{BodyBuild, CharacterGender, CharacterRace, CharacterSubrace, VoiceProfile};

use super::MenuState;

#[derive(Component)]
pub struct RaceSelectionRoot;

#[derive(Component)]
pub(super) struct RaceColumnsContainer;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct CoreRaceCardButton(pub CharacterRace);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct SubraceCardButton(pub CharacterSubrace);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct SkinToneSwatchButton(pub(super) u8);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct BodyBuildButton(pub(super) BodyBuild);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct GenderButton(pub(super) CharacterGender);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct VoiceButton(pub(super) VoiceProfile);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum HairBeardCycleButton {
    HairPrev,
    HairNext,
    BeardPrev,
    BeardNext,
}

/// Controls whether the Character Creator is creating a brand-new hero or editing an existing saved one.
/// When editing (`EditExisting`), Race and Origin are locked while Name, Skin Tone, and all visual options stay editable.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CharacterCreatorMode {
    #[default]
    CreateNew,
    EditExisting(usize),
}

impl CharacterCreatorMode {
    pub fn is_editing(self) -> bool {
        matches!(self, Self::EditExisting(_))
    }
}

/// Camera & turntable state shared with `src/menu/diorama.rs` and `src/player/model.rs`.
#[derive(Resource, Default)]
pub struct CharacterCreatorCameraState {
    /// Continuous zoom factor: `0.0` = Full Body, `1.0` = Face Close-Up (controlled by scroll wheel).
    pub zoom_t: f32,
    pub preview_yaw_offset: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum CreatorDrawer {
    Body,
    Hair,
    Outfit,
}

#[derive(Resource, Default)]
pub(super) struct ActiveCreatorDrawer(pub(super) Option<CreatorDrawer>);

#[derive(Resource, Default)]
pub(super) struct CreatorNameInputState {
    pub(super) focused: bool,
    pub(super) just_unfocused: bool,
    pub(super) cursor: usize,
}

#[derive(Resource, Default)]
pub(super) struct CreatorConfirmModalState(pub(super) bool);

#[derive(Component)]
pub(super) struct CreatorConfirmModalRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum CreatorConfirmModalAction {
    Cancel,
    Create,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct CreatorDrawerButton(pub(super) CreatorDrawer);

#[derive(Component)]
pub(super) struct CreatorNameInputBox;

#[derive(Component)]
pub(super) struct CreatorNameInputText;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct EyeColorSwatchButton(pub(super) u8);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct OutfitPrimarySwatchButton(pub(super) u8);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct OutfitSecondarySwatchButton(pub(super) u8);

#[derive(Component)]
pub(super) struct CreatorRandomizeButton;

#[derive(Component)]
pub(super) struct CenterRotateZone;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct HairColorSwatchButton(pub(super) u8);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum RaceMenuAction {
    Back,
    Confirm,
}

#[derive(Component)]
pub(super) struct CoreRaceCardLabel;

#[derive(Component)]
pub(super) struct SubraceCardLabel;

pub struct RaceSelectionMenuPlugin;

impl Plugin for RaceSelectionMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CharacterCreatorMode>()
            .init_resource::<CharacterCreatorCameraState>()
            .init_resource::<ActiveCreatorDrawer>()
            .init_resource::<CreatorNameInputState>()
            .init_resource::<CreatorConfirmModalState>()
            .add_systems(OnEnter(MenuState::RaceSelection), spawn_race_selection_menu)
            .add_systems(
                OnExit(MenuState::RaceSelection),
                despawn_race_selection_menu,
            )
            .add_systems(
                Update,
                (
                    handle_creator_name_typing,
                    handle_center_turntable_drag,
                    handle_race_selection_buttons,
                    sync_creator_confirm_modal,
                    rebuild_race_selection_columns,
                    update_core_race_card_hover,
                    update_subrace_card_hover,
                )
                    .chain()
                    .run_if(in_state(MenuState::RaceSelection)),
            );
    }
}

pub(super) fn make_text_font(font_handle: Option<&FontSource>, size: f32) -> TextFont {
    crate::menu::theme::ui_text_font(font_handle, size)
}

pub(super) fn despawn_race_selection_menu(
    mut commands: Commands,
    query: Query<Entity, With<RaceSelectionRoot>>,
    modal_q: Query<Entity, With<CreatorConfirmModalRoot>>,
    mut active_drawer: ResMut<ActiveCreatorDrawer>,
    mut name_input: ResMut<CreatorNameInputState>,
    mut confirm_modal: ResMut<CreatorConfirmModalState>,
    mut creator_cam: ResMut<CharacterCreatorCameraState>,
) {
    active_drawer.0 = None;
    name_input.focused = false;
    confirm_modal.0 = false;
    creator_cam.zoom_t = 0.0;
    creator_cam.preview_yaw_offset = 0.0;
    for entity in &query {
        commands.entity(entity).despawn();
    }
    for entity in &modal_q {
        commands.entity(entity).despawn();
    }
}
