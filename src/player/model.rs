use std::f32::consts::PI;

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    prelude::*,
    render::mesh::{Indices, PrimitiveTopology},
};

use crate::{
    gameplay::{
        SelectedVoxel, VoxelItemMeshCache,
        feedback::{BlockBreakEvent, BlockPlaceEvent},
    },
    menu::MenuState,
    meshing::{ChunkMaterial, OpaqueChunkMaterial},
    world::Voxel,
};

use super::{
    CharacterRace, CharacterSubrace, GameMode, InspectorInteraction, PLAYER_HEIGHT, Player,
    PlayerEnvironmentStatus, PlayerStance, SelectedRace, SelectedSubrace,
    controller::{PlayerCamera, PlayerMotion},
    hotbar::Hotbar,
};

pub(crate) const PIXEL_SCALE: f32 = PLAYER_HEIGHT / 32.0; // 0.05625m per pixel -> 32 pixels = 1.8m

#[derive(Component)]
pub struct PlayerModelRoot;

#[derive(Component)]
pub struct PlayerHead;

#[derive(Component)]
pub struct PlayerTorso;

#[derive(Component)]
pub struct PlayerLeftArm;

#[derive(Component)]
pub struct PlayerRightArm;

#[derive(Component)]
pub struct PlayerLeftLeg;

#[derive(Component)]
pub struct PlayerRightLeg;

#[derive(Component)]
pub struct PlayerThirdPersonHeldItem;

#[derive(Component)]
pub struct PlayerLeftArmHeldItem;

#[derive(Component)]
pub struct PlayerFirstPersonRig;

#[derive(Component)]
pub struct PlayerFirstPersonArm;

#[derive(Component)]
pub struct PlayerFirstPersonHeldItem;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerLimb {
    Head,
    Torso,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

#[derive(Component, Default)]
pub struct PlayerAnimState {
    pub walk_cycle: f32,
    pub swim_cycle: f32,
    pub body_yaw: f32,
}

#[derive(Resource)]
pub struct PlayerHandAnimState {
    /// Mining / attack swing progress [0.0 .. 1.0], 0.0 = idle
    pub swing_timer: f32,
    pub is_swinging: bool,
    /// Placement dip/recoil progress [0.0 .. 1.0]
    pub place_recoil: f32,
    /// Equip raise progress [0.0 .. 1.0], 1.0 = fully raised
    pub equip_progress: f32,
    pub last_voxel: Option<Voxel>,
    pub last_slot: usize,
    pub displayed_voxel: Option<Voxel>,
    pub displayed_left_voxel: Option<Voxel>,
    pub mesh_initialized: bool,
    pub left_mesh_initialized: bool,
}

impl Default for PlayerHandAnimState {
    fn default() -> Self {
        Self {
            swing_timer: 0.0,
            is_swinging: false,
            place_recoil: 0.0,
            equip_progress: 1.0,
            last_voxel: None,
            last_slot: 0,
            displayed_voxel: None,
            displayed_left_voxel: None,
            mesh_initialized: false,
            left_mesh_initialized: false,
        }
    }
}

#[derive(Resource)]
pub struct PlayerRaceMaterials {
    pub skin: Handle<StandardMaterial>,
    pub torso: Handle<StandardMaterial>,
    pub arms: Handle<StandardMaterial>,
    pub legs: Handle<StandardMaterial>,
}

pub struct PlayerModelPlugin;

impl Plugin for PlayerModelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerHandAnimState>()
            .add_observer(on_block_break_hand_swing)
            .add_observer(on_block_place_hand_recoil)
            .add_systems(Startup, setup_player_model)
            .add_systems(
                Update,
                (
                    sync_player_race_materials,
                    trigger_hand_swing_on_click,
                    sync_held_item_meshes,
                    update_player_model.after(crate::player::PlayerSet::Movement),
                )
                    .chain(),
            );
    }
}

fn on_block_break_hand_swing(
    _event: On<BlockBreakEvent>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
) {
    hand_anim.is_swinging = true;
    hand_anim.swing_timer = 0.0;
}

fn on_block_place_hand_recoil(
    _event: On<BlockPlaceEvent>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
) {
    hand_anim.place_recoil = 1.0;
    if !hand_anim.is_swinging {
        hand_anim.is_swinging = true;
        hand_anim.swing_timer = 0.0;
    }
}

fn trigger_hand_swing_on_click(
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    menu_state: Option<Res<State<MenuState>>>,
    inspector: Option<Res<InspectorInteraction>>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
) {
    if menu_state.is_some_and(|s| *s.get() != MenuState::None)
        || inspector.is_some_and(|i| i.active)
    {
        return;
    }

    let primary_just_pressed = control_settings
        .as_ref()
        .map_or(mouse.just_pressed(MouseButton::Left), |c| {
            c.is_action_just_pressed(crate::core::InputAction::PrimaryAction, &keyboard, &mouse)
        });
    let primary_held = control_settings
        .as_ref()
        .map_or(mouse.pressed(MouseButton::Left), |c| {
            c.is_action_pressed(crate::core::InputAction::PrimaryAction, &keyboard, &mouse)
        });

    if primary_just_pressed || (primary_held && !hand_anim.is_swinging) {
        hand_anim.is_swinging = true;
        hand_anim.swing_timer = 0.0;
    }
}

pub fn setup_player_model(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    selected_race: Option<Res<SelectedRace>>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<super::CharacterAppearance>>,
) {
    let subrace = selected_subrace.map_or(CharacterSubrace::default(), |s| s.0);
    let rig_race = selected_race.map_or_else(|| subrace.rig_race(), |r| r.0);
    let app = appearance.map_or_else(super::CharacterAppearance::default, |a| a.clone());
    let skin_ramp = app.active_skin_ramp(subrace);

    let skin_image = images.add(super::appearance::compose_character_skin_image(&app, subrace));
    let char_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(skin_image.clone()),
        perceptual_roughness: skin_ramp.perceptual_roughness,
        reflectance: 0.22,
        cull_mode: None,
        ..default()
    });

    commands.insert_resource(super::PlayerCharacterMaterial {
        image: skin_image,
        material: char_mat.clone(),
    });

    let skin_mat = char_mat.clone();
    let torso_mat = char_mat.clone();
    let arms_mat = char_mat.clone();
    let legs_mat = char_mat.clone();

    commands.insert_resource(PlayerRaceMaterials {
        skin: skin_mat.clone(),
        torso: torso_mat.clone(),
        arms: arms_mat.clone(),
        legs: legs_mat.clone(),
    });

    let head_mesh = meshes.add(build_head_mesh(rig_race, app.hair_style, app.beard_style));
    let torso_mesh = meshes.add(build_torso_mesh(rig_race, app.gender));
    let left_arm_mesh = meshes.add(build_left_arm_mesh());
    let right_arm_mesh = meshes.add(build_right_arm_mesh());
    let left_leg_mesh = meshes.add(build_left_leg_mesh());
    let right_leg_mesh = meshes.add(build_right_leg_mesh());
    let dummy_item_mesh = meshes.add(build_left_arm_mesh());

    // Pre-warm the vertex-colored StandardMaterial PBR pipeline used by extruded 3D held items
    // (flint tools, torches, etc.) during startup so they NEVER flash sky-blue on frame 0 of gameplay!
    let mut warmup_mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    warmup_mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0, 0.0, 0.0], [0.001, 0.0, 0.0], [0.0, 0.001, 0.0]],
    );
    warmup_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 3]);
    warmup_mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; 3]);
    warmup_mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 1.0, 1.0, 1.0]; 3]);
    warmup_mesh.insert_indices(bevy::mesh::Indices::U32(vec![0, 1, 2]));
    let warmup_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.78,
        reflectance: 0.22,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(warmup_mesh)),
        MeshMaterial3d(warmup_mat),
        NotShadowCaster,
        bevy::camera::visibility::NoFrustumCulling,
        Transform::from_xyz(0.0, -500.0, 0.0),
        Visibility::Visible,
    ));

    // Also pre-warm the non-vertex-colored double-sided StandardMaterial pipeline used by the
    // player character limbs so Create Character never flashes blue/gray on first reveal!
    let mut char_warmup_mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    char_warmup_mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0, 0.0, 0.0], [0.001, 0.0, 0.0], [0.0, 0.001, 0.0]],
    );
    char_warmup_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 3]);
    char_warmup_mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; 3]);
    char_warmup_mesh.insert_indices(bevy::mesh::Indices::U32(vec![0, 1, 2]));
    commands.spawn((
        Mesh3d(meshes.add(char_warmup_mesh)),
        MeshMaterial3d(skin_mat.clone()),
        NotShadowCaster,
        bevy::camera::visibility::NoFrustumCulling,
        Transform::from_xyz(0.0, -500.0, 0.0),
        Visibility::Visible,
    ));

    // Root entity at player origin (feet at y=0)
    let root = commands
        .spawn((
            PlayerModelRoot,
            PlayerAnimState::default(),
            Transform::default(),
            Visibility::Inherited,
        ))
        .id();

    // Torso (waist pivot at y = 0.675)
    let torso = commands
        .spawn((
            PlayerTorso,
            PlayerLimb::Torso,
            Mesh3d(torso_mesh),
            MeshMaterial3d(torso_mat),
            Transform::from_translation(Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();

    // Head (neck pivot at top of torso: local y = 12 * PIXEL_SCALE)
    let head = commands
        .spawn((
            PlayerHead,
            PlayerLimb::Head,
            Mesh3d(head_mesh),
            MeshMaterial3d(skin_mat),
            Transform::from_translation(Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Hidden, // Hidden in 1st person, visible in 3rd person
        ))
        .id();

    // Left Arm (shoulder pivot at top left of torso: local x = +6 * PIXEL_SCALE, y = 12 * PIXEL_SCALE)
    let left_arm = commands
        .spawn((
            PlayerLeftArm,
            PlayerLimb::LeftArm,
            NotShadowCaster,
            Mesh3d(left_arm_mesh),
            MeshMaterial3d(arms_mat.clone()),
            Transform::from_translation(Vec3::new(6.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();

    let left_held_item = commands
        .spawn((
            PlayerLeftArmHeldItem,
            NotShadowCaster,
            Mesh3d(dummy_item_mesh.clone()),
            Transform::from_translation(Vec3::new(0.0, -10.5 * PIXEL_SCALE, 2.2 * PIXEL_SCALE))
                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.35, 0.75, 0.0))
                .with_scale(Vec3::splat(0.72)),
            Visibility::Hidden,
        ))
        .id();
    commands.entity(left_arm).add_child(left_held_item);

    // Right Arm (shoulder pivot at top right of torso: local x = -6 * PIXEL_SCALE, y = 12 * PIXEL_SCALE)
    let right_arm = commands
        .spawn((
            PlayerRightArm,
            PlayerLimb::RightArm,
            NotShadowCaster,
            Mesh3d(right_arm_mesh),
            MeshMaterial3d(arms_mat),
            Transform::from_translation(Vec3::new(-6.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();

    // Held item attached directly to the tip of the player's right arm (used in both 1st and 3rd person)
    let tp_held_item = commands
        .spawn((
            PlayerThirdPersonHeldItem,
            NotShadowCaster,
            Mesh3d(dummy_item_mesh),
            Transform::from_translation(Vec3::new(0.0, -10.5 * PIXEL_SCALE, 2.2 * PIXEL_SCALE))
                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.35, 0.75, 0.0))
                .with_scale(Vec3::splat(0.72)),
            Visibility::Hidden,
        ))
        .id();
    commands.entity(right_arm).add_child(tp_held_item);

    // Left Leg (hip pivot at y = 12 * PIXEL_SCALE, x = +2 * PIXEL_SCALE)
    let left_leg = commands
        .spawn((
            PlayerLeftLeg,
            PlayerLimb::LeftLeg,
            Mesh3d(left_leg_mesh),
            MeshMaterial3d(legs_mat.clone()),
            Transform::from_translation(Vec3::new(2.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();

    // Right Leg (hip pivot at y = 12 * PIXEL_SCALE, x = -2 * PIXEL_SCALE)
    let right_leg = commands
        .spawn((
            PlayerRightLeg,
            PlayerLimb::RightLeg,
            Mesh3d(right_leg_mesh),
            MeshMaterial3d(legs_mat),
            Transform::from_translation(Vec3::new(-2.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();

    // Build hierarchy:
    // root -> [torso, left_leg, right_leg]
    // torso -> [head, left_arm, right_arm]
    commands
        .entity(torso)
        .add_children(&[head, left_arm, right_arm]);
    commands
        .entity(root)
        .add_children(&[torso, left_leg, right_leg]);
}

#[allow(clippy::too_many_arguments)]
pub fn sync_player_race_materials(
    selected_race: Option<Res<SelectedRace>>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<super::CharacterAppearance>>,
    char_mat: Option<Res<super::PlayerCharacterMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut head_query: Query<&mut Mesh3d, (With<PlayerHead>, Without<PlayerTorso>)>,
    mut torso_query: Query<&mut Mesh3d, (With<PlayerTorso>, Without<PlayerHead>)>,
) {
    let race_changed = selected_race.as_ref().is_some_and(|r| r.is_changed());
    let subrace_changed = selected_subrace.as_ref().is_some_and(|s| s.is_changed());
    let app_changed = appearance.as_ref().is_some_and(|a| a.is_changed());
    if !race_changed && !subrace_changed && !app_changed {
        return;
    }

    let subrace = selected_subrace.map_or(CharacterSubrace::default(), |s| s.0);
    let rig_race = selected_race.map_or_else(|| subrace.rig_race(), |r| r.0);
    let app = appearance.map_or_else(super::CharacterAppearance::default, |a| a.clone());

    if let Some(cm) = char_mat {
        if let Some(mut img) = images.get_mut(&cm.image) {
            img.data = Some(super::appearance::compose_character_skin_bytes(&app, subrace));
        }
        if let Some(mut mat) = materials.get_mut(&cm.material) {
            mat.perceptual_roughness = app.active_skin_ramp(subrace).perceptual_roughness;
        }
    }

    if race_changed || subrace_changed || app_changed {
        let new_head = meshes.add(build_head_mesh(rig_race, app.hair_style, app.beard_style));
        for mut mesh3d in &mut head_query {
            mesh3d.0 = new_head.clone();
        }

        let new_torso = meshes.add(build_torso_mesh(rig_race, app.gender));
        for mut mesh3d in &mut torso_query {
            mesh3d.0 = new_torso.clone();
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_held_item_meshes(
    mut commands: Commands,
    selected_voxel: Option<Res<SelectedVoxel>>,
    hotbar: Option<Res<Hotbar>>,
    player_inv: Option<Res<super::PlayerInventory>>,
    game_settings: Option<Res<crate::menu::GameSettings>>,
    chunk_material: Option<Res<ChunkMaterial>>,
    mut item_mesh_cache: Option<ResMut<VoxelItemMeshCache>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_materials: ResMut<Assets<StandardMaterial>>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
    mut fp_item_query: Query<
        (Entity, &mut Mesh3d),
        (
            With<PlayerFirstPersonHeldItem>,
            Without<PlayerThirdPersonHeldItem>,
            Without<PlayerLeftArmHeldItem>,
        ),
    >,
    mut tp_item_query: Query<
        (Entity, &mut Mesh3d),
        (
            With<PlayerThirdPersonHeldItem>,
            Without<PlayerFirstPersonHeldItem>,
            Without<PlayerLeftArmHeldItem>,
        ),
    >,
    mut left_item_query: Query<
        (Entity, &mut Mesh3d),
        (
            With<PlayerLeftArmHeldItem>,
            Without<PlayerFirstPersonHeldItem>,
            Without<PlayerThirdPersonHeldItem>,
        ),
    >,
) {
    let main_voxel = selected_voxel.and_then(|s| s.0).filter(|v| !v.is_empty());
    let offhand_voxel = player_inv
        .as_ref()
        .and_then(|inv| inv.offhand_slot)
        .filter(|v| !v.is_empty());
    let left_handed = game_settings.as_ref().is_some_and(|s| s.left_handed);
    let current_slot = hotbar.as_ref().map_or(0, |h| h.active_slot);

    // Detect slot or main-hand item change to trigger smooth equip raise animation
    if main_voxel != hand_anim.last_voxel || current_slot != hand_anim.last_slot {
        hand_anim.last_voxel = main_voxel;
        hand_anim.last_slot = current_slot;
        hand_anim.equip_progress = 0.0;
    }

    let (right_voxel, left_voxel) = if left_handed {
        (offhand_voxel, main_voxel)
    } else {
        (main_voxel, offhand_voxel)
    };

    let Some(chunk_material) = chunk_material else {
        return;
    };
    let Some(ref mut cache) = item_mesh_cache else {
        return;
    };

    if hand_anim.displayed_voxel != right_voxel || !hand_anim.mesh_initialized {
        hand_anim.displayed_voxel = right_voxel;
        hand_anim.mesh_initialized = true;

        if let Some(voxel) = right_voxel {
            if let Some(icon_path) = crate::gameplay::voxel_item_texture_path(voxel)
                && let Some(ext_mesh) =
                    cache.get_or_create_extruded_held_mesh(voxel, icon_path, &mut meshes)
            {
                let ext_mat = cache.get_or_create_extruded_material(&mut std_materials);
                for (entity, mut mesh3d) in &mut fp_item_query {
                    mesh3d.0 = ext_mesh.clone();
                    commands
                        .entity(entity)
                        .remove::<MeshMaterial3d<OpaqueChunkMaterial>>()
                        .insert(MeshMaterial3d(ext_mat.clone()));
                }
                for (entity, mut mesh3d) in &mut tp_item_query {
                    mesh3d.0 = ext_mesh.clone();
                    commands
                        .entity(entity)
                        .remove::<MeshMaterial3d<OpaqueChunkMaterial>>()
                        .insert(MeshMaterial3d(ext_mat.clone()));
                }
            } else {
                let mesh_handle =
                    cache.get_or_create_held_mesh(voxel, &mut meshes, &chunk_material);
                let mat_handle = chunk_material.opaque.clone();

                for (entity, mut mesh3d) in &mut fp_item_query {
                    mesh3d.0 = mesh_handle.clone();
                    commands
                        .entity(entity)
                        .remove::<MeshMaterial3d<StandardMaterial>>()
                        .insert(MeshMaterial3d(mat_handle.clone()));
                }

                for (entity, mut mesh3d) in &mut tp_item_query {
                    mesh3d.0 = mesh_handle.clone();
                    commands
                        .entity(entity)
                        .remove::<MeshMaterial3d<StandardMaterial>>()
                        .insert(MeshMaterial3d(mat_handle.clone()));
                }
            }
        }
    }

    if hand_anim.displayed_left_voxel != left_voxel || !hand_anim.left_mesh_initialized {
        hand_anim.displayed_left_voxel = left_voxel;
        hand_anim.left_mesh_initialized = true;

        if let Some(voxel) = left_voxel {
            if let Some(icon_path) = crate::gameplay::voxel_item_texture_path(voxel)
                && let Some(ext_mesh) =
                    cache.get_or_create_extruded_held_mesh(voxel, icon_path, &mut meshes)
            {
                let ext_mat = cache.get_or_create_extruded_material(&mut std_materials);
                for (entity, mut mesh3d) in &mut left_item_query {
                    mesh3d.0 = ext_mesh.clone();
                    commands
                        .entity(entity)
                        .remove::<MeshMaterial3d<OpaqueChunkMaterial>>()
                        .insert(MeshMaterial3d(ext_mat.clone()));
                }
            } else {
                let mesh_handle =
                    cache.get_or_create_held_mesh(voxel, &mut meshes, &chunk_material);
                let mat_handle = chunk_material.opaque.clone();
                for (entity, mut mesh3d) in &mut left_item_query {
                    mesh3d.0 = mesh_handle.clone();
                    commands
                        .entity(entity)
                        .remove::<MeshMaterial3d<StandardMaterial>>()
                        .insert(MeshMaterial3d(mat_handle.clone()));
                }
            }
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn update_player_model(
    time: Res<Time>,
    env_status: Res<PlayerEnvironmentStatus>,
    game_mode: Res<GameMode>,
    (
        selected_race,
        appearance,
        creator_cam,
        game_settings,
        free_cam,
        world_session,
        mut diorama_stand_blend,
    ): (
        Option<Res<SelectedRace>>,
        Option<Res<super::CharacterAppearance>>,
        Option<Res<crate::menu::race_selection::CharacterCreatorCameraState>>,
        Option<Res<crate::menu::GameSettings>>,
        Option<Res<super::FreeCamState>>,
        Option<Res<crate::world::WorldSession>>,
        Local<f32>,
    ),
    menu_state: Option<Res<State<MenuState>>>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
    player: Single<(&Transform, &PlayerMotion), With<Player>>,
    camera: Single<(&PlayerCamera, &Transform), (With<Camera3d>, Without<Player>)>,
    model_root: Single<
        (&mut Transform, &mut PlayerAnimState),
        (
            With<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
            Without<PlayerLimb>,
            Without<PlayerFirstPersonRig>,
        ),
    >,
    mut limbs_query: Query<
        (&PlayerLimb, &mut Transform, Option<&mut Visibility>),
        (
            Without<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
            Without<PlayerFirstPersonRig>,
            Without<PlayerFirstPersonArm>,
            Without<PlayerFirstPersonHeldItem>,
            Without<PlayerThirdPersonHeldItem>,
            Without<PlayerLeftArmHeldItem>,
        ),
    >,
    mut fp_rig_query: Query<
        (&mut Transform, &mut Visibility),
        (
            With<PlayerFirstPersonRig>,
            Without<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
            Without<PlayerLimb>,
            Without<PlayerLeftArmHeldItem>,
        ),
    >,
    mut fp_arm_query: Query<
        (&mut Transform, &mut Visibility),
        (
            With<PlayerFirstPersonArm>,
            Without<PlayerFirstPersonRig>,
            Without<PlayerFirstPersonHeldItem>,
            Without<PlayerThirdPersonHeldItem>,
            Without<PlayerLeftArmHeldItem>,
            Without<PlayerLimb>,
            Without<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
        ),
    >,
    mut fp_item_query: Query<
        (&mut Transform, &mut Visibility),
        (
            With<PlayerFirstPersonHeldItem>,
            Without<PlayerFirstPersonRig>,
            Without<PlayerFirstPersonArm>,
            Without<PlayerThirdPersonHeldItem>,
            Without<PlayerLeftArmHeldItem>,
            Without<PlayerLimb>,
            Without<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
        ),
    >,
    mut tp_item_query: Query<
        (&mut Transform, &mut Visibility),
        (
            With<PlayerThirdPersonHeldItem>,
            Without<PlayerFirstPersonRig>,
            Without<PlayerFirstPersonArm>,
            Without<PlayerFirstPersonHeldItem>,
            Without<PlayerLeftArmHeldItem>,
            Without<PlayerLimb>,
            Without<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
        ),
    >,
    mut left_item_query: Query<
        (&mut Transform, &mut Visibility),
        (
            With<PlayerLeftArmHeldItem>,
            Without<PlayerFirstPersonRig>,
            Without<PlayerFirstPersonArm>,
            Without<PlayerFirstPersonHeldItem>,
            Without<PlayerThirdPersonHeldItem>,
            Without<PlayerLimb>,
            Without<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
        ),
    >,
) {
    let (player_transform, motion) = player.into_inner();
    let (camera_controller, camera_transform) = camera.into_inner();
    let (mut root_transform, mut anim_state) = model_root.into_inner();

    let race = selected_race.map_or(CharacterRace::Human, |r| r.0);
    let mut props = race.proportions();
    if let Some(ref app) = appearance {
        let (tx, ax, sh) = app.body_build.width_multipliers();
        let gm = app.gender.shoulder_multiplier();
        props.torso_scale.x *= tx * gm;
        props.arm_scale.x *= ax * gm;
        props.arm_scale.z *= ax;
        props.shoulder_spread *= sh * gm;
    }

    let current_menu = menu_state.as_ref().map(|s| *s.get());
    let is_paused = matches!(
        current_menu,
        Some(
            MenuState::Pause
                | MenuState::Settings
                | MenuState::Controls
                | MenuState::MainMenu
                | MenuState::RaceSelection
                | MenuState::Loading
        )
    );
    let in_pregame_menu = matches!(
        current_menu,
        Some(MenuState::MainMenu | MenuState::RaceSelection | MenuState::Loading)
    );

    let delta_seconds = if is_paused { 0.0 } else { time.delta_secs() };

    // Advance hand swing, placement recoil, and equip raise animations
    if hand_anim.is_swinging {
        hand_anim.swing_timer += delta_seconds * 4.2;
        if hand_anim.swing_timer >= 1.0 {
            hand_anim.swing_timer = 0.0;
            hand_anim.is_swinging = false;
        }
    }
    if hand_anim.place_recoil > 0.0 {
        hand_anim.place_recoil = (hand_anim.place_recoil - delta_seconds * 5.5).max(0.0);
    }
    if hand_anim.equip_progress < 1.0 {
        hand_anim.equip_progress = (hand_anim.equip_progress + delta_seconds * 6.0).min(1.0);
    }

    let swing_phase = if hand_anim.is_swinging {
        (hand_anim.swing_timer * PI).sin()
    } else {
        0.0
    };

    // 1. First-Person vs Third-Person Visibility:
    let is_third_person = camera_controller.is_third_person();
    let is_free_cam = free_cam.as_ref().is_some_and(|fc| fc.0);
    let is_spectator = *game_mode == GameMode::Spectator;
    let hide_held_items = is_spectator || is_free_cam;
    let should_show_head = is_free_cam || is_third_person;
    let has_right_item = hand_anim.displayed_voxel.is_some();
    let has_left_item = hand_anim.displayed_left_voxel.is_some();
    let left_handed = game_settings.as_ref().is_some_and(|s| s.left_handed);

    // Cozy seated/standing campfire pose across ALL pre-game diorama menus
    // (MainMenu, RaceSelection, Settings, Controls, Screenshots).
    // Smoothly stands up in front of the oak bench in Create Character (RaceSelection)
    // and stays cleanly seated on the bench in MainMenu, Settings, Controls, and Screenshots!
    let in_diorama_menu = !world_session.as_ref().is_some_and(|s| s.is_active)
        && matches!(
            current_menu,
            Some(
                MenuState::MainMenu
                    | MenuState::RaceSelection
                    | MenuState::Settings
                    | MenuState::Controls
                    | MenuState::Screenshots
            )
        );
    if in_diorama_menu {
        let dt = time.delta_secs().min(0.05);
        let target_stand = if current_menu == Some(MenuState::RaceSelection) {
            1.0f32
        } else {
            0.0f32
        };
        let step = 1.0 - (-6.0 * dt).exp();
        *diorama_stand_blend += (target_stand - *diorama_stand_blend) * step;
        let sb = diorama_stand_blend.clamp(0.0, 1.0);
        // Smoothstep easing for natural stand-up / sit-down motion
        let s = sb * sb * (3.0 - 2.0 * sb);

        let breathe = (time.elapsed_secs() * 1.8).sin() * 0.028;
        let head_sway = (time.elapsed_secs() * 0.7).sin() * 0.06;

        // Step comfortably forward off the 0.5m oak slab bench onto the grass as the hero stands up
        // Seated (s=0): drop -0.30m so hips rest flush on the 0.5m oak slab; Standing (s=1): -0.48m onto grass!
        let forward_dir = player_transform.rotation * Vec3::Z;
        let stand_offset = forward_dir * (1.18 * s) + Vec3::Y * (-0.30 * (1.0 - s) - 0.48 * s);
        let preview_yaw = creator_cam.as_ref().map_or(0.0, |c| c.preview_yaw_offset);
        root_transform.translation = player_transform.translation + stand_offset;
        root_transform.rotation =
            player_transform.rotation * Quat::from_rotation_y(preview_yaw * s);

        for (_, mut fp_vis) in &mut fp_rig_query {
            *fp_vis = Visibility::Hidden;
        }
        for (_, mut arm_vis) in &mut fp_arm_query {
            *arm_vis = Visibility::Hidden;
        }
        for (_, mut tp_vis) in &mut tp_item_query {
            *tp_vis = Visibility::Hidden;
        }
        for (_, mut lt_vis) in &mut left_item_query {
            *lt_vis = Visibility::Hidden;
        }

        let seat_hip_y = 6.0 * PIXEL_SCALE * props.leg_scale.y;
        let stand_hip_y = 12.0 * PIXEL_SCALE * props.leg_scale.y;
        let hip_y = seat_hip_y + (stand_hip_y - seat_hip_y) * s;
        let hip_x = 2.0 * PIXEL_SCALE * props.torso_scale.x;

        let torso_lean = 0.08 * (1.0 - s);
        let arm_pitch = -0.55 * (1.0 - s) + -0.06 * s;
        let arm_splay = 0.14 * (1.0 - s) + 0.07 * s;
        let leg_pitch = -1.35 * (1.0 - s);
        let leg_splay = 0.10 * (1.0 - s);

        for (limb, mut transform, mut vis) in &mut limbs_query {
            if let Some(ref mut vis) = vis
                && **vis != Visibility::Inherited
            {
                **vis = Visibility::Inherited;
            }
            match limb {
                PlayerLimb::Torso => {
                    transform.scale = props.torso_scale;
                    transform.translation = Vec3::new(0.0, hip_y, 0.0);
                    transform.rotation = Quat::from_rotation_x(torso_lean + breathe * 0.5);
                }
                PlayerLimb::Head => {
                    transform.scale = props.head_scale / props.torso_scale;
                    transform.translation = Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0);
                    transform.rotation = Quat::from_rotation_y(head_sway)
                        * Quat::from_rotation_x(0.04 * (1.0 - s) - breathe * 0.4);
                }
                PlayerLimb::LeftArm => {
                    transform.scale = props.arm_scale / props.torso_scale;
                    transform.rotation =
                        Quat::from_rotation_x(arm_pitch + breathe) * Quat::from_rotation_z(arm_splay);
                }
                PlayerLimb::RightArm => {
                    transform.scale = props.arm_scale / props.torso_scale;
                    transform.rotation = Quat::from_rotation_x(arm_pitch - breathe)
                        * Quat::from_rotation_z(-arm_splay);
                }
                PlayerLimb::LeftLeg => {
                    transform.scale = props.leg_scale;
                    transform.translation = Vec3::new(hip_x, hip_y, 0.0);
                    transform.rotation =
                        Quat::from_rotation_x(leg_pitch) * Quat::from_rotation_y(leg_splay);
                }
                PlayerLimb::RightLeg => {
                    transform.scale = props.leg_scale;
                    transform.translation = Vec3::new(-hip_x, hip_y, 0.0);
                    transform.rotation =
                        Quat::from_rotation_x(leg_pitch) * Quat::from_rotation_y(-leg_splay);
                }
            }
        }
        return;
    }

    if is_free_cam {
        let breathe = (time.elapsed_secs() * 2.0).sin() * 0.025;
        let leg_height = 12.0 * PIXEL_SCALE * props.leg_scale.y;
        let torso_base_rot = match motion.stance {
            PlayerStance::Crouching => Quat::from_rotation_x(0.22),
            PlayerStance::Crawling => Quat::from_rotation_x(1.52),
            PlayerStance::Standing => Quat::IDENTITY,
        };
        for (limb, mut transform, mut vis) in &mut limbs_query {
            match limb {
                PlayerLimb::Head => {
                    if let Some(ref mut vis) = vis
                        && **vis != Visibility::Inherited
                    {
                        **vis = Visibility::Inherited;
                    }
                }
                PlayerLimb::Torso => {
                    if motion.stance == PlayerStance::Standing && !motion.flying {
                        transform.translation = Vec3::new(0.0, leg_height, 0.0);
                    }
                    transform.rotation = torso_base_rot * Quat::from_rotation_x(breathe * 0.6);
                }
                PlayerLimb::LeftArm => {
                    if motion.grounded && motion.stance == PlayerStance::Standing {
                        transform.rotation = Quat::from_rotation_x(breathe);
                    }
                }
                PlayerLimb::RightArm => {
                    if let Some(ref mut vis) = vis
                        && **vis != Visibility::Inherited
                    {
                        **vis = Visibility::Inherited;
                    }
                    if motion.grounded && motion.stance == PlayerStance::Standing {
                        let hold_offset = if has_right_item { -0.35 } else { -0.08 };
                        transform.rotation = Quat::from_rotation_x(hold_offset - breathe);
                    }
                }
                PlayerLimb::LeftLeg | PlayerLimb::RightLeg => {}
            }
        }
        return;
    }

    // Unused legacy first-person rig queries remain hidden
    for (_, mut fp_vis) in &mut fp_rig_query {
        *fp_vis = Visibility::Hidden;
    }
    for (_, mut arm_vis) in &mut fp_arm_query {
        *arm_vis = Visibility::Hidden;
    }
    for (_, mut item_vis) in &mut fp_item_query {
        *item_vis = Visibility::Hidden;
    }

    // Update right-arm held item (visible in both 1st and 3rd person)
    for (mut tp_tf, mut tp_vis) in &mut tp_item_query {
        let target = if !hide_held_items && !in_pregame_menu && has_right_item {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *tp_vis != target {
            *tp_vis = target;
        }
        if !hide_held_items && !in_pregame_menu && has_right_item {
            let is_extruded_item = hand_anim
                .displayed_voxel
                .is_some_and(|v| crate::gameplay::voxel_item_texture_path(v).is_some());
            if is_extruded_item {
                let is_torch = hand_anim.displayed_voxel.is_some_and(Voxel::is_torch);
                tp_tf.translation = Vec3::new(0.0, -10.4 * PIXEL_SCALE, 5.2 * PIXEL_SCALE);
                tp_tf.rotation = if is_torch {
                    Quat::from_euler(EulerRot::YXZ, 1.57, 0.0, 0.22)
                } else {
                    Quat::from_euler(EulerRot::YXZ, -1.57, 0.0, -0.22)
                };
                tp_tf.scale = Vec3::splat(1.0);
            } else {
                tp_tf.translation = Vec3::new(0.0, -10.2 * PIXEL_SCALE, 2.6 * PIXEL_SCALE);
                tp_tf.rotation = Quat::from_euler(EulerRot::YXZ, 0.25, 0.55, 0.0);
                tp_tf.scale = Vec3::splat(0.82);
            }
        }
    }

    // Update left-arm held item (off-hand in right-handed mode, main hand in left-handed mode)
    for (mut lt_tf, mut lt_vis) in &mut left_item_query {
        let target = if !hide_held_items && !in_pregame_menu && has_left_item {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *lt_vis != target {
            *lt_vis = target;
        }
        if !hide_held_items && !in_pregame_menu && has_left_item {
            let is_extruded_item = hand_anim
                .displayed_left_voxel
                .is_some_and(|v| crate::gameplay::voxel_item_texture_path(v).is_some());
            if is_extruded_item {
                let is_torch = hand_anim.displayed_left_voxel.is_some_and(Voxel::is_torch);
                lt_tf.translation = Vec3::new(0.0, -10.4 * PIXEL_SCALE, 5.2 * PIXEL_SCALE);
                lt_tf.rotation = if is_torch {
                    Quat::from_euler(EulerRot::YXZ, 1.57, 0.0, 0.22)
                } else {
                    Quat::from_euler(EulerRot::YXZ, -1.57, 0.0, -0.22)
                };
                lt_tf.scale = Vec3::splat(1.0);
            } else {
                lt_tf.translation = Vec3::new(0.0, -10.2 * PIXEL_SCALE, 2.6 * PIXEL_SCALE);
                lt_tf.rotation = Quat::from_euler(EulerRot::YXZ, -0.25, 0.55, 0.0);
                lt_tf.scale = Vec3::splat(0.82);
            }
        }
    }

    // 2. Body Yaw Alignment:
    let (_, camera_pitch, _) = camera_transform.rotation.to_euler(EulerRot::YXZ);
    let camera_yaw = camera_controller.yaw;

    let h_vel = Vec2::new(motion.velocity.x, motion.velocity.z);
    let h_speed = h_vel.length();

    let free_orbit_enabled = game_settings
        .as_ref()
        .is_some_and(|s| s.third_person_free_orbit);

    if !is_third_person {
        // In first person, body faces directly along camera yaw so looking down shows body centered
        anim_state.body_yaw = camera_yaw;
    } else if h_speed > 0.15 {
        // In third person, body turns smoothly toward movement heading
        let target_yaw = (-motion.velocity.x).atan2(-motion.velocity.z);
        let diff = (target_yaw - anim_state.body_yaw).rem_euclid(2.0 * PI);
        let shortest = if diff > PI { diff - 2.0 * PI } else { diff };
        anim_state.body_yaw += shortest * (1.0 - (-10.0 * delta_seconds).exp());
    } else if !free_orbit_enabled {
        // When stationary (without Free 360° Orbit), keep body aligned within 65 degrees of camera yaw
        let diff = (camera_yaw - anim_state.body_yaw).rem_euclid(2.0 * PI);
        let shortest = if diff > PI { diff - 2.0 * PI } else { diff };
        if shortest.abs() > 1.15 {
            let adjust = shortest - 1.15 * shortest.signum();
            anim_state.body_yaw += adjust * (1.0 - (-8.0 * delta_seconds).exp());
        }
    }

    // Position root at player feet, apply race silhouette scale, and align with world heading
    root_transform.translation = player_transform.translation;
    root_transform.rotation = Quat::from_rotation_y(anim_state.body_yaw + PI);
    root_transform.scale = props.root_scale;

    let water_submersion = env_status.submersion;
    let in_deep_water = water_submersion > 0.45;
    let is_swimming = in_deep_water
        && (!motion.grounded || h_speed > 1.2 || motion.velocity.y.abs() > 0.3 || motion.flying);

    // 3. Stance Offsets & Base Postures:
    let leg_height = 12.0 * PIXEL_SCALE * props.leg_scale.y;
    let (torso_trans, torso_base_rot, leg_y, leg_z, base_head_pitch_offset) = if is_swimming {
        let swim_y = (motion.current_eye_height - 3.0 * PIXEL_SCALE) / props.root_scale.y;
        (
            Vec3::new(0.0, swim_y, -12.0 * PIXEL_SCALE),
            Quat::from_rotation_x(1.50),
            swim_y,
            -12.0 * PIXEL_SCALE,
            -1.35,
        )
    } else {
        match motion.stance {
            PlayerStance::Standing => (
                Vec3::new(0.0, leg_height, 0.0),
                Quat::IDENTITY,
                leg_height,
                0.0,
                0.0,
            ),
            PlayerStance::Crouching => (
                Vec3::new(
                    0.0,
                    7.0 * PIXEL_SCALE * props.leg_scale.y,
                    -2.0 * PIXEL_SCALE,
                ),
                Quat::from_rotation_x(0.22),
                7.0 * PIXEL_SCALE * props.leg_scale.y,
                -2.0 * PIXEL_SCALE,
                -0.22,
            ),
            PlayerStance::Crawling => {
                root_transform.translation += Vec3::Y * 0.05;
                (
                    Vec3::new(0.0, 3.5 * PIXEL_SCALE, -12.0 * PIXEL_SCALE),
                    Quat::from_rotation_x(1.52),
                    3.5 * PIXEL_SCALE,
                    -12.0 * PIXEL_SCALE,
                    -1.35,
                )
            }
        }
    };

    // 4. Locomotion / Procedural Cycles:
    let breathe = (time.elapsed_secs() * 2.0).sin() * 0.02;

    if is_swimming {
        anim_state.swim_cycle += delta_seconds * 4.0;
    } else if motion.stance == PlayerStance::Crawling && h_speed > 0.05 {
        anim_state.walk_cycle += h_speed * delta_seconds * 2.2;
    } else if h_speed > 0.05 {
        anim_state.walk_cycle += h_speed * delta_seconds * 1.7;
    }

    let leg_angle = (anim_state.walk_cycle * 2.0).sin() * 0.65;
    let arm_angle = -(anim_state.walk_cycle * 2.0).sin() * 0.65;
    let swim_stroke = (anim_state.swim_cycle).sin() * 0.7;
    let swim_kick = (anim_state.swim_cycle * 2.0).sin() * 0.45;
    let crawl_swing = (anim_state.walk_cycle * 1.8).sin() * 0.55;

    let crouch_bend = if motion.stance == PlayerStance::Crouching {
        -0.45
    } else {
        0.0
    };

    // Flight animation variables
    let is_flying_fast = motion.flying && h_speed > 5.0;
    let is_flying_up = motion.flying && motion.velocity.y > 1.0;
    let is_flying_down = motion.flying && motion.velocity.y < -1.0;
    let hover = (time.elapsed_secs() * 3.0).sin() * 0.08;

    let shoulder_x = 6.0 * PIXEL_SCALE * props.shoulder_spread;
    let hip_x = 2.0 * PIXEL_SCALE * props.hip_spread;

    // 5. Update Each Limb Entity:
    for (limb, mut transform, mut vis) in &mut limbs_query {
        match limb {
            PlayerLimb::Torso => {
                transform.translation = torso_trans;
                transform.scale = props.torso_scale;
                if motion.flying {
                    if is_flying_fast {
                        let pitch_tilt = (h_speed / 18.0).clamp(0.2, 0.8) * 1.4;
                        transform.rotation = Quat::from_rotation_x(pitch_tilt);
                    } else if is_flying_up {
                        transform.rotation = Quat::from_rotation_x(-0.25);
                    } else if is_flying_down {
                        transform.rotation = Quat::from_rotation_x(0.35);
                    } else {
                        transform.rotation = Quat::from_rotation_x(hover * 0.5);
                    }
                } else {
                    transform.rotation = torso_base_rot * Quat::from_rotation_x(breathe * 0.5);
                }
            }
            PlayerLimb::Head => {
                if let Some(ref mut vis) = vis {
                    let target_vis = if should_show_head {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                    if **vis != target_vis {
                        **vis = target_vis;
                    }
                }
                // Counter-scale torso so head retains its intended racial proportions
                transform.scale = props.head_scale / props.torso_scale;
                transform.translation = Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0);
                if motion.flying && is_flying_fast {
                    transform.rotation =
                        Quat::from_rotation_x(-0.8 + camera_pitch.clamp(-0.4, 0.4));
                } else {
                    let look_pitch = (-camera_pitch + base_head_pitch_offset).clamp(-1.45, 1.45);
                    transform.rotation = Quat::from_rotation_x(look_pitch);
                }
            }
            PlayerLimb::LeftArm => {
                transform.scale = props.arm_scale / props.torso_scale;
                transform.translation =
                    Vec3::new(shoulder_x / props.torso_scale.x, 12.0 * PIXEL_SCALE, 0.0);
                let equip_dip = if left_handed {
                    (1.0 - hand_anim.equip_progress) * 0.25
                } else {
                    0.0
                };
                let hold_offset = if has_left_item {
                    -0.38 + equip_dip
                } else {
                    0.0
                };
                let action_swing = if left_handed {
                    -swing_phase * 1.25 - hand_anim.place_recoil * 0.45
                } else {
                    0.0
                };

                if is_swimming {
                    transform.rotation = Quat::from_rotation_x(swim_stroke - 0.3 + action_swing)
                        * Quat::from_rotation_z(0.35 + swim_stroke.abs() * 0.3);
                } else if motion.stance == PlayerStance::Crawling {
                    if h_speed > 0.05 {
                        transform.rotation =
                            Quat::from_rotation_x(1.52 + crawl_swing + action_swing)
                                * Quat::from_rotation_z(0.2);
                    } else {
                        transform.rotation =
                            Quat::from_rotation_x(1.4 + action_swing) * Quat::from_rotation_z(0.2);
                    }
                } else if motion.flying {
                    if is_flying_fast {
                        transform.rotation = Quat::from_rotation_x(-2.6 + action_swing)
                            * Quat::from_rotation_z(0.15);
                    } else if is_flying_up {
                        transform.rotation = Quat::from_rotation_x(-1.8 + action_swing)
                            * Quat::from_rotation_z(0.25);
                    } else if is_flying_down {
                        transform.rotation = Quat::from_rotation_z(0.65)
                            * Quat::from_rotation_x(-0.15 + action_swing);
                    } else {
                        transform.rotation = Quat::from_rotation_z(0.25 + hover * 0.5)
                            * Quat::from_rotation_x(-0.1 + hold_offset + action_swing);
                    }
                } else if !motion.grounded {
                    let target = Quat::from_rotation_z(0.35)
                        * Quat::from_rotation_x(-0.25 + hold_offset * 0.5 + action_swing);
                    let blend = 1.0 - (-12.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                } else if h_speed > 0.05 {
                    let swing_mult = if has_left_item { 0.14 } else { 1.0 };
                    transform.rotation =
                        Quat::from_rotation_x(-arm_angle * swing_mult + hold_offset + action_swing);
                } else {
                    let target = Quat::from_rotation_x(breathe + hold_offset + action_swing);
                    let blend = 1.0 - (-10.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                }
            }
            PlayerLimb::RightArm => {
                // Keep the player's real right arm visible in both 1st and 3rd person
                if let Some(ref mut vis) = vis {
                    let target_vis = if in_pregame_menu {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                    if **vis != target_vis {
                        **vis = target_vis;
                    }
                }

                transform.scale = props.arm_scale / props.torso_scale;
                transform.translation =
                    Vec3::new(-shoulder_x / props.torso_scale.x, 12.0 * PIXEL_SCALE, 0.0);

                // Natural resting posture (dominant arm swings on action; off-hand raises gently when holding item)
                let equip_dip = if !left_handed {
                    (1.0 - hand_anim.equip_progress) * 0.25
                } else {
                    0.0
                };
                let hold_offset = if has_right_item {
                    -0.38 + equip_dip
                } else {
                    -0.08
                };
                let action_swing = if !left_handed {
                    -swing_phase * 1.25 - hand_anim.place_recoil * 0.45
                } else {
                    0.0
                };

                if is_swimming {
                    transform.rotation = Quat::from_rotation_x(swim_stroke - 0.3 + action_swing)
                        * Quat::from_rotation_z(-0.35 - swim_stroke.abs() * 0.3);
                } else if motion.stance == PlayerStance::Crawling {
                    if h_speed > 0.05 {
                        transform.rotation =
                            Quat::from_rotation_x(1.52 - crawl_swing + action_swing)
                                * Quat::from_rotation_z(-0.2);
                    } else {
                        transform.rotation =
                            Quat::from_rotation_x(1.4 + action_swing) * Quat::from_rotation_z(-0.2);
                    }
                } else if motion.flying {
                    if is_flying_fast {
                        transform.rotation = Quat::from_rotation_x(-2.6 + action_swing)
                            * Quat::from_rotation_z(-0.15);
                    } else if is_flying_up {
                        transform.rotation = Quat::from_rotation_x(-1.8 + action_swing)
                            * Quat::from_rotation_z(-0.25);
                    } else if is_flying_down {
                        transform.rotation = Quat::from_rotation_z(-0.65)
                            * Quat::from_rotation_x(-0.15 + action_swing);
                    } else {
                        transform.rotation = Quat::from_rotation_z(-0.25 - hover * 0.5)
                            * Quat::from_rotation_x(-0.1 + hold_offset + action_swing);
                    }
                } else if !motion.grounded {
                    let target = Quat::from_rotation_z(-0.35)
                        * Quat::from_rotation_x(-0.25 + hold_offset + action_swing);
                    let blend = 1.0 - (-12.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                } else if h_speed > 0.05 {
                    let swing_mult = if has_right_item { 0.14 } else { 0.75 };
                    transform.rotation =
                        Quat::from_rotation_x(arm_angle * swing_mult + hold_offset + action_swing);
                } else {
                    let target = Quat::from_rotation_x(-breathe + hold_offset + action_swing);
                    let blend = 1.0 - (-12.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                }
            }
            PlayerLimb::LeftLeg => {
                transform.scale = props.leg_scale;
                transform.translation = Vec3::new(hip_x, leg_y, leg_z);
                if is_swimming {
                    transform.rotation = Quat::from_rotation_x(1.50 + swim_kick);
                } else if motion.stance == PlayerStance::Crawling {
                    if h_speed > 0.05 {
                        transform.rotation = Quat::from_rotation_x(1.52 - crawl_swing * 0.25);
                    } else {
                        transform.rotation = Quat::from_rotation_x(1.52);
                    }
                } else if motion.flying {
                    if is_flying_up {
                        transform.rotation = Quat::from_rotation_x(0.30);
                    } else if is_flying_down {
                        transform.rotation =
                            Quat::from_rotation_x(-0.25) * Quat::from_rotation_z(0.1);
                    } else if is_flying_fast {
                        let fly_tilt = (h_speed / 15.0).clamp(0.2, 0.8) * 1.3;
                        transform.rotation = Quat::from_rotation_x(fly_tilt);
                    } else {
                        transform.rotation = Quat::from_rotation_x(0.15 + hover);
                    }
                } else if !motion.grounded {
                    let target = Quat::from_rotation_x(-0.3);
                    let blend = 1.0 - (-12.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                } else if h_speed > 0.05 {
                    transform.rotation = Quat::from_rotation_x(leg_angle + crouch_bend);
                } else {
                    let target = Quat::from_rotation_x(crouch_bend);
                    let blend = 1.0 - (-10.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                }
            }
            PlayerLimb::RightLeg => {
                transform.scale = props.leg_scale;
                transform.translation = Vec3::new(-hip_x, leg_y, leg_z);
                if is_swimming {
                    transform.rotation = Quat::from_rotation_x(1.50 - swim_kick);
                } else if motion.stance == PlayerStance::Crawling {
                    if h_speed > 0.05 {
                        transform.rotation = Quat::from_rotation_x(1.52 + crawl_swing * 0.25);
                    } else {
                        transform.rotation = Quat::from_rotation_x(1.52);
                    }
                } else if motion.flying {
                    if is_flying_up {
                        transform.rotation = Quat::from_rotation_x(0.30);
                    } else if is_flying_down {
                        transform.rotation =
                            Quat::from_rotation_x(-0.25) * Quat::from_rotation_z(-0.1);
                    } else if is_flying_fast {
                        let fly_tilt = (h_speed / 15.0).clamp(0.2, 0.8) * 1.3;
                        transform.rotation = Quat::from_rotation_x(fly_tilt);
                    } else {
                        transform.rotation = Quat::from_rotation_x(0.25 - hover);
                    }
                } else if !motion.grounded {
                    let target = Quat::from_rotation_x(-0.15);
                    let blend = 1.0 - (-12.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                } else if h_speed > 0.05 {
                    transform.rotation = Quat::from_rotation_x(-leg_angle + crouch_bend);
                } else {
                    let target = Quat::from_rotation_x(crouch_bend);
                    let blend = 1.0 - (-10.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Procedural Voxel Humanoid & Race Silhouette Mesh Construction
// ---------------------------------------------------------------------------

pub(crate) fn build_head_mesh(
    race: CharacterRace,
    hair_style: super::HairStyle,
    beard_style: super::BeardStyle,
) -> Mesh {
    use super::{BeardStyle, HairStyle};

    let mut builder = VoxelBoxBuilder::default();
    let s = PIXEL_SCALE;
    let skin_uv = BoxUvFaces::uniform(0, 96, 16, 16);
    let hair_uv = BoxUvFaces::uniform(16, 96, 16, 16);

    // Base head: 8x8x8 px (mapped to 16x16 texels per face in the 128x128 atlas!), pivot at neck base
    builder.add_box_uv(
        Vec3::new(8.0 * s, 8.0 * s, 8.0 * s),
        Vec3::new(0.0, 4.0 * s, 0.0),
        BoxUvFaces {
            front: [16, 16, 16, 16],
            back: [48, 16, 16, 16],
            right: [0, 16, 16, 16],
            left: [32, 16, 16, 16],
            top: [16, 0, 16, 16],
            bottom: [32, 0, 16, 16],
        },
    );

    // Racial head geometry (ears, horns, etc. — beard is now modular via BeardStyle!)
    match race {
        CharacterRace::Human => {}
        CharacterRace::Elf => {
            // Long swept-back pointed elven ears on left (+X) and right (-X)
            for sign in [-1.0, 1.0] {
                builder.add_box_uv(
                    Vec3::new(1.2 * s, 1.8 * s, 2.2 * s),
                    Vec3::new(sign * 4.5 * s, 4.4 * s, -0.5 * s),
                    skin_uv,
                );
                builder.add_box_uv(
                    Vec3::new(1.0 * s, 1.4 * s, 2.8 * s),
                    Vec3::new(sign * 5.2 * s, 5.1 * s, -2.2 * s),
                    skin_uv,
                );
                builder.add_box_uv(
                    Vec3::new(0.8 * s, 1.0 * s, 1.8 * s),
                    Vec3::new(sign * 5.7 * s, 5.7 * s, -3.8 * s),
                    skin_uv,
                );
            }
        }
        CharacterRace::Dwarf => {
            // Sturdy Dwarf nose (skin-textured)
            builder.add_box_uv(
                Vec3::new(1.8 * s, 1.6 * s, 1.0 * s),
                Vec3::new(0.0, 3.6 * s, 4.2 * s),
                skin_uv,
            );
        }
        CharacterRace::Orc => {
            builder.add_box_uv(
                Vec3::new(8.6 * s, 1.6 * s, 1.6 * s),
                Vec3::new(0.0, 5.8 * s, 4.2 * s),
                skin_uv,
            );
            builder.add_box_uv(
                Vec3::new(8.6 * s, 2.8 * s, 2.2 * s),
                Vec3::new(0.0, 1.4 * s, 4.2 * s),
                skin_uv,
            );
            for sign in [-1.0, 1.0] {
                builder.add_box_uv(
                    Vec3::new(1.1 * s, 2.2 * s, 1.1 * s),
                    Vec3::new(sign * 2.5 * s, 2.9 * s, 5.1 * s),
                    skin_uv,
                );
                builder.add_box_uv(
                    Vec3::new(1.4 * s, 1.6 * s, 2.0 * s),
                    Vec3::new(sign * 4.5 * s, 4.5 * s, -0.6 * s),
                    skin_uv,
                );
            }
        }
        CharacterRace::Dragonborn => {
            builder.add_box_uv(
                Vec3::new(6.2 * s, 4.2 * s, 3.6 * s),
                Vec3::new(0.0, 3.2 * s, 5.4 * s),
                skin_uv,
            );
            builder.add_box_uv(
                Vec3::new(5.0 * s, 3.2 * s, 2.2 * s),
                Vec3::new(0.0, 2.9 * s, 7.6 * s),
                skin_uv,
            );
            for sign in [-1.0, 1.0] {
                builder.add_box_uv(
                    Vec3::new(1.6 * s, 1.8 * s, 3.5 * s),
                    Vec3::new(sign * 2.8 * s, 7.6 * s, -2.5 * s),
                    hair_uv,
                );
                builder.add_box_uv(
                    Vec3::new(1.3 * s, 1.5 * s, 3.2 * s),
                    Vec3::new(sign * 3.2 * s, 8.8 * s, -5.0 * s),
                    hair_uv,
                );
            }
            builder.add_box_uv(
                Vec3::new(1.4 * s, 2.0 * s, 6.0 * s),
                Vec3::new(0.0, 8.4 * s, -1.5 * s),
                hair_uv,
            );
        }
        CharacterRace::Tiefling => {
            for sign in [-1.0, 1.0] {
                builder.add_box_uv(
                    Vec3::new(1.1 * s, 1.5 * s, 2.2 * s),
                    Vec3::new(sign * 4.4 * s, 4.4 * s, -0.8 * s),
                    skin_uv,
                );
                builder.add_box_uv(
                    Vec3::new(1.8 * s, 2.2 * s, 2.0 * s),
                    Vec3::new(sign * 2.6 * s, 7.8 * s, 2.2 * s),
                    hair_uv,
                );
                builder.add_box_uv(
                    Vec3::new(1.5 * s, 2.4 * s, 2.6 * s),
                    Vec3::new(sign * 3.2 * s, 9.6 * s, 0.2 * s),
                    hair_uv,
                );
                builder.add_box_uv(
                    Vec3::new(1.2 * s, 2.2 * s, 2.4 * s),
                    Vec3::new(sign * 3.5 * s, 11.2 * s, -1.8 * s),
                    hair_uv,
                );
            }
        }
    }

    // ---- 3D Voxel Hair Geometry ----
    match hair_style {
        HairStyle::Bald => {}
        HairStyle::ShortCropped => {
            // Crisp layered crown cap + back volume
            builder.add_box_uv(
                Vec3::new(8.7 * s, 1.5 * s, 8.7 * s),
                Vec3::new(0.0, 7.9 * s, -0.1 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(8.6 * s, 4.4 * s, 1.1 * s),
                Vec3::new(0.0, 5.4 * s, -4.1 * s),
                hair_uv,
            );
            for sign in [-1.0, 1.0] {
                builder.add_box_uv(
                    Vec3::new(0.8 * s, 2.4 * s, 5.4 * s),
                    Vec3::new(sign * 4.15 * s, 6.4 * s, -1.2 * s),
                    hair_uv,
                );
            }
        }
        HairStyle::Adventurer => {
            // Full tousled crown + swept bangs + side locks
            builder.add_box_uv(
                Vec3::new(8.9 * s, 1.8 * s, 8.9 * s),
                Vec3::new(0.0, 8.0 * s, -0.1 * s),
                hair_uv,
            );
            // Swept bangs overhanging upper forehead
            builder.add_box_uv(
                Vec3::new(5.4 * s, 1.5 * s, 1.1 * s),
                Vec3::new(-1.2 * s, 7.1 * s, 4.15 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(3.2 * s, 1.9 * s, 1.1 * s),
                Vec3::new(2.5 * s, 6.8 * s, 4.15 * s),
                hair_uv,
            );
            // Back volume & layered nape
            builder.add_box_uv(
                Vec3::new(8.8 * s, 6.4 * s, 1.4 * s),
                Vec3::new(0.0, 4.4 * s, -4.2 * s),
                hair_uv,
            );
            for sign in [-1.0, 1.0] {
                builder.add_box_uv(
                    Vec3::new(1.0 * s, 4.6 * s, 4.2 * s),
                    Vec3::new(sign * 4.2 * s, 5.2 * s, -1.7 * s),
                    hair_uv,
                );
            }
        }
        HairStyle::LongFlowing => {
            // Crown + side-parted bangs + cascading back curtain & shoulder locks
            builder.add_box_uv(
                Vec3::new(8.9 * s, 1.7 * s, 8.9 * s),
                Vec3::new(0.0, 7.95 * s, -0.1 * s),
                hair_uv,
            );
            // Soft parted bangs
            for sign in [-1.0, 1.0] {
                builder.add_box_uv(
                    Vec3::new(3.4 * s, 1.6 * s, 1.0 * s),
                    Vec3::new(sign * 2.5 * s, 7.0 * s, 4.1 * s),
                    hair_uv,
                );
                // Side locks framing face down to shoulders
                builder.add_box_uv(
                    Vec3::new(1.1 * s, 9.6 * s, 2.2 * s),
                    Vec3::new(sign * 4.25 * s, 2.6 * s, 1.6 * s),
                    hair_uv,
                );
                builder.add_box_uv(
                    Vec3::new(1.0 * s, 8.8 * s, 4.2 * s),
                    Vec3::new(sign * 4.25 * s, 3.0 * s, -1.8 * s),
                    hair_uv,
                );
            }
            // Flowing back curtain past shoulders
            builder.add_box_uv(
                Vec3::new(8.8 * s, 11.4 * s, 1.6 * s),
                Vec3::new(0.0, 1.9 * s, -4.3 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(7.4 * s, 3.4 * s, 1.4 * s),
                Vec3::new(0.0, -4.2 * s, -4.2 * s),
                hair_uv,
            );
        }
        HairStyle::HighPonytail => {
            // Sleek crown + side framing wisps + cascading high ponytail behind head
            builder.add_box_uv(
                Vec3::new(8.7 * s, 1.6 * s, 8.7 * s),
                Vec3::new(0.0, 7.9 * s, -0.1 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(8.6 * s, 5.2 * s, 1.1 * s),
                Vec3::new(0.0, 5.0 * s, -4.1 * s),
                hair_uv,
            );
            for sign in [-1.0, 1.0] {
                builder.add_box_uv(
                    Vec3::new(0.9 * s, 4.2 * s, 1.6 * s),
                    Vec3::new(sign * 4.15 * s, 5.4 * s, 2.4 * s),
                    hair_uv,
                );
            }
            // Ponytail base knot + cascading tail
            builder.add_box_uv(
                Vec3::new(2.8 * s, 2.4 * s, 2.4 * s),
                Vec3::new(0.0, 6.2 * s, -5.2 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(3.2 * s, 5.6 * s, 2.2 * s),
                Vec3::new(0.0, 3.2 * s, -6.1 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(2.4 * s, 3.2 * s, 1.8 * s),
                Vec3::new(0.0, -0.6 * s, -6.2 * s),
                hair_uv,
            );
        }
        HairStyle::WarriorBun => {
            // Tight sleek crown + top/back samurai warrior bun
            builder.add_box_uv(
                Vec3::new(8.6 * s, 1.5 * s, 8.6 * s),
                Vec3::new(0.0, 7.85 * s, -0.1 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(8.5 * s, 4.6 * s, 1.0 * s),
                Vec3::new(0.0, 5.3 * s, -4.05 * s),
                hair_uv,
            );
            // Top-back bun volume
            builder.add_box_uv(
                Vec3::new(3.6 * s, 2.8 * s, 3.4 * s),
                Vec3::new(0.0, 8.4 * s, -3.4 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(2.4 * s, 1.4 * s, 2.2 * s),
                Vec3::new(0.0, 9.9 * s, -3.6 * s),
                hair_uv,
            );
        }
    }

    // ---- 3D Voxel Beard Geometry ----
    match beard_style {
        BeardStyle::None => {}
        BeardStyle::ShortTrim => {
            builder.add_box_uv(
                Vec3::new(5.4 * s, 1.0 * s, 0.9 * s),
                Vec3::new(0.0, 2.2 * s, 4.15 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(7.4 * s, 1.8 * s, 1.1 * s),
                Vec3::new(0.0, 0.7 * s, 4.1 * s),
                hair_uv,
            );
        }
        BeardStyle::Goatee => {
            builder.add_box_uv(
                Vec3::new(5.0 * s, 0.9 * s, 0.9 * s),
                Vec3::new(0.0, 2.2 * s, 4.15 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(3.4 * s, 2.4 * s, 1.3 * s),
                Vec3::new(0.0, 0.3 * s, 4.1 * s),
                hair_uv,
            );
        }
        BeardStyle::FullBeard => {
            builder.add_box_uv(
                Vec3::new(7.4 * s, 1.6 * s, 1.5 * s),
                Vec3::new(0.0, 2.2 * s, 4.2 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(8.0 * s, 2.8 * s, 2.0 * s),
                Vec3::new(0.0, 0.4 * s, 3.8 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(6.0 * s, 2.0 * s, 1.7 * s),
                Vec3::new(0.0, -1.6 * s, 3.8 * s),
                hair_uv,
            );
        }
        BeardStyle::BraidedDwarf => {
            builder.add_box_uv(
                Vec3::new(7.6 * s, 1.8 * s, 1.8 * s),
                Vec3::new(0.0, 2.2 * s, 4.3 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(8.2 * s, 3.2 * s, 2.4 * s),
                Vec3::new(0.0, 0.3 * s, 3.8 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(6.6 * s, 3.2 * s, 2.2 * s),
                Vec3::new(0.0, -2.2 * s, 3.8 * s),
                hair_uv,
            );
            builder.add_box_uv(
                Vec3::new(4.4 * s, 2.2 * s, 1.8 * s),
                Vec3::new(0.0, -4.3 * s, 3.8 * s),
                hair_uv,
            );
        }
    }

    builder.build()
}

pub(crate) fn build_torso_mesh(race: CharacterRace, gender: super::CharacterGender) -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    let s = PIXEL_SCALE;
    let torso_uv = BoxUvFaces {
        front: [40, 40, 16, 24],
        back: [64, 40, 16, 24],
        right: [32, 40, 8, 24],
        left: [56, 40, 8, 24],
        top: [40, 32, 16, 8],
        bottom: [56, 32, 16, 8],
    };
    let skin_uv = BoxUvFaces::uniform(0, 96, 16, 16);

    // Base torso: 8x12x4 px, pivot at waist (y = 0.0 to 12*scale)
    builder.add_box_uv(
        Vec3::new(8.0 * s, 12.0 * s, 4.0 * s),
        Vec3::new(0.0, 6.0 * s, 0.0),
        torso_uv,
    );

    // Subtle, tasteful voxel feminine chest contour (matches tunic fabric seamlessly)
    if gender == super::CharacterGender::Feminine {
        let chest_uv = BoxUvFaces {
            front: [40, 45, 16, 6],
            back: [40, 45, 16, 6],
            right: [36, 45, 4, 6],
            left: [56, 45, 4, 6],
            top: [40, 44, 16, 2],
            bottom: [40, 50, 16, 2],
        };
        builder.add_box_uv(
            Vec3::new(7.4 * s, 2.7 * s, 1.15 * s),
            Vec3::new(0.0, 8.2 * s, 2.40 * s),
            chest_uv,
        );
        // Soft upper bevel transition into upper chest
        builder.add_box_uv(
            Vec3::new(7.2 * s, 0.7 * s, 0.65 * s),
            Vec3::new(0.0, 9.75 * s, 2.15 * s),
            chest_uv,
        );
    }

    match race {
        CharacterRace::Dragonborn => {
            builder.add_box_uv(
                Vec3::new(1.2 * s, 8.0 * s, 1.4 * s),
                Vec3::new(0.0, 6.5 * s, -2.5 * s),
                skin_uv,
            );
            builder.add_box_uv(
                Vec3::new(3.2 * s, 3.0 * s, 4.5 * s),
                Vec3::new(0.0, 1.8 * s, -3.8 * s),
                skin_uv,
            );
            builder.add_box_uv(
                Vec3::new(2.4 * s, 2.2 * s, 4.8 * s),
                Vec3::new(0.0, 0.4 * s, -7.2 * s),
                skin_uv,
            );
            builder.add_box_uv(
                Vec3::new(1.6 * s, 1.6 * s, 4.2 * s),
                Vec3::new(0.0, -0.8 * s, -10.6 * s),
                skin_uv,
            );
        }
        CharacterRace::Tiefling => {
            builder.add_box_uv(
                Vec3::new(1.4 * s, 1.4 * s, 4.2 * s),
                Vec3::new(0.0, 1.6 * s, -3.6 * s),
                skin_uv,
            );
            builder.add_box_uv(
                Vec3::new(1.1 * s, 1.2 * s, 4.5 * s),
                Vec3::new(0.0, 0.6 * s, -7.2 * s),
                skin_uv,
            );
            builder.add_box_uv(
                Vec3::new(1.0 * s, 1.0 * s, 3.6 * s),
                Vec3::new(0.0, 1.2 * s, -10.4 * s),
                skin_uv,
            );
            builder.add_box_uv(
                Vec3::new(2.2 * s, 0.8 * s, 2.2 * s),
                Vec3::new(0.0, 1.6 * s, -12.4 * s),
                skin_uv,
            );
        }
        _ => {}
    }

    builder.build()
}

pub(crate) fn build_left_arm_mesh() -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    builder.add_box_uv(
        Vec3::new(4.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 4.0 * PIXEL_SCALE),
        Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0),
        BoxUvFaces {
            front: [72, 104, 8, 24],
            back: [88, 104, 8, 24],
            right: [64, 104, 8, 24],
            left: [80, 104, 8, 24],
            top: [72, 96, 8, 8],
            bottom: [80, 96, 8, 8],
        },
    );
    builder.build()
}

pub(crate) fn build_right_arm_mesh() -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    builder.add_box_uv(
        Vec3::new(4.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 4.0 * PIXEL_SCALE),
        Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0),
        BoxUvFaces {
            front: [88, 40, 8, 24],
            back: [104, 40, 8, 24],
            right: [80, 40, 8, 24],
            left: [96, 40, 8, 24],
            top: [88, 32, 8, 8],
            bottom: [96, 32, 8, 8],
        },
    );
    builder.build()
}

pub(crate) fn build_left_leg_mesh() -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    builder.add_box_uv(
        Vec3::new(4.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 4.0 * PIXEL_SCALE),
        Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0),
        BoxUvFaces {
            front: [40, 104, 8, 24],
            back: [56, 104, 8, 24],
            right: [32, 104, 8, 24],
            left: [48, 104, 8, 24],
            top: [40, 96, 8, 8],
            bottom: [48, 96, 8, 8],
        },
    );
    builder.build()
}

pub(crate) fn build_right_leg_mesh() -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    builder.add_box_uv(
        Vec3::new(4.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 4.0 * PIXEL_SCALE),
        Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0),
        BoxUvFaces {
            front: [8, 40, 8, 24],
            back: [24, 40, 8, 24],
            right: [0, 40, 8, 24],
            left: [16, 40, 8, 24],
            top: [8, 32, 8, 8],
            bottom: [16, 32, 8, 8],
        },
    );
    builder.build()
}

#[derive(Clone, Copy)]
struct BoxUvFaces {
    /// `[x, y, width, height]` in texels inside the `128x128` skin atlas.
    front: [u32; 4],
    back: [u32; 4],
    right: [u32; 4],
    left: [u32; 4],
    top: [u32; 4],
    bottom: [u32; 4],
}

impl BoxUvFaces {
    const fn uniform(x: u32, y: u32, w: u32, h: u32) -> Self {
        let r = [x, y, w, h];
        Self {
            front: r,
            back: r,
            right: r,
            left: r,
            top: r,
            bottom: r,
        }
    }
}

#[derive(Default)]
struct VoxelBoxBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl VoxelBoxBuilder {
    fn add_box_uv(&mut self, size: Vec3, center: Vec3, faces: BoxUvFaces) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;

        let cx = center.x;
        let cy = center.y;
        let cz = center.z;

        let x0 = cx - hx;
        let x1 = cx + hx;
        let y0 = cy - hy;
        let y1 = cy + hy;
        let z0 = cz - hz;
        let z1 = cz + hz;

        // Front face (+Z)
        self.push_quad_uv(
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
            [0.0, 0.0, 1.0],
            faces.front,
        );

        // Back face (-Z)
        self.push_quad_uv(
            [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
            [0.0, 0.0, -1.0],
            faces.back,
        );

        // Right face (-X, wearer's right)
        self.push_quad_uv(
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
            [-1.0, 0.0, 0.0],
            faces.right,
        );

        // Left face (+X, wearer's left)
        self.push_quad_uv(
            [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
            [1.0, 0.0, 0.0],
            faces.left,
        );

        // Top face (+Y)
        self.push_quad_uv(
            [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
            [0.0, 1.0, 0.0],
            faces.top,
        );

        // Bottom face (-Y)
        self.push_quad_uv(
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
            [0.0, -1.0, 0.0],
            faces.bottom,
        );
    }

    fn push_quad_uv(&mut self, vertices: [[f32; 3]; 4], normal: [f32; 3], rect: [u32; 4]) {
        let base = self.positions.len() as u32;
        let atlas = super::appearance::SKIN_ATLAS_SIZE as f32;
        let u0 = rect[0] as f32 / atlas;
        let v0 = rect[1] as f32 / atlas;
        let u1 = (rect[0] + rect[2]) as f32 / atlas;
        let v1 = (rect[1] + rect[3]) as f32 / atlas;

        for v in &vertices {
            self.positions.push(*v);
            self.normals.push(normal);
        }

        // Vertices are ordered bottom-left, bottom-right, top-right, top-left
        self.uvs.push([u0, v1]);
        self.uvs.push([u1, v1]);
        self.uvs.push([u1, v0]);
        self.uvs.push([u0, v0]);

        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}
