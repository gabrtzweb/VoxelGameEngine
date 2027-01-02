use bevy::prelude::*;

use crate::{
    gameplay::SpawnItemDropEvent,
    menu::{MenuState, journal::JournalProgress},
    player::{
        CharacterSubrace, GameMode, Player, PlayerMotion, PlayerStance, PlayerVitals,
        SelectedSubrace,
    },
    world::{VOXEL_SIZE, Voxel, VoxelWorld, WorldSession},
};

use super::{
    physics::{Mob, MobPhysics},
    species::{AnimalKind, EnemyFamily, MobDisposition, MobKind},
};

/// Live developer toggles exposed in the F1 Entities & Mobs Inspector.
#[derive(Resource, Debug)]
pub struct MobDebugSettings {
    pub freeze_ai: bool,
    pub peaceful_no_aggro: bool,
    pub natural_spawning_enabled: bool,
    pub selected_kind_idx: usize,
    /// `None` = random tone `0..3`, `Some(v)` = fixed skin tone `0..=2`.
    pub selected_skin_variant: Option<u8>,
    /// When true, spawns baby variants for wildlife species that support them.
    pub spawn_baby: bool,
}

impl Default for MobDebugSettings {
    fn default() -> Self {
        Self {
            freeze_ai: false,
            peaceful_no_aggro: false,
            natural_spawning_enabled: true,
            selected_kind_idx: 0,
            selected_skin_variant: None,
            spawn_baby: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MobAiState {
    Idle,
    Wander,
    Graze,
    Flee,
    Suspicious,
    Chase,
    AttackWindup,
    AttackCooldown,
    ReturnHome,
}

#[derive(Component, Debug)]
pub struct MobAi {
    pub state: MobAiState,
    pub state_timer: f32,
    pub target_pos: Vec3,
    pub provoked_timer: f32,
    pub attack_windup_duration: f32,
    pub attack_did_hit: bool,
    pub rng_state: u32,
}

impl MobAi {
    pub fn new(kind: MobKind, home: Vec3) -> Self {
        let seed =
            ((home.x.to_bits() ^ home.z.to_bits().rotate_left(13)) ^ (kind.id().len() as u32)) | 1;
        Self {
            state: MobAiState::Idle,
            state_timer: 1.5,
            target_pos: home,
            provoked_timer: 0.0,
            attack_windup_duration: match kind {
                MobKind::Enemy(s) if s.family() == EnemyFamily::Troll => 0.55,
                MobKind::Enemy(super::species::EnemySubrace::SkeletonBrute) => 0.45,
                MobKind::Enemy(super::species::EnemySubrace::SkeletonStalker) => 0.22,
                MobKind::Enemy(s) if s.family() == EnemyFamily::Orc => 0.36,
                MobKind::Enemy(s) if s.family() == EnemyFamily::Slime => 0.28,
                _ => 0.26,
            },
            attack_did_hit: false,
            rng_state: seed,
        }
    }

    pub fn is_grazing(&self) -> bool {
        self.state == MobAiState::Graze
    }

    pub fn attack_arm_pitch(&self) -> f32 {
        match self.state {
            MobAiState::AttackWindup => {
                let p = 1.0
                    - (self.state_timer / self.attack_windup_duration.max(0.05)).clamp(0.0, 1.0);
                // Raise arms overhead during windup (-2.1 rad)
                -2.1 * p
            }
            MobAiState::AttackCooldown => {
                // Follow-through swing down
                if self.state_timer > 0.55 { 0.9 } else { 0.0 }
            }
            _ => 0.0,
        }
    }

    pub(super) fn next_rand_u32(&mut self) -> u32 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.rng_state
    }

    fn next_rand(&mut self) -> f32 {
        ((self.next_rand_u32() >> 8) as f32) / ((1u32 << 24) as f32)
    }
}

/// Returns `true` if the segment from `from` to `to` does not cross any opaque/collidable non-foliage voxel.
pub fn has_voxel_los(world: &VoxelWorld, from: Vec3, to: Vec3) -> bool {
    let delta = to - from;
    let dist = delta.length();
    if dist <= 0.15 {
        return true;
    }
    let dir = delta / dist;
    let step_len = 0.25 * VOXEL_SIZE;
    let mut t = 0.20 * VOXEL_SIZE;
    let mut last_voxel = IVec3::new(i32::MIN, i32::MIN, i32::MIN);

    while t < (dist - 0.24 * VOXEL_SIZE) {
        let p = from + dir * t;
        let v_coord = IVec3::new(
            (p.x / VOXEL_SIZE).floor() as i32,
            (p.y / VOXEL_SIZE).floor() as i32,
            (p.z / VOXEL_SIZE).floor() as i32,
        );
        if v_coord != last_voxel {
            last_voxel = v_coord;
            if let Some(v) = world.get_voxel(v_coord)
                && (v.is_solid_opaque()
                    || (v.is_collidable() && !v.is_transparent() && !v.is_leaves()))
            {
                return false;
            }
        }
        t += step_len;
    }
    true
}

fn turn_toward(current_yaw: f32, dir_xz: Vec2, dt: f32, turn_rate: f32) -> f32 {
    if dir_xz.length_squared() < 1e-4 {
        return current_yaw;
    }
    let desired = dir_xz.x.atan2(dir_xz.y);
    let mut diff = desired - current_yaw;
    while diff > std::f32::consts::PI {
        diff -= std::f32::consts::TAU;
    }
    while diff < -std::f32::consts::PI {
        diff += std::f32::consts::TAU;
    }
    current_yaw + diff.clamp(-turn_rate * dt, turn_rate * dt)
}

fn is_safe_step_ahead(
    world: &VoxelWorld,
    pos: Vec3,
    dir_xz: Vec2,
    is_aquatic: bool,
    is_aerial: bool,
) -> bool {
    let probe = pos + Vec3::new(dir_xz.x * 1.1, 0.0, dir_xz.y * 1.1);
    let bx = (probe.x / VOXEL_SIZE).floor() as i32;
    let by = (probe.y / VOXEL_SIZE).floor() as i32;
    let bz = (probe.z / VOXEL_SIZE).floor() as i32;

    if is_aerial {
        // Birds fly freely anywhere there is open air ahead
        return !world
            .get_voxel(IVec3::new(bx, by, bz))
            .is_some_and(|v| v.is_collidable());
    }

    if is_aquatic {
        // Fish strictly prefer staying inside water blocks
        return world
            .get_voxel(IVec3::new(bx, by, bz))
            .is_some_and(|v| v.is_fluid());
    }

    // Avoid walking into lava/acid/deep drops (> 2 blocks)
    if let Some(v) = world.get_voxel(IVec3::new(bx, by, bz))
        && matches!(
            v,
            Voxel::LiquidLava | Voxel::LiquidCoreMagma | Voxel::LiquidMolten | Voxel::LiquidAcid
        )
    {
        return false;
    }
    for dy in 1..=3 {
        if let Some(v) = world.get_voxel(IVec3::new(bx, by - dy, bz))
            && v.is_collidable()
        {
            return true;
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
pub fn update_mob_ai(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<VoxelWorld>,
    world_session: Option<Res<WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    game_mode: Res<GameMode>,
    generator: Option<Res<crate::generation::TerrainGenerator>>,
    debug: Res<MobDebugSettings>,
    (selected_subrace, player_xp, mut player_inv, mut toast_state, loc): (
        Option<Res<SelectedSubrace>>,
        Option<Res<crate::player::PlayerExperience>>,
        Option<ResMut<crate::player::PlayerInventory>>,
        Option<ResMut<crate::player::GameModeToastState>>,
        Option<Res<crate::core::Localization>>,
    ),
    mut vitals: Option<ResMut<PlayerVitals>>,
    mut journal: Option<ResMut<JournalProgress>>,
    mut player_q: Query<(&Transform, &mut PlayerMotion), With<Player>>,
    mut mob_q: Query<(&Transform, &mut Mob, &mut MobPhysics, &mut MobAi), Without<Player>>,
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

    if debug.freeze_ai || generator.as_deref().is_some_and(|g| g.block_lab_mode) {
        for (_, _, mut phys, _) in &mut mob_q {
            phys.desired_velocity_xz = Vec2::ZERO;
        }
        return;
    }

    // Compute player stealth & noise radius
    let subrace = selected_subrace
        .as_ref()
        .map_or(CharacterSubrace::default(), |s| s.0);
    let attrs = subrace.attributes();
    let sb = player_xp.as_deref().map(|x| x.bonuses).unwrap_or_default();
    let mut player_entry = player_q.iter_mut().next();
    let player_info = player_entry.as_ref().map(|(tf, motion)| {
        let speed_xz = Vec2::new(motion.velocity.x, motion.velocity.z).length();
        let race_noise = attrs.footstep_noise_multiplier * sb.footstep_noise_mult;
        let stance_mult = match motion.stance {
            PlayerStance::Standing => {
                if speed_xz > 6.2 {
                    1.65
                } else if speed_xz > 0.4 {
                    1.0
                } else {
                    0.0
                }
            }
            PlayerStance::Crouching => {
                if speed_xz > 0.3 {
                    0.35
                } else {
                    0.0
                }
            }
            PlayerStance::Crawling => {
                if speed_xz > 0.2 {
                    0.15
                } else {
                    0.0
                }
            }
        };
        let noise_factor = race_noise * stance_mult;
        (tf.translation, noise_factor, motion.stance)
    });

    let can_aggro_player = *game_mode == GameMode::Survival && !debug.peaceful_no_aggro;

    for (tf, mut mob, mut phys, mut ai) in &mut mob_q {
        if !phys.in_sim_range {
            phys.desired_velocity_xz = Vec2::ZERO;
            continue;
        }
        let spec = mob.kind.spec();
        ai.state_timer -= dt;
        if ai.provoked_timer > 0.0 {
            ai.provoked_timer = (ai.provoked_timer - dt).max(0.0);
        }

        // Chickens periodically lay eggs in the world
        if mob.kind == MobKind::Animal(AnimalKind::Chicken) {
            mob.egg_timer -= dt;
            if mob.egg_timer <= 0.0 {
                mob.egg_timer = 240.0 + ai.next_rand() * 120.0;
                commands.trigger(SpawnItemDropEvent {
                    voxel: Voxel::DropEgg,
                    position: tf.translation + Vec3::Y * 0.35,
                    velocity: Vec3::new(0.0, 1.8, 0.0),
                    pickup_delay: 0.35,
                    durability: None,
                });
            }
        }

        // Trolls slowly regenerate when out of combat
        if matches!(mob.kind, MobKind::Enemy(s) if s.family() == EnemyFamily::Troll)
            && !matches!(
                ai.state,
                MobAiState::Chase | MobAiState::AttackWindup | MobAiState::AttackCooldown
            )
            && mob.health < mob.max_health
        {
            mob.health = (mob.health + 1.4 * dt).min(mob.max_health);
        }

        // Perception check against player
        let mut sees_player = false;
        let mut hears_player = false;
        let mut player_pos = Vec3::ZERO;
        let mut dist_to_player = f32::MAX;

        if let Some((p_pos, noise_factor, stance)) = player_info {
            player_pos = p_pos;
            let to_player = p_pos - tf.translation;
            dist_to_player = to_player.length();

            let forward = Vec2::new(phys.facing_yaw.sin(), phys.facing_yaw.cos());
            let dir_xz = Vec2::new(to_player.x, to_player.z).normalize_or_zero();
            let in_fov = forward.dot(dir_xz) > -0.15 || dist_to_player < 4.0;
            let sight_mult = match stance {
                PlayerStance::Standing => 1.0,
                PlayerStance::Crouching => 0.72 * sb.crouch_detection_mult,
                PlayerStance::Crawling => 0.50 * sb.crouch_detection_mult,
            };

            if dist_to_player <= spec.sight_range * sight_mult
                && in_fov
                && has_voxel_los(
                    &world,
                    tf.translation + Vec3::Y * (phys.height * 0.85),
                    p_pos + Vec3::Y * 1.4,
                )
            {
                sees_player = true;
            }
            if noise_factor > 0.01 && dist_to_player <= spec.hearing_range * noise_factor {
                hears_player = true;
            }
        }

        // State transitions by disposition
        match spec.disposition {
            MobDisposition::Passive => {
                if ai.state == MobAiState::Flee && ai.state_timer <= 0.0 {
                    ai.state = MobAiState::Idle;
                    ai.state_timer = 2.0 + ai.next_rand() * 3.0;
                }
            }
            MobDisposition::Skittish => {
                if *game_mode == GameMode::Survival
                    && ((sees_player && dist_to_player < 8.0)
                        || (hears_player && dist_to_player < 12.0))
                {
                    if ai.state != MobAiState::Flee {
                        ai.state = MobAiState::Flee;
                        ai.state_timer = 4.0 + ai.next_rand() * 2.5;
                    }
                    let away = (tf.translation - player_pos).normalize_or_zero();
                    ai.target_pos = tf.translation + Vec3::new(away.x, 0.0, away.z) * 14.0;
                } else if ai.state == MobAiState::Flee && ai.state_timer <= 0.0 {
                    ai.state = MobAiState::Idle;
                    ai.state_timer = 2.0 + ai.next_rand() * 2.0;
                }
            }
            MobDisposition::Neutral => {
                let aggro = can_aggro_player && ai.provoked_timer > 0.0 && dist_to_player < 28.0;
                if aggro
                    && !matches!(
                        ai.state,
                        MobAiState::Chase | MobAiState::AttackWindup | MobAiState::AttackCooldown
                    )
                {
                    ai.state = MobAiState::Chase;
                    ai.state_timer = 1.0;
                } else if !aggro
                    && matches!(
                        ai.state,
                        MobAiState::Chase | MobAiState::AttackWindup | MobAiState::AttackCooldown
                    )
                {
                    ai.state = MobAiState::ReturnHome;
                    ai.state_timer = 5.0;
                }
            }
            MobDisposition::Hostile => {
                if can_aggro_player {
                    // Goblins briefly flee when critically wounded (< 25% HP)
                    let goblin_low_hp = matches!(mob.kind, MobKind::Enemy(s) if s.family() == EnemyFamily::Goblin)
                        && mob.health < mob.max_health * 0.25;

                    if goblin_low_hp && dist_to_player < 16.0 {
                        ai.state = MobAiState::Flee;
                        ai.state_timer = 3.0;
                        let away = (tf.translation - player_pos).normalize_or_zero();
                        ai.target_pos = tf.translation + Vec3::new(away.x, 0.0, away.z) * 14.0;
                    } else if sees_player || ai.provoked_timer > 0.0 {
                        if !matches!(
                            ai.state,
                            MobAiState::Chase
                                | MobAiState::AttackWindup
                                | MobAiState::AttackCooldown
                        ) {
                            ai.state = MobAiState::Chase;
                            ai.state_timer = 1.0;
                        }
                    } else if hears_player
                        && matches!(ai.state, MobAiState::Idle | MobAiState::Wander)
                    {
                        ai.state = MobAiState::Suspicious;
                        ai.target_pos = player_pos;
                        ai.state_timer = 3.2;
                    }

                    // Leash check: stop chasing if player runs far away
                    if ai.state == MobAiState::Chase && dist_to_player > 36.0 {
                        ai.state = MobAiState::ReturnHome;
                        ai.state_timer = 6.0;
                    }
                } else if matches!(
                    ai.state,
                    MobAiState::Chase
                        | MobAiState::AttackWindup
                        | MobAiState::AttackCooldown
                        | MobAiState::Suspicious
                ) {
                    ai.state = MobAiState::Idle;
                    ai.state_timer = 2.0;
                }
            }
        }

        // Execute current state steering & actions
        match ai.state {
            MobAiState::Idle => {
                phys.desired_velocity_xz = Vec2::ZERO;
                if ai.state_timer <= 0.0 {
                    let r = ai.next_rand();
                    if r < 0.30
                        && matches!(
                            spec.disposition,
                            MobDisposition::Passive | MobDisposition::Skittish
                        )
                    {
                        ai.state = MobAiState::Graze;
                        ai.state_timer = 2.5 + ai.next_rand() * 3.0;
                    } else if r < 0.82 {
                        let angle = ai.next_rand() * std::f32::consts::TAU;
                        let dist = 4.0 + ai.next_rand() * 7.0;
                        ai.target_pos =
                            mob.home_pos + Vec3::new(angle.sin() * dist, 0.0, angle.cos() * dist);
                        ai.state = MobAiState::Wander;
                        ai.state_timer = 3.5 + ai.next_rand() * 4.0;
                    } else {
                        ai.state_timer = 1.8 + ai.next_rand() * 2.5;
                    }
                }
            }
            MobAiState::Graze => {
                phys.desired_velocity_xz = Vec2::ZERO;
                if ai.state_timer <= 0.0 {
                    ai.state = MobAiState::Idle;
                    ai.state_timer = 1.5 + ai.next_rand() * 2.0;
                }
            }
            MobAiState::Wander | MobAiState::ReturnHome => {
                let to_target = Vec2::new(
                    ai.target_pos.x - tf.translation.x,
                    ai.target_pos.z - tf.translation.z,
                );
                if to_target.length() < 1.2 || ai.state_timer <= 0.0 || phys.blocked_horizontally {
                    ai.state = MobAiState::Idle;
                    ai.state_timer = 1.5 + ai.next_rand() * 3.0;
                    phys.desired_velocity_xz = Vec2::ZERO;
                } else {
                    let dir = to_target.normalize();
                    if is_safe_step_ahead(
                        &world,
                        tf.translation,
                        dir,
                        mob.kind.is_aquatic(),
                        mob.kind.is_aerial(),
                    ) {
                        phys.facing_yaw = turn_toward(phys.facing_yaw, dir, dt, 5.5);
                        phys.desired_velocity_xz = dir * spec.walk_speed;
                    } else {
                        ai.state = MobAiState::Idle;
                        ai.state_timer = 1.2;
                        phys.desired_velocity_xz = Vec2::ZERO;
                    }
                }
            }
            MobAiState::Suspicious => {
                let to_sound = Vec2::new(
                    ai.target_pos.x - tf.translation.x,
                    ai.target_pos.z - tf.translation.z,
                );
                let dir = to_sound.normalize_or_zero();
                phys.facing_yaw = turn_toward(phys.facing_yaw, dir, dt, 6.5);
                phys.desired_velocity_xz = if to_sound.length() > 2.0 {
                    dir * (spec.walk_speed * 0.85)
                } else {
                    Vec2::ZERO
                };
                if ai.state_timer <= 0.0 {
                    ai.state = MobAiState::Idle;
                    ai.state_timer = 1.5;
                }
            }
            MobAiState::Flee => {
                let to_target = Vec2::new(
                    ai.target_pos.x - tf.translation.x,
                    ai.target_pos.z - tf.translation.z,
                );
                let dir = to_target.normalize_or_zero();
                phys.facing_yaw = turn_toward(phys.facing_yaw, dir, dt, 9.0);
                phys.desired_velocity_xz = dir * spec.run_speed;
                if ai.state_timer <= 0.0 {
                    ai.state = MobAiState::Idle;
                    ai.state_timer = 2.0;
                }
            }
            MobAiState::Chase => {
                let to_player = Vec2::new(
                    player_pos.x - tf.translation.x,
                    player_pos.z - tf.translation.z,
                );
                let dir = to_player.normalize_or_zero();
                phys.facing_yaw = turn_toward(phys.facing_yaw, dir, dt, 8.5);
                if dist_to_player <= spec.attack_range {
                    ai.state = MobAiState::AttackWindup;
                    ai.state_timer = ai.attack_windup_duration;
                    ai.attack_did_hit = false;
                    phys.desired_velocity_xz = Vec2::ZERO;
                } else {
                    phys.desired_velocity_xz = dir * spec.run_speed;
                }
            }
            MobAiState::AttackWindup => {
                let to_player = Vec2::new(
                    player_pos.x - tf.translation.x,
                    player_pos.z - tf.translation.z,
                );
                phys.facing_yaw =
                    turn_toward(phys.facing_yaw, to_player.normalize_or_zero(), dt, 10.0);
                phys.desired_velocity_xz = Vec2::ZERO;
                if ai.state_timer <= 0.0 {
                    if can_aggro_player
                        && !ai.attack_did_hit
                        && dist_to_player <= spec.attack_range + 0.65
                        && has_voxel_los(
                            &world,
                            tf.translation + Vec3::Y * (phys.height * 0.85),
                            player_pos + Vec3::Y * 1.2,
                        )
                        && let Some(ref mut v) = vitals
                    {
                        let armor_def = player_inv
                            .as_deref()
                            .map_or(0.0, |inv| inv.total_armor_defense());
                        let heavy_bonus = if player_inv
                            .as_deref()
                            .is_some_and(|inv| inv.chestplate_slot.is_some())
                        {
                            sb.heavy_armor_defense_flat
                        } else {
                            0.0
                        };
                        let defense =
                            attrs.defense as f32 + armor_def + sb.defense_flat + heavy_bonus;
                        let mitigated = ((spec.attack_damage * (100.0 / (100.0 + defense * 6.0)))
                            * (1.0 - sb.incoming_damage_reduction))
                            .max(1.0);
                        v.health = (v.health - mitigated).max(0.0);
                        // Survival armor, gloves, and cloak durability wear when taking mob damage
                        let armor_save_roll = ((ai.next_rand_u32() % 1000) as f32) / 1000.0;
                        if *game_mode == GameMode::Survival
                            && !(sb.tool_wear_save_chance > 0.0
                                && armor_save_roll < sb.tool_wear_save_chance)
                            && let Some(ref mut inv) = player_inv
                        {
                            let wear = (mitigated / 6.0).ceil().clamp(1.0, 4.0) as u16;
                            for broken in inv.damage_equipped_armor(wear) {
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
                        if let MobKind::Animal(animal) = mob.kind {
                            commands.trigger(crate::audio::EntityAudioEvent::AnimalAttack {
                                kind: animal,
                                position: tf.translation + Vec3::Y * (phys.height * 0.6),
                            });
                        } else if let MobKind::Enemy(subrace) = mob.kind {
                            commands.trigger(crate::audio::EntityAudioEvent::EnemyAttack {
                                family: subrace.family(),
                                position: tf.translation + Vec3::Y * (phys.height * 0.65),
                            });
                        } else if let MobKind::Npc(subrace) = mob.kind {
                            commands.trigger(crate::audio::PlayerVoiceEvent::NpcAttack {
                                voice: mob.voice,
                                race: subrace.rig_race(),
                                position: tf.translation + Vec3::Y * (phys.height * 0.8),
                            });
                        }
                        if v.health <= 0.0 {
                            commands.trigger(crate::audio::PlayerVoiceEvent::Death);
                        } else {
                            commands.trigger(crate::audio::PlayerVoiceEvent::Hurt);
                        }
                        if let Some(ref mut j) = journal {
                            j.record_damage_taken(mitigated);
                        }
                        if let Some((_, ref mut p_motion)) = player_entry {
                            let kb_res = (1.0
                                - (attrs.knockback_resistance + sb.knockback_resistance))
                                .clamp(0.1, 1.0);
                            let kb_dir = to_player.normalize_or_zero();
                            p_motion.velocity.x += kb_dir.x * 5.2 * kb_res;
                            p_motion.velocity.z += kb_dir.y * 5.2 * kb_res;
                            p_motion.velocity.y = p_motion.velocity.y.max(3.2 * kb_res);
                            p_motion.grounded = false;
                        }
                        ai.attack_did_hit = true;
                    }
                    ai.state = MobAiState::AttackCooldown;
                    ai.state_timer = spec.attack_cooldown;
                }
            }
            MobAiState::AttackCooldown => {
                let to_player = Vec2::new(
                    player_pos.x - tf.translation.x,
                    player_pos.z - tf.translation.z,
                );
                phys.facing_yaw =
                    turn_toward(phys.facing_yaw, to_player.normalize_or_zero(), dt, 6.0);
                phys.desired_velocity_xz = Vec2::ZERO;
                if ai.state_timer <= 0.0 {
                    ai.state = MobAiState::Chase;
                }
            }
        }
    }
}
