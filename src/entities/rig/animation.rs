use super::*;
use bevy::prelude::*;

use super::super::{
    ai::MobAi,
    physics::{Mob, MobPhysics},
    species::{AnimalKind, EnemyFamily, MobKind},
};

/// Animates articulated wildlife bones, legacy enemy/NPC rigs, hit-flash, and overhead health bars.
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
        if !phys.in_sim_range {
            continue;
        }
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
            if !rig.mesh_entities.is_empty() {
                for &part_entity in &rig.mesh_entities {
                    if let Ok(mut mm) = part_mat_q.get_mut(part_entity) {
                        mm.0 = target_mat.clone();
                    }
                }
            } else {
                for part_entity in [rig.body, rig.head]
                    .into_iter()
                    .chain(rig.limbs.iter().map(|(e, _)| *e))
                {
                    if let Ok(mut mm) = part_mat_q.get_mut(part_entity) {
                        mm.0 = target_mat.clone();
                    }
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
                let to_cam =
                    Vec2::new(cpos.x - mob_tf.translation.x, cpos.z - mob_tf.translation.z);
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
        let phase = mob.home_pos.x * 1.37 + mob.home_pos.z * 0.73;
        let swing = phys.walk_cycle.sin() * 0.62 * speed_ratio;
        let idle_breath = (t * 2.2 + phase).sin() * 0.012;

        if rig.uses_model_rig {
            let is_aerial = mob.kind.is_aerial();
            let is_aquatic = mob.kind.is_aquatic();
            let is_hovering = mob.kind.is_hovering();
            let is_slime =
                matches!(mob.kind, MobKind::Enemy(s) if s.family() == EnemyFamily::Slime);
            let is_turtle = matches!(mob.kind, MobKind::Animal(AnimalKind::Turtle));
            let is_croc = matches!(mob.kind, MobKind::Animal(AnimalKind::Crocodile));
            let is_insect = matches!(mob.kind, MobKind::Animal(a) if a.is_insect() || a == AnimalKind::Crab);
            let graze_pitch = if ai.is_grazing() { -0.45 } else { 0.0 };
            let swim_wave = (t * (3.2 + speed_ratio * 4.5) + phase).sin();
            let attack_arm_pitch = ai.attack_arm_pitch();

            for (idx, &(bone_entity, role, rest)) in rig.animated_bones.iter().enumerate() {
                let Ok(mut btf) = part_tf_q.get_mut(bone_entity) else {
                    continue;
                };
                match role {
                    BoneRole::Body => {
                        if is_slime {
                            let idle_squash = (t * 2.8 + phase).sin() * 0.045;
                            let hop = (phys.walk_cycle * 1.15).sin().abs() * speed_ratio.min(1.2);
                            let sy = (1.0 + hop * 0.24 - idle_squash).clamp(0.76, 1.32);
                            let sxz = 1.0 / sy.sqrt();
                            btf.translation = rest.translation + Vec3::Y * (hop * 0.14);
                            btf.scale = rest.scale * Vec3::new(sxz, sy, sxz);
                            btf.rotation = rest.rotation * Quat::from_rotation_x(hurt_wobble);
                        } else if is_hovering {
                            let float_bob = (t * 2.4 + phase).sin() * 0.075;
                            let chase_lean = -0.15 * speed_ratio.min(1.0);
                            btf.translation = rest.translation + Vec3::Y * float_bob;
                            btf.rotation = rest.rotation
                                * Quat::from_rotation_x(chase_lean + hurt_wobble);
                        } else {
                            let bob = if is_aquatic {
                                swim_wave * 0.015
                            } else {
                                idle_breath * 0.5 + swing.abs() * 0.015
                            };
                            btf.translation = rest.translation + Vec3::Y * bob;
                            btf.rotation = rest.rotation
                                * Quat::from_rotation_x(hurt_wobble)
                                * if is_aquatic {
                                    Quat::from_rotation_y(swim_wave * 0.05 * (0.3 + speed_ratio))
                                } else {
                                    Quat::IDENTITY
                                };
                        }
                    }
                    BoneRole::Head | BoneRole::Neck => {
                        let head_bob = (t * 1.8 + phase).sin() * 0.04;
                        let pitch = graze_pitch + head_bob + hurt_wobble * 0.4;
                        let yaw = if is_aquatic {
                            swim_wave * 0.06
                        } else {
                            (t * 0.7 + phase).sin() * 0.08 * (1.0 - speed_ratio.min(1.0))
                        };
                        btf.rotation = rest.rotation * Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
                    }
                    BoneRole::Jaw => {
                        let chomp = ((t * 2.4 + phase).sin() * 0.5 + 0.5) * 0.12;
                        btf.rotation = rest.rotation * Quat::from_rotation_x(-chomp);
                    }
                    BoneRole::Tail => {
                        let wag = if is_aquatic {
                            swim_wave * (0.24 + speed_ratio * 0.22)
                        } else {
                            (t * 3.0 + phase).sin() * 0.18 + swing * 0.25
                        };
                        btf.rotation = rest.rotation * Quat::from_rotation_y(wag);
                    }
                    BoneRole::TailFin => {
                        let wag = (t * (3.6 + speed_ratio * 4.5) + phase - 0.7).sin()
                            * (0.28 + speed_ratio * 0.25);
                        btf.rotation = rest.rotation * Quat::from_rotation_y(wag);
                    }
                    BoneRole::LeftWing => {
                        let flap = if is_aerial {
                            (t * 11.5 + phase).sin() * 0.65
                        } else if !phys.grounded {
                            (t * 16.0).sin().abs() * 0.85
                        } else {
                            speed_ratio * 0.10
                        };
                        btf.rotation = rest.rotation * Quat::from_rotation_z(flap);
                    }
                    BoneRole::RightWing => {
                        let flap = if is_aerial {
                            (t * 11.5 + phase).sin() * 0.65
                        } else if !phys.grounded {
                            (t * 16.0).sin().abs() * 0.85
                        } else {
                            speed_ratio * 0.10
                        };
                        btf.rotation = rest.rotation * Quat::from_rotation_z(-flap);
                    }
                    BoneRole::LeftFin => {
                        let stroke = (t * (2.8 + speed_ratio * 3.0) + phase).sin() * 0.22;
                        btf.rotation = rest.rotation * Quat::from_rotation_z(stroke);
                    }
                    BoneRole::RightFin => {
                        let stroke = (t * (2.8 + speed_ratio * 3.0) + phase).sin() * 0.22;
                        btf.rotation = rest.rotation * Quat::from_rotation_z(-stroke);
                    }
                    BoneRole::LeftArm => {
                        let idle_roll = 0.03 + (t * 2.1 + phase).sin() * 0.025;
                        let pitch = if attack_arm_pitch.abs() > 0.01 {
                            -attack_arm_pitch * 0.85
                        } else {
                            -swing * 0.85
                        };
                        btf.rotation = rest.rotation
                            * Quat::from_euler(EulerRot::XYZ, pitch, 0.0, idle_roll);
                    }
                    BoneRole::RightArm => {
                        let idle_roll = -0.03 - (t * 2.1 + phase).sin() * 0.025;
                        let pitch = if attack_arm_pitch.abs() > 0.01 {
                            -attack_arm_pitch
                        } else {
                            swing * 0.85
                        };
                        btf.rotation = rest.rotation
                            * Quat::from_euler(EulerRot::XYZ, pitch, 0.0, idle_roll);
                    }
                    BoneRole::LeftLeg | BoneRole::FrontLeftLeg | BoneRole::BackRightLeg => {
                        if is_turtle {
                            let is_front = role == BoneRole::FrontLeftLeg;
                            let paddle = (t * (2.2 + speed_ratio * 2.8) + phase).sin()
                                * (0.20 + speed_ratio * 0.26)
                                * if is_front { 1.0 } else { -0.55 };
                            btf.rotation = rest.rotation * Quat::from_rotation_y(paddle);
                        } else if is_insect {
                            let scuttle = phys.walk_cycle.sin() * 0.14 * speed_ratio;
                            let lift = (phys.walk_cycle.cos() * 0.05 * speed_ratio).max(0.0);
                            let yaw = if role == BoneRole::LeftLeg {
                                scuttle * 0.7
                            } else {
                                -scuttle * 0.6
                            };
                            btf.rotation = rest.rotation
                                * Quat::from_euler(EulerRot::YXZ, yaw, 0.0, lift);
                        } else if is_croc {
                            btf.rotation = rest.rotation * Quat::from_rotation_x(swing * 0.45);
                        } else {
                            btf.rotation = rest.rotation * Quat::from_rotation_x(swing);
                        }
                    }
                    BoneRole::RightLeg | BoneRole::FrontRightLeg | BoneRole::BackLeftLeg => {
                        if is_turtle {
                            let is_front = role == BoneRole::FrontRightLeg;
                            let paddle = (t * (2.2 + speed_ratio * 2.8) + phase).sin()
                                * (0.20 + speed_ratio * 0.26)
                                * if is_front { -1.0 } else { 0.55 };
                            btf.rotation = rest.rotation * Quat::from_rotation_y(paddle);
                        } else if is_insect {
                            let scuttle = phys.walk_cycle.sin() * 0.14 * speed_ratio;
                            let lift = ((-phys.walk_cycle.cos()) * 0.05 * speed_ratio).max(0.0);
                            let yaw = if role == BoneRole::RightLeg {
                                -scuttle * 0.7
                            } else {
                                scuttle * 0.6
                            };
                            btf.rotation = rest.rotation
                                * Quat::from_euler(EulerRot::YXZ, yaw, 0.0, -lift);
                        } else if is_croc {
                            btf.rotation = rest.rotation * Quat::from_rotation_x(-swing * 0.45);
                        } else {
                            btf.rotation = rest.rotation * Quat::from_rotation_x(-swing);
                        }
                    }
                    BoneRole::Tentacle => {
                        let offset = idx as f32 * 0.785;
                        let sway = (t * (2.4 + speed_ratio * 2.2) + phase + offset).sin() * 0.26;
                        btf.rotation = rest.rotation * Quat::from_rotation_x(sway);
                    }
                    BoneRole::Antenna => {
                        let twitch = (t * 6.5 + phase + idx as f32).sin() * 0.12;
                        btf.rotation = rest.rotation * Quat::from_rotation_x(twitch);
                    }
                    BoneRole::None => {}
                }
            }
            continue;
        }

        // Legacy Enemy / NPC rig animation
        if let Ok(mut btf) = part_tf_q.get_mut(rig.body) {
            btf.translation.y = rig.base_body_y + idle_breath + swing.abs() * 0.03;
            btf.rotation = Quat::from_rotation_x(hurt_wobble);
        }

        if let Ok(mut htf) = part_tf_q.get_mut(rig.head) {
            let graze_pitch = if ai.is_grazing() { 0.55 } else { 0.0 };
            htf.translation.y = rig.base_head_y + idle_breath - graze_pitch * 0.14;
            htf.rotation = Quat::from_rotation_x(graze_pitch + hurt_wobble * 0.5);
        }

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
