use bevy::prelude::*;

use crate::{
    menu::MenuState,
    world::{VOXEL_SIZE, VoxelWorld, WorldSession},
};

use super::species::MobKind;

const MOB_GRAVITY: f32 = 24.0;
const MOB_TERMINAL_VELOCITY: f32 = 38.0;
const MOB_JUMP_VELOCITY: f32 = 7.6;
const MOB_WATER_GRAVITY: f32 = 5.0;
const MOB_WATER_BUOYANCY: f32 = 9.5;
const MOB_STEP_HEIGHT: f32 = 0.60;
const COLLISION_EPS: f32 = 0.002;

/// Core identity & health component on every spawned creature root entity.
#[derive(Component, Debug)]
pub struct Mob {
    pub kind: MobKind,
    /// Skin tone / coat variant index (`0..3`).
    pub skin_variant: u8,
    /// True when this creature is a juvenile/baby variant.
    pub is_baby: bool,
    pub health: f32,
    pub max_health: f32,
    /// Countdown for brief red hurt tint feedback.
    pub hurt_flash_timer: f32,
    /// Periodic egg-laying timer (chickens only).
    pub egg_timer: f32,
    /// Home anchor position used for patrol & leash return.
    pub home_pos: Vec3,
    /// Randomized voice tone for playable-race NPCs.
    pub voice: crate::player::VoiceProfile,
}

impl Mob {
    pub fn new(kind: MobKind, skin_variant: u8, is_baby: bool, home_pos: Vec3) -> Self {
        let spec = kind.spec();
        let hash = (home_pos.x.to_bits().wrapping_mul(0x9E37_79B9)
            ^ home_pos.z.to_bits().wrapping_mul(0x85EB_CA6B)
            ^ (skin_variant as u32).wrapping_mul(0xC2B2_AE35)) as usize;
        let voice = crate::player::VoiceProfile::ALL[hash % crate::player::VoiceProfile::ALL.len()];
        let hp_scale = if is_baby { 0.60 } else { 1.0 };
        let max_health = (spec.max_health * hp_scale).max(4.0);
        Self {
            kind,
            skin_variant: skin_variant % 3,
            is_baby,
            health: max_health,
            max_health,
            hurt_flash_timer: 0.0,
            egg_timer: 180.0 + (skin_variant as f32) * 35.0,
            home_pos,
            voice,
        }
    }
}

/// Dynamic AABB physics and steering input for a mob.
#[derive(Component, Debug)]
pub struct MobPhysics {
    pub velocity: Vec3,
    pub grounded: bool,
    pub in_water: bool,
    pub facing_yaw: f32,
    /// Desired horizontal velocity (XZ) requested by AI.
    pub desired_velocity_xz: Vec2,
    pub wants_jump: bool,
    pub half_width: f32,
    pub height: f32,
    /// Local-space `+Z`-forward oriented bounding box used for accurate crosshair targeting and melee hits.
    pub hitbox_min: Vec3,
    pub hitbox_max: Vec3,
    /// Accumulates distance walked for procedural limb swing animation.
    pub walk_cycle: f32,
    pub horizontal_speed: f32,
    pub blocked_horizontally: bool,
    /// True when the mob lies within `ChunkStreamingSettings.simulation_distance` of the player.
    pub in_sim_range: bool,
}

impl MobPhysics {
    pub fn from_kind(kind: MobKind, yaw: f32, is_baby: bool) -> Self {
        let spec = kind.spec();
        let s = if is_baby { 0.55 } else { 1.0 };
        let hw = (spec.half_width * s).max(0.12);
        let h = (spec.height * s).max(0.18);
        let hit_hw = hw.max(0.18);
        let hit_h = h.max(0.36);
        Self {
            velocity: Vec3::ZERO,
            grounded: false,
            in_water: false,
            facing_yaw: yaw,
            desired_velocity_xz: Vec2::ZERO,
            wants_jump: false,
            half_width: hw,
            height: h,
            hitbox_min: Vec3::new(-hit_hw, 0.0, -hit_hw),
            hitbox_max: Vec3::new(hit_hw, hit_h, hit_hw),
            walk_cycle: 0.0,
            horizontal_speed: 0.0,
            blocked_horizontally: false,
            in_sim_range: true,
        }
    }
}

/// Tests whether a mob AABB centered horizontally at `pos.xz` with feet at `pos.y` overlaps any solid voxel.
pub fn mob_collides_at(world: &VoxelWorld, pos: Vec3, half_width: f32, height: f32) -> bool {
    let min_x = ((pos.x - half_width + COLLISION_EPS) / VOXEL_SIZE).floor() as i32;
    let max_x = ((pos.x + half_width - COLLISION_EPS) / VOXEL_SIZE).floor() as i32;
    let min_y = ((pos.y + COLLISION_EPS) / VOXEL_SIZE).floor() as i32;
    let max_y = ((pos.y + height - COLLISION_EPS) / VOXEL_SIZE).floor() as i32;
    let min_z = ((pos.z - half_width + COLLISION_EPS) / VOXEL_SIZE).floor() as i32;
    let max_z = ((pos.z + half_width - COLLISION_EPS) / VOXEL_SIZE).floor() as i32;

    for y in min_y..=max_y {
        for z in min_z..=max_z {
            for x in min_x..=max_x {
                if let Some(v) = world.get_voxel(IVec3::new(x, y, z))
                    && v.is_collidable()
                {
                    return true;
                }
            }
        }
    }
    false
}

/// Returns true if the mob's chunk column is currently loaded so we don't drop mobs into unloaded void.
pub fn is_mob_chunk_loaded(world: &VoxelWorld, pos: Vec3) -> bool {
    let bx = (pos.x / VOXEL_SIZE).floor() as i32;
    let by = (pos.y / VOXEL_SIZE).floor() as i32;
    let bz = (pos.z / VOXEL_SIZE).floor() as i32;
    world.get_voxel(IVec3::new(bx, by, bz)).is_some()
        || world.get_voxel(IVec3::new(bx, by - 1, bz)).is_some()
}

/// Updates `MobPhysics::in_sim_range` and toggles mob visibility so mobs outside
/// `ChunkStreamingSettings.simulation_distance` are neither rendered nor simulated.
pub fn sync_mob_simulation_distance(
    world_session: Option<Res<WorldSession>>,
    stream_settings: Option<Res<crate::world::streaming::manager::ChunkStreamingSettings>>,
    player_q: Query<&Transform, With<crate::player::Player>>,
    camera_q: Query<&GlobalTransform, With<crate::player::PlayerCamera>>,
    mut mob_q: Query<(&Transform, &mut Visibility, &mut MobPhysics), With<Mob>>,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active) {
        return;
    }
    let Some(ref_pos) = player_q
        .iter()
        .next()
        .map(|t| t.translation)
        .or_else(|| camera_q.iter().next().map(|c| c.translation()))
    else {
        return;
    };
    let sim_chunks = stream_settings
        .map_or(
            crate::world::streaming::manager::DEFAULT_SIMULATION_DISTANCE,
            |s| s.simulation_distance,
        )
        .clamp(2, 16);
    let sim_radius = (sim_chunks as f32) * crate::world::CHUNK_WORLD_SIZE;
    let sim_radius_sq = sim_radius * sim_radius;

    for (tf, mut vis, mut phys) in &mut mob_q {
        let dx = tf.translation.x - ref_pos.x;
        let dz = tf.translation.z - ref_pos.z;
        let active = (dx * dx + dz * dz) <= sim_radius_sq;
        phys.in_sim_range = active;
        let target_vis = if active {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != target_vis {
            *vis = target_vis;
        }
    }
}

pub fn step_mob_physics(
    time: Res<Time>,
    world: Res<VoxelWorld>,
    world_session: Option<Res<WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    generator: Option<Res<crate::generation::TerrainGenerator>>,
    mut mob_q: Query<(Entity, &mut Transform, &mut MobPhysics, &Mob)>,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active) {
        return;
    }
    if menu_state
        .as_ref()
        .is_some_and(|s| *s.get() != MenuState::None)
    {
        return;
    }

    let dt = time.delta_secs().min(0.05);
    if dt <= 0.0 {
        return;
    }

    let is_block_lab = generator.as_deref().is_some_and(|g| g.block_lab_mode);
    let snapshot: Vec<(Entity, Vec3, f32, f32)> = if is_block_lab {
        Vec::new()
    } else {
        mob_q
            .iter()
            .filter(|(_, _, phys, _)| phys.in_sim_range)
            .map(|(e, tf, phys, _)| (e, tf.translation, phys.half_width, phys.height))
            .collect()
    };

    for (entity, mut tf, mut phys, mob) in &mut mob_q {
        if !phys.in_sim_range || !is_mob_chunk_loaded(&world, tf.translation) {
            continue;
        }

        // Check fluid submersion at waist height
        let sample_voxel = IVec3::new(
            (tf.translation.x / VOXEL_SIZE).floor() as i32,
            ((tf.translation.y + phys.height * 0.35) / VOXEL_SIZE).floor() as i32,
            (tf.translation.z / VOXEL_SIZE).floor() as i32,
        );
        phys.in_water = world.get_voxel(sample_voxel).is_some_and(|v| v.is_fluid());

        let is_aquatic = mob.kind.is_aquatic();
        let is_aerial = mob.kind.is_aerial();
        let is_hovering = mob.kind.is_hovering();

        // Smooth horizontal acceleration toward AI desired velocity
        let accel = if phys.grounded || is_aquatic || is_aerial || is_hovering {
            14.0
        } else {
            5.0
        };
        let water_mult = if is_aquatic {
            if phys.in_water { 1.0 } else { 0.35 }
        } else if phys.in_water && !is_hovering {
            0.58
        } else {
            1.0
        };
        let target_x = phys.desired_velocity_xz.x * water_mult;
        let target_z = phys.desired_velocity_xz.y * water_mult;
        let blend = (accel * dt).min(1.0);
        phys.velocity.x += (target_x - phys.velocity.x) * blend;
        phys.velocity.z += (target_z - phys.velocity.z) * blend;

        // Vertical gravity / buoyancy / aquatic swimming / aerial flight / spectral hover
        if is_hovering {
            // Keep Wraith & Banshee smoothly gliding ~0.45m above solid ground or water below
            let mut ground_y: Option<f32> = None;
            let foot_by = (tf.translation.y / VOXEL_SIZE).floor() as i32;
            let bx = (tf.translation.x / VOXEL_SIZE).floor() as i32;
            let bz = (tf.translation.z / VOXEL_SIZE).floor() as i32;
            for dy in 0..=4 {
                if world
                    .get_voxel(IVec3::new(bx, foot_by - dy, bz))
                    .is_some_and(|v| v.is_collidable() || v.is_fluid())
                {
                    ground_y = Some(((foot_by - dy + 1) as f32) * VOXEL_SIZE);
                    break;
                }
            }
            let target_vy = if let Some(gy) = ground_y {
                let desired_y = gy + 0.45;
                ((desired_y - tf.translation.y) * 5.0).clamp(-2.8, 3.4)
            } else {
                -1.6
            };
            phys.velocity.y += (target_vy - phys.velocity.y) * (6.0 * dt).min(1.0);
            phys.grounded = false;
        } else if is_aerial {
            // Keep birds cruising smoothly 4..10 blocks above ground/obstacles
            let low_ground = (1..=4).any(|dy| {
                world
                    .get_voxel(sample_voxel - IVec3::Y * dy)
                    .is_some_and(|v| v.is_collidable() || v.is_fluid())
            });
            let target_vy = if low_ground || phys.blocked_horizontally {
                2.4
            } else if tf.translation.y > mob.home_pos.y + 11.0 {
                -1.4
            } else {
                (phys.walk_cycle * 0.35).sin() * 0.65
            };
            phys.velocity.y += (target_vy - phys.velocity.y) * (5.0 * dt).min(1.0);
        } else if is_aquatic && phys.in_water {
            // Stay comfortably submerged below the water surface
            let above_is_fluid = world
                .get_voxel(sample_voxel + IVec3::Y)
                .is_some_and(|v| v.is_fluid());
            let target_vy = if !above_is_fluid {
                -0.8 // gently stay below surface
            } else {
                (phys.walk_cycle * 0.4).sin() * 0.45
            };
            phys.velocity.y += (target_vy - phys.velocity.y) * (6.0 * dt).min(1.0);
        } else if phys.in_water {
            phys.velocity.y =
                (phys.velocity.y + (MOB_WATER_BUOYANCY - MOB_WATER_GRAVITY) * dt).clamp(-4.0, 3.2);
            if phys.wants_jump {
                phys.velocity.y = 3.6;
            }
        } else {
            if phys.grounded && (phys.wants_jump || is_aquatic) {
                phys.velocity.y = if is_aquatic { 4.2 } else { MOB_JUMP_VELOCITY };
                phys.grounded = false;
            }
            phys.velocity.y = (phys.velocity.y - MOB_GRAVITY * dt).max(-MOB_TERMINAL_VELOCITY);
        }
        phys.wants_jump = false;

        let mut pos = tf.translation;
        let mut blocked_h = false;

        // X axis with optional auto-step
        let dx = phys.velocity.x * dt;
        if dx.abs() > 1e-5 {
            let next_x = pos + Vec3::X * dx;
            if !mob_collides_at(&world, next_x, phys.half_width, phys.height) {
                pos = next_x;
            } else {
                let stepped = next_x + Vec3::Y * MOB_STEP_HEIGHT;
                if phys.grounded && !mob_collides_at(&world, stepped, phys.half_width, phys.height)
                {
                    pos = stepped;
                } else {
                    phys.velocity.x = 0.0;
                    blocked_h = true;
                }
            }
        }

        // Z axis with optional auto-step
        let dz = phys.velocity.z * dt;
        if dz.abs() > 1e-5 {
            let next_z = pos + Vec3::Z * dz;
            if !mob_collides_at(&world, next_z, phys.half_width, phys.height) {
                pos = next_z;
            } else {
                let stepped = next_z + Vec3::Y * MOB_STEP_HEIGHT;
                if phys.grounded && !mob_collides_at(&world, stepped, phys.half_width, phys.height)
                {
                    pos = stepped;
                } else {
                    phys.velocity.z = 0.0;
                    blocked_h = true;
                }
            }
        }

        // Auto-jump over 1-block ledges when actively trying to walk forward
        if blocked_h && phys.grounded && phys.desired_velocity_xz.length_squared() > 0.25 {
            let probe = pos
                + Vec3::new(
                    phys.desired_velocity_xz.x.clamp(-1.0, 1.0) * 0.35,
                    1.08,
                    phys.desired_velocity_xz.y.clamp(-1.0, 1.0) * 0.35,
                );
            if !mob_collides_at(&world, probe, phys.half_width, phys.height) {
                phys.velocity.y = MOB_JUMP_VELOCITY;
                phys.grounded = false;
            }
        }
        phys.blocked_horizontally = blocked_h;

        // Y axis
        let dy = phys.velocity.y * dt;
        if dy.abs() > 1e-5 {
            let next_y = pos + Vec3::Y * dy;
            if !mob_collides_at(&world, next_y, phys.half_width, phys.height) {
                pos = next_y;
                phys.grounded = false;
            } else {
                if dy < 0.0 {
                    // Snap feet cleanly onto voxel top
                    let foot_voxel_y = ((next_y.y) / VOXEL_SIZE).floor();
                    let snapped = (foot_voxel_y + 1.0) * VOXEL_SIZE;
                    if (snapped - pos.y).abs() <= 0.55
                        && !mob_collides_at(
                            &world,
                            Vec3::new(pos.x, snapped, pos.z),
                            phys.half_width,
                            phys.height,
                        )
                    {
                        pos.y = snapped;
                    }
                    phys.grounded = true;
                }
                phys.velocity.y = 0.0;
            }
        } else {
            phys.grounded =
                mob_collides_at(&world, pos - Vec3::Y * 0.04, phys.half_width, phys.height);
        }

        // Gentle mob-to-mob horizontal separation in normal worlds (keeps Display World rows neat)
        if !is_block_lab {
            let mut push_xz = Vec2::ZERO;
            for &(other_e, other_pos, other_hw, other_h) in &snapshot {
                if other_e == entity {
                    continue;
                }
                if pos.y >= other_pos.y + other_h || pos.y + phys.height <= other_pos.y {
                    continue;
                }
                let delta_xz = Vec2::new(pos.x - other_pos.x, pos.z - other_pos.z);
                let dist_sq = delta_xz.length_squared();
                let min_dist = phys.half_width + other_hw;
                if dist_sq < min_dist * min_dist {
                    let dist = dist_sq.sqrt();
                    let dir = if dist > 1e-4 {
                        delta_xz / dist
                    } else {
                        Vec2::X
                    };
                    push_xz += dir * (min_dist - dist);
                }
            }
            if push_xz.length_squared() > 1e-6 {
                let step = push_xz.clamp_length_max(2.2 * dt);
                let candidate = pos + Vec3::new(step.x, 0.0, step.y);
                if !mob_collides_at(&world, candidate, phys.half_width, phys.height) {
                    pos = candidate;
                }
            }
        }

        let moved_xz = Vec2::new(pos.x - tf.translation.x, pos.z - tf.translation.z).length();
        phys.horizontal_speed = moved_xz / dt;
        if phys.horizontal_speed > 0.15 {
            phys.walk_cycle += moved_xz * 2.6;
        }

        tf.translation = pos;
        tf.rotation = Quat::from_rotation_y(phys.facing_yaw);
    }
}
