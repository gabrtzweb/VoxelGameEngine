use super::*;
use bevy::{input::mouse::MouseButton, prelude::*};

use crate::{
    core::{ControlSettings, InputAction},
    menu::{MenuState, theme::palette},
    player::{GameMode, InspectorInteraction, PlayerInventory, PlayerVitals, hotbar::Hotbar},
    world::{Voxel, VoxelWorld, WorldSession},
};

use super::super::SelectedVoxel;

#[derive(Clone, Copy, Debug)]
pub struct ActiveFoodBuff {
    pub voxel: Voxel,
    pub buff: ConsumableBuff,
    pub remaining_secs: f32,
    pub total_secs: f32,
}

#[derive(Resource, Default, Debug, Clone)]
pub struct ActiveConsumableBuffs {
    pub slots: Vec<ActiveFoodBuff>,
}

impl ActiveConsumableBuffs {
    pub fn apply(&mut self, voxel: Voxel, buff: ConsumableBuff, duration_secs: f32) {
        if matches!(buff, ConsumableBuff::None) || duration_secs <= 0.0 {
            return;
        }
        // Refresh if the same food/drink is already active
        if let Some(existing) = self.slots.iter_mut().find(|b| b.voxel == voxel) {
            existing.remaining_secs = duration_secs;
            existing.total_secs = duration_secs;
            return;
        }
        // Cap at MAX_ACTIVE_FOOD_BUFFS (Enshrouded-style 3 slots): replace shortest remaining slot
        if self.slots.len() >= MAX_ACTIVE_FOOD_BUFFS
            && let Some((min_idx, _)) = self
                .slots
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.remaining_secs.total_cmp(&b.1.remaining_secs))
        {
            self.slots.remove(min_idx);
        }
        self.slots.push(ActiveFoodBuff {
            voxel,
            buff,
            remaining_secs: duration_secs,
            total_secs: duration_secs,
        });
    }

    pub fn clear(&mut self) {
        self.slots.clear();
    }

    pub fn bonus_max_health(&self) -> f32 {
        self.slots
            .iter()
            .map(|b| match b.buff {
                ConsumableBuff::MaxHealth(v) => v,
                _ => 0.0,
            })
            .sum()
    }

    pub fn bonus_max_stamina(&self) -> f32 {
        self.slots
            .iter()
            .map(|b| match b.buff {
                ConsumableBuff::MaxStamina(v) => v,
                _ => 0.0,
            })
            .sum()
    }

    pub fn bonus_max_mana(&self) -> f32 {
        self.slots
            .iter()
            .map(|b| match b.buff {
                ConsumableBuff::MaxMana(v) => v,
                _ => 0.0,
            })
            .sum()
    }

    pub fn bonus_mana_regen(&self) -> f32 {
        self.slots
            .iter()
            .map(|b| match b.buff {
                ConsumableBuff::ManaRegen(v) => v,
                _ => 0.0,
            })
            .sum()
    }

    pub fn stamina_regen_multiplier(&self) -> f32 {
        let mut mul = 1.0f32;
        for b in &self.slots {
            match b.buff {
                ConsumableBuff::StaminaRegen(v) => mul += v,
                ConsumableBuff::Poisoned => mul *= 0.65,
                _ => {}
            }
        }
        mul.max(0.3)
    }

    pub fn mining_speed_multiplier(&self) -> f32 {
        let mut mul = 1.0f32;
        for b in &self.slots {
            if let ConsumableBuff::MiningSpeed(v) = b.buff {
                mul += v;
            }
        }
        mul
    }

    pub fn move_speed_multiplier(&self) -> f32 {
        let mut mul = 1.0f32;
        for b in &self.slots {
            if let ConsumableBuff::MoveSpeed(v) = b.buff {
                mul += v;
            }
        }
        mul
    }

    pub fn cold_resist_bonus(&self) -> f32 {
        self.slots
            .iter()
            .map(|b| match b.buff {
                ConsumableBuff::ColdResist(v) => v,
                _ => 0.0,
            })
            .sum::<f32>()
            .min(0.60)
    }

    pub fn heat_resist_bonus(&self) -> f32 {
        self.slots
            .iter()
            .map(|b| match b.buff {
                ConsumableBuff::HeatResist(v) => v,
                _ => 0.0,
            })
            .sum::<f32>()
            .min(0.60)
    }

    pub fn is_poisoned(&self) -> bool {
        self.slots
            .iter()
            .any(|b| matches!(b.buff, ConsumableBuff::Poisoned))
    }
}

#[derive(Resource, Default, Debug)]
pub struct ConsumingState {
    pub active_voxel: Option<Voxel>,
    pub using_offhand: bool,
    pub progress: f32,
}

#[derive(Component)]
struct ConsumeProgressBarRoot;

#[derive(Component)]
struct ConsumeProgressBarFill;

pub struct ConsumablesPlugin;

impl Plugin for ConsumablesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveConsumableBuffs>()
            .init_resource::<ConsumingState>()
            .add_systems(Startup, setup_consume_progress_bar)
            .add_systems(
                Update,
                (
                    tick_active_food_buffs,
                    update_consumable_eating,
                    update_consume_progress_bar,
                ),
            );
    }
}

fn setup_consume_progress_bar(mut commands: Commands) {
    commands
        .spawn((
            ConsumeProgressBarRoot,
            Node {
                position_type: PositionType::Absolute,
                left: percent(50.0),
                top: percent(50.0),
                margin: UiRect {
                    left: px(-24.0),
                    top: px(18.0),
                    ..default()
                },
                width: px(48.0),
                height: px(5.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.85)),
            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
            Visibility::Hidden,
            GlobalZIndex(120),
        ))
        .with_children(|bar| {
            bar.spawn((
                ConsumeProgressBarFill,
                Node {
                    width: percent(0.0),
                    height: percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.92, 0.72, 0.28)),
            ));
        });
}

fn tick_active_food_buffs(
    time: Res<Time>,
    menu_state: Option<Res<State<MenuState>>>,
    world_session: Option<Res<WorldSession>>,
    mut buffs: ResMut<ActiveConsumableBuffs>,
    mut vitals: Option<ResMut<PlayerVitals>>,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active) {
        if !buffs.slots.is_empty() {
            buffs.clear();
        }
        return;
    }
    let is_paused = menu_state.as_ref().is_some_and(|s| {
        matches!(
            *s.get(),
            MenuState::Pause
                | MenuState::Settings
                | MenuState::Controls
                | MenuState::MainMenu
                | MenuState::RaceSelection
                | MenuState::Loading
        )
    });
    if is_paused {
        return;
    }

    let dt = time.delta_secs();
    if dt <= 0.0 || buffs.slots.is_empty() {
        return;
    }

    // Mild poison DoT (non-lethal: stops at 5 HP)
    if buffs.is_poisoned()
        && let Some(ref mut v) = vitals
    {
        v.health = (v.health - 1.5 * dt).max(5.0);
    }

    for slot in &mut buffs.slots {
        slot.remaining_secs -= dt;
    }
    buffs.slots.retain(|s| s.remaining_secs > 0.0);
}

fn is_plantable_on_target(
    voxel: Voxel,
    target: Option<&super::super::CurrentTarget>,
    world: Option<&VoxelWorld>,
) -> bool {
    let Some(hit) = target.and_then(|t| t.hit) else {
        return false;
    };
    let Some(w) = world else {
        return false;
    };
    let existing = w.get_voxel(hit.hit_voxel);
    if super::super::crops::seed_to_crop(voxel).is_some() {
        return hit.face_normal == IVec3::Y
            && existing.is_some_and(super::super::crops::is_tilled_soil);
    }
    if voxel == Voxel::CraftCocoaBeans {
        return hit.face_normal.y == 0 && existing == Some(Voxel::MahoganyLog);
    }
    if voxel == Voxel::DropCoconut {
        return hit.face_normal == IVec3::NEG_Y
            && matches!(existing, Some(Voxel::PalmLeaves | Voxel::PalmLog));
    }
    false
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_consumable_eating(
    mut commands: Commands,
    time: Res<Time>,
    (mouse_buttons, keyboard_input, controls): (
        Res<ButtonInput<MouseButton>>,
        Res<ButtonInput<KeyCode>>,
        Res<ControlSettings>,
    ),
    (menu_state, world_session, inspector, game_mode): (
        Res<State<MenuState>>,
        Option<Res<WorldSession>>,
        Res<InspectorInteraction>,
        Res<GameMode>,
    ),
    (world, current_target, player_xp): (
        Option<Res<VoxelWorld>>,
        Option<Res<super::super::CurrentTarget>>,
        Option<Res<crate::player::PlayerExperience>>,
    ),
    player_q: Query<&Transform, With<crate::player::Player>>,
    (mut selected, mut hotbar, mut player_inv, mut vitals, mut buffs, mut consuming): (
        ResMut<SelectedVoxel>,
        Option<ResMut<Hotbar>>,
        Option<ResMut<PlayerInventory>>,
        Option<ResMut<PlayerVitals>>,
        ResMut<ActiveConsumableBuffs>,
        ResMut<ConsumingState>,
    ),
    mut sfx_timer: Local<f32>,
) {
    if *menu_state.get() != MenuState::None
        || !world_session.as_ref().is_some_and(|s| s.is_active)
        || inspector.active
        || *game_mode == GameMode::Spectator
    {
        if consuming.active_voxel.is_some() || consuming.progress != 0.0 {
            consuming.active_voxel = None;
            consuming.progress = 0.0;
        }
        *sfx_timer = 0.0;
        return;
    }

    let rmb_held = controls.is_action_pressed(
        InputAction::SecondaryAction,
        &keyboard_input,
        &mouse_buttons,
    );
    if !rmb_held {
        if consuming.active_voxel.is_some() || consuming.progress != 0.0 {
            consuming.active_voxel = None;
            consuming.progress = 0.0;
        }
        *sfx_timer = 0.0;
        return;
    }

    // Check main hand first, then off-hand for a consumable item
    let offhand_voxel = player_inv.as_ref().and_then(|inv| inv.offhand_slot);
    let (candidate, using_offhand) = match selected.0 {
        Some(v) if consumable_spec(v).is_some() => (Some(v), false),
        _ => match offhand_voxel {
            Some(ov) if consumable_spec(ov).is_some() => (Some(ov), true),
            _ => (None, false),
        },
    };

    let Some(voxel) = candidate else {
        if consuming.active_voxel.is_some() || consuming.progress != 0.0 {
            consuming.active_voxel = None;
            consuming.progress = 0.0;
        }
        return;
    };
    let Some(spec) = consumable_spec(voxel) else {
        if consuming.active_voxel.is_some() || consuming.progress != 0.0 {
            consuming.active_voxel = None;
            consuming.progress = 0.0;
        }
        return;
    };

    if is_plantable_on_target(voxel, current_target.as_deref(), world.as_deref()) {
        if consuming.active_voxel.is_some() || consuming.progress != 0.0 {
            consuming.active_voxel = None;
            consuming.progress = 0.0;
        }
        return;
    }

    if consuming.active_voxel != Some(voxel) || consuming.using_offhand != using_offhand {
        consuming.active_voxel = Some(voxel);
        consuming.using_offhand = using_offhand;
        consuming.progress = 0.0;
        *sfx_timer = 0.0;
    }

    let duration = spec.consume_secs.max(0.25);
    consuming.progress = (consuming.progress + time.delta_secs() / duration).min(1.0);

    if consuming.progress < 1.0 {
        *sfx_timer -= time.delta_secs();
        if *sfx_timer <= 0.0 {
            *sfx_timer = 0.34;
            match spec.category {
                ConsumableCategory::Food => {
                    commands.trigger(crate::audio::GameplaySfxEvent::EatTick);
                }
                ConsumableCategory::Drink => {
                    commands.trigger(crate::audio::GameplaySfxEvent::DrinkTick);
                }
            }
        }
    }

    if consuming.progress >= 1.0 {
        consuming.progress = 0.0;
        consuming.active_voxel = None;
        *sfx_timer = 0.0;
        match spec.category {
            ConsumableCategory::Food => {
                commands.trigger(crate::audio::GameplaySfxEvent::EatFinish);
            }
            ConsumableCategory::Drink => {
                commands.trigger(crate::audio::GameplaySfxEvent::DrinkFinish);
            }
        }

        let sb = player_xp.as_deref().map(|x| x.bonuses).unwrap_or_default();
        // Apply nutrition, healing, thermal shift, and timed Enshrouded-style buff
        if let Some(ref mut v) = vitals {
            v.hunger = (v.hunger + spec.hunger * sb.food_restore_mult).clamp(0.0, 100.0);
            v.thirst = (v.thirst + spec.thirst * sb.food_restore_mult).clamp(0.0, 100.0);
            if spec.heal > 0.0 {
                v.health = (v.health + spec.heal * sb.food_restore_mult).min(v.max_health);
            } else if spec.heal < 0.0 {
                v.health = (v.health + spec.heal).max(5.0);
            }
            v.temperature = (v.temperature + spec.thermal).clamp(0.0, 100.0);
        }
        buffs.apply(
            voxel,
            spec.buff,
            spec.buff_duration_secs * sb.food_buff_duration_mult,
        );

        // Consume 1 item in Survival and return empty bowl/bottle if applicable
        if *game_mode == GameMode::Survival {
            if using_offhand {
                if let Some(ref mut inv) = player_inv {
                    if inv.offhand_count <= 1 {
                        inv.offhand_slot = None;
                        inv.offhand_count = 0;
                    } else {
                        inv.offhand_count -= 1;
                    }
                }
            } else if let Some(ref mut hb) = hotbar {
                hb.consume_active(1);
                selected.0 = hb.slots[hb.active_slot];
            }

            if let Some(container) = spec.return_container {
                let stored = player_inv
                    .as_mut()
                    .is_some_and(|inv| inv.add_item(container));
                if !stored && let Some(ptf) = player_q.iter().next() {
                    commands.trigger(super::super::SpawnItemDropEvent {
                        voxel: container,
                        position: ptf.translation + Vec3::Y * 0.9,
                        velocity: Vec3::new(0.0, 2.2, 0.0),
                        pickup_delay: 0.25,
                        durability: None,
                    });
                }
            }
        }
    }
}

fn update_consume_progress_bar(
    consuming: Res<ConsumingState>,
    mut root_q: Query<&mut Visibility, With<ConsumeProgressBarRoot>>,
    mut fill_q: Query<(&mut Node, &mut BackgroundColor), With<ConsumeProgressBarFill>>,
) {
    let Ok(mut vis) = root_q.single_mut() else {
        return;
    };
    if let Some(voxel) = consuming.active_voxel
        && consuming.progress > 0.02
    {
        *vis = Visibility::Visible;
        if let Ok((mut node, mut bg)) = fill_q.single_mut() {
            node.width = percent((consuming.progress * 100.0).clamp(0.0, 100.0));
            let is_drink =
                consumable_spec(voxel).is_some_and(|s| s.category == ConsumableCategory::Drink);
            bg.0 = if is_drink {
                Color::srgb(0.32, 0.74, 0.94)
            } else {
                Color::srgb(0.92, 0.72, 0.28)
            };
        }
    } else if *vis != Visibility::Hidden {
        *vis = Visibility::Hidden;
    }
}
