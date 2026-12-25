pub mod catalog;
pub mod systems;

pub use catalog::{consumable_spec, format_consumable_journal_details};
pub use systems::{ActiveConsumableBuffs, ActiveFoodBuff, ConsumablesPlugin, ConsumingState};

use crate::world::Voxel;

pub const MAX_ACTIVE_FOOD_BUFFS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsumableCategory {
    Food,
    Drink,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConsumableBuff {
    None,
    /// +Max Health (Constitution)
    MaxHealth(f32),
    /// +Max Stamina (Endurance)
    MaxStamina(f32),
    /// +Max Mana (Arcana)
    MaxMana(f32),
    /// +Mana Regen per second
    ManaRegen(f32),
    /// +Stamina Regen multiplier bonus (e.g. 0.35 = +35%)
    StaminaRegen(f32),
    /// +Mining Speed multiplier bonus (e.g. 0.25 = +25%)
    MiningSpeed(f32),
    /// +Move Speed multiplier bonus (e.g. 0.12 = +12%)
    MoveSpeed(f32),
    /// +Cold Resistance bonus (0.0..0.5)
    ColdResist(f32),
    /// +Heat Resistance bonus (0.0..0.5)
    HeatResist(f32),
    /// Mild food poisoning (rotten flesh / raw meat / raw fish)
    Poisoned,
}

#[derive(Clone, Copy, Debug)]
pub struct ConsumableSpec {
    pub category: ConsumableCategory,
    pub hunger: f32,
    pub thirst: f32,
    pub heal: f32,
    /// Positive warms the player (+temp), negative cools the player (-temp).
    pub thermal: f32,
    pub buff: ConsumableBuff,
    pub buff_duration_secs: f32,
    /// Hold-RMB time in seconds to consume this item.
    pub consume_secs: f32,
    pub return_container: Option<Voxel>,
}
