use super::*;

use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    gameplay::{SelectedVoxel, VoxelItemMeshCache},
    meshing::{ChunkMaterial, OpaqueChunkMaterial},
};

use super::super::{
    CharacterRace, CharacterSubrace, PLAYER_HEIGHT, SelectedRace, SelectedSubrace, hotbar::Hotbar,
};

pub(crate) const PIXEL_SCALE: f32 = PLAYER_HEIGHT / 32.0; // 0.05625m per pixel -> 32 pixels = 1.8m

pub fn setup_player_model(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    selected_race: Option<Res<SelectedRace>>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<super::super::CharacterAppearance>>,
    eq_assets: Option<Res<super::equipment::EquipmentRenderAssets>>,
) {
    let subrace = selected_subrace.map_or(CharacterSubrace::default(), |s| s.0);
    let rig_race = selected_race.map_or_else(|| subrace.rig_race(), |r| r.0);
    let app = appearance.map_or_else(super::super::CharacterAppearance::default, |a| a.clone());
    let skin_ramp = app.active_skin_ramp(subrace);

    let skin_image = images.add(super::super::appearance::compose_character_skin_image(
        &app, subrace,
    ));
    let char_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(skin_image.clone()),
        perceptual_roughness: skin_ramp.perceptual_roughness,
        reflectance: 0.22,
        cull_mode: None,
        ..default()
    });

    commands.insert_resource(super::super::PlayerCharacterMaterial {
        image: skin_image,
        material: char_mat.clone(),
    });

    let head_mesh = meshes.add(build_head_mesh(rig_race, app.hair_style, app.beard_style));
    let torso_mesh = meshes.add(build_torso_mesh(rig_race, app.gender));
    let left_upper_arm_mesh = meshes.add(build_left_upper_arm_mesh());
    let left_forearm_mesh = meshes.add(build_left_forearm_mesh());
    let right_upper_arm_mesh = meshes.add(build_right_upper_arm_mesh());
    let right_forearm_mesh = meshes.add(build_right_forearm_mesh());
    let left_thigh_mesh = meshes.add(build_left_thigh_mesh());
    let left_shin_mesh = meshes.add(build_left_shin_mesh());
    let right_thigh_mesh = meshes.add(build_right_thigh_mesh());
    let right_shin_mesh = meshes.add(build_right_shin_mesh());
    let dummy_item_mesh = meshes.add(build_left_arm_mesh());

    // Pre-warm the vertex-colored StandardMaterial PBR pipeline used by extruded 3D held items
    // (tools, torches, etc.) during startup so they NEVER flash sky-blue on frame 0 of gameplay!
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
        MeshMaterial3d(char_mat.clone()),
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
            MeshMaterial3d(char_mat.clone()),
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
            MeshMaterial3d(char_mat.clone()),
            Transform::from_translation(Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Hidden, // Hidden in 1st person, visible in 3rd person
        ))
        .id();

    // Left Arm: upper arm (shoulder pivot) -> forearm (elbow pivot at y = -6 * PIXEL_SCALE) -> held item
    let left_arm = commands
        .spawn((
            PlayerLeftArm,
            PlayerLimb::LeftArm,
            NotShadowCaster,
            Mesh3d(left_upper_arm_mesh),
            MeshMaterial3d(char_mat.clone()),
            Transform::from_translation(Vec3::new(6.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();

    let left_forearm = commands
        .spawn((
            PlayerLeftForearm,
            PlayerLimb::LeftForearm,
            NotShadowCaster,
            Mesh3d(left_forearm_mesh),
            MeshMaterial3d(char_mat.clone()),
            Transform::from_translation(Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();
    commands.entity(left_arm).add_child(left_forearm);

    let left_held_item = commands
        .spawn((
            PlayerLeftArmHeldItem,
            NotShadowCaster,
            Mesh3d(dummy_item_mesh.clone()),
            Transform::from_translation(Vec3::new(0.0, -4.5 * PIXEL_SCALE, 2.2 * PIXEL_SCALE))
                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.35, 0.75, 0.0))
                .with_scale(Vec3::splat(0.72)),
            Visibility::Hidden,
        ))
        .id();
    commands.entity(left_forearm).add_child(left_held_item);

    // Right Arm: upper arm (shoulder pivot) -> forearm (elbow pivot at y = -6 * PIXEL_SCALE) -> held item
    let right_arm = commands
        .spawn((
            PlayerRightArm,
            PlayerLimb::RightArm,
            NotShadowCaster,
            Mesh3d(right_upper_arm_mesh),
            MeshMaterial3d(char_mat.clone()),
            Transform::from_translation(Vec3::new(-6.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();

    let right_forearm = commands
        .spawn((
            PlayerRightForearm,
            PlayerLimb::RightForearm,
            NotShadowCaster,
            Mesh3d(right_forearm_mesh),
            MeshMaterial3d(char_mat.clone()),
            Transform::from_translation(Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();
    commands.entity(right_arm).add_child(right_forearm);

    // Held item attached directly to the tip of the player's right forearm (used in both 1st and 3rd person)
    let tp_held_item = commands
        .spawn((
            PlayerThirdPersonHeldItem,
            NotShadowCaster,
            Mesh3d(dummy_item_mesh),
            Transform::from_translation(Vec3::new(0.0, -4.5 * PIXEL_SCALE, 2.2 * PIXEL_SCALE))
                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.35, 0.75, 0.0))
                .with_scale(Vec3::splat(0.72)),
            Visibility::Hidden,
        ))
        .id();
    commands.entity(right_forearm).add_child(tp_held_item);

    // Left Leg: thigh (hip pivot) -> shin (knee pivot at y = -6 * PIXEL_SCALE)
    let left_leg = commands
        .spawn((
            PlayerLeftLeg,
            PlayerLimb::LeftLeg,
            Mesh3d(left_thigh_mesh),
            MeshMaterial3d(char_mat.clone()),
            Transform::from_translation(Vec3::new(2.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();

    let left_shin = commands
        .spawn((
            PlayerLeftShin,
            PlayerLimb::LeftShin,
            Mesh3d(left_shin_mesh),
            MeshMaterial3d(char_mat.clone()),
            Transform::from_translation(Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();
    commands.entity(left_leg).add_child(left_shin);

    // Right Leg: thigh (hip pivot) -> shin (knee pivot at y = -6 * PIXEL_SCALE)
    let right_leg = commands
        .spawn((
            PlayerRightLeg,
            PlayerLimb::RightLeg,
            Mesh3d(right_thigh_mesh),
            MeshMaterial3d(char_mat.clone()),
            Transform::from_translation(Vec3::new(-2.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();

    let right_shin = commands
        .spawn((
            PlayerRightShin,
            PlayerLimb::RightShin,
            Mesh3d(right_shin_mesh),
            MeshMaterial3d(char_mat),
            Transform::from_translation(Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0)),
            Visibility::Inherited,
        ))
        .id();
    commands.entity(right_leg).add_child(right_shin);

    // Build hierarchy:
    // root -> [torso, left_leg, right_leg]
    // torso -> [head, left_arm, right_arm]
    commands
        .entity(torso)
        .add_children(&[head, left_arm, right_arm]);
    commands
        .entity(root)
        .add_children(&[torso, left_leg, right_leg]);

    if let Some(ref eq) = eq_assets {
        super::equipment::spawn_rig_equipment_children(
            &mut commands,
            eq,
            super::equipment::EquipmentRigEntities {
                head,
                torso,
                left_arm,
                right_arm,
                left_forearm: Some(left_forearm),
                right_forearm: Some(right_forearm),
                left_leg: Some(left_leg),
                right_leg: Some(right_leg),
                left_shin: Some(left_shin),
                right_shin: Some(right_shin),
            },
            None,
            true,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sync_player_race_materials(
    selected_race: Option<Res<SelectedRace>>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<super::super::CharacterAppearance>>,
    face_state: Option<Res<super::super::CharacterFaceState>>,
    char_mat: Option<Res<super::super::PlayerCharacterMaterial>>,
    player_inv: Option<Res<super::super::PlayerInventory>>,
    mut cached_head: Local<
        Option<(
            CharacterRace,
            super::super::HairStyle,
            super::super::BeardStyle,
            bool,
        )>,
    >,
    mut cached_torso: Local<Option<(CharacterRace, super::super::CharacterGender)>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut head_query: Query<&mut Mesh3d, (With<PlayerHead>, Without<PlayerTorso>)>,
    mut torso_query: Query<&mut Mesh3d, (With<PlayerTorso>, Without<PlayerHead>)>,
) {
    let race_changed = selected_race.as_ref().is_some_and(|r| r.is_changed());
    let subrace_changed = selected_subrace.as_ref().is_some_and(|s| s.is_changed());
    let app_changed = appearance.as_ref().is_some_and(|a| a.is_changed());
    let face_changed = face_state.as_ref().is_some_and(|f| f.is_changed());
    let inv_changed = player_inv.as_ref().is_some_and(|i| i.is_changed());
    if !race_changed && !subrace_changed && !app_changed && !face_changed && !inv_changed {
        return;
    }

    let subrace = selected_subrace.map_or(CharacterSubrace::default(), |s| s.0);
    let rig_race = selected_race.map_or_else(|| subrace.rig_race(), |r| r.0);
    let app = appearance.map_or_else(super::super::CharacterAppearance::default, |a| a.clone());
    let face = face_state.map_or_else(super::super::CharacterFaceState::default, |f| *f);
    let wearing_helmet = player_inv.as_ref().is_some_and(|i| i.helmet_slot.is_some());

    if (race_changed || subrace_changed || app_changed || face_changed)
        && let Some(cm) = char_mat
    {
        if let Some(mut img) = images.get_mut(&cm.image) {
            img.data = Some(
                super::super::appearance::compose_character_skin_bytes_with_condition(
                    &app, subrace, face,
                ),
            );
        }
        if (race_changed || subrace_changed || app_changed)
            && let Some(mut mat) = materials.get_mut(&cm.material)
        {
            mat.perceptual_roughness = app.active_skin_ramp(subrace).perceptual_roughness;
        }
    }

    if !race_changed && !subrace_changed && !app_changed && !inv_changed {
        return;
    }

    let head_key = (rig_race, app.hair_style, app.beard_style, wearing_helmet);
    if *cached_head != Some(head_key) {
        *cached_head = Some(head_key);
        let new_head = meshes.add(build_head_mesh_with_helmet(
            rig_race,
            app.hair_style,
            app.beard_style,
            wearing_helmet,
        ));
        let mut old_handles = Vec::new();
        for mut mesh3d in &mut head_query {
            old_handles.push(mesh3d.0.id());
            mesh3d.0 = new_head.clone();
        }
        for old_id in old_handles {
            if old_id != new_head.id() {
                meshes.remove(old_id);
            }
        }
    }

    let torso_key = (rig_race, app.gender);
    if *cached_torso != Some(torso_key) {
        *cached_torso = Some(torso_key);
        let new_torso = meshes.add(build_torso_mesh(rig_race, app.gender));
        let mut old_handles = Vec::new();
        for mut mesh3d in &mut torso_query {
            old_handles.push(mesh3d.0.id());
            mesh3d.0 = new_torso.clone();
        }
        for old_id in old_handles {
            if old_id != new_torso.id() {
                meshes.remove(old_id);
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_held_item_meshes(
    mut commands: Commands,
    selected_voxel: Option<Res<SelectedVoxel>>,
    hotbar: Option<Res<Hotbar>>,
    player_inv: Option<Res<super::super::PlayerInventory>>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    chunk_material: Option<Res<ChunkMaterial>>,
    mut item_mesh_cache: Option<ResMut<VoxelItemMeshCache>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_materials: ResMut<Assets<StandardMaterial>>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
    mut tp_item_query: Query<
        (Entity, &mut Mesh3d),
        (
            With<PlayerThirdPersonHeldItem>,
            Without<PlayerLeftArmHeldItem>,
        ),
    >,
    mut left_item_query: Query<
        (Entity, &mut Mesh3d),
        (
            With<PlayerLeftArmHeldItem>,
            Without<PlayerThirdPersonHeldItem>,
        ),
    >,
) {
    let main_voxel = selected_voxel.and_then(|s| s.0).filter(|v| !v.is_empty());
    let offhand_voxel = player_inv
        .as_ref()
        .and_then(|inv| inv.offhand_slot)
        .filter(|v| !v.is_empty());
    let left_handed = local_config.as_ref().is_some_and(|s| s.left_handed);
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
