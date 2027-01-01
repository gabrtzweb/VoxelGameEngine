use super::*;
use bevy::prelude::*;

use super::super::{
    ai::MobAi,
    physics::{Mob, MobPhysics},
    skin::{ENEMY_ATLAS_SIZE, MobMaterialCache},
    species::{AnimalKind, EnemyFamily, MobKind},
};

/// Spawns a complete mob entity (physics + AI + rig) at `position`.
#[allow(clippy::too_many_arguments)]
pub fn spawn_mob_entity(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    mat_cache: &mut MobMaterialCache,
    kind: MobKind,
    skin_variant: u8,
    is_baby: bool,
    position: Vec3,
    yaw: f32,
) -> Entity {
    let eff_baby = matches!(kind, MobKind::Animal(a) if is_baby && a.has_baby());
    let mat = mat_cache.get_or_create(
        kind,
        skin_variant,
        eff_baby,
        meshes,
        images,
        materials,
        asset_server,
    );

    let mut physics = MobPhysics::from_kind(kind, yaw, eff_baby, skin_variant);
    if let MobKind::Animal(animal) = kind
        && let Some(compiled) = mat_cache.ensure_animal_model(animal, skin_variant, eff_baby, meshes)
    {
        physics.hitbox_min = compiled.bounds_min;
        physics.hitbox_max = compiled.bounds_max;
    }

    let root = commands
        .spawn((
            Mob::new(kind, skin_variant, eff_baby, position),
            physics,
            MobAi::new(kind, position),
            Transform::from_translation(position).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::Visible,
            Name::new(format!("Mob_{}", kind.id())),
        ))
        .id();

    let mut rig_refs = match kind {
        MobKind::Enemy(subrace) => {
            build_enemy_rig(commands, meshes, mat_cache, root, mat, subrace.family())
        }
        MobKind::Animal(animal) => build_animal_rig(
            commands,
            meshes,
            mat_cache,
            root,
            mat,
            animal,
            skin_variant,
            eff_baby,
        ),
        MobKind::Npc(subrace) => build_npc_rig(
            commands,
            meshes,
            mat_cache,
            root,
            mat,
            subrace,
            skin_variant,
        ),
    };

    // Subtle floating overhead health bar (hidden until damaged)
    let shared = mat_cache.ensure_shared(meshes, materials);
    let height_s = if kind == MobKind::Animal(AnimalKind::Jelly) {
        match skin_variant % 3 {
            0 => 0.55,
            1 => 1.0,
            _ => 1.45,
        }
    } else if eff_baby {
        0.55
    } else {
        1.0
    };
    let bar_y = kind.spec().height * height_s + 0.28;
    let fill_mat = if kind.is_enemy() {
        shared.hp_enemy_fill_mat.clone()
    } else {
        shared.hp_animal_fill_mat.clone()
    };

    let hp_bar_root = commands
        .spawn((
            Mesh3d(shared.hp_bg_mesh),
            MeshMaterial3d(shared.hp_bg_mat),
            Transform::from_xyz(0.0, bar_y, 0.0),
            Visibility::Hidden,
            ChildOf(root),
        ))
        .id();
    let hp_bar_fill = commands
        .spawn((
            Mesh3d(shared.hp_fill_mesh),
            MeshMaterial3d(fill_mat),
            Transform::from_xyz(0.0, 0.0, 0.004),
            ChildOf(hp_bar_root),
        ))
        .id();
    rig_refs.hit_material = shared.hit_flash_mat;
    rig_refs.hp_bar_root = hp_bar_root;
    rig_refs.hp_bar_fill = hp_bar_fill;

    commands.entity(root).insert(rig_refs);
    root
}

pub(super) fn build_enemy_rig(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mat_cache: &mut MobMaterialCache,
    root: Entity,
    mat: Handle<StandardMaterial>,
    family: EnemyFamily,
) -> MobRigRefs {
    let atlas = ENEMY_ATLAS_SIZE as f32;
    let face_uv = [0.0, 0.0, 16.0, 16.0];
    let skin_uv = [16.0, 0.0, 16.0, 16.0];
    let torso_uv = [32.0, 0.0, 32.0, 32.0];
    let arm_uv = [64.0, 0.0, 32.0, 32.0];
    let leg_uv = [96.0, 0.0, 32.0, 32.0];
    let accent_uv = [0.0, 32.0, 32.0, 32.0];

    let (scale, head_size, torso_size, arm_size, leg_size, shoulder_x, hip_x) = match family {
        EnemyFamily::Orc => (
            1.06,
            Vec3::new(8.2, 8.2, 8.2) * PX,
            Vec3::new(10.0, 12.2, 5.4) * PX,
            Vec3::new(4.6, 12.0, 4.6) * PX,
            Vec3::new(4.4, 11.4, 4.4) * PX,
            7.4 * PX,
            2.4 * PX,
        ),
        EnemyFamily::Goblin => (
            0.76,
            Vec3::new(8.6, 7.6, 8.0) * PX,
            Vec3::new(7.4, 9.6, 4.4) * PX,
            Vec3::new(3.2, 9.4, 3.2) * PX,
            Vec3::new(3.4, 8.8, 3.4) * PX,
            5.4 * PX,
            2.0 * PX,
        ),
        EnemyFamily::Troll => (
            1.30,
            Vec3::new(8.6, 8.4, 8.4) * PX,
            Vec3::new(12.2, 13.6, 6.8) * PX,
            Vec3::new(5.2, 15.0, 5.2) * PX,
            Vec3::new(5.2, 11.0, 5.2) * PX,
            8.8 * PX,
            3.2 * PX,
        ),
    };

    let leg_h = leg_size.y * scale;
    let torso_h = torso_size.y * scale;
    let body_y = leg_h + torso_h * 0.5;
    let head_y = leg_h + torso_h;
    let shoulder_y = leg_h + torso_h * 0.88;

    let [head_mesh, torso_mesh, arm_mesh, leg_mesh] =
        if let Some(cached) = mat_cache.enemy_meshes.get(&family).cloned() {
            cached
        } else {
            let mut head_b = UvBoxBuilder::default();
            head_b.add_box(
                head_size * scale,
                Vec3::Y * (head_size.y * 0.5 * scale),
                face_uv,
                skin_uv,
                atlas,
            );
            match family {
                EnemyFamily::Orc => {
                    // Heavy brow + jutting jaw + ivory tusks
                    head_b.add_box(
                        Vec3::new(8.8, 1.6, 1.5) * PX * scale,
                        Vec3::new(0.0, 6.2, 4.2) * PX * scale,
                        skin_uv,
                        skin_uv,
                        atlas,
                    );
                    head_b.add_box(
                        Vec3::new(8.4, 2.4, 2.0) * PX * scale,
                        Vec3::new(0.0, 1.3, 4.1) * PX * scale,
                        skin_uv,
                        skin_uv,
                        atlas,
                    );
                    for sign in [-1.0, 1.0] {
                        head_b.add_box(
                            Vec3::new(1.1, 2.4, 1.1) * PX * scale,
                            Vec3::new(sign * 2.4, 2.6, 5.0) * PX * scale,
                            accent_uv,
                            accent_uv,
                            atlas,
                        );
                    }
                }
                EnemyFamily::Goblin => {
                    // Long pointed ears + sharp goblin nose
                    head_b.add_box(
                        Vec3::new(1.8, 1.8, 2.8) * PX * scale,
                        Vec3::new(0.0, 3.0, 5.0) * PX * scale,
                        skin_uv,
                        skin_uv,
                        atlas,
                    );
                    for sign in [-1.0, 1.0] {
                        head_b.add_box(
                            Vec3::new(4.4, 1.6, 1.4) * PX * scale,
                            Vec3::new(sign * 6.2, 4.4, -0.4) * PX * scale,
                            skin_uv,
                            skin_uv,
                            atlas,
                        );
                    }
                }
                EnemyFamily::Troll => {
                    // Massive brow, broad nose, curved tusks & shoulder crest
                    head_b.add_box(
                        Vec3::new(9.2, 2.0, 1.8) * PX * scale,
                        Vec3::new(0.0, 6.5, 4.3) * PX * scale,
                        skin_uv,
                        skin_uv,
                        atlas,
                    );
                    head_b.add_box(
                        Vec3::new(2.4, 2.8, 2.2) * PX * scale,
                        Vec3::new(0.0, 3.6, 4.8) * PX * scale,
                        skin_uv,
                        skin_uv,
                        atlas,
                    );
                    for sign in [-1.0, 1.0] {
                        head_b.add_box(
                            Vec3::new(1.3, 3.0, 1.3) * PX * scale,
                            Vec3::new(sign * 2.6, 2.5, 5.1) * PX * scale,
                            accent_uv,
                            accent_uv,
                            atlas,
                        );
                    }
                }
            }

            let built = [
                meshes.add(head_b.build()),
                meshes.add(single_box_mesh(
                    torso_size * scale,
                    Vec3::ZERO,
                    torso_uv,
                    torso_uv,
                    atlas,
                )),
                meshes.add(single_box_mesh(
                    arm_size * scale,
                    Vec3::new(0.0, -arm_size.y * 0.45 * scale, 0.0),
                    arm_uv,
                    arm_uv,
                    atlas,
                )),
                meshes.add(single_box_mesh(
                    leg_size * scale,
                    Vec3::new(0.0, -leg_size.y * 0.5 * scale, 0.0),
                    leg_uv,
                    leg_uv,
                    atlas,
                )),
            ];
            mat_cache.enemy_meshes.insert(family, built.clone());
            built
        };

    let body = commands
        .spawn((
            Mesh3d(torso_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, body_y, 0.0),
            ChildOf(root),
        ))
        .id();

    let head = commands
        .spawn((
            Mesh3d(head_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, head_y, 0.0),
            ChildOf(root),
        ))
        .id();

    let left_arm = commands
        .spawn((
            Mesh3d(arm_mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(-shoulder_x * scale, shoulder_y, 0.0),
            ChildOf(root),
        ))
        .id();

    let right_arm = commands
        .spawn((
            Mesh3d(arm_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(shoulder_x * scale, shoulder_y, 0.0),
            ChildOf(root),
        ))
        .id();

    let left_leg = commands
        .spawn((
            Mesh3d(leg_mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(-hip_x * scale, leg_h, 0.0),
            ChildOf(root),
        ))
        .id();

    let right_leg = commands
        .spawn((
            Mesh3d(leg_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(hip_x * scale, leg_h, 0.0),
            ChildOf(root),
        ))
        .id();

    MobRigRefs {
        head,
        body,
        limbs: vec![
            (left_arm, LimbRole::LeftArm),
            (right_arm, LimbRole::RightArm),
            (left_leg, LimbRole::LeftLeg),
            (right_leg, LimbRole::RightLeg),
        ],
        mesh_entities: vec![head, body, left_arm, right_arm, left_leg, right_leg],
        animated_bones: Vec::new(),
        uses_model_rig: false,
        base_head_y: head_y,
        base_body_y: body_y,
        base_material: mat,
        hit_material: Handle::default(),
        was_flashing: false,
        hp_bar_root: Entity::PLACEHOLDER,
        hp_bar_fill: Entity::PLACEHOLDER,
    }
}

/// Builds a playable-race NPC rig reusing the Player Character Creator meshes (3D hair, beards, racial proportions).
pub(super) fn build_npc_rig(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mat_cache: &mut MobMaterialCache,
    root: Entity,
    mat: Handle<StandardMaterial>,
    subrace: crate::player::CharacterSubrace,
    skin_variant: u8,
) -> MobRigRefs {
    let race = subrace.parent_race();
    let p = race.proportions();
    let app = super::super::skin::random_npc_appearance(subrace, skin_variant);
    let (build_tx, build_ax, build_sh) = app.body_build.width_multipliers();
    let gender_sh = app.gender.shoulder_multiplier();
    let s = crate::player::model::PIXEL_SCALE;

    let head_mesh = mat_cache
        .npc_head_meshes
        .entry((race, app.hair_style, app.beard_style))
        .or_insert_with(|| {
            meshes.add(crate::player::model::build_head_mesh(
                race,
                app.hair_style,
                app.beard_style,
            ))
        })
        .clone();
    let torso_mesh = mat_cache
        .npc_torso_meshes
        .entry((race, app.gender))
        .or_insert_with(|| meshes.add(crate::player::model::build_torso_mesh(race, app.gender)))
        .clone();
    let [left_arm_mesh, right_arm_mesh, left_leg_mesh, right_leg_mesh] = mat_cache
        .npc_limb_meshes
        .get_or_insert_with(|| {
            [
                meshes.add(crate::player::model::build_left_arm_mesh()),
                meshes.add(crate::player::model::build_right_arm_mesh()),
                meshes.add(crate::player::model::build_left_leg_mesh()),
                meshes.add(crate::player::model::build_right_leg_mesh()),
            ]
        })
        .clone();

    let rs = p.root_scale;
    let leg_h = 12.0 * s * p.leg_scale.y * rs.y;
    let torso_h = 12.0 * s * p.torso_scale.y * rs.y;
    let body_y = leg_h;
    let head_y = leg_h + torso_h;
    let shoulder_y = leg_h + torso_h;
    let shoulder_x = 6.0 * s * p.shoulder_spread * build_sh * gender_sh * rs.x;
    let hip_x = 2.0 * s * p.hip_spread * rs.x;

    let body = commands
        .spawn((
            Mesh3d(torso_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, body_y, 0.0).with_scale(Vec3::new(
                p.torso_scale.x * build_tx * rs.x,
                p.torso_scale.y * rs.y,
                p.torso_scale.z * rs.z,
            )),
            ChildOf(root),
        ))
        .id();

    let head = commands
        .spawn((
            Mesh3d(head_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, head_y, 0.0).with_scale(p.head_scale * rs),
            ChildOf(root),
        ))
        .id();

    let left_arm = commands
        .spawn((
            Mesh3d(left_arm_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(shoulder_x, shoulder_y, 0.0).with_scale(Vec3::new(
                p.arm_scale.x * build_ax * rs.x,
                p.arm_scale.y * rs.y,
                p.arm_scale.z * build_ax * rs.z,
            )),
            ChildOf(root),
        ))
        .id();

    let right_arm = commands
        .spawn((
            Mesh3d(right_arm_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(-shoulder_x, shoulder_y, 0.0).with_scale(Vec3::new(
                p.arm_scale.x * build_ax * rs.x,
                p.arm_scale.y * rs.y,
                p.arm_scale.z * build_ax * rs.z,
            )),
            ChildOf(root),
        ))
        .id();

    let left_leg = commands
        .spawn((
            Mesh3d(left_leg_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(hip_x, leg_h, 0.0).with_scale(p.leg_scale * rs),
            ChildOf(root),
        ))
        .id();

    let right_leg = commands
        .spawn((
            Mesh3d(right_leg_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(-hip_x, leg_h, 0.0).with_scale(p.leg_scale * rs),
            ChildOf(root),
        ))
        .id();

    MobRigRefs {
        head,
        body,
        limbs: vec![
            (left_arm, LimbRole::LeftArm),
            (right_arm, LimbRole::RightArm),
            (left_leg, LimbRole::LeftLeg),
            (right_leg, LimbRole::RightLeg),
        ],
        mesh_entities: vec![head, body, left_arm, right_arm, left_leg, right_leg],
        animated_bones: Vec::new(),
        uses_model_rig: false,
        base_head_y: head_y,
        base_body_y: body_y,
        base_material: mat,
        hit_material: Handle::default(),
        was_flashing: false,
        hp_bar_root: Entity::PLACEHOLDER,
        hp_bar_fill: Entity::PLACEHOLDER,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_animal_rig(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mat_cache: &mut MobMaterialCache,
    root: Entity,
    mat: Handle<StandardMaterial>,
    animal: AnimalKind,
    skin_variant: u8,
    is_baby: bool,
) -> MobRigRefs {
    if let Some(compiled) = mat_cache.ensure_animal_model(animal, skin_variant, is_baby, meshes) {
        let (model_root, mesh_entities, animated_bones) =
            super::model::spawn_model_rig(commands, root, compiled, mat.clone());
        return MobRigRefs {
            head: model_root,
            body: model_root,
            limbs: Vec::new(),
            mesh_entities,
            animated_bones,
            uses_model_rig: true,
            base_head_y: 0.0,
            base_body_y: 0.0,
            base_material: mat,
            hit_material: Handle::default(),
            was_flashing: false,
            hp_bar_root: Entity::PLACEHOLDER,
            hp_bar_fill: Entity::PLACEHOLDER,
        };
    }

    // Fallback cube if a model JSON is ever missing
    let cube = meshes.add(Cuboid::new(0.5, 0.5, 0.5));
    let body = commands
        .spawn((
            Mesh3d(cube),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, 0.25, 0.0),
            ChildOf(root),
        ))
        .id();
    MobRigRefs {
        head: body,
        body,
        limbs: Vec::new(),
        mesh_entities: vec![body],
        animated_bones: Vec::new(),
        uses_model_rig: true,
        base_head_y: 0.25,
        base_body_y: 0.25,
        base_material: mat,
        hit_material: Handle::default(),
        was_flashing: false,
        hp_bar_root: Entity::PLACEHOLDER,
        hp_bar_fill: Entity::PLACEHOLDER,
    }
}
