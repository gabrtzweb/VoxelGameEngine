use bevy::prelude::*;

use crate::{
    core::{ControlSettings, InputAction},
    gameplay::{SelectedVoxel, SpawnItemDropEvent},
    menu::{MenuState, journal::JournalProgress},
    player::{GameMode, InspectorInteraction, Player, PlayerCamera, hotbar::Hotbar},
    world::{Voxel, VoxelWorld, WorldSession},
};

use super::{
    ai::{MobAi, MobAiState, has_voxel_los},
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
    shared: &super::skin::MobSharedAssets,
    hit_pos: Vec3,
    hit_dir: Vec3,
    kind: MobKind,
    seed: u32,
) {
    let (blood_mat_a, blood_mat_b) = match kind {
        MobKind::Enemy(super::species::EnemySubrace::IceTroll) => {
            (shared.blood_ice_mat.clone(), shared.blood_ice_mat.clone())
        }
        MobKind::Enemy(super::species::EnemySubrace::DeepTroll) => {
            (shared.blood_deep_mat.clone(), shared.blood_dark_mat.clone())
        }
        MobKind::Enemy(
            super::species::EnemySubrace::RockTroll
            | super::species::EnemySubrace::SkeletonSoldier
            | super::species::EnemySubrace::SkeletonStalker
            | super::species::EnemySubrace::SkeletonBrute,
        ) => (shared.blood_rock_mat.clone(), shared.blood_rock_mat.clone()),
        MobKind::Enemy(super::species::EnemySubrace::Banshee) => {
            (shared.blood_ice_mat.clone(), shared.blood_deep_mat.clone())
        }
        MobKind::Enemy(super::species::EnemySubrace::Wraith) => {
            (shared.blood_deep_mat.clone(), shared.blood_rock_mat.clone())
        }
        MobKind::Enemy(super::species::EnemySubrace::SlimeBlue) => {
            (shared.blood_ice_mat.clone(), shared.blood_ice_mat.clone())
        }
        MobKind::Enemy(super::species::EnemySubrace::SlimeGreen) => {
            (shared.blood_rock_mat.clone(), shared.blood_rock_mat.clone())
        }
        _ => (shared.blood_red_mat.clone(), shared.blood_dark_mat.clone()),
    };

    let mut r = seed | 1;
    let mut next_f = || {
        r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((r >> 8) as f32) / ((1u32 << 24) as f32)
    };

    // 7 pixel-art blood droplets + 3 crisp impact sparks (zero runtime GPU asset allocations)
    for i in 0..10 {
        let is_spark = i >= 7;
        let rx = (next_f() - 0.5) * 3.8;
        let ry = 1.6 + next_f() * 3.4;
        let rz = (next_f() - 0.5) * 3.8;
        let vel = Vec3::new(rx, ry, rz) + hit_dir * (1.2 + next_f() * 1.4);
        let life = if is_spark {
            0.24
        } else {
            0.45 + next_f() * 0.30
        };
        let mat = if is_spark {
            shared.spark_mat.clone()
        } else if i % 2 == 0 {
            blood_mat_a.clone()
        } else {
            blood_mat_b.clone()
        };
        commands.spawn((
            Mesh3d(if is_spark {
                shared.spark_mesh.clone()
            } else {
                shared.blood_mesh.clone()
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
    pub is_baby: bool,
    pub health: f32,
    pub max_health: f32,
    pub distance: f32,
}

/// Ray-vs-OBB test in the mob's yaw-rotated local frame (`+Z` forward).
pub fn ray_mob_obb_distance(
    origin: Vec3,
    dir: Vec3,
    mob_pos: Vec3,
    phys: &MobPhysics,
    pad: f32,
) -> Option<f32> {
    let inv_rot = Quat::from_rotation_y(-phys.facing_yaw);
    let local_origin = inv_rot * (origin - mob_pos);
    let local_dir = inv_rot * dir;
    ray_aabb_distance(
        local_origin,
        local_dir,
        phys.hitbox_min - Vec3::splat(pad),
        phys.hitbox_max + Vec3::splat(pad),
    )
}

pub fn update_targeted_mob(
    world: Res<VoxelWorld>,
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
        if let Some(t) = ray_mob_obb_distance(origin, dir, tf.translation, phys, 0.10)
            && t <= 10.5
            && best.is_none_or(|b| t < b.distance)
            && has_voxel_los(&world, origin, origin + dir * t)
        {
            best = Some(TargetedMobInfo {
                entity,
                kind: mob.kind,
                skin_variant: mob.skin_variant,
                is_baby: mob.is_baby,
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

pub fn weapon_melee_stats(held: Option<Voxel>) -> (f32, f32) {
    held.and_then(Voxel::melee_stats).unwrap_or((5.0, 3.6))
}

/// Handles player melee attacks on mobs, cow milking with empty buckets, loot drops, and Bestiary unlocks.
#[allow(clippy::too_many_arguments)]
pub fn handle_player_mob_interaction(
    mut commands: Commands,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    controls: Res<ControlSettings>,
    world: Res<VoxelWorld>,
    menu_state: Res<State<MenuState>>,
    world_session: Option<Res<WorldSession>>,
    inspector: Res<InspectorInteraction>,
    game_mode: Res<GameMode>,
    mut selected: ResMut<SelectedVoxel>,
    (mut hotbar, mut journal, player_inv, player_xp, mut toast_state, loc): (
        Option<ResMut<Hotbar>>,
        Option<ResMut<JournalProgress>>,
        Option<Res<crate::player::inventory::PlayerInventory>>,
        Option<Res<crate::player::PlayerExperience>>,
        Option<ResMut<crate::player::GameModeToastState>>,
        Option<Res<crate::core::Localization>>,
    ),
    (mut mat_cache, mut meshes, mut materials): (
        ResMut<super::skin::MobMaterialCache>,
        ResMut<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
    ),
    (camera_q, player_motion_q): (
        Query<&GlobalTransform, With<PlayerCamera>>,
        Query<&crate::player::PlayerMotion, With<crate::player::Player>>,
    ),
    mut mob_q: Query<(Entity, &Transform, &mut Mob, &mut MobPhysics, &mut MobAi)>,
) {
    if *menu_state.get() != MenuState::None
        || !world_session.as_ref().is_some_and(|s| s.is_active)
        || inspector.active
        || *game_mode == GameMode::Spectator
    {
        return;
    }

    let attack_pressed = controls.is_action_just_pressed(
        InputAction::PrimaryAction,
        &keyboard_input,
        &mouse_buttons,
    );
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

    let sb = player_xp.as_deref().map(|x| x.bonuses).unwrap_or_default();
    let is_crouching = player_motion_q
        .single()
        .is_ok_and(|m| m.stance == crate::player::PlayerStance::Crouching);
    let is_heavy_weapon = matches!(
        selected.0,
        Some(
            Voxel::ToolCopperAxe
                | Voxel::ToolIronAxe
                | Voxel::ToolCopperMace
                | Voxel::ToolIronMace
                | Voxel::ToolCopperPickaxe
                | Voxel::ToolIronPickaxe
        )
    );
    let (base_damage, reach) = weapon_melee_stats(selected.0);
    let damage = (base_damage
        + player_inv
            .as_ref()
            .map_or(0.0, |i| i.total_melee_damage_bonus()))
        * sb.melee_damage_mult
        * if is_heavy_weapon {
            sb.heavy_weapon_damage_mult
        } else {
            1.0
        };
    let max_dist = if attack_pressed {
        if *game_mode == GameMode::Creative {
            reach.max(5.5)
        } else {
            reach
        }
    } else {
        3.5
    };

    // Find closest intersected mob using its yaw-rotated OBB hitbox
    let mut best_hit: Option<(Entity, f32)> = None;
    for (entity, tf, _, phys, _) in &mob_q {
        if let Some(t) = ray_mob_obb_distance(origin, dir, tf.translation, phys, 0.10)
            && t <= max_dist
            && best_hit.is_none_or(|(_, best_t)| t < best_t)
            && has_voxel_los(&world, origin, origin + dir * t)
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
                Some(Voxel::ToolBucketCeramicEmpty) => Some(Voxel::ToolBucketCeramicMilk),
                Some(Voxel::ToolBucketIronEmpty) => Some(Voxel::ToolBucketIronMilk),
                _ => None,
            };
            if let Some(milk_bucket) = filled {
                if let Some(hb) = hotbar.as_deref_mut() {
                    let slot = hb.active_slot;
                    hb.slots[slot] = Some(milk_bucket);
                    hb.counts[slot] = 1;
                }
                selected.0 = Some(milk_bucket);
            }
        }
        return;
    }

    // Left-click melee strike
    let mut killed_drops: Vec<(Voxel, Vec3)> = Vec::new();
    let mut pack_alert_origin: Option<Vec3> = None;
    let mut landed_hit = false;

    let mut weapon_save_roll = 1.0f32;
    if let Ok((entity, tf, mut mob, mut phys, mut ai)) = mob_q.get_mut(hit_entity) {
        landed_hit = true;
        let mut strike_damage = damage;
        if mob.health / mob.max_health.max(1.0) < 0.45 {
            strike_damage *= 1.0 + sb.executioner_damage_bonus;
        }
        let crit_roll = ((ai.next_rand_u32() % 1000) as f32) / 1000.0;
        let is_crit = sb.crit_chance > 0.0 && crit_roll < sb.crit_chance;
        if is_crit {
            strike_damage *= 1.35 + sb.crit_damage_bonus;
        }
        if is_crouching && (ai.state != MobAiState::Chase || is_crit) {
            strike_damage *= 1.0 + sb.stealth_crit_damage_bonus;
        }
        weapon_save_roll = ((ai.next_rand_u32() % 1000) as f32) / 1000.0;
        mob.health -= strike_damage;
        mob.hurt_flash_timer = 0.18;
        if let MobKind::Animal(animal) = mob.kind {
            if mob.health <= 0.0 {
                commands.trigger(crate::audio::EntityAudioEvent::AnimalDeath {
                    kind: animal,
                    position: tf.translation + Vec3::Y * (phys.height * 0.6),
                });
            } else {
                commands.trigger(crate::audio::EntityAudioEvent::AnimalHurt {
                    kind: animal,
                    position: tf.translation + Vec3::Y * (phys.height * 0.6),
                });
            }
        } else if let MobKind::Enemy(subrace) = mob.kind {
            let family = subrace.family();
            if mob.health <= 0.0 {
                commands.trigger(crate::audio::EntityAudioEvent::EnemyDeath {
                    family,
                    position: tf.translation + Vec3::Y * (phys.height * 0.65),
                });
            } else {
                commands.trigger(crate::audio::EntityAudioEvent::EnemyHurt {
                    family,
                    position: tf.translation + Vec3::Y * (phys.height * 0.65),
                });
            }
        } else if let MobKind::Npc(subrace) = mob.kind {
            if mob.health <= 0.0 {
                commands.trigger(crate::audio::PlayerVoiceEvent::NpcDeath {
                    voice: mob.voice,
                    race: subrace.rig_race(),
                    position: tf.translation + Vec3::Y * (phys.height * 0.8),
                });
            } else {
                commands.trigger(crate::audio::PlayerVoiceEvent::NpcHurt {
                    voice: mob.voice,
                    race: subrace.rig_race(),
                    position: tf.translation + Vec3::Y * (phys.height * 0.8),
                });
            }
        }

        let hit_pos = tf.translation + Vec3::Y * (phys.height * 0.62);
        let shared = mat_cache.ensure_shared(&mut meshes, &mut materials);
        spawn_mob_hit_particles(&mut commands, &shared, hit_pos, dir, mob.kind, ai.rng_state);

        // Knockback impulse away from camera
        let kb_xz = Vec2::new(dir.x, dir.z).normalize_or_zero();
        phys.velocity.x += kb_xz.x * 5.2;
        phys.velocity.z += kb_xz.y * 5.2;
        phys.velocity.y = phys.velocity.y.max(3.6);
        phys.grounded = false;

        if let Some(ref mut j) = journal
            && j.record_mob(mob.kind.id())
        {
            commands.trigger(crate::player::GrantXpEvent { amount: 15 });
        }

        if mob.health <= 0.0 {
            let spec = mob.kind.spec();
            let kill_xp = match spec.disposition {
                MobDisposition::Hostile => {
                    if spec.max_health >= 50.0 {
                        45
                    } else {
                        30
                    }
                }
                MobDisposition::Neutral => 18,
                MobDisposition::Passive | MobDisposition::Skittish => 10,
            };
            commands.trigger(crate::player::GrantXpEvent { amount: kill_xp });
            let base_pos = tf.translation + Vec3::Y * 0.5;
            for &(drop_voxel, min_cnt, max_cnt) in spec.drops {
                let range = max_cnt.saturating_sub(min_cnt) + 1;
                let count = min_cnt + (ai.next_rand_u32() % range);
                for i in 0..count {
                    let offset = Vec3::new(((i as f32) - 0.5) * 0.25, 0.2, 0.0);
                    killed_drops.push((drop_voxel, base_pos + offset));
                }
            }
            if sb.bonus_rare_drop_chance > 0.0
                && !killed_drops.is_empty()
                && ((ai.next_rand_u32() % 1000) as f32) / 1000.0 < sb.bonus_rare_drop_chance
            {
                killed_drops.push(killed_drops[0]);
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
                    if mob.kind == MobKind::Animal(AnimalKind::Wolf) {
                        pack_alert_origin = Some(tf.translation);
                    }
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

    // Survival weapon/tool durability wear on melee hits
    if landed_hit
        && *game_mode == GameMode::Survival
        && let Some(ref mut hb) = hotbar
        && let Some(held) = hb.slots[hb.active_slot]
        && held.max_durability().is_some()
    {
        let wear = if matches!(
            held,
            Voxel::ToolWoodenSword
                | Voxel::ToolCopperSword
                | Voxel::ToolIronSword
                | Voxel::ToolSilverSword
                | Voxel::ToolCopperSpear
                | Voxel::ToolIronSpear
                | Voxel::ToolCopperTrident
                | Voxel::ToolIronTrident
                | Voxel::ToolCopperMace
                | Voxel::ToolIronMace
                | Voxel::ToolCopperKnife
                | Voxel::ToolIronKnife
                | Voxel::ToolCopperAxe
                | Voxel::ToolIronAxe
        ) {
            1
        } else {
            2
        };
        if !(sb.tool_wear_save_chance > 0.0 && weapon_save_roll < sb.tool_wear_save_chance)
            && let Some(broken) = hb.damage_active_tool(wear)
        {
            selected.0 = None;
            commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(
                broken
                    .armor_audio_material()
                    .unwrap_or(crate::world::ArmorAudioMaterial::Iron),
            ));
            if let Some(ref mut ts) = toast_state {
                let name = loc.as_deref().map_or_else(
                    || broken.label().to_string(),
                    |l| l.t_block(broken).to_string(),
                );
                let fmt = loc
                    .as_deref()
                    .map_or("{item} broke!", |l| l.t("hud.item_broke"));
                ts.show_message(fmt.replace("{item}", &name));
            }
        }
    }

    for (voxel, pos) in killed_drops {
        commands.trigger(SpawnItemDropEvent {
            voxel,
            position: pos,
            velocity: Vec3::new(0.0, 2.2, 0.0),
            pickup_delay: 0.25,
            durability: None,
        });
    }
}

/// Automatically unlocks nearby mobs in the player's Journal Bestiary when observed closely.
pub fn discover_nearby_mobs_in_journal(
    mut commands: Commands,
    time: Res<Time>,
    mut check_timer: Local<f32>,
    world_session: Option<Res<WorldSession>>,
    player_q: Query<&Transform, With<Player>>,
    mob_q: Query<(&Transform, &Mob), Without<Player>>,
    mut journal: Option<ResMut<JournalProgress>>,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active) {
        return;
    }
    *check_timer += time.delta_secs();
    if *check_timer < 0.5 {
        return;
    }
    *check_timer = 0.0;
    let (Some(player_tf), Some(ref mut journal)) = (player_q.iter().next(), journal.as_deref_mut())
    else {
        return;
    };

    for (tf, mob) in &mob_q {
        if tf.translation.distance_squared(player_tf.translation) <= 14.0 * 14.0
            && journal.record_mob(mob.kind.id())
        {
            commands.trigger(crate::player::GrantXpEvent { amount: 15 });
        }
    }
}
