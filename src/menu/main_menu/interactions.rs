use super::*;
use std::sync::Arc;

use bevy::{
    ecs::system::SystemParam, picking::hover::Hovered, prelude::*, ui::Pressed, ui_widgets::Button,
};

use crate::{
    audio::UiSound,
    core::{AppFont, Localization},
    generation::TerrainGenerator,
    player::{
        CharacterReady, CharacterSubrace, PLAYER_EYE_HEIGHT, Player, PlayerCamera, PlayerMotion,
        SelectedRace, SelectedSubrace, WorldSpawnPoint,
    },
    world::{VOXEL_SIZE, WorldSession},
};

use super::super::{
    MenuReturnTarget, MenuState, ThemedButton,
    theme::{DarkFantasyUiKit, FantasyButtonStyle, palette},
};

pub(super) fn handle_main_menu_splash_inputs(
    time: Res<Time>,
    mut phase: ResMut<MainMenuPhase>,
    diorama: Option<Res<super::super::diorama::MenuDioramaState>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut quit_modal_q: Query<(&mut Node, &mut Visibility), With<MainMenuQuitModal>>,
    quit_btns_q: Query<(Entity, &Hovered, &MainMenuButtonAction), With<Button>>,
    mut commands: Commands,
) {
    if *phase != MainMenuPhase::Splash {
        return;
    }

    // Wait until the startup black curtain & Splash title fade-in are underway
    let ui_alpha = diorama.as_ref().map_or(1.0, |d| d.intro_ui_alpha);
    if time.elapsed_secs() < 0.45 || ui_alpha < 0.35 {
        return;
    }

    let modal_open = quit_modal_q
        .iter()
        .any(|(_, vis)| *vis == Visibility::Visible);

    // Pressing ESC on Splash toggles the "Quit to Desktop?" confirmation modal instead of entering ActionMenu!
    if keyboard.just_pressed(KeyCode::Escape) {
        let next_open = !modal_open;
        for (mut node, mut vis) in &mut quit_modal_q {
            node.display = if next_open {
                Display::Flex
            } else {
                Display::None
            };
            *vis = if next_open {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
        commands.trigger(UiSound::Click);
        return;
    }

    // While the Quit confirmation modal is open, handle only ConfirmQuit / CancelQuit clicks
    if modal_open {
        if mouse.just_pressed(MouseButton::Left) {
            for (entity, hovered, action) in &quit_btns_q {
                if !hovered.get() {
                    continue;
                }
                commands.entity(entity).remove::<Pressed>();
                match *action {
                    MainMenuButtonAction::ConfirmQuit => {
                        commands.write_message(bevy::app::AppExit::Success);
                        return;
                    }
                    MainMenuButtonAction::CancelQuit => {
                        for (mut node, mut vis) in &mut quit_modal_q {
                            node.display = Display::None;
                            *vis = Visibility::Hidden;
                        }
                        commands.trigger(UiSound::Click);
                        return;
                    }
                    _ => {}
                }
            }
        }
        return;
    }

    let key_pressed = keyboard.get_just_pressed().any(|k| *k != KeyCode::Escape);
    let mouse_pressed = mouse.get_just_pressed().next().is_some();

    if key_pressed || mouse_pressed {
        *phase = MainMenuPhase::ActionMenu;
        commands.trigger(UiSound::Click);
    }
}

#[derive(SystemParam)]
pub(super) struct WorldLaunchParams<'w, 's> {
    pub(super) terrain_generator: Option<ResMut<'w, TerrainGenerator>>,
    pub(super) world_spawn: Option<ResMut<'w, WorldSpawnPoint>>,
    pub(super) player_q:
        Query<'w, 's, (&'static mut Transform, &'static mut PlayerMotion), With<Player>>,
    pub(super) camera_q:
        Query<'w, 's, &'static mut Transform, (With<PlayerCamera>, Without<Player>)>,
    pub(super) world_session: Option<ResMut<'w, WorldSession>>,
    pub(super) game_mode: Option<ResMut<'w, crate::player::GameMode>>,
    pub(super) env_state: Option<ResMut<'w, crate::environment::EnvironmentState>>,
    pub(super) local_config: Option<Res<'w, crate::core::LocalConfig>>,
    pub(super) active_save: Option<ResMut<'w, crate::world::ActiveCampaignSave>>,
    pub(super) saves_list: Option<ResMut<'w, MainMenuSavesList>>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn handle_main_menu_action_buttons(
    buttons_query: Query<(Entity, &Hovered, &MainMenuButtonAction), With<Button>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut phase: ResMut<MainMenuPhase>,
    mut launch: WorldLaunchParams,
    mut next_state: ResMut<NextState<MenuState>>,
    mut menu_return_target: ResMut<MenuReturnTarget>,
    (
        mut roster,
        mut creator_mode,
        mut selected_subrace,
        mut selected_race,
        mut appearance,
        mut character_ready,
    ): (
        ResMut<crate::player::CharacterRoster>,
        ResMut<super::super::race_selection::CharacterCreatorMode>,
        Option<ResMut<SelectedSubrace>>,
        Option<ResMut<SelectedRace>>,
        Option<ResMut<crate::player::CharacterAppearance>>,
        Option<ResMut<CharacterReady>>,
    ),
    mut commands: Commands,
) {
    if *phase == MainMenuPhase::Splash {
        return;
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        *phase = match *phase {
            MainMenuPhase::NewGameModeSelect | MainMenuPhase::LoadSaveSelect => {
                MainMenuPhase::ActionMenu
            }
            MainMenuPhase::ActionMenu => MainMenuPhase::Splash,
            MainMenuPhase::Splash => MainMenuPhase::Splash,
        };
        for (entity, _, _) in &buttons_query {
            commands.entity(entity).remove::<Pressed>();
        }
        commands.trigger(UiSound::Click);
        return;
    }

    let left_clicked = mouse.just_pressed(MouseButton::Left);
    if !left_clicked {
        return;
    }

    for (clicked_entity, hovered, action) in &buttons_query {
        if hovered.get() {
            commands.entity(clicked_entity).remove::<Pressed>();
            match action {
                MainMenuButtonAction::Continue => {
                    if *phase == MainMenuPhase::Splash
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    if let Some(latest) = launch
                        .saves_list
                        .as_ref()
                        .and_then(|l| l.0.first().cloned())
                        && let Some(ref mut active_save) = launch.active_save
                    {
                        active_save.pending_load_slot = Some(latest.slot_id);
                        commands.trigger(UiSound::Click);
                    }
                }
                MainMenuButtonAction::LoadSaveMenu => {
                    if *phase == MainMenuPhase::Splash
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    *phase = if *phase == MainMenuPhase::LoadSaveSelect {
                        MainMenuPhase::ActionMenu
                    } else {
                        MainMenuPhase::LoadSaveSelect
                    };
                    commands.trigger(UiSound::Click);
                }
                MainMenuButtonAction::LoadSaveSlot(slot_id) => {
                    if *phase != MainMenuPhase::LoadSaveSelect
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    if let Some(ref mut active_save) = launch.active_save {
                        active_save.pending_load_slot = Some(slot_id.clone());
                        commands.trigger(UiSound::Click);
                    }
                }
                MainMenuButtonAction::DeleteSaveSlot(slot_id) => {
                    if *phase != MainMenuPhase::LoadSaveSelect {
                        return;
                    }
                    if let Err(e) = crate::world::saves::delete_campaign_save(slot_id) {
                        error!("Failed to delete save '{slot_id}': {e}");
                    } else {
                        commands.trigger(UiSound::Click);
                        if let Some(ref mut active_save) = launch.active_save {
                            active_save.saves_dirty = true;
                        }
                        roster.set_changed();
                    }
                }
                MainMenuButtonAction::NewGame => {
                    if *phase == MainMenuPhase::Splash
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    *phase = if *phase == MainMenuPhase::NewGameModeSelect {
                        MainMenuPhase::ActionMenu
                    } else {
                        MainMenuPhase::NewGameModeSelect
                    };
                    commands.trigger(UiSound::Click);
                }
                MainMenuButtonAction::StartAdventure => {
                    if *phase != MainMenuPhase::NewGameModeSelect
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    if let Some(ref mut gm) = launch.game_mode {
                        **gm = crate::player::GameMode::Survival;
                    }

                    if let Some(ref mut terrain_gen) = launch.terrain_generator {
                        let adv = Arc::new(crate::generation::AdventureWorldMap::new());
                        crate::generation::biome::set_active_adventure_tint_map(Some(adv.clone()));
                        terrain_gen.adventure_map = Some(adv);
                        terrain_gen.block_lab_mode = false;
                        terrain_gen.version = terrain_gen.version.wrapping_add(1);

                        let (sx, sz) = terrain_gen.active_spawn_world_xz();
                        let col = terrain_gen.sample_column(sx, sz);
                        let sy =
                            (col.terrain_height.max(terrain_gen.sea_level) + 2) as f32 * VOXEL_SIZE;
                        let spawn_pos =
                            Vec3::new(sx as f32 * VOXEL_SIZE, sy, sz as f32 * VOXEL_SIZE);
                        if let Some(ref mut ws) = launch.world_spawn {
                            ws.0 = spawn_pos;
                        }
                        for (mut tf, mut motion) in &mut launch.player_q {
                            tf.translation = spawn_pos;
                            motion.velocity = Vec3::ZERO;
                        }
                        for mut cam_tf in &mut launch.camera_q {
                            cam_tf.translation = spawn_pos + Vec3::Y * PLAYER_EYE_HEIGHT;
                        }
                    }

                    if let (Some(sub), Some(race)) = (&selected_subrace, selected_race.as_mut()) {
                        race.0 = sub.0.rig_race();
                    }
                    if let Some(ref mut env) = launch.env_state {
                        env.day_count = 1;
                        env.time_of_day = crate::environment::time::NEW_WORLD_START_TIME;
                        env.phase = crate::environment::DayPhase::Morning;
                        env.is_time_paused = false;
                    }
                    if let Some(ref mut active_save) = launch.active_save {
                        let (host_name, host_id) = roster
                            .active()
                            .map(|c| (c.appearance.name.clone(), c.id))
                            .unwrap_or_else(|| ("Adventurer".to_string(), 0));
                        active_save.current_slot_id = None;
                        active_save.current_save_name.clear();
                        active_save.host_character_name = host_name;
                        active_save.host_character_id = host_id;
                        active_save.autosave_elapsed_secs = 0.0;
                    }
                    if let Some(ref mut session) = launch.world_session {
                        session.is_active = true;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    menu_return_target.0 = MenuState::Pause;
                    next_state.set(MenuState::Loading);
                }
                MainMenuButtonAction::StartLaboratory
                | MainMenuButtonAction::StartBlockLaboratory => {
                    if *phase != MainMenuPhase::NewGameModeSelect
                        || !character_ready.as_ref().is_some_and(|r| r.0)
                    {
                        return;
                    }
                    let is_block_lab =
                        matches!(action, MainMenuButtonAction::StartBlockLaboratory);
                    if let Some(ref mut gm) = launch.game_mode {
                        **gm = crate::player::GameMode::Creative;
                    }
                    if let Some(ref mut env) = launch.env_state {
                        env.day_count = 1;
                        env.time_of_day = crate::environment::time::NEW_WORLD_START_TIME;
                        env.phase = crate::environment::DayPhase::Morning;
                        env.is_time_paused = if is_block_lab {
                            launch
                                .local_config
                                .as_deref()
                                .is_some_and(|c| c.display_world_time_paused)
                        } else {
                            false
                        };
                    }

                    if let Some(ref mut terrain_gen) = launch.terrain_generator {
                        let lab = crate::generation::LaboratoryWorldMap::new();
                        crate::generation::biome::set_active_adventure_tint_map(None);
                        terrain_gen.laboratory_map = Arc::new(lab);
                        terrain_gen.adventure_map = None;
                        terrain_gen.block_lab_mode = is_block_lab;
                        terrain_gen.version = terrain_gen.version.wrapping_add(1);

                        let (sx, sz, sy) = if is_block_lab {
                            (0, 0, 15.0 * VOXEL_SIZE)
                        } else {
                            let (lx, lz) = terrain_gen.laboratory_map.spawn_world_xz();
                            let col = terrain_gen.sample_column(lx, lz);
                            let ly = (col.terrain_height.max(terrain_gen.sea_level) + 2) as f32
                                * VOXEL_SIZE;
                            (lx, lz, ly)
                        };
                        let spawn_pos =
                            Vec3::new(sx as f32 * VOXEL_SIZE, sy, sz as f32 * VOXEL_SIZE);
                        if let Some(ref mut ws) = launch.world_spawn {
                            ws.0 = spawn_pos;
                        }
                        for (mut tf, mut motion) in &mut launch.player_q {
                            tf.translation = spawn_pos;
                            motion.velocity = Vec3::ZERO;
                        }
                        for mut cam_tf in &mut launch.camera_q {
                            cam_tf.translation = spawn_pos + Vec3::Y * PLAYER_EYE_HEIGHT;
                        }
                    }

                    if let (Some(sub), Some(race)) = (&selected_subrace, selected_race.as_mut()) {
                        race.0 = sub.0.rig_race();
                    }
                    if let Some(ref mut session) = launch.world_session {
                        session.is_active = true;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    menu_return_target.0 = MenuState::Pause;
                    next_state.set(MenuState::Loading);
                }
                MainMenuButtonAction::SelectCharacter => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    commands.trigger(UiSound::Click);
                    *creator_mode = super::super::race_selection::CharacterCreatorMode::CreateNew;
                    let def_origin = CharacterSubrace::default();
                    if let Some(ref mut sub) = selected_subrace {
                        sub.0 = def_origin;
                    }
                    if let Some(ref mut race) = selected_race {
                        race.0 = def_origin.rig_race();
                    }
                    if let Some(ref mut app) = appearance {
                        let mut fresh = crate::player::CharacterAppearance::default();
                        fresh.apply_origin_defaults(def_origin);
                        *app.as_mut() = fresh;
                    }
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::RaceSelection);
                }
                MainMenuButtonAction::SelectRosterSlot(idx) => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    if let Some(saved) = roster.characters.get(*idx).cloned() {
                        commands.trigger(UiSound::Click);
                        roster.active_index = Some(*idx);
                        roster.save_to_disk();
                        if let Some(ref mut sub) = selected_subrace {
                            sub.0 = saved.origin;
                        }
                        if let Some(ref mut race) = selected_race {
                            race.0 = saved.origin.rig_race();
                        }
                        if let Some(ref mut app) = appearance {
                            *app.as_mut() = saved.appearance;
                        }
                        if let Some(ref mut ready) = character_ready {
                            ready.0 = true;
                        }
                    }
                }
                MainMenuButtonAction::EditActiveCharacter => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    if let Some(idx) = roster.active_index
                        && let Some(saved) = roster.characters.get(idx).cloned()
                    {
                        *phase = MainMenuPhase::ActionMenu;
                        commands.trigger(UiSound::Click);
                        *creator_mode =
                            super::super::race_selection::CharacterCreatorMode::EditExisting(idx);
                        if let Some(ref mut sub) = selected_subrace {
                            sub.0 = saved.origin;
                        }
                        if let Some(ref mut race) = selected_race {
                            race.0 = saved.origin.rig_race();
                        }
                        if let Some(ref mut app) = appearance {
                            *app.as_mut() = saved.appearance;
                        }
                        menu_return_target.0 = MenuState::MainMenu;
                        next_state.set(MenuState::RaceSelection);
                    }
                }
                MainMenuButtonAction::DeleteActiveCharacter => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    if let Some(idx) = roster.active_index {
                        commands.trigger(UiSound::Click);
                        roster.delete_character(idx);
                        if let Some(active) = roster.active().cloned() {
                            if let Some(ref mut sub) = selected_subrace {
                                sub.0 = active.origin;
                            }
                            if let Some(ref mut race) = selected_race {
                                race.0 = active.origin.rig_race();
                            }
                            if let Some(ref mut app) = appearance {
                                *app.as_mut() = active.appearance;
                            }
                            if let Some(ref mut ready) = character_ready {
                                ready.0 = true;
                            }
                        } else {
                            *phase = MainMenuPhase::ActionMenu;
                            if let Some(ref mut ready) = character_ready {
                                ready.0 = false;
                            }
                        }
                    }
                }
                MainMenuButtonAction::Settings => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::Settings);
                }
                MainMenuButtonAction::Controls => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::Controls);
                }
                MainMenuButtonAction::Screenshots => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    *phase = MainMenuPhase::ActionMenu;
                    menu_return_target.0 = MenuState::MainMenu;
                    next_state.set(MenuState::Screenshots);
                }
                MainMenuButtonAction::Quit | MainMenuButtonAction::ConfirmQuit => {
                    if *phase == MainMenuPhase::Splash {
                        return;
                    }
                    commands.write_message(bevy::app::AppExit::Success);
                }
                MainMenuButtonAction::CancelQuit => {}
            }
            return;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn refresh_main_menu_on_roster_change(
    mut commands: Commands,
    root_q: Query<Entity, With<MainMenuRoot>>,
    asset_server: Res<AssetServer>,
    kit: Res<DarkFantasyUiKit>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<Localization>>,
    phase: Res<MainMenuPhase>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<crate::player::CharacterAppearance>>,
    roster: Option<Res<crate::player::CharacterRoster>>,
    character_ready: Option<Res<CharacterReady>>,
    saves_list: Option<ResMut<MainMenuSavesList>>,
) {
    if !roster.as_ref().is_some_and(|r| r.is_changed()) || *phase == MainMenuPhase::Splash {
        return;
    }
    for e in &root_q {
        commands.entity(e).despawn();
    }
    spawn_main_menu(
        commands,
        asset_server,
        kit,
        app_font,
        loc,
        phase,
        selected_subrace,
        appearance,
        roster,
        character_ready,
        saves_list,
    );
}

pub(super) fn update_main_menu_button_hover(
    mut themed_buttons_query: Query<
        (
            &Hovered,
            Has<Pressed>,
            &ThemedButton,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children,
        ),
        (With<Button>, Without<FantasyButtonStyle>),
    >,
    mut labels_query: Query<&mut TextColor, With<MainMenuButtonLabel>>,
) {
    for (hovered, is_pressed, style, mut bg, mut border, children) in &mut themed_buttons_query {
        let is_active = hovered.get() || is_pressed;
        let (bg_col, border_col) = style.colors(hovered.get(), is_pressed);
        bg.0 = bg_col;
        *border = BorderColor::all(border_col);

        for child in children.iter() {
            if let Ok(mut text_color) = labels_query.get_mut(child) {
                text_color.0 = if is_active {
                    palette::TEXT_SILVER_BRIGHT
                } else {
                    palette::TEXT_PRIMARY
                };
            }
        }
    }
}

pub(super) fn animate_main_menu_splash(
    time: Res<Time>,
    phase: Res<MainMenuPhase>,
    diorama: Option<Res<super::super::diorama::MenuDioramaState>>,
    mut title_query: Query<
        (&mut TextColor, &mut TextShadow),
        (
            With<MainMenuSplashTitleText>,
            Without<MainMenuSplashVersionText>,
            Without<MainMenuPromptText>,
        ),
    >,
    mut divider_query: Query<&mut ImageNode, With<MainMenuSplashDivider>>,
    mut version_query: Query<
        (&mut TextColor, &mut TextShadow),
        (
            With<MainMenuSplashVersionText>,
            Without<MainMenuSplashTitleText>,
            Without<MainMenuPromptText>,
        ),
    >,
    mut prompt_query: Query<
        (&mut TextColor, &mut TextShadow),
        (
            With<MainMenuPromptText>,
            Without<MainMenuSplashTitleText>,
            Without<MainMenuSplashVersionText>,
        ),
    >,
) {
    if *phase != MainMenuPhase::Splash {
        return;
    }

    let ui_a = diorama.as_ref().map_or(1.0, |d| d.intro_ui_alpha);
    let t = time.elapsed_secs() * 3.5;
    let prompt_pulse = (0.35 + 0.65 * t.sin().abs()) * ui_a;

    for (mut color, mut shadow) in &mut title_query {
        color.0 = Color::srgba(0.93, 0.92, 0.90, ui_a);
        shadow.color = Color::srgba(0.0, 0.0, 0.0, 0.92 * ui_a);
    }
    for mut img in &mut divider_query {
        img.color = Color::srgba(1.0, 1.0, 1.0, 0.88 * ui_a);
    }
    for (mut color, mut shadow) in &mut version_query {
        color.0 = Color::srgba(0.84, 0.28, 0.32, 0.90 * ui_a);
        shadow.color = Color::srgba(0.0, 0.0, 0.0, 0.85 * ui_a);
    }
    for (mut color, mut shadow) in &mut prompt_query {
        color.0 = Color::srgba(0.96, 0.97, 1.0, prompt_pulse);
        shadow.color = Color::srgba(0.0, 0.0, 0.0, 0.95 * prompt_pulse);
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn sync_main_menu_phase(
    phase: Res<MainMenuPhase>,
    mut splash_query: Query<
        (&mut Node, &mut Visibility),
        (
            With<MainMenuSplashContainer>,
            Without<MainMenuActionContainer>,
            Without<MainMenuNewGameContainer>,
            Without<MainMenuLoadSaveContainer>,
        ),
    >,
    mut action_query: Query<
        (&mut Node, &mut Visibility),
        (
            With<MainMenuActionContainer>,
            Without<MainMenuSplashContainer>,
            Without<MainMenuNewGameContainer>,
            Without<MainMenuLoadSaveContainer>,
        ),
    >,
    mut new_game_query: Query<
        (&mut Node, &mut Visibility),
        (
            With<MainMenuNewGameContainer>,
            Without<MainMenuSplashContainer>,
            Without<MainMenuActionContainer>,
            Without<MainMenuLoadSaveContainer>,
        ),
    >,
    mut load_save_query: Query<
        (&mut Node, &mut Visibility),
        (
            With<MainMenuLoadSaveContainer>,
            Without<MainMenuSplashContainer>,
            Without<MainMenuActionContainer>,
            Without<MainMenuNewGameContainer>,
        ),
    >,
    mut nav_styles: Query<(&MainMenuButtonAction, &mut FantasyButtonStyle)>,
) {
    let is_splash = *phase == MainMenuPhase::Splash;
    let is_action = *phase != MainMenuPhase::Splash;
    let is_new_game = *phase == MainMenuPhase::NewGameModeSelect;
    let is_load_save = *phase == MainMenuPhase::LoadSaveSelect;

    if !phase.is_changed() {
        return;
    }

    for (action, mut style) in &mut nav_styles {
        let next = (is_new_game && matches!(action, MainMenuButtonAction::NewGame))
            || (is_load_save && matches!(action, MainMenuButtonAction::LoadSaveMenu));
        if style.active != next {
            style.active = next;
        }
    }

    for (mut node, mut vis) in &mut splash_query {
        node.display = if is_splash {
            Display::Flex
        } else {
            Display::None
        };
        *vis = if is_splash {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for (mut node, mut vis) in &mut action_query {
        node.display = if is_action {
            Display::Flex
        } else {
            Display::None
        };
        *vis = if is_action {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for (mut node, mut vis) in &mut new_game_query {
        node.display = if is_new_game {
            Display::Flex
        } else {
            Display::None
        };
        *vis = if is_new_game {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for (mut node, mut vis) in &mut load_save_query {
        node.display = if is_load_save {
            Display::Flex
        } else {
            Display::None
        };
        *vis = if is_load_save {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
