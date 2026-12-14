use bevy::prelude::*;
#[cfg(feature = "dev-tools")]
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

#[cfg(feature = "dev-tools")]
use crate::{
    core::Localization,
    player::{InspectorInteraction, PlayerCamera},
};
use crate::{
    generation::TerrainGenerator,
    menu::MenuState,
    player::Player,
    world::{VOXEL_SIZE, Voxel, VoxelWorld, WorldSession},
};

#[cfg(feature = "dev-tools")]
use super::{
    skin::export_all_entity_uv_pngs,
    species::{AnimalKind, EnemySubrace},
};
use super::{
    ai::MobDebugSettings,
    physics::Mob,
    rig::spawn_mob_entity,
    skin::MobMaterialCache,
    species::{MobKind, pick_biome_animal, pick_biome_enemy, pick_biome_fish},
};

const MAX_ACTIVE_ANIMALS: usize = 16;
const MAX_ACTIVE_ENEMIES: usize = 10;
const SPAWN_MIN_DIST: f32 = 22.0;
const SPAWN_MAX_DIST: f32 = 52.0;
const DESPAWN_DIST: f32 = 82.0;

#[derive(Resource)]
pub struct MobSpawnerState {
    pub timer: f32,
    pub rng: u32,
}

impl Default for MobSpawnerState {
    fn default() -> Self {
        Self {
            timer: 3.0,
            rng: 0x5EED_9001,
        }
    }
}

impl MobSpawnerState {
    fn next_u32(&mut self) -> u32 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.rng
    }

    fn next_f32(&mut self) -> f32 {
        ((self.next_u32() >> 8) as f32) / ((1u32 << 24) as f32)
    }
}

/// Scans vertically near `ref_y` for a submerged water block suitable for fish spawning.
fn find_water_spawn_y(world: &VoxelWorld, bx: i32, bz: i32, ref_y: i32) -> Option<f32> {
    let y_hi = ref_y + 12;
    let y_lo = ref_y - 16;
    for y in (y_lo..=y_hi).rev() {
        let cur = world.get_voxel(IVec3::new(bx, y, bz));
        let below = world.get_voxel(IVec3::new(bx, y - 1, bz));
        if cur.is_some_and(|v| v.is_water()) && below.is_some_and(|v| v.is_water()) {
            return Some((y - 1) as f32 * VOXEL_SIZE + 0.35);
        }
    }
    None
}

/// Scans vertically near `ref_y` for a dry solid surface block with 3 air voxels above.
/// When `allow_canopy` is false (all ground animals & enemies), tree canopies, logs, bamboo,
/// cacti, and giant mushroom caps are skipped so mobs spawn on the terrain surface.
fn find_surface_spawn_y(
    world: &VoxelWorld,
    bx: i32,
    bz: i32,
    ref_y: i32,
    allow_canopy: bool,
) -> Option<f32> {
    let y_hi = ref_y + 22;
    let y_lo = ref_y - 24;
    for y in (y_lo..=y_hi).rev() {
        let Some(floor) = world.get_voxel(IVec3::new(bx, y, bz)) else {
            continue;
        };
        if !floor.is_collidable() || floor.is_fluid() {
            continue;
        }
        if !allow_canopy
            && (floor.is_leaves()
                || floor.is_wood_block()
                || matches!(
                    floor,
                    Voxel::VegeCactus
                        | Voxel::BambooStalk
                        | Voxel::BambooLeaves
                        | Voxel::FungiStem
                        | Voxel::FungiAmanitaCap
                        | Voxel::FungiPorciniCap
                        | Voxel::FungiInside
                ))
        {
            continue;
        }
        let a1 = world.get_voxel(IVec3::new(bx, y + 1, bz));
        let a2 = world.get_voxel(IVec3::new(bx, y + 2, bz));
        let a3 = world.get_voxel(IVec3::new(bx, y + 3, bz));
        if a1.is_some_and(|v| !v.is_collidable() && !v.is_fluid())
            && a2.is_some_and(|v| !v.is_collidable() && !v.is_fluid())
            && a3.is_some_and(|v| !v.is_collidable() && !v.is_fluid())
        {
            return Some((y + 1) as f32 * VOXEL_SIZE + 0.02);
        }
    }
    None
}

/// Natural biome-based mob spawner and distance/session despawner.
#[allow(clippy::too_many_arguments)]
pub fn update_natural_mob_spawner(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<VoxelWorld>,
    world_session: Option<Res<WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    generator: Option<Res<TerrainGenerator>>,
    debug: Res<MobDebugSettings>,
    mut spawner: ResMut<MobSpawnerState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    mut mat_cache: ResMut<MobMaterialCache>,
    player_q: Query<&Transform, With<Player>>,
    mob_q: Query<(Entity, &Transform, &Mob), Without<Player>>,
) {
    // Despawn all mobs cleanly when returning to Main Menu
    if !world_session.as_ref().is_some_and(|s| s.is_active) {
        for (entity, _, _) in &mob_q {
            commands.entity(entity).despawn();
        }
        return;
    }

    if menu_state
        .as_ref()
        .is_some_and(|s| *s.get() != MenuState::None)
    {
        return;
    }

    let Some(player_tf) = player_q.iter().next() else {
        return;
    };
    let p_pos = player_tf.translation;

    // Count active mobs & despawn far-away mobs
    let mut animal_count = 0usize;
    let mut enemy_count = 0usize;
    for (entity, tf, mob) in &mob_q {
        if tf.translation.distance(p_pos) > DESPAWN_DIST {
            commands.entity(entity).despawn();
            continue;
        }
        if mob.kind.is_enemy() {
            enemy_count += 1;
        } else {
            animal_count += 1;
        }
    }

    if !debug.natural_spawning_enabled {
        return;
    }

    spawner.timer -= time.delta_secs();
    if spawner.timer > 0.0 {
        return;
    }
    spawner.timer = 2.8;

    let Some(terrain_gen) = generator else {
        return;
    };

    let want_enemy = enemy_count < MAX_ACTIVE_ENEMIES
        && (animal_count >= MAX_ACTIVE_ANIMALS || (spawner.next_u32() % 3 == 0));
    let want_animal = !want_enemy && animal_count < MAX_ACTIVE_ANIMALS;
    if !want_enemy && !want_animal {
        return;
    }

    // Try up to 4 candidate spots in the ring around the player
    for _ in 0..4 {
        let angle = spawner.next_f32() * std::f32::consts::TAU;
        let dist = SPAWN_MIN_DIST + spawner.next_f32() * (SPAWN_MAX_DIST - SPAWN_MIN_DIST);
        let wx = p_pos.x + angle.sin() * dist;
        let wz = p_pos.z + angle.cos() * dist;
        let bx = (wx / VOXEL_SIZE).floor() as i32;
        let bz = (wz / VOXEL_SIZE).floor() as i32;
        let ref_y = (p_pos.y / VOXEL_SIZE).floor() as i32;

        let biome = terrain_gen.sample_column(bx, bz).biome;
        let roll = spawner.next_u32();

        let (spawn_y, kind) = if want_enemy {
            if let (Some(y), Some(enemy)) = (
                find_surface_spawn_y(&world, bx, bz, ref_y, false),
                pick_biome_enemy(biome, roll),
            ) {
                (y, MobKind::Enemy(enemy))
            } else {
                continue;
            }
        } else if let Some(wy) = find_water_spawn_y(&world, bx, bz, ref_y) {
            (wy, MobKind::Animal(pick_biome_fish(biome, roll)))
        } else if let Some(animal) = pick_biome_animal(biome, roll) {
            if let Some(y) = find_surface_spawn_y(&world, bx, bz, ref_y, animal.is_aerial()) {
                (y, MobKind::Animal(animal))
            } else {
                continue;
            }
        } else {
            continue;
        };

        let variant = (spawner.next_u32() % 3) as u8;
        let yaw = spawner.next_f32() * std::f32::consts::TAU;
        spawn_mob_entity(
            &mut commands,
            &mut meshes,
            &mut images,
            &mut materials,
            &asset_server,
            &mut mat_cache,
            kind,
            variant,
            Vec3::new(bx as f32 + 0.5, spawn_y, bz as f32 + 0.5),
            yaw,
        );
        break;
    }
}

/// F1 Developer Inspector window for fast testing of all 7 animals and all 9 enemy subraces.
#[allow(clippy::too_many_arguments)]
#[cfg(feature = "dev-tools")]
#[allow(clippy::too_many_arguments)]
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
            ui.checkbox(&mut debug.natural_spawning_enabled, "Natural Biome Spawning");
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
            });

            ui.add_space(4.0);

            let spawn_base = camera_q
                .iter()
                .next()
                .map(|c| {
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
                            Vec3::new(pos_xz.x, y, pos_xz.z),
                            yaw,
                        );
                    }
                }

                if ui.button("Spawn All 11 Land Animals").clicked()
                    && let Some((base, fwd, right, yaw)) = spawn_base
                {
                    let variant = debug.selected_skin_variant.unwrap_or(0);
                    let land: Vec<AnimalKind> = AnimalKind::ALL
                        .iter()
                        .copied()
                        .filter(|a| !a.is_aquatic() && !a.is_aerial())
                        .collect();
                    for (i, animal) in land.iter().copied().enumerate() {
                        let offset = (i as f32 - 5.0) * 2.1;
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
                            Vec3::new(pos_xz.x, y, pos_xz.z),
                            yaw,
                        );
                    }
                }
            });

            ui.horizontal(|ui| {
                if ui.button("Spawn All 4 Fish").clicked()
                    && let Some((base, fwd, right, yaw)) = spawn_base
                {
                    let variant = debug.selected_skin_variant.unwrap_or(0);
                    let fish: Vec<AnimalKind> = AnimalKind::ALL
                        .iter()
                        .copied()
                        .filter(|a| a.is_aquatic())
                        .collect();
                    for (i, animal) in fish.iter().copied().enumerate() {
                        let offset = (i as f32 - 1.5) * 1.4;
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
                            Vec3::new(pos_xz.x, base.y + 0.4, pos_xz.z),
                            yaw,
                        );
                    }
                }

                if ui.button("Spawn Both Birds").clicked()
                    && let Some((base, fwd, right, yaw)) = spawn_base
                {
                    let variant = debug.selected_skin_variant.unwrap_or(0);
                    for (i, animal) in [AnimalKind::Songbird, AnimalKind::Owl]
                        .into_iter()
                        .enumerate()
                    {
                        let offset = (i as f32 - 0.5) * 2.2;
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
                            Vec3::new(pos_xz.x, base.y + 3.5, pos_xz.z),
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
