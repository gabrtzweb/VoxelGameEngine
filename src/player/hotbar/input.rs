use super::*;
use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*};

use crate::gameplay::SelectedVoxel;
use crate::player::InspectorInteraction;
use crate::player::inventory::PlayerInventory;

pub(super) fn handle_hotbar_input(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    inspector: Option<Res<InspectorInteraction>>,
    player_query: Query<&Transform, With<crate::player::Player>>,
    camera_query: Query<&Transform, With<crate::player::PlayerCamera>>,
    mut hotbar: ResMut<Hotbar>,
    mut player_inv: Option<ResMut<PlayerInventory>>,
    mut selected: ResMut<SelectedVoxel>,
) {
    if menu_state.is_some_and(|s| *s.get() != crate::menu::MenuState::None)
        || inspector.is_some_and(|i| i.active)
    {
        return;
    }

    if let Some(ref c) = control_settings {
        for (idx, action) in HOTBAR_INPUT_ACTIONS.iter().enumerate() {
            if c.is_action_just_pressed(*action, &keyboard, &mouse) {
                hotbar.active_slot = idx;
            }
        }
    } else {
        let digit_keys = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
            KeyCode::Digit8,
            KeyCode::Digit9,
        ];
        for (idx, key) in digit_keys.iter().enumerate() {
            if keyboard.just_pressed(*key) {
                hotbar.active_slot = idx;
            }
        }
    }

    // When holding Zoom, mouse wheel scroll adjusts zoom level instead of cycling hotbar
    let is_zooming = control_settings
        .as_ref()
        .map_or(keyboard.pressed(KeyCode::KeyZ), |c| {
            c.is_action_pressed(crate::core::InputAction::Zoom, &keyboard, &mouse)
        });

    if !is_zooming {
        let scroll = mouse_scroll.delta.y;
        if scroll > 0.05 {
            // Scroll up = previous slot
            hotbar.active_slot = (hotbar.active_slot + HOTBAR_SLOT_COUNT - 1) % HOTBAR_SLOT_COUNT;
        } else if scroll < -0.05 {
            // Scroll down = next slot
            hotbar.active_slot = (hotbar.active_slot + 1) % HOTBAR_SLOT_COUNT;
        }
    }

    // Drop item key clears the active hotbar slot and tosses a 3D item drop into the world
    let is_drop = control_settings
        .as_ref()
        .map_or(keyboard.just_pressed(KeyCode::KeyQ), |c| {
            c.is_action_just_pressed(crate::core::InputAction::DropItem, &keyboard, &mouse)
        });
    if is_drop {
        let active = hotbar.active_slot;
        if let Some(dropped_voxel) = hotbar.slots[active] {
            let dropped_dur = hotbar.durabilities[active];
            hotbar.consume_active(1);
            let spawn_pos = player_query
                .iter()
                .next()
                .map_or(Vec3::new(0.0, 20.0, 0.0), |t| {
                    t.translation + Vec3::Y * 1.38
                });
            let forward = camera_query
                .iter()
                .next()
                .map_or(Vec3::NEG_Z, |c| *c.forward());
            let throw_dir =
                Vec3::new(forward.x, forward.y.max(-0.15) + 0.22, forward.z).normalize_or_zero();
            commands.trigger(crate::audio::GameplaySfxEvent::ItemDrop);
            commands.trigger(crate::gameplay::SpawnItemDropEvent {
                position: spawn_pos + throw_dir * 0.45,
                velocity: throw_dir * 5.8 + Vec3::Y * 1.4,
                voxel: dropped_voxel,
                pickup_delay: 1.35,
                durability: dropped_dur,
            });
        }
    }

    // Quick-swap active main-hand slot with off-hand slot (default E in gameplay, disabled in menus)
    let is_swap_hands = control_settings
        .as_ref()
        .map_or(keyboard.just_pressed(KeyCode::KeyE), |c| {
            c.is_action_just_pressed(crate::core::InputAction::SwapHands, &keyboard, &mouse)
        });
    if is_swap_hands && let Some(ref mut inv) = player_inv {
        let active = hotbar.active_slot;
        let hb = &mut *hotbar;
        let inv_ref = &mut **inv;
        std::mem::swap(&mut hb.slots[active], &mut inv_ref.offhand_slot);
        std::mem::swap(&mut hb.counts[active], &mut inv_ref.offhand_count);
        std::mem::swap(
            &mut hb.durabilities[active],
            &mut inv_ref.offhand_durability,
        );
    }

    let active = hotbar.active_slot;
    selected.0 = hotbar.slots[active];
}
