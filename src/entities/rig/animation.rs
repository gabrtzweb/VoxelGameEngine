use super::*;
use bevy::prelude::*;

use super::super::{
    ai::MobAi,
    physics::{Mob, MobPhysics},
};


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
