use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

use crate::{
    core::Localization,
    player::{InspectorInteraction, Player, PlayerCamera},
    world::{VOXEL_SIZE, VoxelWorld},
};

use super::{
    ai::MobDebugSettings,
    physics::Mob,
    rig::spawn_mob_entity,
    skin::{MobMaterialCache, export_all_entity_uv_pngs},
    spawner::{MobSpawnerState, find_surface_spawn_y},
    species::{AnimalKind, EnemySubrace, MobKind},
};

/// F1 Developer Inspector window for fast testing of all 7 animals and all 9 enemy subraces.
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "dev-tools")]
pub fn entities_inspector_ui(
    mut commands: Commands,
    mut contexts: EguiContexts,
    world: Res<VoxelWorld>,
    loc: Option<Res<Localization>>,
    mut debug: ResMut<MobDebugSettings>,
    mut spawner: ResMut<MobSpawnerState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    mut mat_cache: ResMut<MobMaterialCache>,
    camera_q: Query<&GlobalTransform, With<PlayerCamera>>,
    player_q: Query<&Transform, With<Player>>,
    mob_q: Query<(Entity, &Mob)>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    let mut animal_cnt = 0usize;
    let mut enemy_cnt = 0usize;
    for (_, mob) in &mob_q {
        if mob.kind.is_enemy() {
            enemy_cnt += 1;
        } else {
            animal_cnt += 1;
        }
    }

    egui::Window::new("Entities & Mobs Inspector")
        .id(egui::Id::new("entities_mobs_inspector_window"))
        .default_pos(egui::pos2(30.0, 30.0))
        .default_width(340.0)
        .resizable(true)
        .collapsible(true)
        .show(ctx, |ui| {
            ui.label(format!(
                "Active Mobs: {} total ({} Animals, {} Enemies)",
                animal_cnt + enemy_cnt,
                animal_cnt,
                enemy_cnt
            ));
            ui.separator();

            ui.checkbox(&mut debug.freeze_ai, "Freeze AI (inspect models/skins)");
            ui.checkbox(&mut debug.peaceful_no_aggro, "Peaceful (No Enemy Aggro)");
            ui.checkbox(
                &mut debug.natural_spawning_enabled,
                "Natural Biome Spawning",
            );
            ui.separator();

            let selected_kind = MobKind::ALL[debug.selected_kind_idx % MobKind::ALL.len()];
            egui::ComboBox::from_label("Species")
                .selected_text(selected_kind.display_name(loc.as_deref()))
                .show_ui(ui, |ui| {
                    for (idx, kind) in MobKind::ALL.iter().enumerate() {
                        let tag = if kind.is_enemy() {
                            "[Enemy]"
                        } else if kind.is_npc() {
                            "[NPC]"
                        } else if kind.is_aerial() {
                            "[Bird]"
                        } else if kind.is_aquatic() {
                            "[Fish]"
                        } else {
                            "[Animal]"
                        };
                        let label = format!("{tag} {}", kind.display_name(loc.as_deref()));
                        ui.selectable_value(&mut debug.selected_kind_idx, idx, label);
                    }
                });

            ui.horizontal(|ui| {
                ui.label("Skin Tone:");
                ui.selectable_value(&mut debug.selected_skin_variant, None, "Random");
                ui.selectable_value(&mut debug.selected_skin_variant, Some(0), "1");
                ui.selectable_value(&mut debug.selected_skin_variant, Some(1), "2");
                ui.selectable_value(&mut debug.selected_skin_variant, Some(2), "3");
                ui.checkbox(&mut debug.spawn_baby, "Baby");
            });

            ui.add_space(4.0);

            let spawn_base = camera_q.iter().next().map(|c| {
                let fwd = c.forward().as_vec3();
                let flat_fwd = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero();
                let right = Vec3::new(-flat_fwd.z, 0.0, flat_fwd.x);
                let base = player_q
                    .iter()
                    .next()
                    .map_or(c.translation(), |p| p.translation);
                let yaw = (-flat_fwd.x).atan2(-flat_fwd.z);
                (base, flat_fwd, right, yaw)
            });

            if ui.button("Spawn Selected (+4m in front)").clicked()
                && let Some((base, fwd, _, yaw)) = spawn_base
            {
                let pos_xz = base + fwd * 4.2;
                let bx = (pos_xz.x / VOXEL_SIZE).floor() as i32;
                let bz = (pos_xz.z / VOXEL_SIZE).floor() as i32;
                let y = if selected_kind.is_aerial() {
                    base.y + 3.2
                } else {
                    find_surface_spawn_y(
                        &world,
                        bx,
                        bz,
                        (base.y / VOXEL_SIZE).floor() as i32,
                        false,
                    )
                    .unwrap_or(base.y + 0.2)
                };
                let variant = debug
                    .selected_skin_variant
                    .unwrap_or_else(|| (spawner.next_u32() % 3) as u8);
                spawn_mob_entity(
                    &mut commands,
                    &mut meshes,
                    &mut images,
                    &mut materials,
                    &asset_server,
                    &mut mat_cache,
                    selected_kind,
                    variant,
                    debug.spawn_baby,
                    Vec3::new(pos_xz.x, y, pos_xz.z),
                    yaw,
                );
            }

            ui.horizontal(|ui| {
                if ui.button("Spawn All 9 Enemies Row").clicked()
                    && let Some((base, fwd, right, yaw)) = spawn_base
                {
                    let variant = debug.selected_skin_variant.unwrap_or(0);
                    for (i, &subrace) in EnemySubrace::ALL.iter().enumerate() {
                        let offset = (i as f32 - 4.0) * 2.4;
                        let pos_xz = base + fwd * 6.0 + right * offset;
                        let bx = (pos_xz.x / VOXEL_SIZE).floor() as i32;
                        let bz = (pos_xz.z / VOXEL_SIZE).floor() as i32;
                        let y = find_surface_spawn_y(
                            &world,
                            bx,
                            bz,
                            (base.y / VOXEL_SIZE).floor() as i32,
                            false,
                        )
                        .unwrap_or(base.y + 0.2);
                        spawn_mob_entity(
                            &mut commands,
                            &mut meshes,
                            &mut images,
                            &mut materials,
                            &asset_server,
                            &mut mat_cache,
                            MobKind::Enemy(subrace),
                            variant,
                            false,
                            Vec3::new(pos_xz.x, y, pos_xz.z),
                            yaw,
                        );
                    }
                }

                if ui.button("Spawn All 10 Mammals").clicked()
                    && let Some((base, fwd, right, yaw)) = spawn_base
                {
                    let variant = debug.selected_skin_variant.unwrap_or(0);
                    let land: Vec<AnimalKind> = AnimalKind::ALL
                        .iter()
                        .copied()
                        .filter(|a| a.category_prefix() == "mammal")
                        .collect();
                    for (i, animal) in land.iter().copied().enumerate() {
                        let offset = (i as f32 - (land.len() as f32 - 1.0) * 0.5) * 2.1;
                        let pos_xz = base + fwd * 5.8 + right * offset;
                        let bx = (pos_xz.x / VOXEL_SIZE).floor() as i32;
                        let bz = (pos_xz.z / VOXEL_SIZE).floor() as i32;
                        let y = find_surface_spawn_y(
                            &world,
                            bx,
                            bz,
                            (base.y / VOXEL_SIZE).floor() as i32,
                            false,
                        )
                        .unwrap_or(base.y + 0.2);
                        spawn_mob_entity(
                            &mut commands,
                            &mut meshes,
                            &mut images,
                            &mut materials,
                            &asset_server,
                            &mut mat_cache,
                            MobKind::Animal(animal),
                            variant,
                            debug.spawn_baby,
                            Vec3::new(pos_xz.x, y, pos_xz.z),
                            yaw,
                        );
                    }
                }
            });

            ui.horizontal(|ui| {
                if ui.button("Spawn All 21 Aquatic").clicked()
                    && let Some((base, fwd, right, yaw)) = spawn_base
                {
                    let variant = debug.selected_skin_variant.unwrap_or(0);
                    let fish: Vec<AnimalKind> = AnimalKind::ALL
                        .iter()
                        .copied()
                        .filter(|a| a.is_aquatic())
                        .collect();
                    for (i, animal) in fish.iter().copied().enumerate() {
                        let offset = (i as f32 - (fish.len() as f32 - 1.0) * 0.5) * 1.6;
                        let pos_xz = base + fwd * 5.5 + right * offset;
                        spawn_mob_entity(
                            &mut commands,
                            &mut meshes,
                            &mut images,
                            &mut materials,
                            &asset_server,
                            &mut mat_cache,
                            MobKind::Animal(animal),
                            variant,
                            debug.spawn_baby,
                            Vec3::new(pos_xz.x, base.y + 0.6, pos_xz.z),
                            yaw,
                        );
                    }
                }

                if ui.button("Spawn All 12 Birds").clicked()
                    && let Some((base, fwd, right, yaw)) = spawn_base
                {
                    let variant = debug.selected_skin_variant.unwrap_or(0);
                    let birds: Vec<AnimalKind> = AnimalKind::ALL
                        .iter()
                        .copied()
                        .filter(|a| a.category_prefix() == "bird")
                        .collect();
                    for (i, animal) in birds.iter().copied().enumerate() {
                        let offset = (i as f32 - (birds.len() as f32 - 1.0) * 0.5) * 1.5;
                        let pos_xz = base + fwd * 4.5 + right * offset;
                        spawn_mob_entity(
                            &mut commands,
                            &mut meshes,
                            &mut images,
                            &mut materials,
                            &asset_server,
                            &mut mat_cache,
                            MobKind::Animal(animal),
                            variant,
                            debug.spawn_baby,
                            Vec3::new(pos_xz.x, base.y + 2.8, pos_xz.z),
                            yaw,
                        );
                    }
                }
            });

            ui.horizontal(|ui| {
                if ui.button("Spawn All 9 NPCs Row").clicked()
                    && let Some((base, fwd, right, yaw)) = spawn_base
                {
                    for (i, &subrace) in crate::player::CharacterSubrace::ALL.iter().enumerate() {
                        let offset = (i as f32 - 4.0) * 2.1;
                        let pos_xz = base + fwd * 5.5 + right * offset;
                        let bx = (pos_xz.x / VOXEL_SIZE).floor() as i32;
                        let bz = (pos_xz.z / VOXEL_SIZE).floor() as i32;
                        let y = find_surface_spawn_y(
                            &world,
                            bx,
                            bz,
                            (base.y / VOXEL_SIZE).floor() as i32,
                            false,
                        )
                        .unwrap_or(base.y + 0.2);
                        let variant = debug
                            .selected_skin_variant
                            .unwrap_or_else(|| (spawner.next_u32() % 3) as u8);
                        spawn_mob_entity(
                            &mut commands,
                            &mut meshes,
                            &mut images,
                            &mut materials,
                            &asset_server,
                            &mut mat_cache,
                            MobKind::Npc(subrace),
                            variant,
                            false,
                            Vec3::new(pos_xz.x, y, pos_xz.z),
                            yaw,
                        );
                    }
                }

                if ui.button("Export UV PNGs").clicked() {
                    let count = export_all_entity_uv_pngs(false);
                    info!("Exported {count} entity UV PNG(s) to assets/textures/entities/");
                }
            });

            if ui.button("Despawn All Mobs").clicked() {
                for (entity, _) in &mob_q {
                    commands.entity(entity).despawn();
                }
            }
        });
}

#[cfg(feature = "dev-tools")]
pub fn register_entities_inspector(app: &mut App) {
    app.add_systems(
        EguiPrimaryContextPass,
        entities_inspector_ui.run_if(|inspector: Res<InspectorInteraction>| inspector.active),
    );
}
