use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{
    ai::MobAi,
    physics::{Mob, MobPhysics},
    skin::{ANIMAL_ATLAS_SIZE, ENEMY_ATLAS_SIZE, MobMaterialCache},
    species::{AnimalKind, EnemyFamily, MobKind},
};

/// Pixel unit scale (16 pixels = 1.0 meter, matching player character scale).
const PX: f32 = 1.0 / 16.0;

#[derive(Component)]
pub struct MobRigRefs {
    pub head: Entity,
    pub body: Entity,
    pub limbs: Vec<(Entity, LimbRole)>,
    pub base_head_y: f32,
    pub base_body_y: f32,
    pub base_material: Handle<StandardMaterial>,
    pub hit_material: Handle<StandardMaterial>,
    pub was_flashing: bool,
    pub hp_bar_root: Entity,
    pub hp_bar_fill: Entity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimbRole {
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
    FrontLeftLeg,
    FrontRightLeg,
    BackLeftLeg,
    BackRightLeg,
    Tail,
    LeftWing,
    RightWing,
}

#[derive(Default)]
struct UvBoxBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl UvBoxBuilder {
    fn add_box(
        &mut self,
        size: Vec3,
        center: Vec3,
        uv_front: [f32; 4],
        uv_other: [f32; 4],
        atlas_size: f32,
    ) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let cx = center.x;
        let cy = center.y;
        let cz = center.z;

        let faces: [([f32; 3], [[f32; 3]; 4], [f32; 4]); 6] = [
            // +Z (Front)
            (
                [0.0, 0.0, 1.0],
                [
                    [cx - hx, cy - hy, cz + hz],
                    [cx + hx, cy - hy, cz + hz],
                    [cx + hx, cy + hy, cz + hz],
                    [cx - hx, cy + hy, cz + hz],
                ],
                uv_front,
            ),
            // -Z (Back)
            (
                [0.0, 0.0, -1.0],
                [
                    [cx + hx, cy - hy, cz - hz],
                    [cx - hx, cy - hy, cz - hz],
                    [cx - hx, cy + hy, cz - hz],
                    [cx + hx, cy + hy, cz - hz],
                ],
                uv_other,
            ),
            // +X (Right)
            (
                [1.0, 0.0, 0.0],
                [
                    [cx + hx, cy - hy, cz + hz],
                    [cx + hx, cy - hy, cz - hz],
                    [cx + hx, cy + hy, cz - hz],
                    [cx + hx, cy + hy, cz + hz],
                ],
                uv_other,
            ),
            // -X (Left)
            (
                [-1.0, 0.0, 0.0],
                [
                    [cx - hx, cy - hy, cz - hz],
                    [cx - hx, cy - hy, cz + hz],
                    [cx - hx, cy + hy, cz + hz],
                    [cx - hx, cy + hy, cz - hz],
                ],
                uv_other,
            ),
            // +Y (Top)
            (
                [0.0, 1.0, 0.0],
                [
                    [cx - hx, cy + hy, cz + hz],
                    [cx + hx, cy + hy, cz + hz],
                    [cx + hx, cy + hy, cz - hz],
                    [cx - hx, cy + hy, cz - hz],
                ],
                uv_other,
            ),
            // -Y (Bottom)
            (
                [0.0, -1.0, 0.0],
                [
                    [cx - hx, cy - hy, cz - hz],
                    [cx + hx, cy - hy, cz - hz],
                    [cx + hx, cy - hy, cz + hz],
                    [cx - hx, cy - hy, cz + hz],
                ],
                uv_other,
            ),
        ];

        for (normal, verts, rect) in faces {
            let base = self.positions.len() as u32;
            let u0 = rect[0] / atlas_size;
            let v0 = rect[1] / atlas_size;
            let u1 = (rect[0] + rect[2]) / atlas_size;
            let v1 = (rect[1] + rect[3]) / atlas_size;

            self.positions.extend_from_slice(&verts);
            self.normals.extend_from_slice(&[normal; 4]);
            self.uvs
                .extend_from_slice(&[[u0, v1], [u1, v1], [u1, v0], [u0, v0]]);
            self.indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

fn single_box_mesh(
    size: Vec3,
    center: Vec3,
    uv_front: [f32; 4],
    uv_other: [f32; 4],
    atlas: f32,
) -> Mesh {
    let mut b = UvBoxBuilder::default();
    b.add_box(size, center, uv_front, uv_other, atlas);
    b.build()
}

/// Spawns a complete mob entity (physics + AI + blocky UV rig) at `position`.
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
    position: Vec3,
    yaw: f32,
) -> Entity {
    let mat = mat_cache.get_or_create(kind, skin_variant, images, materials, asset_server);

    let root = commands
        .spawn((
            Mob::new(kind, skin_variant, position),
            MobPhysics::from_kind(kind, yaw),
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
        MobKind::Animal(animal) => build_animal_rig(commands, meshes, mat_cache, root, mat, animal),
        MobKind::Npc(subrace) => {
            build_npc_rig(commands, meshes, mat_cache, root, mat, subrace, skin_variant)
        }
    };

    // Subtle floating overhead health bar (hidden until damaged) — reuses shared GPU meshes & materials!
    let shared = mat_cache.ensure_shared(meshes, materials);
    let bar_y = kind.spec().height + 0.28;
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

fn build_enemy_rig(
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
fn build_npc_rig(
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
    let app = super::skin::random_npc_appearance(subrace, skin_variant);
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
        base_head_y: head_y,
        base_body_y: body_y,
        base_material: mat,
        hit_material: Handle::default(),
        was_flashing: false,
        hp_bar_root: Entity::PLACEHOLDER,
        hp_bar_fill: Entity::PLACEHOLDER,
    }
}

fn build_animal_rig(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mat_cache: &mut MobMaterialCache,
    root: Entity,
    mat: Handle<StandardMaterial>,
    animal: AnimalKind,
) -> MobRigRefs {
    let atlas = ANIMAL_ATLAS_SIZE as f32;
    let face_uv = [0.0, 0.0, 16.0, 16.0];
    let fur_uv = [16.0, 0.0, 16.0, 16.0];
    let body_uv = [32.0, 0.0, 32.0, 32.0];
    let leg_uv = [0.0, 32.0, 16.0, 32.0];
    let muzzle_uv = [16.0, 32.0, 16.0, 16.0];
    let accent_uv = [32.0, 32.0, 16.0, 16.0];

    if animal == AnimalKind::Chicken {
        // Bipedal blocky bird
        let body_y = 0.36;
        let head_y = 0.50;
        let cached = mat_cache.animal_meshes.entry(animal).or_insert_with(|| {
            let body_mesh = meshes.add(single_box_mesh(
                Vec3::new(6.0, 5.5, 8.0) * PX,
                Vec3::ZERO,
                body_uv,
                body_uv,
                atlas,
            ));
            let mut hb = UvBoxBuilder::default();
            hb.add_box(Vec3::new(4.2, 5.2, 4.2) * PX, Vec3::ZERO, face_uv, fur_uv, atlas);
            hb.add_box(
                Vec3::new(2.0, 1.4, 2.2) * PX,
                Vec3::new(0.0, -0.4, 3.0) * PX,
                muzzle_uv,
                muzzle_uv,
                atlas,
            );
            hb.add_box(
                Vec3::new(1.2, 1.8, 2.4) * PX,
                Vec3::new(0.0, 3.2, 0.4) * PX,
                accent_uv,
                accent_uv,
                atlas,
            );
            let head_mesh = meshes.add(hb.build());
            let leg_mesh = meshes.add(single_box_mesh(
                Vec3::new(1.4, 4.2, 1.4) * PX,
                Vec3::new(0.0, -2.1, 0.0) * PX,
                leg_uv,
                leg_uv,
                atlas,
            ));
            let wing_mesh = meshes.add(single_box_mesh(
                Vec3::new(1.2, 3.6, 5.8) * PX,
                Vec3::new(0.0, -1.6, 0.0) * PX,
                fur_uv,
                fur_uv,
                atlas,
            ));
            vec![body_mesh, head_mesh, leg_mesh, wing_mesh]
        });
        let body_mesh = cached[0].clone();
        let head_mesh = cached[1].clone();
        let leg_mesh = cached[2].clone();
        let wing_mesh = cached[3].clone();

        let body = commands
            .spawn((
                Mesh3d(body_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, body_y, 0.0),
                ChildOf(root),
            ))
            .id();
        let head = commands
            .spawn((
                Mesh3d(head_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, head_y, 4.4 * PX),
                ChildOf(root),
            ))
            .id();
        let l_leg = commands
            .spawn((
                Mesh3d(leg_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(-1.6 * PX, 4.2 * PX, 0.0),
                ChildOf(root),
            ))
            .id();
        let r_leg = commands
            .spawn((
                Mesh3d(leg_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(1.6 * PX, 4.2 * PX, 0.0),
                ChildOf(root),
            ))
            .id();
        let l_wing = commands
            .spawn((
                Mesh3d(wing_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(-3.5 * PX, body_y + 1.2 * PX, 0.0),
                ChildOf(root),
            ))
            .id();
        let r_wing = commands
            .spawn((
                Mesh3d(wing_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(3.5 * PX, body_y + 1.2 * PX, 0.0),
                ChildOf(root),
            ))
            .id();

        return MobRigRefs {
            head,
            body,
            limbs: vec![
                (l_leg, LimbRole::LeftLeg),
                (r_leg, LimbRole::RightLeg),
                (l_wing, LimbRole::LeftWing),
                (r_wing, LimbRole::RightWing),
            ],
            base_head_y: head_y,
            base_body_y: body_y,
            base_material: mat,
            hit_material: Handle::default(),
            was_flashing: false,
            hp_bar_root: Entity::PLACEHOLDER,
            hp_bar_fill: Entity::PLACEHOLDER,
        };
    }

    if animal.is_aerial() {
        // Aerial blocky bird rig (Songbird / Owl) with flapping wings + tail
        let (body_sz, head_sz, wing_sz, tail_sz) = match animal {
            AnimalKind::Songbird => (
                Vec3::new(3.2, 3.0, 4.8),
                Vec3::new(2.8, 2.8, 2.8),
                Vec3::new(4.8, 0.8, 3.2),
                Vec3::new(2.2, 0.8, 3.2),
            ),
            AnimalKind::Owl => (
                Vec3::new(5.2, 6.2, 5.4),
                Vec3::new(5.0, 4.6, 4.8),
                Vec3::new(7.4, 1.0, 4.8),
                Vec3::new(3.2, 1.0, 3.8),
            ),
            _ => unreachable!(),
        };
        let center_y = body_sz.y * 0.55 * PX;
        let cached = mat_cache.animal_meshes.entry(animal).or_insert_with(|| {
            let body_mesh =
                meshes.add(single_box_mesh(body_sz * PX, Vec3::ZERO, body_uv, body_uv, atlas));
            let mut hb = UvBoxBuilder::default();
            hb.add_box(head_sz * PX, Vec3::ZERO, face_uv, fur_uv, atlas);
            hb.add_box(
                Vec3::new(1.2, 1.0, 1.6) * PX,
                Vec3::new(0.0, -0.3, head_sz.z * 0.5 + 0.6) * PX,
                muzzle_uv,
                muzzle_uv,
                atlas,
            );
            if animal == AnimalKind::Owl {
                // Owl ear tufts
                for sign in [-1.0, 1.0] {
                    hb.add_box(
                        Vec3::new(1.2, 1.6, 1.0) * PX,
                        Vec3::new(sign * 2.0, head_sz.y * 0.5 + 0.6, 0.0) * PX,
                        fur_uv,
                        fur_uv,
                        atlas,
                    );
                }
            }
            let head_mesh = meshes.add(hb.build());
            let l_wing_mesh = meshes.add(single_box_mesh(
                wing_sz * PX,
                Vec3::new(-wing_sz.x * 0.5 * PX, 0.0, 0.0),
                fur_uv,
                fur_uv,
                atlas,
            ));
            let r_wing_mesh = meshes.add(single_box_mesh(
                wing_sz * PX,
                Vec3::new(wing_sz.x * 0.5 * PX, 0.0, 0.0),
                fur_uv,
                fur_uv,
                atlas,
            ));
            let tail_mesh = meshes.add(single_box_mesh(
                tail_sz * PX,
                Vec3::new(0.0, 0.0, -tail_sz.z * 0.5 * PX),
                accent_uv,
                accent_uv,
                atlas,
            ));
            vec![body_mesh, head_mesh, l_wing_mesh, r_wing_mesh, tail_mesh]
        });
        let body_mesh = cached[0].clone();
        let head_mesh = cached[1].clone();
        let l_wing_mesh = cached[2].clone();
        let r_wing_mesh = cached[3].clone();
        let tail_mesh = cached[4].clone();

        let body = commands
            .spawn((
                Mesh3d(body_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, center_y, 0.0),
                ChildOf(root),
            ))
            .id();
        let head = commands
            .spawn((
                Mesh3d(head_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, center_y + body_sz.y * 0.35 * PX, body_sz.z * 0.45 * PX),
                ChildOf(root),
            ))
            .id();
        let l_wing = commands
            .spawn((
                Mesh3d(l_wing_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(-body_sz.x * 0.5 * PX, center_y + 0.03, 0.0),
                ChildOf(root),
            ))
            .id();
        let r_wing = commands
            .spawn((
                Mesh3d(r_wing_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(body_sz.x * 0.5 * PX, center_y + 0.03, 0.0),
                ChildOf(root),
            ))
            .id();
        let tail = commands
            .spawn((
                Mesh3d(tail_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, center_y - 0.02, -body_sz.z * 0.5 * PX),
                ChildOf(root),
            ))
            .id();

        return MobRigRefs {
            head,
            body,
            limbs: vec![
                (l_wing, LimbRole::LeftWing),
                (r_wing, LimbRole::RightWing),
                (tail, LimbRole::Tail),
            ],
            base_head_y: center_y + body_sz.y * 0.35 * PX,
            base_body_y: center_y,
            base_material: mat,
            hit_material: Handle::default(),
            was_flashing: false,
            hp_bar_root: Entity::PLACEHOLDER,
            hp_bar_fill: Entity::PLACEHOLDER,
        };
    }

    if animal.is_aquatic() {
        // Aquatic blocky fish rig (body + head + dorsal/side fins + wagging tail)
        let (body_sz, head_sz, tail_sz) = match animal {
            AnimalKind::Cod => (
                Vec3::new(3.2, 4.2, 8.6),
                Vec3::new(3.0, 3.6, 3.2),
                Vec3::new(1.0, 4.0, 4.2),
            ),
            AnimalKind::Salmon => (
                Vec3::new(3.4, 4.8, 10.2),
                Vec3::new(3.2, 4.0, 3.4),
                Vec3::new(1.0, 4.4, 4.6),
            ),
            AnimalKind::TropicalFish => (
                Vec3::new(2.2, 4.8, 6.2),
                Vec3::new(2.0, 4.0, 2.4),
                Vec3::new(0.8, 4.2, 3.6),
            ),
            AnimalKind::Pufferfish => (
                Vec3::new(5.6, 5.4, 5.8),
                Vec3::new(4.2, 3.8, 2.0),
                Vec3::new(1.0, 2.6, 2.6),
            ),
            _ => unreachable!(),
        };
        let center_y = 0.22;
        let cached = mat_cache.animal_meshes.entry(animal).or_insert_with(|| {
            let mut bb = UvBoxBuilder::default();
            bb.add_box(body_sz * PX, Vec3::ZERO, body_uv, body_uv, atlas);
            // Dorsal fin
            bb.add_box(
                Vec3::new(0.8, 2.0, body_sz.z * 0.55) * PX,
                Vec3::new(0.0, (body_sz.y * 0.5 + 0.9) * PX, 0.0),
                accent_uv,
                accent_uv,
                atlas,
            );
            let body_mesh = meshes.add(bb.build());
            let head_mesh = meshes.add(single_box_mesh(
                head_sz * PX,
                Vec3::ZERO,
                face_uv,
                fur_uv,
                atlas,
            ));
            let tail_mesh = meshes.add(single_box_mesh(
                tail_sz * PX,
                Vec3::new(0.0, 0.0, -tail_sz.z * 0.5 * PX),
                accent_uv,
                accent_uv,
                atlas,
            ));
            let fin_mesh = meshes.add(single_box_mesh(
                Vec3::new(2.4, 0.8, 2.2) * PX,
                Vec3::ZERO,
                accent_uv,
                accent_uv,
                atlas,
            ));
            vec![body_mesh, head_mesh, tail_mesh, fin_mesh]
        });
        let body_mesh = cached[0].clone();
        let head_mesh = cached[1].clone();
        let tail_mesh = cached[2].clone();
        let fin_mesh = cached[3].clone();

        let body = commands
            .spawn((
                Mesh3d(body_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, center_y, 0.0),
                ChildOf(root),
            ))
            .id();
        let head = commands
            .spawn((
                Mesh3d(head_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, center_y, (body_sz.z * 0.5 + head_sz.z * 0.4) * PX),
                ChildOf(root),
            ))
            .id();
        let tail = commands
            .spawn((
                Mesh3d(tail_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, center_y, -body_sz.z * 0.5 * PX),
                ChildOf(root),
            ))
            .id();
        let l_fin = commands
            .spawn((
                Mesh3d(fin_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(-(body_sz.x * 0.5 + 0.8) * PX, center_y - 0.04, 0.04),
                ChildOf(root),
            ))
            .id();
        let r_fin = commands
            .spawn((
                Mesh3d(fin_mesh),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz((body_sz.x * 0.5 + 0.8) * PX, center_y - 0.04, 0.04),
                ChildOf(root),
            ))
            .id();

        return MobRigRefs {
            head,
            body,
            limbs: vec![
                (tail, LimbRole::Tail),
                (l_fin, LimbRole::LeftWing),
                (r_fin, LimbRole::RightWing),
            ],
            base_head_y: center_y,
            base_body_y: center_y,
            base_material: mat,
            hit_material: Handle::default(),
            was_flashing: false,
            hp_bar_root: Entity::PLACEHOLDER,
            hp_bar_fill: Entity::PLACEHOLDER,
        };
    }

    // Quadruped proportions (in pixel units)
    let (body_sz, head_sz, leg_sz, leg_x, leg_z_f, leg_z_b, head_pos, tail_sz) = match animal {
        AnimalKind::Cow => (
            Vec3::new(11.0, 10.0, 17.0),
            Vec3::new(7.8, 7.6, 6.2),
            Vec3::new(3.6, 9.6, 3.6),
            3.6,
            6.0,
            -6.0,
            Vec3::new(0.0, 17.5, 10.5),
            Vec3::new(1.6, 6.0, 1.6),
        ),
        AnimalKind::Pig => (
            Vec3::new(9.6, 8.0, 14.0),
            Vec3::new(7.4, 7.2, 6.8),
            Vec3::new(3.4, 5.4, 3.4),
            3.0,
            4.8,
            -4.8,
            Vec3::new(0.0, 10.6, 8.8),
            Vec3::new(1.6, 1.6, 1.8),
        ),
        AnimalKind::Sheep => (
            Vec3::new(10.6, 9.6, 15.0),
            Vec3::new(6.4, 6.2, 6.6),
            Vec3::new(3.2, 8.6, 3.2),
            3.2,
            5.0,
            -5.0,
            Vec3::new(0.0, 15.8, 9.2),
            Vec3::new(2.2, 2.4, 2.2),
        ),
        AnimalKind::Rabbit => (
            Vec3::new(4.8, 4.2, 6.8),
            Vec3::new(4.2, 3.8, 4.4),
            Vec3::new(1.8, 2.6, 2.2),
            1.6,
            2.0,
            -2.2,
            Vec3::new(0.0, 6.2, 4.2),
            Vec3::new(2.0, 2.0, 2.0),
        ),
        AnimalKind::Deer => (
            Vec3::new(8.2, 8.2, 16.0),
            Vec3::new(5.6, 5.4, 6.8),
            Vec3::new(2.4, 12.0, 2.4),
            2.8,
            5.8,
            -5.8,
            Vec3::new(0.0, 22.0, 9.4),
            Vec3::new(2.0, 3.2, 2.0),
        ),
        AnimalKind::Wolf => (
            Vec3::new(6.8, 6.4, 13.0),
            Vec3::new(6.2, 5.8, 5.8),
            Vec3::new(2.4, 7.0, 2.4),
            2.2,
            4.4,
            -4.4,
            Vec3::new(0.0, 11.4, 8.2),
            Vec3::new(2.2, 2.2, 6.8),
        ),
        AnimalKind::Bear => (
            Vec3::new(13.6, 11.8, 20.0),
            Vec3::new(9.2, 8.4, 8.0),
            Vec3::new(4.4, 8.8, 4.4),
            4.4,
            6.8,
            -6.8,
            Vec3::new(0.0, 16.4, 12.2),
            Vec3::new(2.6, 2.4, 2.4),
        ),
        AnimalKind::Fox => (
            Vec3::new(5.6, 5.2, 11.2),
            Vec3::new(5.8, 4.8, 5.4),
            Vec3::new(2.0, 5.4, 2.0),
            1.8,
            3.8,
            -3.8,
            Vec3::new(0.0, 8.6, 7.2),
            Vec3::new(2.8, 2.6, 7.8),
        ),
        AnimalKind::Boar => (
            Vec3::new(10.2, 8.8, 15.2),
            Vec3::new(7.8, 7.4, 7.4),
            Vec3::new(3.4, 5.8, 3.4),
            3.2,
            5.2,
            -5.2,
            Vec3::new(0.0, 11.2, 9.4),
            Vec3::new(1.6, 2.2, 2.0),
        ),
        AnimalKind::Goat => (
            Vec3::new(8.0, 8.2, 13.8),
            Vec3::new(5.8, 5.8, 6.6),
            Vec3::new(2.6, 8.8, 2.6),
            2.6,
            4.8,
            -4.8,
            Vec3::new(0.0, 15.6, 8.4),
            Vec3::new(1.8, 2.4, 2.0),
        ),
        AnimalKind::Chicken
        | AnimalKind::Cod
        | AnimalKind::Salmon
        | AnimalKind::TropicalFish
        | AnimalKind::Pufferfish
        | AnimalKind::Songbird
        | AnimalKind::Owl => unreachable!(),
    };

    let leg_h = leg_sz.y * PX;
    let body_y = leg_h + body_sz.y * 0.45 * PX;
    let head_y = head_pos.y * PX;

    let cached = mat_cache.animal_meshes.entry(animal).or_insert_with(|| {
        let mut body_b = UvBoxBuilder::default();
        body_b.add_box(body_sz * PX, Vec3::ZERO, body_uv, body_uv, atlas);
        if animal == AnimalKind::Deer {
            // Graceful deer neck
            body_b.add_box(
                Vec3::new(4.2, 6.8, 4.2) * PX,
                Vec3::new(0.0, 5.0, 6.8) * PX,
                fur_uv,
                fur_uv,
                atlas,
            );
        }
        let body_mesh = meshes.add(body_b.build());

        let mut head_b = UvBoxBuilder::default();
        head_b.add_box(head_sz * PX, Vec3::ZERO, face_uv, fur_uv, atlas);
        match animal {
        AnimalKind::Cow => {
            // Horns + broad snout
            head_b.add_box(
                Vec3::new(5.0, 3.0, 2.0) * PX,
                Vec3::new(0.0, -1.6, 3.6) * PX,
                muzzle_uv,
                muzzle_uv,
                atlas,
            );
            for sign in [-1.0, 1.0] {
                head_b.add_box(
                    Vec3::new(1.4, 2.8, 1.4) * PX,
                    Vec3::new(sign * 4.2, 3.4, 0.2) * PX,
                    accent_uv,
                    accent_uv,
                    atlas,
                );
            }
        }
        AnimalKind::Pig => {
            head_b.add_box(
                Vec3::new(4.0, 2.8, 1.8) * PX,
                Vec3::new(0.0, -1.0, 3.8) * PX,
                muzzle_uv,
                muzzle_uv,
                atlas,
            );
        }
        AnimalKind::Rabbit => {
            // Tall upright rabbit ears
            for sign in [-1.0, 1.0] {
                head_b.add_box(
                    Vec3::new(1.2, 4.2, 1.2) * PX,
                    Vec3::new(sign * 1.4, 3.6, -0.4) * PX,
                    fur_uv,
                    fur_uv,
                    atlas,
                );
            }
        }
        AnimalKind::Deer => {
            head_b.add_box(
                Vec3::new(3.2, 2.4, 2.6) * PX,
                Vec3::new(0.0, -0.8, 4.2) * PX,
                muzzle_uv,
                muzzle_uv,
                atlas,
            );
            // Branching blocky antlers
            for sign in [-1.0, 1.0] {
                head_b.add_box(
                    Vec3::new(1.0, 4.8, 1.0) * PX,
                    Vec3::new(sign * 2.4, 4.4, -0.4) * PX,
                    accent_uv,
                    accent_uv,
                    atlas,
                );
                head_b.add_box(
                    Vec3::new(3.0, 1.0, 1.0) * PX,
                    Vec3::new(sign * 3.8, 5.8, -0.4) * PX,
                    accent_uv,
                    accent_uv,
                    atlas,
                );
                head_b.add_box(
                    Vec3::new(1.0, 2.6, 1.0) * PX,
                    Vec3::new(sign * 4.8, 7.0, -0.4) * PX,
                    accent_uv,
                    accent_uv,
                    atlas,
                );
            }
        }
        AnimalKind::Wolf => {
            head_b.add_box(
                Vec3::new(3.4, 2.8, 3.2) * PX,
                Vec3::new(0.0, -1.0, 4.0) * PX,
                muzzle_uv,
                muzzle_uv,
                atlas,
            );
            for sign in [-1.0, 1.0] {
                head_b.add_box(
                    Vec3::new(1.6, 2.2, 1.2) * PX,
                    Vec3::new(sign * 2.2, 3.6, -0.6) * PX,
                    fur_uv,
                    fur_uv,
                    atlas,
                );
            }
        }
        AnimalKind::Bear => {
            // Broad muzzle + rounded bear ears
            head_b.add_box(
                Vec3::new(4.8, 3.6, 3.0) * PX,
                Vec3::new(0.0, -1.2, 4.8) * PX,
                muzzle_uv,
                muzzle_uv,
                atlas,
            );
            for sign in [-1.0, 1.0] {
                head_b.add_box(
                    Vec3::new(2.2, 2.0, 1.4) * PX,
                    Vec3::new(sign * 3.6, 4.2, -0.8) * PX,
                    fur_uv,
                    fur_uv,
                    atlas,
                );
            }
        }
        AnimalKind::Fox => {
            // Pointed muzzle + tall fox ears
            head_b.add_box(
                Vec3::new(2.8, 2.2, 3.4) * PX,
                Vec3::new(0.0, -1.0, 3.8) * PX,
                muzzle_uv,
                muzzle_uv,
                atlas,
            );
            for sign in [-1.0, 1.0] {
                head_b.add_box(
                    Vec3::new(1.6, 2.8, 1.2) * PX,
                    Vec3::new(sign * 2.2, 3.4, -0.4) * PX,
                    fur_uv,
                    fur_uv,
                    atlas,
                );
            }
        }
        AnimalKind::Boar => {
            // Broad boar snout + curved ivory tusks
            head_b.add_box(
                Vec3::new(4.4, 3.0, 2.4) * PX,
                Vec3::new(0.0, -1.2, 4.4) * PX,
                muzzle_uv,
                muzzle_uv,
                atlas,
            );
            for sign in [-1.0, 1.0] {
                head_b.add_box(
                    Vec3::new(1.1, 2.6, 1.1) * PX,
                    Vec3::new(sign * 2.4, -0.2, 5.2) * PX,
                    accent_uv,
                    accent_uv,
                    atlas,
                );
            }
        }
        AnimalKind::Goat => {
            // Swept-back goat horns + chin beard
            head_b.add_box(
                Vec3::new(2.0, 2.4, 1.6) * PX,
                Vec3::new(0.0, -3.6, 2.4) * PX,
                fur_uv,
                fur_uv,
                atlas,
            );
            for sign in [-1.0, 1.0] {
                head_b.add_box(
                    Vec3::new(1.1, 3.8, 1.2) * PX,
                    Vec3::new(sign * 1.8, 4.4, -0.8) * PX,
                    accent_uv,
                    accent_uv,
                    atlas,
                );
            }
        }
        _ => {}
        }
        let head_mesh = meshes.add(head_b.build());

        let leg_mesh = meshes.add(single_box_mesh(
            leg_sz * PX,
            Vec3::new(0.0, -leg_sz.y * 0.5 * PX, 0.0),
            leg_uv,
            leg_uv,
            atlas,
        ));

        let tail_uv = if animal == AnimalKind::Rabbit {
            accent_uv
        } else {
            fur_uv
        };
        let tail_mesh = meshes.add(single_box_mesh(
            tail_sz * PX,
            Vec3::new(0.0, -tail_sz.y * 0.35 * PX, -tail_sz.z * 0.4 * PX),
            tail_uv,
            tail_uv,
            atlas,
        ));
        vec![body_mesh, head_mesh, leg_mesh, tail_mesh]
    });
    let body_mesh = cached[0].clone();
    let head_mesh = cached[1].clone();
    let leg_mesh = cached[2].clone();
    let tail_mesh = cached[3].clone();

    let body = commands
        .spawn((
            Mesh3d(body_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, body_y, 0.0),
            ChildOf(root),
        ))
        .id();

    let head = commands
        .spawn((
            Mesh3d(head_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(head_pos.x * PX, head_y, head_pos.z * PX),
            ChildOf(root),
        ))
        .id();

    let fl = commands
        .spawn((
            Mesh3d(leg_mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(-leg_x * PX, leg_h, leg_z_f * PX),
            ChildOf(root),
        ))
        .id();
    let fr = commands
        .spawn((
            Mesh3d(leg_mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(leg_x * PX, leg_h, leg_z_f * PX),
            ChildOf(root),
        ))
        .id();
    let bl = commands
        .spawn((
            Mesh3d(leg_mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(-leg_x * PX, leg_h, leg_z_b * PX),
            ChildOf(root),
        ))
        .id();
    let br = commands
        .spawn((
            Mesh3d(leg_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(leg_x * PX, leg_h, leg_z_b * PX),
            ChildOf(root),
        ))
        .id();
    let tail = commands
        .spawn((
            Mesh3d(tail_mesh),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, body_y + body_sz.y * 0.2 * PX, -body_sz.z * 0.5 * PX),
            ChildOf(root),
        ))
        .id();

    MobRigRefs {
        head,
        body,
        limbs: vec![
            (fl, LimbRole::FrontLeftLeg),
            (fr, LimbRole::FrontRightLeg),
            (bl, LimbRole::BackLeftLeg),
            (br, LimbRole::BackRightLeg),
            (tail, LimbRole::Tail),
        ],
        base_head_y: head_y,
        base_body_y: body_y,
        base_material: mat,
        hit_material: Handle::default(),
        was_flashing: false,
        hp_bar_root: Entity::PLACEHOLDER,
        hp_bar_fill: Entity::PLACEHOLDER,
    }
}

/// Animates blocky limbs, head grazing/looking, attack windup swings, red hit-flash, and overhead health bars.
pub fn animate_mob_rigs(
    time: Res<Time>,
    world_session: Option<Res<crate::world::WorldSession>>,
    camera_q: Query<&GlobalTransform, With<crate::player::PlayerCamera>>,
    mut mob_q: Query<(&Transform, &mut Mob, &MobPhysics, &MobAi, &mut MobRigRefs)>,
    mut part_tf_q: Query<&mut Transform, Without<Mob>>,
    mut part_mat_q: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut vis_q: Query<&mut Visibility>,
) {
    let dt = time.delta_secs();
    if !world_session.as_ref().is_some_and(|s| s.is_active) || dt <= 0.0 {
        return;
    }
    let t = time.elapsed_secs();
    let cam_pos = camera_q.iter().next().map(|c| c.translation());

    for (mob_tf, mut mob, phys, ai, mut rig) in &mut mob_q {
        if mob.hurt_flash_timer > 0.0 {
            mob.hurt_flash_timer = (mob.hurt_flash_timer - dt).max(0.0);
        }

        // Crisp red hit-flash material swap on damage
        let is_flashing = mob.hurt_flash_timer > 0.0;
        if is_flashing != rig.was_flashing {
            rig.was_flashing = is_flashing;
            let target_mat = if is_flashing {
                rig.hit_material.clone()
            } else {
                rig.base_material.clone()
            };
            for part_entity in [rig.body, rig.head]
                .into_iter()
                .chain(rig.limbs.iter().map(|(e, _)| *e))
            {
                if let Ok(mut mm) = part_mat_q.get_mut(part_entity) {
                    mm.0 = target_mat.clone();
                }
            }
        }

        // Subtle overhead health bar: only visible once the mob has taken damage
        let show_hp = mob.health < mob.max_health - 0.05 && mob.health > 0.0;
        if let Ok(mut bar_vis) = vis_q.get_mut(rig.hp_bar_root) {
            let next = if show_hp {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            if *bar_vis != next {
                *bar_vis = next;
            }
        }
        if show_hp {
            let ratio = (mob.health / mob.max_health.max(1.0)).clamp(0.0, 1.0);
            if let Some(cpos) = cam_pos
                && let Ok(mut bar_tf) = part_tf_q.get_mut(rig.hp_bar_root)
            {
                let to_cam = Vec2::new(
                    cpos.x - mob_tf.translation.x,
                    cpos.z - mob_tf.translation.z,
                );
                let world_yaw = to_cam.x.atan2(to_cam.y);
                bar_tf.rotation = Quat::from_rotation_y(world_yaw - phys.facing_yaw);
            }
            if let Ok(mut fill_tf) = part_tf_q.get_mut(rig.hp_bar_fill) {
                fill_tf.scale.x = ratio.max(0.02);
                fill_tf.translation.x = -0.29 * (1.0 - ratio);
            }
        }

        let hurt_wobble = if mob.hurt_flash_timer > 0.0 {
            (mob.hurt_flash_timer * 28.0).sin() * 0.14
        } else {
            0.0
        };

        let speed_ratio = (phys.horizontal_speed / 3.6).clamp(0.0, 1.4);
        let swing = phys.walk_cycle.sin() * 0.65 * speed_ratio;
        let idle_breath = (t * 2.2 + mob.home_pos.x).sin() * 0.015;

        // Body subtle bob & hurt recoil
        if let Ok(mut btf) = part_tf_q.get_mut(rig.body) {
            btf.translation.y = rig.base_body_y + idle_breath + swing.abs() * 0.03;
            btf.rotation = Quat::from_rotation_x(hurt_wobble);
        }

        // Head pitch (graze down when grazing, slight bob otherwise)
        if let Ok(mut htf) = part_tf_q.get_mut(rig.head) {
            let graze_pitch = if ai.is_grazing() { 0.55 } else { 0.0 };
            htf.translation.y = rig.base_head_y + idle_breath - graze_pitch * 0.14;
            htf.rotation = Quat::from_rotation_x(graze_pitch + hurt_wobble * 0.5);
        }

        // Attack swing angle for hostile humanoids
        let attack_arm_pitch = ai.attack_arm_pitch();

        for &(limb_entity, role) in &rig.limbs {
            let Ok(mut ltf) = part_tf_q.get_mut(limb_entity) else {
                continue;
            };
            match role {
                LimbRole::LeftArm => {
                    let pitch = if attack_arm_pitch.abs() > 0.01 {
                        attack_arm_pitch * 0.85
                    } else {
                        -swing
                    };
                    ltf.rotation = Quat::from_rotation_x(pitch);
                }
                LimbRole::RightArm => {
                    let pitch = if attack_arm_pitch.abs() > 0.01 {
                        attack_arm_pitch
                    } else {
                        swing
                    };
                    ltf.rotation = Quat::from_rotation_x(pitch);
                }
                LimbRole::LeftLeg | LimbRole::FrontLeftLeg | LimbRole::BackRightLeg => {
                    ltf.rotation = Quat::from_rotation_x(swing);
                }
                LimbRole::RightLeg | LimbRole::FrontRightLeg | LimbRole::BackLeftLeg => {
                    ltf.rotation = Quat::from_rotation_x(-swing);
                }
                LimbRole::Tail => {
                    ltf.rotation = Quat::from_rotation_y((t * 3.5).sin() * 0.25 + swing * 0.3);
                }
                LimbRole::LeftWing => {
                    let flap = if mob.kind.is_aerial() {
                        (t * 14.0 + mob.home_pos.x).sin() * 0.72
                    } else if !phys.grounded {
                        (t * 18.0).sin().abs() * 0.9
                    } else {
                        speed_ratio * 0.12
                    };
                    ltf.rotation = Quat::from_rotation_z(-flap);
                }
                LimbRole::RightWing => {
                    let flap = if mob.kind.is_aerial() {
                        (t * 14.0 + mob.home_pos.x).sin() * 0.72
                    } else if !phys.grounded {
                        (t * 18.0).sin().abs() * 0.9
                    } else {
                        speed_ratio * 0.12
                    };
                    ltf.rotation = Quat::from_rotation_z(flap);
                }
            }
        }
    }
}
