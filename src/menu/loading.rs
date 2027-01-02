use bevy::prelude::*;

use crate::{
    core::{AppFont, Localization, text_shadow_default},
    meshing::ChunkMeshingTask,
    world::{
        storage::VoxelWorld,
        streaming::{ChunkStreamingQueues, ChunkStreamingState, manager::ChunkGenerationTask},
    },
};

use super::{
    MenuState,
    theme::{DarkFantasyUiKit, palette, spawn_divider_h, spawn_nine_slice_panel},
};

pub const TOTAL_LOADING_TIPS: usize = 10;

/// Generates a well-distributed random tip index in 1..=TOTAL_LOADING_TIPS.
/// Uses SplitMix64 to break Windows high-resolution timer quantization (100ns chunks ending in 00).
pub fn random_loading_tip() -> usize {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0xA5A5_5A5A_1234_5678);

    let mut z = nanos.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z % TOTAL_LOADING_TIPS as u64) as usize) + 1
}

#[derive(Resource, Debug, Clone)]
pub struct LoadingState {
    pub display_progress: f32,
    pub target_progress: f32,
    pub total_chunks: usize,
    pub loaded_chunks: usize,
    pub elapsed_time: f32,
    pub min_duration: f32,
    pub max_duration: f32,
    pub is_complete: bool,
    pub return_cleanup_done: bool,
    pub current_tip_idx: usize,
    pub tip_cycle_timer: f32,
}

impl Default for LoadingState {
    fn default() -> Self {
        Self {
            display_progress: 0.0,
            target_progress: 0.0,
            total_chunks: 0,
            loaded_chunks: 0,
            elapsed_time: 0.0,
            min_duration: 0.5,
            max_duration: 8.0,
            is_complete: false,
            return_cleanup_done: false,
            current_tip_idx: random_loading_tip(),
            tip_cycle_timer: 0.0,
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadingPurpose {
    #[default]
    EnteringWorld,
    ReturningToMainMenu,
}

#[derive(Resource, Default)]
struct LoadingBackgroundCache(Vec<Handle<Image>>);

#[derive(Component)]
pub struct LoadingScreenRoot;

#[derive(Component)]
pub struct LoadingBarFill;

#[derive(Component)]
pub struct LoadingStatusText;

#[derive(Component)]
pub struct LoadingPercentText;

#[derive(Component)]
pub struct LoadingCounterText;

#[derive(Component)]
pub struct LoadingTipText;

pub struct LoadingScreenPlugin;

impl Plugin for LoadingScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoadingState>()
            .init_resource::<LoadingPurpose>()
            .init_resource::<LoadingBackgroundCache>()
            .add_systems(Startup, preload_loading_backgrounds)
            .add_systems(
                OnEnter(MenuState::Loading),
                (spawn_loading_screen, clear_particles_on_loading_enter),
            )
            .add_systems(OnExit(MenuState::Loading), despawn_loading_screen)
            .add_systems(
                Update,
                (
                    update_loading_progress,
                    animate_loading_ui,
                    check_loading_transition,
                )
                    .chain()
                    .run_if(in_state(MenuState::Loading)),
            );
    }
}

const LOADING_BG_PATHS: [&str; 6] = [
    "textures/interfaces/loading/loading_bg_01.png",
    "textures/interfaces/loading/loading_bg_02.png",
    "textures/interfaces/loading/loading_bg_03.png",
    "textures/interfaces/loading/loading_bg_04.png",
    "textures/interfaces/loading/loading_bg_05.png",
    "textures/interfaces/loading/loading_bg_06.png",
];

fn preload_loading_backgrounds(
    asset_server: Res<AssetServer>,
    mut cache: ResMut<LoadingBackgroundCache>,
) {
    cache.0 = LOADING_BG_PATHS
        .iter()
        .map(|path| asset_server.load(*path))
        .collect();
}

fn spawn_loading_screen(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    bg_cache: Res<LoadingBackgroundCache>,
    purpose: Res<LoadingPurpose>,
    app_font: Option<Res<AppFont>>,
    kit: Res<DarkFantasyUiKit>,
    loc: Option<Res<Localization>>,
    mut loading_state: ResMut<LoadingState>,
    mut last_bg_idx: Local<Option<usize>>,
) {
    *loading_state = LoadingState::default();
    if *purpose == LoadingPurpose::ReturningToMainMenu {
        loading_state.min_duration = 0.55;
    }
    let initial_tip = loading_state.current_tip_idx;

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0usize, |d| d.subsec_nanos() as usize);
    let mut bg_idx = (nanos.wrapping_mul(2654435761) >> 12) % LOADING_BG_PATHS.len();
    if Some(bg_idx) == *last_bg_idx {
        bg_idx = (bg_idx + 1) % LOADING_BG_PATHS.len();
    }
    *last_bg_idx = Some(bg_idx);
    let bg_texture: Handle<Image> = bg_cache
        .0
        .get(bg_idx)
        .cloned()
        .unwrap_or_else(|| asset_server.load(LOADING_BG_PATHS[bg_idx]));

    let font_handle = app_font.as_ref().map(|f| f.source());
    let heading_handle = app_font.as_ref().map(|f| f.heading());

    let make_heading_font = |size: f32| {
        let mut tf = TextFont {
            font_size: FontSize::Px(size),
            ..default()
        };
        if let Some(ref font) = heading_handle {
            tf.font = font.clone();
        }
        tf
    };

    let make_font = |size: f32| {
        let mut tf = TextFont {
            font_size: FontSize::Px(size),
            ..default()
        };
        if let Some(ref font) = font_handle {
            tf.font = font.clone();
        }
        tf
    };

    let title_str = loc
        .as_ref()
        .map_or("VOXEL ENGINE", |l| l.t("menu.main.title"));
    let version_str = loc
        .as_ref()
        .map_or("Alpha 0.4.0", |l| l.t("menu.main.version"));
    let loading_header_str = if *purpose == LoadingPurpose::ReturningToMainMenu {
        loc.as_ref().map_or("RETURNING TO MAIN MENU...", |l| {
            l.t("menu.loading.returning")
        })
    } else {
        loc.as_ref()
            .map_or("LOADING WORLD...", |l| l.t("menu.loading.title"))
    };
    let initial_status_str = if *purpose == LoadingPurpose::ReturningToMainMenu {
        loc.as_ref()
            .map_or("Unloading world & preparing camp...", |l| {
                l.t("menu.loading.unloading")
            })
    } else {
        loc.as_ref()
            .map_or("Generating terrain...", |l| l.t("menu.loading.generating"))
    };

    let tip_key = format!("menu.loading.tip_{initial_tip}");
    let tip_str = loc.as_ref().map_or(
        "Tip: No voxels were harmed during the procedural generation of this world.",
        |l| l.t(&tip_key),
    );

    commands
        .spawn((
            LoadingScreenRoot,
            BackgroundColor(Color::srgb(0.03, 0.04, 0.06)),
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                width: percent(100.0),
                height: percent(100.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            ZIndex(350),
        ))
        .with_children(|root| {
            // Randomized blurred in-game scenic screenshot background
            root.spawn((
                ImageNode {
                    image: bg_texture,
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    width: percent(100.0),
                    height: percent(100.0),
                    ..default()
                },
                ZIndex(0),
            ));

            // Atmospheric Dimming & Contrast Overlay
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    width: percent(100.0),
                    height: percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.01, 0.02, 0.03, 0.44)),
                ZIndex(1),
            ));

            // Header Container (Title & Subtitle)
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(12.0),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(6.0),
                    ..default()
                },
                ZIndex(10),
            ))
            .with_children(|header| {
                header.spawn((
                    Text::new(title_str),
                    make_heading_font(60.0),
                    TextColor(palette::TEXT_SILVER_BRIGHT),
                    TextShadow {
                        offset: Vec2::new(3.0, 3.0),
                        color: Color::srgba(0.0, 0.0, 0.0, 0.90),
                    },
                ));

                header.spawn((
                    Text::new(version_str),
                    make_heading_font(17.0),
                    TextColor(palette::TEXT_ACCENT),
                    text_shadow_default(),
                ));
            });

            // Center Loading Box Card (Dark Fantasy 9-slice frame)
            root.spawn((
                Node {
                    position_type: PositionType::Relative,
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(14.0),
                    padding: UiRect::axes(px(40.0), px(30.0)),
                    width: px(540.0),
                    ..default()
                },
                ZIndex(10),
            ))
            .with_children(|card| {
                spawn_nine_slice_panel(card, &kit);

                // Loading Section Title
                card.spawn((
                    Text::new(loading_header_str),
                    make_heading_font(22.0),
                    TextColor(palette::TEXT_SILVER_BRIGHT),
                    text_shadow_default(),
                    ZIndex(2),
                ));

                spawn_divider_h(
                    card,
                    &kit,
                    percent(100.0),
                    UiRect::vertical(px(2.0)),
                    Color::WHITE,
                );

                // Status row: Status message on left, Percentage on right
                card.spawn((
                    Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        width: percent(100.0),
                        ..default()
                    },
                    ZIndex(2),
                ))
                .with_children(|row| {
                    row.spawn((
                        LoadingStatusText,
                        Text::new(initial_status_str),
                        make_font(15.0),
                        TextColor(palette::TEXT_PRIMARY),
                        text_shadow_default(),
                    ));

                    row.spawn((
                        LoadingPercentText,
                        Text::new("0%"),
                        make_font(16.0),
                        TextColor(palette::TEXT_ACCENT),
                        text_shadow_default(),
                    ));
                });

                // Progress Bar Track
                card.spawn((
                    Node {
                        width: percent(100.0),
                        height: px(18.0),
                        border: UiRect::all(px(1.5)),
                        overflow: Overflow::clip(),
                        display: Display::Flex,
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(palette::SLOT_EMPTY_BG),
                    BorderColor::all(palette::PANEL_BORDER),
                    ZIndex(2),
                ))
                .with_children(|track| {
                    track.spawn((
                        LoadingBarFill,
                        Node {
                            width: percent(0.0),
                            height: percent(100.0),
                            ..default()
                        },
                        BackgroundColor(palette::CRIMSON_BORDER),
                    ));
                });

                // Chunk Counter
                card.spawn((
                    LoadingCounterText,
                    Text::new("0 / 0 chunks"),
                    make_font(13.0),
                    TextColor(palette::TEXT_MUTED),
                    text_shadow_default(),
                    ZIndex(2),
                ));
            });

            // Bottom Tip Container
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: percent(12.0),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(24.0), px(10.0)),
                    border: UiRect::all(px(1.0)),
                    max_width: px(700.0),
                    ..default()
                },
                BackgroundColor(palette::PANEL_INNER_BG),
                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                ZIndex(10),
            ))
            .with_children(|tip_box| {
                tip_box.spawn((
                    LoadingTipText,
                    Text::new(tip_str),
                    make_font(14.0),
                    TextColor(Color::srgba(0.85, 0.89, 0.95, 0.85)),
                    text_shadow_default(),
                ));
            });
        });
}

fn clear_particles_on_loading_enter(mut commands: Commands) {
    commands.queue(crate::environment::particles::clear_all_particle_pools);
}

fn despawn_loading_screen(mut commands: Commands, query: Query<Entity, With<LoadingScreenRoot>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

fn update_loading_progress(
    mut commands: Commands,
    time: Res<Time<Real>>,
    purpose: Res<LoadingPurpose>,
    diorama: Option<Res<super::diorama::MenuDioramaState>>,
    mut loading_state: ResMut<LoadingState>,
    streaming_state: Res<ChunkStreamingState>,
    world: Res<VoxelWorld>,
    queues: Res<ChunkStreamingQueues>,
    meshing_tasks: Query<&ChunkMeshingTask>,
    generation_tasks: Query<&ChunkGenerationTask>,
) {
    let dt = time.delta_secs();
    loading_state.elapsed_time += dt;

    if *purpose == LoadingPurpose::ReturningToMainMenu {
        // Perform the heavy world/mesh/session teardown ONLY after the opaque Loading Screen
        // has rendered for at least 1 frame (elapsed_time >= 0.03s) so zero void frame is ever visible!
        if !loading_state.return_cleanup_done && loading_state.elapsed_time >= 0.03 {
            loading_state.return_cleanup_done = true;
            commands.queue(|w: &mut World| {
                teardown_world_session(w, true);
            });
        }

        let diorama_ready = loading_state.return_cleanup_done && diorama.is_none_or(|d| d.loaded);
        let t = (loading_state.elapsed_time / loading_state.min_duration.max(0.25)).clamp(0.0, 1.0);
        loading_state.target_progress = if diorama_ready { t } else { t.min(0.85) };
        let smooth = 1.0 - (-10.0 * dt).exp();
        loading_state.display_progress +=
            (loading_state.target_progress - loading_state.display_progress) * smooth;
        if diorama_ready && loading_state.elapsed_time >= loading_state.min_duration {
            loading_state.display_progress = 1.0;
            loading_state.is_complete = true;
        }
        return;
    }

    let total_desired = streaming_state.desired_chunks.len();
    if total_desired == 0 {
        loading_state.target_progress = 0.05;
        let smooth = 1.0 - (-4.0 * dt).exp();
        loading_state.display_progress +=
            (loading_state.target_progress - loading_state.display_progress) * smooth;
        return;
    }

    loading_state.total_chunks = total_desired;

    let generated_count = streaming_state
        .desired_chunks
        .iter()
        .filter(|coord| world.contains_chunk(**coord))
        .count();

    let pending_remesh = queues.remesh.len() + meshing_tasks.iter().count();
    let pending_generation = queues.load.len() + generation_tasks.iter().count();

    let meshed_count = (generated_count as isize - pending_remesh as isize).max(0) as usize;
    loading_state.loaded_chunks = meshed_count.min(total_desired);

    let gen_ratio = (generated_count as f32 / total_desired as f32).clamp(0.0, 1.0);
    let mesh_ratio = (meshed_count as f32 / total_desired as f32).clamp(0.0, 1.0);
    let raw_progress = (gen_ratio * 0.5 + mesh_ratio * 0.5).clamp(0.0, 1.0);

    let fully_loaded =
        generated_count >= total_desired && pending_remesh == 0 && pending_generation == 0;
    let timed_out = loading_state.elapsed_time >= loading_state.max_duration;

    if fully_loaded || timed_out {
        loading_state.target_progress = 1.0;
        loading_state.is_complete = true;
    } else {
        loading_state.target_progress = raw_progress.clamp(0.05, 0.99);
    }

    let speed = if loading_state.is_complete { 8.0 } else { 4.0 };
    let smooth = 1.0 - (-speed * dt).exp();
    loading_state.display_progress +=
        (loading_state.target_progress - loading_state.display_progress) * smooth;
}

fn animate_loading_ui(
    time: Res<Time<Real>>,
    mut loading_state: ResMut<LoadingState>,
    loc: Option<Res<Localization>>,
    mut fill_query: Query<&mut Node, With<LoadingBarFill>>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<LoadingStatusText>>,
    mut percent_query: Query<
        &mut Text,
        (
            With<LoadingPercentText>,
            Without<LoadingStatusText>,
            Without<LoadingCounterText>,
            Without<LoadingTipText>,
        ),
    >,
    mut counter_query: Query<
        &mut Text,
        (
            With<LoadingCounterText>,
            Without<LoadingStatusText>,
            Without<LoadingPercentText>,
            Without<LoadingTipText>,
        ),
    >,
    mut tip_query: Query<
        &mut Text,
        (
            With<LoadingTipText>,
            Without<LoadingStatusText>,
            Without<LoadingPercentText>,
            Without<LoadingCounterText>,
        ),
    >,
) {
    let dt = time.delta_secs();
    let p = loading_state.display_progress.clamp(0.0, 1.0);

    for mut node in &mut fill_query {
        node.width = percent(p * 100.0);
    }

    let percent_int = (p * 100.0).floor() as u32;
    for mut text in &mut percent_query {
        **text = format!("{percent_int}%");
    }

    for mut text in &mut counter_query {
        **text = format!(
            "{} / {} chunks",
            loading_state.loaded_chunks, loading_state.total_chunks
        );
    }

    let status_str = if loading_state.is_complete || p >= 0.98 {
        loc.as_ref()
            .map_or("Mundo pronto!", |l| l.t("menu.loading.ready"))
    } else if p < 0.45 {
        loc.as_ref()
            .map_or("Gerando terreno...", |l| l.t("menu.loading.generating"))
    } else if p < 0.90 {
        loc.as_ref().map_or("Construindo blocos e malhas...", |l| {
            l.t("menu.loading.meshing")
        })
    } else {
        loc.as_ref()
            .map_or("Finalizando mundo...", |l| l.t("menu.loading.finalizing"))
    };

    let pulse = 0.75 + 0.25 * (time.elapsed_secs() * 4.0).sin().abs();
    for (mut text, mut color) in &mut status_query {
        **text = status_str.to_string();
        color.0 = Color::srgba(0.85, 0.90, 0.98, pulse);
    }

    // Dynamic tip rotation every 3.5 seconds during loading
    loading_state.tip_cycle_timer += dt;
    if loading_state.tip_cycle_timer >= 3.5 {
        loading_state.tip_cycle_timer = 0.0;
        let current = loading_state.current_tip_idx;
        let mut next = random_loading_tip();
        if next == current {
            next = (current % TOTAL_LOADING_TIPS) + 1;
        }
        loading_state.current_tip_idx = next;
        let tip_key = format!("menu.loading.tip_{}", loading_state.current_tip_idx);
        for mut tip_text in &mut tip_query {
            **tip_text = loc
                .as_ref()
                .map_or(
                    "Tip: No voxels were harmed during the procedural generation of this world.",
                    |l| l.t(&tip_key),
                )
                .to_string();
        }
    }
}

fn check_loading_transition(
    mut next_state: ResMut<NextState<MenuState>>,
    mut purpose: ResMut<LoadingPurpose>,
    loading_state: Res<LoadingState>,
) {
    if loading_state.is_complete
        && loading_state.elapsed_time >= loading_state.min_duration
        && loading_state.display_progress >= 0.98
    {
        match *purpose {
            LoadingPurpose::EnteringWorld => {
                next_state.set(MenuState::None);
            }
            LoadingPurpose::ReturningToMainMenu => {
                *purpose = LoadingPurpose::EnteringWorld;
                next_state.set(MenuState::MainMenu);
            }
        }
    }
}

/// Centralized session teardown shared when returning to the Main Menu (`deactivate_session = true`)
/// or restarting the active session (`deactivate_session = false`).
pub fn teardown_world_session(w: &mut World, deactivate_session: bool) {
    // Persist active character's XP, discoveries, and lifetime stats before resetting world stats
    if let (Some(xp), Some(journal)) = (
        w.get_resource::<crate::player::PlayerExperience>().cloned(),
        w.get_resource::<crate::menu::journal::JournalProgress>()
            .map(|j| {
                let mut snap = j.clone();
                snap.active_character_id = j.active_character_id;
                snap
            }),
    ) && let Some(mut roster) = w.get_resource_mut::<crate::player::CharacterRoster>()
        && let Some(active) = roster.active_mut()
    {
        xp.write_to_saved(&mut active.progression);
        journal.write_to_saved(&mut active.progression);
        roster.save_to_disk();
    }
    if let Some(mut journal) = w.get_resource_mut::<crate::menu::journal::JournalProgress>() {
        journal.reset_world_session();
    }

    if deactivate_session
        && let Some(mut session) = w.get_resource_mut::<crate::world::WorldSession>()
    {
        session.is_active = false;
    }

    if deactivate_session {
        if let Some(mut vw) = w.get_resource_mut::<VoxelWorld>() {
            vw.clear();
        }
        if let Some(mut mods) = w.get_resource_mut::<crate::world::WorldModificationStore>() {
            mods.clear();
        }
    }

    if let Some(mut cache) = w.get_resource_mut::<crate::world::ChunkCache>() {
        cache.clear();
    }
    if let Some(mut fq) = w.get_resource_mut::<crate::simulation::fluid::FluidUpdateQueue>() {
        fq.clear();
    }
    if let Some(mut cache) = w.get_resource_mut::<crate::map::cache::MapCache>() {
        cache.clear();
    }
    if let Some(mut wp) = w.get_resource_mut::<crate::map::world_map::WorldWaypoints>() {
        wp.waypoints.clear();
        wp.editing_id = None;
        wp.placing_mode = false;
        wp.ui_dirty = true;
    }

    // Despawn chunk/LOD meshes and lights safely via CommandQueue
    let mut cmd_queue = bevy::ecs::world::CommandQueue::default();
    if deactivate_session {
        if let Some(mut light_reg) = w.remove_resource::<crate::simulation::VoxelLightRegistry>() {
            let mut cmds = Commands::new(&mut cmd_queue, w);
            light_reg.clear(&mut cmds);
            cmd_queue.apply(w);
            w.insert_resource(light_reg);
        }
        if let Some(mut mesh_reg) = w.remove_resource::<crate::meshing::ChunkMeshRegistry>() {
            let mut cmds = Commands::new(&mut cmd_queue, w);
            mesh_reg.clear(&mut cmds);
            cmd_queue.apply(w);
            w.insert_resource(mesh_reg);
        }
    }
    if let Some(mut lod_reg) = w.remove_resource::<crate::meshing::LodMeshRegistry>() {
        let mut cmds = Commands::new(&mut cmd_queue, w);
        lod_reg.clear(&mut cmds);
        cmd_queue.apply(w);
        w.insert_resource(lod_reg);
    }

    if let Some(mut st) = w.get_resource_mut::<ChunkStreamingState>() {
        *st = ChunkStreamingState::default();
    }
    if let Some(mut q) = w.get_resource_mut::<ChunkStreamingQueues>() {
        *q = ChunkStreamingQueues::default();
    }
    let keep_display_pause = !deactivate_session
        && w.get_resource::<crate::generation::TerrainGenerator>()
            .is_some_and(|g| g.block_lab_mode)
        && w.get_resource::<crate::core::LocalConfig>()
            .is_some_and(|c| c.display_world_time_paused);
    if let Some(mut env) = w.get_resource_mut::<crate::environment::EnvironmentState>() {
        *env = crate::environment::EnvironmentState::default();
        env.is_time_paused = keep_display_pause;
    }
    if let Some(mut weather) = w.get_resource_mut::<crate::environment::weather::WeatherManager>() {
        *weather = crate::environment::weather::WeatherManager::default();
    }
    if let Some(mut lightning) = w.get_resource_mut::<crate::environment::weather::LightningState>()
    {
        *lightning = crate::environment::weather::LightningState::default();
    }
    if let Some(mut wind) = w.get_resource_mut::<crate::environment::weather::WindState>() {
        *wind = crate::environment::weather::WindState::default();
    }
    crate::environment::particles::clear_all_particle_pools(w);
    if let Some(mut spawner) = w.get_resource_mut::<crate::entities::spawner::MobSpawnerState>() {
        spawner.block_lab_spawned = false;
        spawner.timer = 1.0;
    }
    let mob_entities: Vec<Entity> = w
        .query_filtered::<Entity, With<crate::entities::Mob>>()
        .iter(w)
        .collect();
    for entity in mob_entities {
        if let Ok(ec) = w.get_entity_mut(entity) {
            ec.despawn();
        }
    }
    if let Some(mut thunder) =
        w.get_resource_mut::<crate::audio::weather_audio::PendingThunderQueue>()
    {
        thunder.0.clear();
    }
    if let Some(mut vitals) = w.get_resource_mut::<crate::player::PlayerVitals>() {
        *vitals = crate::player::PlayerVitals::default();
    }
    if let Some(mut hb) = w.get_resource_mut::<crate::player::hotbar::Hotbar>() {
        *hb = crate::player::hotbar::Hotbar::default();
    }
    if let Some(mut inv) = w.get_resource_mut::<crate::player::PlayerInventory>() {
        *inv = crate::player::PlayerInventory::default();
    }
    if let Some(mut sel) = w.get_resource_mut::<crate::gameplay::SelectedVoxel>() {
        sel.0 = None;
    }
}
