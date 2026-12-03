use bevy::prelude::*;

use crate::{
    core::{ControlSettings, InputAction},
    gameplay::{SelectedVoxel, SpawnItemDropEvent},
    menu::{MenuState, journal::JournalProgress},
    player::{
        GameMode, InspectorInteraction, Player, PlayerCamera, PlayerInventory, hotbar::Hotbar,
    },
    world::{Voxel, WorldSession},
};

use super::{
    ai::{MobAi, MobAiState},
    physics::{Mob, MobPhysics},
    species::{AnimalKind, MobDisposition, MobKind},
};

/// Pixel-art impact sparks and blood droplets spawned when striking a mob.
#[derive(Component)]
pub struct MobHitParticle {
    pub velocity: Vec3,
    pub lifetime: f32,
    pub max_lifetime: f32,
}

fn spawn_mob_hit_particles(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    hit_pos: Vec3,
    hit_dir: Vec3,
    kind: MobKind,
    seed: u32,
) {
    let (blood_primary, blood_dark) = match kind {
        MobKind::Enemy(super::species::EnemySubrace::IceTroll) => (
            Color::srgb(0.45, 0.86, 0.98),
            Color::srgb(0.24, 0.56, 0.78),
        ),
        MobKind::Enemy(super::species::EnemySubrace::DeepTroll) => (
            Color::srgb(0.68, 0.24, 0.78),
            Color::srgb(0.36, 0.12, 0.46),
        ),
        MobKind::Enemy(super::species::EnemySubrace::RockTroll) => (
            Color::srgb(0.58, 0.56, 0.54),
            Color::srgb(0.36, 0.34, 0.32),
        ),
        _ => (
            Color::srgb(0.84, 0.12, 0.12),
            Color::srgb(0.48, 0.06, 0.06),
        ),
    };

    let blood_mesh = meshes.add(Cuboid::new(0.075, 0.075, 0.075));
    let spark_mesh = meshes.add(Cuboid::new(0.06, 0.06, 0.06));
    let blood_mat_a = materials.add(StandardMaterial {
        base_color: blood_primary,
        perceptual_roughness: 0.75,
        ..default()
    });
    let blood_mat_b = materials.add(StandardMaterial {
        base_color: blood_dark,
        perceptual_roughness: 0.80,
        ..default()
    });
    let spark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.94, 0.76),
        emissive: LinearRgba::new(0.9, 0.8, 0.5, 1.0),
        unlit: true,
        ..default()
    });

    let mut r = seed | 1;
    let mut next_f = || {
        r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((r >> 8) as f32) / ((1u32 << 24) as f32)
    };

    // 7 pixel-art blood droplets + 3 crisp impact sparks
    for i in 0..10 {
        let is_spark = i >= 7;
        let rx = (next_f() - 0.5) * 3.8;
        let ry = 1.6 + next_f() * 3.4;
        let rz = (next_f() - 0.5) * 3.8;
        let vel = Vec3::new(rx, ry, rz) + hit_dir * (1.2 + next_f() * 1.4);
        let life = if is_spark { 0.24 } else { 0.45 + next_f() * 0.30 };
        let mat = if is_spark {
            spark_mat.clone()
        } else if i % 2 == 0 {
            blood_mat_a.clone()
        } else {
            blood_mat_b.clone()
        };
        commands.spawn((
            Mesh3d(if is_spark {
                spark_mesh.clone()
            } else {
                blood_mesh.clone()
            }),
            MeshMaterial3d(mat),
            Transform::from_translation(hit_pos),
            MobHitParticle {
                velocity: vel,
                lifetime: life,
                max_lifetime: life,
            },
        ));
    }
}

pub fn update_mob_hit_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut MobHitParticle)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut tf, mut p) in &mut q {
        p.lifetime -= dt;
        if p.lifetime <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        p.velocity.y -= 14.5 * dt;
        tf.translation += p.velocity * dt;
        let scale = (p.lifetime / p.max_lifetime).clamp(0.15, 1.0);
        tf.scale = Vec3::splat(scale);
    }
}

/// Tracks the mob currently under the player's crosshair (up to 10m) for the top Target HUD.
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct TargetedMob {
    pub hit: Option<TargetedMobInfo>,
}

#[derive(Debug, Clone, Copy)]
pub struct TargetedMobInfo {
    pub entity: Entity,
    pub kind: MobKind,
    pub skin_variant: u8,
    pub health: f32,
    pub max_health: f32,
    pub distance: f32,
}

pub fn update_targeted_mob(
    world_session: Option<Res<WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    camera_q: Query<&GlobalTransform, With<PlayerCamera>>,
    mob_q: Query<(Entity, &Transform, &Mob, &MobPhysics)>,
    mut targeted: ResMut<TargetedMob>,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active)
        || menu_state
            .as_ref()
            .is_some_and(|s| *s.get() != MenuState::None)
    {
        targeted.hit = None;
        return;
    }

    let Ok(cam_tf) = camera_q.single() else {
        targeted.hit = None;
        return;
    };
    let origin = cam_tf.translation();
    let dir = cam_tf.forward().as_vec3();

    let mut best: Option<TargetedMobInfo> = None;
    for (entity, tf, mob, phys) in &mob_q {
        let min = Vec3::new(
            tf.translation.x - phys.half_width - 0.14,
            tf.translation.y,
            tf.translation.z - phys.half_width - 0.14,
        );
        let max = Vec3::new(
            tf.translation.x + phys.half_width + 0.14,
            tf.translation.y + phys.height + 0.12,
            tf.translation.z + phys.half_width + 0.14,
        );
        if let Some(t) = ray_aabb_distance(origin, dir, min, max)
            && t <= 10.5
            && best.is_none_or(|b| t < b.distance)
        {
            best = Some(TargetedMobInfo {
                entity,
                kind: mob.kind,
                skin_variant: mob.skin_variant,
                health: mob.health,
                max_health: mob.max_health,
                distance: t,
            });
        }
    }
    targeted.hit = best;
}

/// Ray-vs-AABB intersection returning distance `t >= 0.0` if hit.
fn ray_aabb_distance(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut tmin = 0.0f32;
    let mut tmax = f32::INFINITY;

    for i in 0..3 {
        let o = origin[i];
        let d = dir[i];
        if d.abs() < 1e-6 {
            if o < min[i] || o > max[i] {
                return None;
            }
        } else {
            let inv_d = 1.0 / d;
            let mut t1 = (min[i] - o) * inv_d;
            let mut t2 = (max[i] - o) * inv_d;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }

    (tmin >= 0.0).then_some(tmin)
}

fn weapon_melee_stats(held: Option<Voxel>) -> (f32, f32) {
    match held {
        Some(Voxel::ToolFlintSpear) => (14.5, 4.4),
        Some(Voxel::ToolFlintAxe) => (14.0, 3.4),
        Some(Voxel::ToolFlintKnife) => (11.5, 3.1),
        Some(Voxel::ToolFlintHammer) => (12.0, 3.3),
        Some(Voxel::ToolFlintPickaxe) | Some(Voxel::ToolFlintShovel) | Some(Voxel::ToolFlintHoe) => {
            (8.5, 3.3)
        }
        _ => (5.0, 3.1),
    }
}

/// Handles player melee attacks on mobs, cow milking with empty buckets, loot drops, and Bestiary unlocks.
#[allow(clippy::too_many_arguments)]
pub fn handle_player_mob_interaction(
    mut commands: Commands,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    controls: Res<ControlSettings>,
    menu_state: Res<State<MenuState>>,
    world_session: Option<Res<WorldSession>>,
    inspector: Res<InspectorInteraction>,
    game_mode: Res<GameMode>,
    mut selected: ResMut<SelectedVoxel>,
    mut hotbar: Option<ResMut<Hotbar>>,
    mut player_inv: Option<ResMut<PlayerInventory>>,
    mut journal: Option<ResMut<JournalProgress>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    camera_q: Query<&GlobalTransform, With<PlayerCamera>>,
    mut mob_q: Query<(Entity, &Transform, &mut Mob, &mut MobPhysics, &mut MobAi)>,
) {
    if *menu_state.get() != MenuState::None
        || !world_session.as_ref().is_some_and(|s| s.is_active)
        || inspector.active
        || *game_mode == GameMode::Spectator
    {
        return;
    }

    let attack_pressed =
        controls.is_action_just_pressed(InputAction::PrimaryAction, &keyboard_input, &mouse_buttons);
    let interact_pressed = controls.is_action_just_pressed(
        InputAction::SecondaryAction,
        &keyboard_input,
        &mouse_buttons,
    );

    if !attack_pressed && !interact_pressed {
        return;
    }

    let Ok(cam_tf) = camera_q.single() else {
        return;
    };
    let origin = cam_tf.translation();
    let dir = cam_tf.forward().as_vec3();

    let (damage, reach) = weapon_melee_stats(selected.0);
    let max_dist = if attack_pressed { reach } else { 3.5 };

    // Find closest intersected mob
    let mut best_hit: Option<(Entity, f32)> = None;
    for (entity, tf, _, phys, _) in &mob_q {
        let min = Vec3::new(
            tf.translation.x - phys.half_width - 0.12,
            tf.translation.y,
            tf.translation.z - phys.half_width - 0.12,
        );
        let max = Vec3::new(
            tf.translation.x + phys.half_width + 0.12,
            tf.translation.y + phys.height + 0.10,
            tf.translation.z + phys.half_width + 0.12,
        );
        if let Some(t) = ray_aabb_distance(origin, dir, min, max)
            && t <= max_dist
            && best_hit.is_none_or(|(_, best_t)| t < best_t)
        {
            best_hit = Some((entity, t));
        }
    }

    let Some((hit_entity, _)) = best_hit else {
        return;
    };

    // Right-click milking a Cow or Goat with an empty ceramic or iron bucket
    if interact_pressed {
        if let Ok((_, _, mob, _, _)) = mob_q.get(hit_entity)
            && matches!(
                mob.kind,
                MobKind::Animal(AnimalKind::Cow | AnimalKind::Goat)
            )
        {
            let filled = match selected.0 {
                Some(Voxel::ToolCeramicBucketEmpty) => Some(Voxel::ToolCeramicBucketMilk),
                Some(Voxel::ToolIronBucketEmpty) => Some(Voxel::ToolIronBucketMilk),
                _ => None,
            };
            if let Some(milk_bucket) = filled {
                if let Some(hb) = hotbar.as_deref_mut() {
                    let slot = hb.active_slot;
                    hb.slots[slot] = Some(milk_bucket);
                    hb.counts[slot] = 1;
                }
                let _ = &mut player_inv;
                selected.0 = Some(milk_bucket);
            }
        }
        return;
    }

    // Left-click melee strike
    let mut killed_drops: Vec<(Voxel, Vec3)> = Vec::new();
    let mut pack_alert_origin: Option<Vec3> = None;

    if let Ok((entity, tf, mut mob, mut phys, mut ai)) = mob_q.get_mut(hit_entity) {
        mob.health -= damage;
        mob.hurt_flash_timer = 0.18;

        let hit_pos = tf.translation + Vec3::Y * (phys.height * 0.62);
        spawn_mob_hit_particles(
            &mut commands,
            &mut meshes,
            &mut materials,
            hit_pos,
            dir,
            mob.kind,
            ai.rng_state,
        );

        // Knockback impulse away from camera
        let kb_xz = Vec2::new(dir.x, dir.z).normalize_or_zero();
        phys.velocity.x += kb_xz.x * 5.2;
        phys.velocity.z += kb_xz.y * 5.2;
        phys.velocity.y = phys.velocity.y.max(3.6);
        phys.grounded = false;

        if let Some(ref mut j) = journal {
            j.record_mob(mob.kind.id());
        }

        if mob.health <= 0.0 {
            let spec = mob.kind.spec();
            let base_pos = tf.translation + Vec3::Y * 0.5;
            for &(drop_voxel, min_cnt, max_cnt) in spec.drops {
                let range = max_cnt.saturating_sub(min_cnt) + 1;
                let count = min_cnt + (ai.rng_state % range);
                for i in 0..count {
                    let offset = Vec3::new(((i as f32) - 0.5) * 0.25, 0.2, 0.0);
                    killed_drops.push((drop_voxel, base_pos + offset));
                }
            }
            commands.entity(entity).despawn();
        } else {
            let disp = mob.kind.spec().disposition;
            match disp {
                MobDisposition::Passive | MobDisposition::Skittish => {
                    ai.state = MobAiState::Flee;
                    ai.state_timer = 4.5;
                    ai.target_pos = tf.translation + Vec3::new(kb_xz.x, 0.0, kb_xz.y) * 14.0;
                }
                MobDisposition::Neutral => {
                    ai.provoked_timer = 22.0;
                    ai.state = MobAiState::Chase;
                    pack_alert_origin = Some(tf.translation);
                }
                MobDisposition::Hostile => {
                    ai.provoked_timer = 18.0;
                    ai.state = MobAiState::Chase;
                }
            }
        }
    }

    // Alert nearby packmates if a neutral Wolf was provoked
    if let Some(origin_pos) = pack_alert_origin {
        for (_, tf, mob, _, mut ai) in &mut mob_q {
            if mob.kind == MobKind::Animal(AnimalKind::Wolf)
                && tf.translation.distance(origin_pos) < 14.0
            {
                ai.provoked_timer = 20.0;
            }
        }
    }

    for (voxel, pos) in killed_drops {
        commands.trigger(SpawnItemDropEvent {
            voxel,
            position: pos,
            velocity: Vec3::new(0.0, 2.2, 0.0),
            pickup_delay: 0.25,
        });
    }
}

/// Automatically unlocks nearby mobs in the player's Journal Bestiary when observed closely.
pub fn discover_nearby_mobs_in_journal(
    world_session: Option<Res<WorldSession>>,
    player_q: Query<&Transform, With<Player>>,
    mob_q: Query<(&Transform, &Mob), Without<Player>>,
    mut journal: Option<ResMut<JournalProgress>>,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active) {
        return;
    }
    let (Some(player_tf), Some(ref mut journal)) = (player_q.iter().next(), journal.as_deref_mut())
    else {
        return;
    };

    for (tf, mob) in &mob_q {
        if tf.translation.distance_squared(player_tf.translation) <= 14.0 * 14.0 {
            journal.record_mob(mob.kind.id());
        }
    }
}
