use bevy::prelude::*;

use crate::world::{ArmorSlotKind, Voxel};

pub const PLAYER_INVENTORY_COLS: usize = 9;
pub const PLAYER_INVENTORY_ROWS: usize = 4;
pub const PLAYER_INVENTORY_SLOTS: usize = PLAYER_INVENTORY_COLS * PLAYER_INVENTORY_ROWS; // 36 slots
pub const BASE_UNLOCKED_INVENTORY_SLOTS: usize = 27;

#[derive(Resource, Debug, Clone)]
pub struct PlayerInventory {
    pub slots: [Option<Voxel>; PLAYER_INVENTORY_SLOTS],
    pub counts: [u16; PLAYER_INVENTORY_SLOTS],
    pub unlocked_slots: usize,
    pub offhand_slot: Option<Voxel>,
    pub offhand_count: u16,
    pub utility_slot: Option<Voxel>,
    pub utility_count: u16,
    pub ring_slot: Option<Voxel>,
    pub ring_count: u16,
    pub necklace_slot: Option<Voxel>,
    pub necklace_count: u16,
    pub gloves_slot: Option<Voxel>,
    pub gloves_count: u16,
    pub cloak_slot: Option<Voxel>,
    pub cloak_count: u16,
    pub helmet_slot: Option<Voxel>,
    pub chestplate_slot: Option<Voxel>,
    pub leggings_slot: Option<Voxel>,
    pub boots_slot: Option<Voxel>,
}

impl Default for PlayerInventory {
    fn default() -> Self {
        Self {
            slots: [None; PLAYER_INVENTORY_SLOTS],
            counts: [0; PLAYER_INVENTORY_SLOTS],
            unlocked_slots: BASE_UNLOCKED_INVENTORY_SLOTS,
            offhand_slot: None,
            offhand_count: 0,
            utility_slot: None,
            utility_count: 0,
            ring_slot: None,
            ring_count: 0,
            necklace_slot: None,
            necklace_count: 0,
            gloves_slot: None,
            gloves_count: 0,
            cloak_slot: None,
            cloak_count: 0,
            helmet_slot: None,
            chestplate_slot: None,
            leggings_slot: None,
            boots_slot: None,
        }
    }
}

#[allow(dead_code)]
impl PlayerInventory {
    #[inline]
    pub fn armor_slot_ref(&self, kind: ArmorSlotKind) -> Option<Voxel> {
        match kind {
            ArmorSlotKind::Helmet => self.helmet_slot,
            ArmorSlotKind::Chestplate => self.chestplate_slot,
            ArmorSlotKind::Leggings => self.leggings_slot,
            ArmorSlotKind::Boots => self.boots_slot,
        }
    }

    #[inline]
    pub fn armor_slot_mut(&mut self, kind: ArmorSlotKind) -> &mut Option<Voxel> {
        match kind {
            ArmorSlotKind::Helmet => &mut self.helmet_slot,
            ArmorSlotKind::Chestplate => &mut self.chestplate_slot,
            ArmorSlotKind::Leggings => &mut self.leggings_slot,
            ArmorSlotKind::Boots => &mut self.boots_slot,
        }
    }

    #[inline]
    pub fn equipped_items(&self) -> [Option<Voxel>; 8] {
        [
            self.helmet_slot,
            self.chestplate_slot,
            self.leggings_slot,
            self.boots_slot,
            self.gloves_slot,
            self.cloak_slot,
            self.necklace_slot,
            self.ring_slot,
        ]
    }

    #[inline]
    pub fn total_equipment_stats(&self) -> crate::world::EquipmentStats {
        let mut total = crate::world::EquipmentStats::ZERO;
        for v in self.equipped_items().into_iter().flatten() {
            total.add_assign(v.equipment_stats());
        }
        total
    }

    #[inline]
    pub fn total_armor_defense(&self) -> f32 {
        self.total_equipment_stats().defense as f32
    }

    #[inline]
    pub fn total_cold_resistance(&self) -> f32 {
        self.total_equipment_stats().cold_resist
    }

    #[inline]
    pub fn total_heat_resistance(&self) -> f32 {
        self.total_equipment_stats().heat_resist
    }

    #[inline]
    pub fn total_max_health_bonus(&self) -> f32 {
        self.total_equipment_stats().max_health
    }

    #[inline]
    pub fn total_max_stamina_bonus(&self) -> f32 {
        self.total_equipment_stats().max_stamina
    }

    #[inline]
    pub fn total_max_mana_bonus(&self) -> f32 {
        self.total_equipment_stats().max_mana
    }

    #[inline]
    pub fn total_mana_regen_bonus(&self) -> f32 {
        self.total_equipment_stats().mana_regen
    }

    #[inline]
    pub fn total_melee_damage_bonus(&self) -> f32 {
        self.total_equipment_stats().melee_damage
    }
    #[inline]
    pub fn is_slot_unlocked(&self, slot: usize) -> bool {
        slot < self.unlocked_slots.min(PLAYER_INVENTORY_SLOTS)
    }

    #[inline]
    pub fn get(&self, slot: usize) -> Option<Voxel> {
        self.slots.get(slot).copied().flatten()
    }

    #[inline]
    pub fn set(&mut self, slot: usize, voxel: Option<Voxel>) {
        if self.is_slot_unlocked(slot) {
            self.slots[slot] = voxel;
            self.counts[slot] = if voxel.is_some() { 1 } else { 0 };
        }
    }

    #[inline]
    pub fn first_empty_slot(&self) -> Option<usize> {
        let limit = self.unlocked_slots.min(PLAYER_INVENTORY_SLOTS);
        self.slots[..limit].iter().position(|s| s.is_none())
    }

    pub fn try_stack_existing(&mut self, voxel: Voxel, mut amount: u16) -> u16 {
        let max_stack = voxel.max_stack_size();
        let limit = self.unlocked_slots.min(PLAYER_INVENTORY_SLOTS);
        for i in 0..limit {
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

    pub fn add_item_stack(&mut self, voxel: Voxel, amount: u16) -> u16 {
        let mut remaining = self.try_stack_existing(voxel, amount);
        let max_stack = voxel.max_stack_size();
        let limit = self.unlocked_slots.min(PLAYER_INVENTORY_SLOTS);
        for i in 0..limit {
            if remaining == 0 {
                break;
            }
            if self.slots[i].is_none() {
                let add = remaining.min(max_stack);
                self.slots[i] = Some(voxel);
                self.counts[i] = add;
                remaining -= add;
            }
        }
        remaining
    }

    pub fn add_item(&mut self, voxel: Voxel) -> bool {
        self.add_item_stack(voxel, 1) == 0
    }
}
