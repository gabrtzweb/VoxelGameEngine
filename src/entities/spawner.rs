use bevy::prelude::*;

use crate::{
    generation::TerrainGenerator,
    menu::MenuState,
    player::Player,
    world::{VOXEL_SIZE, Voxel, VoxelWorld, WorldSession},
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

/// Event triggered when the player summons a creature using a Creative summoning miniature item.
#[derive(Event, Debug, Clone, Copy)]
pub struct SpawnMobItemEvent {
    pub kind: MobKind,
    pub position: Vec3,
    pub yaw: f32,
    pub is_baby: bool,
    /// `None` picks a random valid skin variant for the summoned creature.
    pub variant: Option<u8>,
}

/// Spawns a creature from a `SpawnMobItemEvent`.
#[allow(clippy::too_many_arguments)]
pub fn handle_spawn_mob_item(
    trigger: On<SpawnMobItemEvent>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    mut mat_cache: ResMut<MobMaterialCache>,
    mut spawner: ResMut<MobSpawnerState>,
) {
    let ev = *trigger.event();
    let variant = ev.variant.unwrap_or_else(|| {
        let count = match ev.kind {
            MobKind::Animal(a) => a.variant_count().max(1),
            MobKind::Enemy(_) | MobKind::Npc(_) => 3,
        };
        (spawner.next_u32() % count as u32) as u8
    });
    spawn_mob_entity(
        &mut commands,
        &mut meshes,
        &mut images,
        &mut materials,
        &asset_server,
        &mut mat_cache,
        ev.kind,
        variant,
        ev.is_baby,
        ev.position,
        ev.yaw,
    );
}

#[derive(Resource)]
pub struct MobSpawnerState {
    pub timer: f32,
    pub rng: u32,
    pub block_lab_spawned: bool,
}

impl Default for MobSpawnerState {
    fn default() -> Self {
        Self {
            timer: 3.0,
            rng: 0x5EED_9001,
            block_lab_spawned: false,
        }
    }
}

impl MobSpawnerState {
    pub(super) fn next_u32(&mut self) -> u32 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.rng
    }

    fn next_f32(&mut self) -> f32 {
        ((self.next_u32() >> 8) as f32) / ((1u32 << 24) as f32)
    }
}

/// Scans vertically near `ref_y` for a submerged water block suitable for fish spawning.
pub(super) fn find_water_spawn_y(world: &VoxelWorld, bx: i32, bz: i32, ref_y: i32) -> Option<f32> {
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
pub(super) fn find_surface_spawn_y(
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
                    Voxel::WildCactus
                        | Voxel::WildBambooStalk
                        | Voxel::MushroomStem
                        | Voxel::MushroomAmanitaCap
                        | Voxel::MushroomPorciniCap
                        | Voxel::MushroomInside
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
        spawner.block_lab_spawned = false;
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

    if generator.as_deref().is_some_and(|g| g.block_lab_mode) {
        if !spawner.block_lab_spawned && world.get_voxel(IVec3::new(-68, 13, 86)).is_some() {
            spawner.block_lab_spawned = true;
            // Lay out all 90 mobs (+ 57 babies side-by-side) inside the grass arena (-72..-10, 72..120).
            let mut land_idx = 0usize;
            let mut giant_idx = 0usize;
            let mut char_idx = 0usize;
            let mut undead_idx = 0usize;
            for &kind in &MobKind::ALL {
                match kind {
                    MobKind::Animal(a) if a.is_giant_aquatic() => {
                        let x = -67.0 + (giant_idx as f32) * 7.6;
                        giant_idx += 1;
                        spawn_mob_entity(
                            &mut commands,
                            &mut meshes,
                            &mut images,
                            &mut materials,
                            &asset_server,
                            &mut mat_cache,
                            kind,
                            0,
                            false,
                            Vec3::new(x, 14.02, 118.0),
                            std::f32::consts::PI,
                        );
                        if a.has_baby() {
                            spawn_mob_entity(
                                &mut commands,
                                &mut meshes,
                                &mut images,
                                &mut materials,
                                &asset_server,
                                &mut mat_cache,
                                kind,
                                0,
                                true,
                                Vec3::new(x, 14.02, 125.5),
                                std::f32::consts::PI,
                            );
                        }
                    }
                    MobKind::Animal(a) => {
                        let col = (land_idx % 14) as f32;
                        let row = (land_idx / 14) as f32;
                        land_idx += 1;
                        let lift = if a.is_aerial() { 1.4 } else { 0.02 };
                        let base_x = -68.5 + col * 4.2;
                        let base_z = 84.5 + row * 5.7;
                        spawn_mob_entity(
                            &mut commands,
                            &mut meshes,
                            &mut images,
                            &mut materials,
                            &asset_server,
                            &mut mat_cache,
                            kind,
                            0,
                            false,
                            Vec3::new(base_x, 14.0 + lift, base_z),
                            std::f32::consts::PI,
                        );
                        if a.has_baby() {
                            spawn_mob_entity(
                                &mut commands,
                                &mut meshes,
                                &mut images,
                                &mut materials,
                                &asset_server,
                                &mut mat_cache,
                                kind,
                                0,
                                true,
                                Vec3::new(base_x, 14.0 + lift, base_z + 1.9),
                                std::f32::consts::PI,
                            );
                        }
                    }
                    MobKind::Enemy(subrace)
                        if matches!(
                            subrace.family(),
                            super::species::EnemyFamily::Skeleton
                                | super::species::EnemyFamily::Slime
                                | super::species::EnemyFamily::Ghoul
                                | super::species::EnemyFamily::Wraith
                                | super::species::EnemyFamily::Banshee
                        ) =>
                    {
                        let x = -65.0 + (undead_idx as f32) * 5.8;
                        undead_idx += 1;
                        let lift = if kind.is_hovering() { 0.45 } else { 0.02 };
                        spawn_mob_entity(
                            &mut commands,
                            &mut meshes,
                            &mut images,
                            &mut materials,
                            &asset_server,
                            &mut mat_cache,
                            kind,
                            0,
                            false,
                            Vec3::new(x, 14.0 + lift, 112.5),
                            std::f32::consts::PI,
                        );
                    }
                    MobKind::Enemy(_) | MobKind::Npc(_) => {
                        let x = -68.5 + (char_idx as f32) * 3.15;
                        char_idx += 1;
                        spawn_mob_entity(
                            &mut commands,
                            &mut meshes,
                            &mut images,
                            &mut materials,
                            &asset_server,
                            &mut mat_cache,
                            kind,
                            0,
                            false,
                            Vec3::new(x, 14.02, 107.5),
                            std::f32::consts::PI,
                        );
                    }
                }
            }
        }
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
        && (animal_count >= MAX_ACTIVE_ANIMALS || spawner.next_u32().is_multiple_of(3));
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
        let is_baby =
            matches!(kind, MobKind::Animal(a) if a.has_baby()) && spawner.next_u32().is_multiple_of(5);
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
            is_baby,
            Vec3::new(bx as f32 + 0.5, spawn_y, bz as f32 + 0.5),
            yaw,
        );
        break;
    }
}
