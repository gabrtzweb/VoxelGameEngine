pub mod input;
pub mod ui;

use input::*;
use ui::*;

use bevy::prelude::*;

use crate::world::Voxel;

pub const HOTBAR_SLOT_COUNT: usize = 9;

pub const HOTBAR_SLOT_SIZE: f32 = 74.0;
pub const HOTBAR_ICON_SIZE: f32 = 54.0;
pub const HOTBAR_SLOT_GAP: f32 = 1.0;
pub const HOTBAR_OFFHAND_GAP: f32 = 14.0;
pub const HOTBAR_BOTTOM_MARGIN: f32 = 18.0;
pub const KEY_BADGE_HEIGHT: f32 = 20.0;
pub const KEY_BADGE_MIN_WIDTH: f32 = 20.0;
pub(super) const HOTBAR_PRIMARY_WIDTH: f32 =
    HOTBAR_SLOT_COUNT as f32 * HOTBAR_SLOT_SIZE + (HOTBAR_SLOT_COUNT - 1) as f32 * HOTBAR_SLOT_GAP;

pub(super) const KEY_BADGE_BG_NORMAL: Color = Color::srgba(0.07, 0.06, 0.09, 0.94);
pub(super) const KEY_BADGE_BG_SELECTED: Color = Color::srgba(0.50, 0.09, 0.14, 0.98);
pub(super) const KEY_BADGE_BORDER_NORMAL: Color = Color::srgba(0.45, 0.47, 0.52, 0.90);
pub(super) const KEY_BADGE_BORDER_SELECTED: Color = Color::srgba(0.92, 0.93, 0.96, 1.0);
pub(super) const KEY_BADGE_TEXT: Color = Color::srgb(0.92, 0.93, 0.96);

pub(super) const HOTBAR_INPUT_ACTIONS: [crate::core::InputAction; HOTBAR_SLOT_COUNT] = [
    crate::core::InputAction::Hotbar1,
    crate::core::InputAction::Hotbar2,
    crate::core::InputAction::Hotbar3,
    crate::core::InputAction::Hotbar4,
    crate::core::InputAction::Hotbar5,
    crate::core::InputAction::Hotbar6,
    crate::core::InputAction::Hotbar7,
    crate::core::InputAction::Hotbar8,
    crate::core::InputAction::Hotbar9,
];

#[derive(Resource, Debug, Clone)]
pub struct Hotbar {
    pub slots: [Option<Voxel>; HOTBAR_SLOT_COUNT],
    pub counts: [u16; HOTBAR_SLOT_COUNT],
    pub durabilities: [Option<u16>; HOTBAR_SLOT_COUNT],
    pub active_slot: usize,
}

impl Default for Hotbar {
    fn default() -> Self {
        Self {
            slots: [None; HOTBAR_SLOT_COUNT],
            counts: [0u16; HOTBAR_SLOT_COUNT],
            durabilities: [None; HOTBAR_SLOT_COUNT],
            active_slot: 0,
        }
    }
}

impl Hotbar {
    pub fn try_stack_existing(&mut self, voxel: Voxel, mut amount: u16) -> u16 {
        let max_stack = voxel.max_stack_size();
        for i in 0..HOTBAR_SLOT_COUNT {
            if amount == 0 {
                break;
            }
            if self.slots[i] == Some(voxel) && self.counts[i] < max_stack {
                let space = max_stack - self.counts[i];
                let add = amount.min(space);
                self.counts[i] += add;
                amount -= add;
            }
        }
        amount
    }

    pub fn add_to_empty(&mut self, voxel: Voxel, amount: u16) -> u16 {
        self.add_to_empty_with_durability(voxel, amount, None)
    }

    pub fn add_to_empty_with_durability(
        &mut self,
        voxel: Voxel,
        mut amount: u16,
        durability: Option<u16>,
    ) -> u16 {
        let max_stack = voxel.max_stack_size();
        for i in 0..HOTBAR_SLOT_COUNT {
            if amount == 0 {
                break;
            }
            if self.slots[i].is_none() {
                let add = amount.min(max_stack);
                self.slots[i] = Some(voxel);
                self.counts[i] = add;
                self.durabilities[i] = durability;
                amount -= add;
            }
        }
        amount
    }

    pub fn consume_active(&mut self, amount: u16) {
        let active = self.active_slot % HOTBAR_SLOT_COUNT;
        if self.slots[active].is_some() {
            if self.counts[active] <= amount {
                self.slots[active] = None;
                self.counts[active] = 0;
                self.durabilities[active] = None;
            } else {
                self.counts[active] -= amount;
            }
        }
    }

    #[inline]
    #[allow(dead_code)]
    pub fn active_durability(&self) -> Option<u16> {
        let active = self.active_slot % HOTBAR_SLOT_COUNT;
        self.durabilities[active]
    }

    /// Applies wear to the active hotbar tool/weapon if it has durability.
    /// Returns `Some(broken_voxel)` when durability reaches 0 and clears the slot.
    pub fn damage_active_tool(&mut self, amount: u16) -> Option<Voxel> {
        let active = self.active_slot % HOTBAR_SLOT_COUNT;
        let voxel = self.slots[active]?;
        let (cur, _max) = voxel.effective_durability(self.durabilities[active])?;
        let next = cur.saturating_sub(amount);
        if next == 0 {
            self.slots[active] = None;
            self.counts[active] = 0;
            self.durabilities[active] = None;
            Some(voxel)
        } else {
            self.durabilities[active] = Some(next);
            None
        }
    }
}

pub const TOOLTIP_HOLD_SECS: f32 = 1.4;
pub const TOOLTIP_FADE_SECS: f32 = 0.8;
pub const TOOLTIP_TOTAL_SECS: f32 = TOOLTIP_HOLD_SECS + TOOLTIP_FADE_SECS;

#[derive(Component)]
pub struct HotbarSlotUi {
    #[allow(dead_code)]
    pub index: usize,
}

#[derive(Component)]
pub(super) struct HotbarSlotFrame {
    index: usize,
}

#[derive(Resource)]
pub(super) struct HotbarSlotTextures {
    normal: Handle<Image>,
    selected: Handle<Image>,
}

#[derive(Component)]
pub struct HotbarSlotIcon {
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarSlotCount {
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarSlotDurabilityTrack {
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarSlotDurabilityFill {
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarSlotKeyBadge {
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarSlotKeyLabel {
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarOffhandIcon;

#[derive(Component)]
pub struct HotbarOffhandCount;

#[derive(Component)]
pub struct HotbarOffhandDurabilityTrack;

#[derive(Component)]
pub struct HotbarOffhandDurabilityFill;

#[derive(Component)]
pub struct HotbarOffhandKeyLabel;

#[derive(Resource, Debug, Clone)]
pub struct HotbarTooltipState {
    pub text: String,
    pub timer: f32,
    pub last_slot: usize,
    pub last_voxel: Option<Voxel>,
    pub initialized: bool,
}

impl Default for HotbarTooltipState {
    fn default() -> Self {
        Self {
            text: String::new(),
            timer: 0.0,
            last_slot: 0,
            last_voxel: None,
            initialized: false,
        }
    }
}

#[derive(Component)]
pub struct HotbarTooltipText;

#[derive(Component)]
pub struct HotbarRoot;

#[derive(Component)]
pub(super) struct HotbarLevelText;

#[derive(Component)]
pub(super) struct HotbarXpText;

#[derive(Component)]
pub(super) struct HotbarXpFill;

pub struct HotbarPlugin;

impl Plugin for HotbarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hotbar>()
            .init_resource::<HotbarTooltipState>()
            .add_systems(
                Startup,
                setup_hotbar_ui.after(crate::gameplay::setup_block_icons),
            )
            .add_systems(
                Update,
                (
                    handle_hotbar_input,
                    sync_hotbar_ui,
                    sync_hotbar_xp_ui,
                    update_hotbar_tooltip,
                    manage_hotbar_visibility,
                )
                    .chain(),
            );
    }
}

pub(super) fn short_binding_label(binding: crate::core::InputBinding) -> String {
    match binding {
        crate::core::InputBinding::Mouse(MouseButton::Left) => "LMB".to_string(),
        crate::core::InputBinding::Mouse(MouseButton::Right) => "RMB".to_string(),
        crate::core::InputBinding::Mouse(MouseButton::Middle) => "MMB".to_string(),
        crate::core::InputBinding::Mouse(MouseButton::Back) => "MB4".to_string(),
        crate::core::InputBinding::Mouse(MouseButton::Forward) => "MB5".to_string(),
        crate::core::InputBinding::Mouse(_) => "M".to_string(),
        crate::core::InputBinding::Key(KeyCode::Space) => "SPC".to_string(),
        crate::core::InputBinding::Key(KeyCode::ShiftLeft | KeyCode::ShiftRight) => {
            "SHF".to_string()
        }
        crate::core::InputBinding::Key(KeyCode::ControlLeft | KeyCode::ControlRight) => {
            "CTL".to_string()
        }
        crate::core::InputBinding::Key(KeyCode::AltLeft | KeyCode::AltRight) => "ALT".to_string(),
        crate::core::InputBinding::Key(KeyCode::Tab) => "TAB".to_string(),
        crate::core::InputBinding::Key(KeyCode::Enter) => "ENT".to_string(),
        crate::core::InputBinding::Key(KeyCode::Backspace) => "BSP".to_string(),
        other => other.display_name(None),
    }
}
