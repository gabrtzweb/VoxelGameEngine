use super::*;
use bevy::{
    input::keyboard::KeyboardInput,
    input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::Button,
};

use crate::{
    audio::{PlayerVoiceEvent, UiSound},
    player::{
        BodyBuild, CharacterAppearance, CharacterGender, CharacterReady, CharacterRoster,
        SelectedRace, SelectedSubrace, VoiceProfile, skin_ramps_for_origin,
    },
};

use super::super::{MenuState, main_menu::MainMenuPhase, theme::palette};

pub(super) fn handle_creator_name_typing(
    mut key_evr: MessageReader<KeyboardInput>,
    mut name_input: ResMut<CreatorNameInputState>,
    mut appearance: ResMut<CharacterAppearance>,
) {
    name_input.just_unfocused = false;
    if !name_input.focused {
        key_evr.clear();
        return;
    }

    let mut cursor = name_input.cursor;
    for ev in key_evr.read() {
        match crate::menu::text_input::apply_filtered_keyboard_input_with_cursor(
            ev,
            &mut appearance.name,
            &mut cursor,
            20,
            false,
            false,
            |ch| ch.is_alphanumeric() || ch == '-' || ch == '\'' || ch == ' ',
        ) {
            crate::menu::text_input::TextInputOutcome::Submitted
            | crate::menu::text_input::TextInputOutcome::Cancelled => {
                name_input.focused = false;
                name_input.just_unfocused = true;
            }
            crate::menu::text_input::TextInputOutcome::CursorMoved => {
                name_input.cursor = cursor;
            }
            _ => {}
        }
    }
    name_input.cursor = cursor;
}

pub(super) fn handle_center_turntable_drag(
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion_evr: MessageReader<MouseMotion>,
    mut wheel_evr: MessageReader<MouseWheel>,
    center_q: Query<&Hovered, With<CenterRotateZone>>,
    mut creator_cam: ResMut<CharacterCreatorCameraState>,
    mut dragging: Local<bool>,
) {
    let mut dx = 0.0f32;
    for ev in motion_evr.read() {
        dx += ev.delta.x;
    }

    let center_hovered = center_q.iter().any(|h| h.get());
    if mouse.just_pressed(MouseButton::Left) && center_hovered {
        *dragging = true;
    }
    if !mouse.pressed(MouseButton::Left) {
        *dragging = false;
    }
    if *dragging && dx.abs() > 0.001 {
        creator_cam.preview_yaw_offset += dx * 0.011;
    }

    // Scroll wheel zooms smoothly between Full Body (0.0) and Face Close-Up (1.0)
    for ev in wheel_evr.read() {
        if center_hovered {
            let delta = match ev.unit {
                MouseScrollUnit::Line => ev.y * 0.16,
                MouseScrollUnit::Pixel => ev.y * 0.003,
            };
            creator_cam.zoom_t = (creator_cam.zoom_t + delta).clamp(0.0, 1.0);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn handle_race_selection_buttons(
    (
        drawer_buttons,
        name_box_q,
        core_race_buttons,
        subrace_buttons,
        skin_buttons,
        build_buttons,
        gender_buttons,
        voice_buttons,
        cycle_buttons,
    ): (
        Query<(&Hovered, &CreatorDrawerButton), With<Button>>,
        Query<&Hovered, With<CreatorNameInputBox>>,
        Query<(&Hovered, &CoreRaceCardButton), With<Button>>,
        Query<(&Hovered, &SubraceCardButton), With<Button>>,
        Query<(&Hovered, &SkinToneSwatchButton), With<Button>>,
        Query<(&Hovered, &BodyBuildButton), With<Button>>,
        Query<(&Hovered, &GenderButton), With<Button>>,
        Query<(&Hovered, &VoiceButton), With<Button>>,
        Query<(&Hovered, &HairBeardCycleButton), With<Button>>,
    ),
    (
        hair_color_buttons,
        eye_color_buttons,
        outfit_pri_buttons,
        outfit_sec_buttons,
        randomize_buttons,
        action_buttons,
        modal_buttons,
    ): (
        Query<(&Hovered, &HairColorSwatchButton), With<Button>>,
        Query<(&Hovered, &EyeColorSwatchButton), With<Button>>,
        Query<(&Hovered, &OutfitPrimarySwatchButton), With<Button>>,
        Query<(&Hovered, &OutfitSecondarySwatchButton), With<Button>>,
        Query<&Hovered, With<CreatorRandomizeButton>>,
        Query<(&Hovered, &RaceMenuAction), With<Button>>,
        Query<(&Hovered, &CreatorConfirmModalAction), With<Button>>,
    ),
    (time, mouse, keyboard, creator_mode, mut active_drawer, mut name_input, mut confirm_modal): (
        Res<Time<Real>>,
        Res<ButtonInput<MouseButton>>,
        Res<ButtonInput<KeyCode>>,
        Res<CharacterCreatorMode>,
        ResMut<ActiveCreatorDrawer>,
        ResMut<CreatorNameInputState>,
        ResMut<CreatorConfirmModalState>,
    ),
    (mut roster, mut selected_race, mut selected_subrace, mut appearance, mut character_ready): (
        ResMut<CharacterRoster>,
        ResMut<SelectedRace>,
        ResMut<SelectedSubrace>,
        ResMut<CharacterAppearance>,
        ResMut<CharacterReady>,
    ),
    mut main_menu_phase: ResMut<MainMenuPhase>,
    mut next_state: ResMut<NextState<MenuState>>,
    mut commands: Commands,
) {
    let left_clicked = mouse.just_pressed(MouseButton::Left);
    let escape_pressed = keyboard.just_pressed(KeyCode::Escape);
    let enter_pressed =
        keyboard.just_pressed(KeyCode::Enter) || keyboard.just_pressed(KeyCode::NumpadEnter);

    let revert_to_active_roster =
        |roster: &CharacterRoster,
         selected_race: &mut SelectedRace,
         selected_subrace: &mut SelectedSubrace,
         appearance: &mut CharacterAppearance,
         character_ready: &mut CharacterReady| {
            if let Some(active) = roster.active() {
                selected_subrace.0 = active.origin;
                selected_race.0 = active.origin.rig_race();
                *appearance = active.appearance.clone();
                character_ready.0 = true;
            } else {
                character_ready.0 = false;
            }
        };

    let commit_character = |roster: &mut CharacterRoster,
                            mode: CharacterCreatorMode,
                            selected_race: &mut SelectedRace,
                            selected_subrace: &SelectedSubrace,
                            appearance: &mut CharacterAppearance,
                            character_ready: &mut CharacterReady| {
        if appearance.name.trim().is_empty() {
            appearance.name = "Adventurer".to_string();
        }
        selected_race.0 = selected_subrace.0.rig_race();
        match mode {
            CharacterCreatorMode::CreateNew => {
                roster.add_character(selected_subrace.0, appearance.clone());
            }
            CharacterCreatorMode::EditExisting(idx) => {
                roster.update_character(idx, appearance.clone());
            }
        }
        character_ready.0 = !roster.characters.is_empty();
    };

    // If the creation confirmation modal is open, handle ONLY modal inputs!
    if confirm_modal.0 {
        if escape_pressed {
            commands.trigger(UiSound::Click);
            confirm_modal.0 = false;
            return;
        }
        if enter_pressed {
            commands.trigger(UiSound::Click);
            confirm_modal.0 = false;
            commit_character(
                &mut roster,
                *creator_mode,
                &mut selected_race,
                &selected_subrace,
                &mut appearance,
                &mut character_ready,
            );
            *main_menu_phase = MainMenuPhase::ActionMenu;
            next_state.set(MenuState::MainMenu);
            return;
        }
        if left_clicked {
            for (hovered, m_action) in &modal_buttons {
                if hovered.get() {
                    commands.trigger(UiSound::Click);
                    confirm_modal.0 = false;
                    if *m_action == CreatorConfirmModalAction::Create {
                        commit_character(
                            &mut roster,
                            *creator_mode,
                            &mut selected_race,
                            &selected_subrace,
                            &mut appearance,
                            &mut character_ready,
                        );
                        *main_menu_phase = MainMenuPhase::ActionMenu;
                        next_state.set(MenuState::MainMenu);
                    }
                    return;
                }
            }
        }
        return;
    }

    let input_blocked_by_name = name_input.focused || name_input.just_unfocused;

    if !input_blocked_by_name && escape_pressed {
        commands.trigger(UiSound::Click);
        if active_drawer.0.is_some() {
            active_drawer.0 = None;
            return;
        }
        revert_to_active_roster(
            &roster,
            &mut selected_race,
            &mut selected_subrace,
            &mut appearance,
            &mut character_ready,
        );
        *main_menu_phase = MainMenuPhase::ActionMenu;
        next_state.set(MenuState::MainMenu);
        return;
    }

    if !input_blocked_by_name && enter_pressed {
        commands.trigger(UiSound::Click);
        if creator_mode.is_editing() {
            commit_character(
                &mut roster,
                *creator_mode,
                &mut selected_race,
                &selected_subrace,
                &mut appearance,
                &mut character_ready,
            );
            *main_menu_phase = MainMenuPhase::ActionMenu;
            next_state.set(MenuState::MainMenu);
        } else {
            confirm_modal.0 = true;
        }
        return;
    }

    if !left_clicked {
        return;
    }

    // Focus/unfocus Character Name input
    let clicked_name = name_box_q.iter().any(|h| h.get());
    if clicked_name {
        if !name_input.focused {
            commands.trigger(UiSound::Click);
            name_input.focused = true;
            name_input.cursor = appearance.name.chars().count();
        }
        return;
    } else if name_input.focused {
        name_input.focused = false;
    }

    // Toggle Settings-style cascading appearance drawer
    for (hovered, drawer_btn) in &drawer_buttons {
        if hovered.get() {
            commands.trigger(UiSound::Click);
            if active_drawer.0 == Some(drawer_btn.0) {
                active_drawer.0 = None;
            } else {
                active_drawer.0 = Some(drawer_btn.0);
            }
            return;
        }
    }

    // Race & Origin are LOCKED when editing an existing saved character!
    if !creator_mode.is_editing() {
        for (hovered, core_btn) in &core_race_buttons {
            if hovered.get() {
                let default_sub = core_btn.0.default_subrace();
                if selected_subrace.0.parent_race() != core_btn.0 {
                    selected_subrace.0 = default_sub;
                    selected_race.0 = default_sub.rig_race();
                    appearance.apply_origin_defaults(default_sub);
                }
                return;
            }
        }

        for (hovered, sub_btn) in &subrace_buttons {
            if hovered.get() {
                if selected_subrace.0 != sub_btn.0 {
                    selected_subrace.0 = sub_btn.0;
                    selected_race.0 = sub_btn.0.rig_race();
                    appearance.apply_origin_defaults(sub_btn.0);
                }
                return;
            }
        }
    }

    for (hovered, skin_btn) in &skin_buttons {
        if hovered.get() {
            if appearance.skin_tone != skin_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.skin_tone = skin_btn.0;
            }
            return;
        }
    }

    for (hovered, build_btn) in &build_buttons {
        if hovered.get() {
            if appearance.body_build != build_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.body_build = build_btn.0;
            }
            return;
        }
    }

    for (hovered, gender_btn) in &gender_buttons {
        if hovered.get() {
            if appearance.gender != gender_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.gender = gender_btn.0;
                if gender_btn.0 == CharacterGender::Feminine {
                    appearance.beard_style = crate::player::BeardStyle::None;
                    if !appearance.voice.is_female() {
                        appearance.voice = VoiceProfile::FemaleStandard;
                    }
                } else if appearance.voice.is_female() {
                    appearance.voice = VoiceProfile::MaleStandard;
                }
            }
            return;
        }
    }

    for (hovered, voice_btn) in &voice_buttons {
        if hovered.get() {
            appearance.voice = voice_btn.0;
            commands.trigger(PlayerVoiceEvent::Preview {
                voice: voice_btn.0,
                race: selected_subrace.0.rig_race(),
            });
            return;
        }
    }

    for (hovered, cyc_btn) in &cycle_buttons {
        if hovered.get() {
            commands.trigger(UiSound::Click);
            match cyc_btn {
                HairBeardCycleButton::HairPrev => {
                    appearance.hair_style = appearance.hair_style.prev();
                }
                HairBeardCycleButton::HairNext => {
                    appearance.hair_style = appearance.hair_style.next();
                }
                HairBeardCycleButton::BeardPrev => {
                    appearance.beard_style = appearance.beard_style.prev();
                }
                HairBeardCycleButton::BeardNext => {
                    appearance.beard_style = appearance.beard_style.next();
                }
            }
            return;
        }
    }

    for (hovered, hc_btn) in &hair_color_buttons {
        if hovered.get() {
            if appearance.hair_color != hc_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.hair_color = hc_btn.0;
            }
            return;
        }
    }

    for (hovered, ec_btn) in &eye_color_buttons {
        if hovered.get() {
            if appearance.eye_color != ec_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.eye_color = ec_btn.0;
            }
            return;
        }
    }

    for (hovered, pri_btn) in &outfit_pri_buttons {
        if hovered.get() {
            if appearance.outfit_primary != pri_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.outfit_primary = pri_btn.0;
            }
            return;
        }
    }

    for (hovered, sec_btn) in &outfit_sec_buttons {
        if hovered.get() {
            if appearance.outfit_secondary != sec_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.outfit_secondary = sec_btn.0;
            }
            return;
        }
    }

    for hovered in &randomize_buttons {
        if hovered.get() {
            commands.trigger(UiSound::Click);
            let mut s = (time.elapsed_secs_f64() * 1_000_000.0) as u64
                ^ ((appearance.skin_tone as u64) << 3)
                ^ ((appearance.hair_color as u64) << 7)
                ^ 0x9E37_79B9_7F4A_7C15;
            let mut next_u = || -> usize {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s as usize
            };
            let ramp_count = skin_ramps_for_origin(selected_subrace.0).len().max(1);
            appearance.skin_tone = (next_u() % ramp_count) as u8;
            appearance.body_build = BodyBuild::ALL[next_u() % BodyBuild::ALL.len()];
            appearance.gender = CharacterGender::ALL[next_u() % CharacterGender::ALL.len()];
            appearance.voice = VoiceProfile::ALL[next_u() % VoiceProfile::ALL.len()];
            appearance.hair_style =
                crate::player::HairStyle::ALL[next_u() % crate::player::HairStyle::ALL.len()];
            appearance.beard_style = if appearance.gender == CharacterGender::Feminine {
                crate::player::BeardStyle::None
            } else {
                crate::player::BeardStyle::ALL[next_u() % crate::player::BeardStyle::ALL.len()]
            };
            appearance.hair_color = (next_u() % crate::player::appearance::HAIR_COLORS.len()) as u8;
            appearance.eye_color = (next_u() % crate::player::appearance::EYE_COLORS.len()) as u8;
            appearance.outfit_primary =
                (next_u() % crate::player::appearance::OUTFIT_COLORS.len()) as u8;
            appearance.outfit_secondary =
                (next_u() % crate::player::appearance::OUTFIT_COLORS.len()) as u8;
            return;
        }
    }

    for (hovered, action) in &action_buttons {
        if hovered.get() {
            match action {
                RaceMenuAction::Back => {
                    revert_to_active_roster(
                        &roster,
                        &mut selected_race,
                        &mut selected_subrace,
                        &mut appearance,
                        &mut character_ready,
                    );
                    *main_menu_phase = MainMenuPhase::ActionMenu;
                    next_state.set(MenuState::MainMenu);
                }
                RaceMenuAction::Confirm => {
                    if creator_mode.is_editing() {
                        commit_character(
                            &mut roster,
                            *creator_mode,
                            &mut selected_race,
                            &selected_subrace,
                            &mut appearance,
                            &mut character_ready,
                        );
                        *main_menu_phase = MainMenuPhase::ActionMenu;
                        next_state.set(MenuState::MainMenu);
                    } else {
                        confirm_modal.0 = true;
                    }
                }
            }
            return;
        }
    }
}

pub(super) fn update_core_race_card_hover(
    creator_mode: Res<CharacterCreatorMode>,
    selected_subrace: Res<SelectedSubrace>,
    mut cards: Query<
        (
            &Hovered,
            Has<Pressed>,
            &CoreRaceCardButton,
            &mut BorderColor,
            &mut BackgroundColor,
            &Children,
        ),
        With<Button>,
    >,
    mut labels: Query<&mut TextColor, With<CoreRaceCardLabel>>,
) {
    if creator_mode.is_editing() {
        return;
    }
    let active_race = selected_subrace.0.parent_race();
    for (hovered, is_pressed, btn, mut border, mut bg, children) in &mut cards {
        let is_current = btn.0 == active_race;
        let is_active = hovered.get() || is_pressed;

        if is_active || is_current {
            *border = BorderColor::all(palette::ACCENT_LINE);
            *bg = BackgroundColor(palette::BTN_HOVER_BG);
        } else {
            *border = BorderColor::all(palette::PANEL_BORDER_SUBTLE);
            *bg = BackgroundColor(palette::PANEL_INNER_BG);
        }

        for child in children.iter() {
            if let Ok(mut text_color) = labels.get_mut(child) {
                text_color.0 = if is_active || is_current {
                    palette::TEXT_ACCENT
                } else {
                    palette::TEXT_PRIMARY
                };
            }
        }
    }
}

pub(super) fn update_subrace_card_hover(
    creator_mode: Res<CharacterCreatorMode>,
    selected_subrace: Res<SelectedSubrace>,
    mut cards: Query<
        (
            &Hovered,
            Has<Pressed>,
            &SubraceCardButton,
            &mut BorderColor,
            &mut BackgroundColor,
            &Children,
        ),
        With<Button>,
    >,
    mut labels: Query<&mut TextColor, With<SubraceCardLabel>>,
) {
    if creator_mode.is_editing() {
        return;
    }
    for (hovered, is_pressed, btn, mut border, mut bg, children) in &mut cards {
        let is_current = btn.0 == selected_subrace.0;
        let is_active = hovered.get() || is_pressed;

        if is_active || is_current {
            *border = BorderColor::all(palette::ACCENT_LINE);
            *bg = BackgroundColor(palette::BTN_HOVER_BG);
        } else {
            *border = BorderColor::all(palette::PANEL_BORDER_SUBTLE);
            *bg = BackgroundColor(palette::PANEL_INNER_BG);
        }

        for child in children.iter() {
            if let Ok(mut text_color) = labels.get_mut(child) {
                text_color.0 = if is_active || is_current {
                    palette::TEXT_ACCENT
                } else {
                    palette::TEXT_PRIMARY
                };
            }
        }
    }
}
