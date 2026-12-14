use bevy::{input::mouse::MouseButton, prelude::*};

use crate::{
    core::{ControlSettings, InputAction, Localization},
    menu::{MenuState, theme::palette},
    player::{GameMode, InspectorInteraction, PlayerInventory, PlayerVitals, hotbar::Hotbar},
    world::{Voxel, VoxelWorld, WorldSession},
};

use super::SelectedVoxel;

pub const MAX_ACTIVE_FOOD_BUFFS: usize = 3;
const EAT_DURATION_SECS: f32 = 1.25;
const DRINK_DURATION_SECS: f32 = 1.05;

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
    /// Mild food poisoning (rotten flesh / pufferfish)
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
    pub return_container: Option<Voxel>,
}

/// Returns the complete nutritional, thermal, and Enshrouded-style buff profile for any edible/drinkable voxel.
pub fn consumable_spec(voxel: Voxel) -> Option<ConsumableSpec> {
    use ConsumableBuff::{
        ColdResist, HeatResist, MaxHealth, MaxStamina, MiningSpeed, MoveSpeed, Poisoned,
        StaminaRegen,
    };
    use ConsumableCategory::*;
    let bowl = Some(Voxel::CraftBowl);
    let bottle = Some(Voxel::CraftGlassBottle);

    let spec = match voxel {
        // ==================== DRINKS ====================
        Voxel::DrinkWaterBottle => ConsumableSpec {
            category: Drink,
            hunger: 0.0,
            thirst: 36.0,
            heal: 2.0,
            thermal: -10.0,
            buff: HeatResist(0.20),
            buff_duration_secs: 180.0,
            return_container: bottle,
        },
        Voxel::DrinkMilkBottle => ConsumableSpec {
            category: Drink,
            hunger: 8.0,
            thirst: 28.0,
            heal: 4.0,
            thermal: -6.0,
            buff: MaxHealth(10.0),
            buff_duration_secs: 240.0,
            return_container: bottle,
        },
        Voxel::DrinkHoneyBottle => ConsumableSpec {
            category: Drink,
            hunger: 12.0,
            thirst: 18.0,
            heal: 6.0,
            thermal: 2.0,
            buff: StaminaRegen(0.30),
            buff_duration_secs: 240.0,
            return_container: bottle,
        },
        Voxel::DrinkCoconutWater => ConsumableSpec {
            category: Drink,
            hunger: 4.0,
            thirst: 42.0,
            heal: 4.0,
            thermal: -14.0,
            buff: HeatResist(0.35),
            buff_duration_secs: 300.0,
            return_container: None,
        },
        Voxel::DrinkAppleCider => ConsumableSpec {
            category: Drink,
            hunger: 8.0,
            thirst: 30.0,
            heal: 4.0,
            thermal: 8.0,
            buff: StaminaRegen(0.28),
            buff_duration_secs: 300.0,
            return_container: None,
        },
        Voxel::DrinkBerryJuice => ConsumableSpec {
            category: Drink,
            hunger: 6.0,
            thirst: 32.0,
            heal: 4.0,
            thermal: -8.0,
            buff: MoveSpeed(0.10),
            buff_duration_secs: 240.0,
            return_container: None,
        },
        Voxel::DrinkMelonJuice => ConsumableSpec {
            category: Drink,
            hunger: 6.0,
            thirst: 38.0,
            heal: 3.0,
            thermal: -12.0,
            buff: HeatResist(0.28),
            buff_duration_secs: 240.0,
            return_container: None,
        },
        Voxel::DrinkHotCocoa => ConsumableSpec {
            category: Drink,
            hunger: 10.0,
            thirst: 26.0,
            heal: 5.0,
            thermal: 16.0,
            buff: ColdResist(0.35),
            buff_duration_secs: 360.0,
            return_container: None,
        },
        Voxel::DrinkHerbalTea => ConsumableSpec {
            category: Drink,
            hunger: 2.0,
            thirst: 32.0,
            heal: 8.0,
            thermal: 10.0,
            buff: ColdResist(0.25),
            buff_duration_secs: 300.0,
            return_container: None,
        },

        // ==================== FRESH FRUITS, BERRIES & RAW CROPS ====================
        Voxel::FoodApple => ConsumableSpec {
            category: Food,
            hunger: 14.0,
            thirst: 8.0,
            heal: 3.0,
            thermal: -2.0,
            buff: StaminaRegen(0.12),
            buff_duration_secs: 150.0,
            return_container: None,
        },
        Voxel::FoodSweetBerries | Voxel::FoodBlueBerries => ConsumableSpec {
            category: Food,
            hunger: 8.0,
            thirst: 6.0,
            heal: 2.0,
            thermal: -2.0,
            buff: StaminaRegen(0.15),
            buff_duration_secs: 120.0,
            return_container: None,
        },
        Voxel::ItemMelonSlice => ConsumableSpec {
            category: Food,
            hunger: 8.0,
            thirst: 14.0,
            heal: 2.0,
            thermal: -6.0,
            buff: HeatResist(0.15),
            buff_duration_secs: 120.0,
            return_container: None,
        },
        Voxel::ItemCoconut => ConsumableSpec {
            category: Food,
            hunger: 10.0,
            thirst: 12.0,
            heal: 2.0,
            thermal: -4.0,
            buff: ConsumableBuff::None,
            buff_duration_secs: 0.0,
            return_container: None,
        },
        Voxel::ItemCarrot
        | Voxel::ItemPotato
        | Voxel::ItemBeetroot
        | Voxel::ItemOnion
        | Voxel::ItemGarlicBulb
        | Voxel::ItemCabbage
        | Voxel::ItemLettuce
        | Voxel::ItemTomato
        | Voxel::ItemPumpkinSlice => ConsumableSpec {
            category: Food,
            hunger: 8.0,
            thirst: 3.0,
            heal: 1.0,
            thermal: 0.0,
            buff: ConsumableBuff::None,
            buff_duration_secs: 0.0,
            return_container: None,
        },
        Voxel::ItemSugar => ConsumableSpec {
            category: Food,
            hunger: 4.0,
            thirst: -2.0,
            heal: 0.0,
            thermal: 0.0,
            buff: StaminaRegen(0.22),
            buff_duration_secs: 90.0,
            return_container: None,
        },

        // ==================== RAW MEATS, FISH & EGGS ====================
        Voxel::FoodBeef
        | Voxel::FoodPorkchop
        | Voxel::FoodMutton
        | Voxel::FoodChicken
        | Voxel::FoodRabbit
        | Voxel::FoodHam
        | Voxel::FoodBacon
        | Voxel::FoodChickenCuts
        | Voxel::FoodMuttonChops => ConsumableSpec {
            category: Food,
            hunger: 10.0,
            thirst: 0.0,
            heal: 1.0,
            thermal: 0.0,
            buff: ConsumableBuff::None,
            buff_duration_secs: 0.0,
            return_container: None,
        },
        Voxel::FoodCod | Voxel::FoodSalmon | Voxel::FoodSalmonSlice | Voxel::FoodTropicalFish => {
            ConsumableSpec {
                category: Food,
                hunger: 8.0,
                thirst: 2.0,
                heal: 1.0,
                thermal: -2.0,
                buff: ConsumableBuff::None,
                buff_duration_secs: 0.0,
                return_container: None,
            }
        }
        Voxel::FoodEgg | Voxel::FoodWheatDough => ConsumableSpec {
            category: Food,
            hunger: 6.0,
            thirst: 0.0,
            heal: 0.0,
            thermal: 0.0,
            buff: ConsumableBuff::None,
            buff_duration_secs: 0.0,
            return_container: None,
        },
        Voxel::FoodRottenFlesh | Voxel::FoodPufferfish => ConsumableSpec {
            category: Food,
            hunger: 10.0,
            thirst: -8.0,
            heal: -6.0,
            thermal: 0.0,
            buff: Poisoned,
            buff_duration_secs: 20.0,
            return_container: None,
        },

        // ==================== COOKED MEATS & FISH ====================
        Voxel::FoodBeefCooked | Voxel::FoodPorkchopCooked | Voxel::FoodHamSmoked => {
            ConsumableSpec {
                category: Food,
                hunger: 32.0,
                thirst: -2.0,
                heal: 12.0,
                thermal: 8.0,
                buff: MaxHealth(25.0),
                buff_duration_secs: 360.0,
                return_container: None,
            }
        }
        Voxel::FoodMuttonCooked | Voxel::FoodChickenCooked | Voxel::FoodRabbitCooked => {
            ConsumableSpec {
                category: Food,
                hunger: 26.0,
                thirst: 0.0,
                heal: 10.0,
                thermal: 6.0,
                buff: MaxHealth(18.0),
                buff_duration_secs: 300.0,
                return_container: None,
            }
        }
        Voxel::FoodBaconCooked | Voxel::FoodChickenCutsCooked | Voxel::FoodMuttonChopsCooked => {
            ConsumableSpec {
                category: Food,
                hunger: 20.0,
                thirst: -2.0,
                heal: 7.0,
                thermal: 5.0,
                buff: MiningSpeed(0.18),
                buff_duration_secs: 240.0,
                return_container: None,
            }
        }
        Voxel::FoodCodCooked | Voxel::FoodSalmonCooked => ConsumableSpec {
            category: Food,
            hunger: 24.0,
            thirst: 2.0,
            heal: 9.0,
            thermal: 4.0,
            buff: MaxStamina(18.0),
            buff_duration_secs: 300.0,
            return_container: None,
        },
        Voxel::FoodFriedEgg => ConsumableSpec {
            category: Food,
            hunger: 16.0,
            thirst: 0.0,
            heal: 5.0,
            thermal: 4.0,
            buff: MaxStamina(12.0),
            buff_duration_secs: 210.0,
            return_container: None,
        },

        // ==================== BAKED GOODS, ROASTS & SWEETS ====================
        Voxel::FoodBakedPotato => ConsumableSpec {
            category: Food,
            hunger: 20.0,
            thirst: 0.0,
            heal: 6.0,
            thermal: 8.0,
            buff: MaxStamina(20.0),
            buff_duration_secs: 270.0,
            return_container: None,
        },
        Voxel::FoodBread => ConsumableSpec {
            category: Food,
            hunger: 22.0,
            thirst: -2.0,
            heal: 6.0,
            thermal: 3.0,
            buff: MaxStamina(22.0),
            buff_duration_secs: 300.0,
            return_container: None,
        },
        Voxel::FoodGarlicBread => ConsumableSpec {
            category: Food,
            hunger: 26.0,
            thirst: -2.0,
            heal: 9.0,
            thermal: 8.0,
            buff: MiningSpeed(0.25),
            buff_duration_secs: 360.0,
            return_container: None,
        },
        Voxel::FoodCookie => ConsumableSpec {
            category: Food,
            hunger: 16.0,
            thirst: -2.0,
            heal: 4.0,
            thermal: 3.0,
            buff: StaminaRegen(0.25),
            buff_duration_secs: 240.0,
            return_container: None,
        },
        Voxel::FoodCakeSlice
        | Voxel::FoodApplePieSlice
        | Voxel::FoodSweetBerryCheesecakeSlice => ConsumableSpec {
            category: Food,
            hunger: 20.0,
            thirst: 2.0,
            heal: 7.0,
            thermal: 0.0,
            buff: MaxStamina(25.0),
            buff_duration_secs: 300.0,
            return_container: None,
        },
        Voxel::FoodCake | Voxel::FoodApplePie | Voxel::FoodSweetBerryCheesecake => ConsumableSpec {
            category: Food,
            hunger: 42.0,
            thirst: 4.0,
            heal: 16.0,
            thermal: 2.0,
            buff: MaxStamina(40.0),
            buff_duration_secs: 480.0,
            return_container: None,
        },
        Voxel::FoodSalmonRoll => ConsumableSpec {
            category: Food,
            hunger: 24.0,
            thirst: 4.0,
            heal: 8.0,
            thermal: -3.0,
            buff: MoveSpeed(0.14),
            buff_duration_secs: 300.0,
            return_container: None,
        },
        Voxel::FoodStuffedPumpkin => ConsumableSpec {
            category: Food,
            hunger: 48.0,
            thirst: 8.0,
            heal: 22.0,
            thermal: 16.0,
            buff: MaxHealth(40.0),
            buff_duration_secs: 480.0,
            return_container: None,
        },

        // ==================== BOWL DISHES (RETURN CRAFT_BOWL) ====================
        Voxel::FoodCookedRice => ConsumableSpec {
            category: Food,
            hunger: 22.0,
            thirst: 4.0,
            heal: 6.0,
            thermal: 6.0,
            buff: MaxStamina(18.0),
            buff_duration_secs: 240.0,
            return_container: bowl,
        },
        Voxel::FoodFriedRice => ConsumableSpec {
            category: Food,
            hunger: 34.0,
            thirst: 4.0,
            heal: 12.0,
            thermal: 10.0,
            buff: MaxStamina(32.0),
            buff_duration_secs: 420.0,
            return_container: bowl,
        },
        Voxel::FoodBaconAndEggs => ConsumableSpec {
            category: Food,
            hunger: 36.0,
            thirst: 0.0,
            heal: 14.0,
            thermal: 10.0,
            buff: MaxHealth(30.0),
            buff_duration_secs: 420.0,
            return_container: bowl,
        },
        Voxel::FoodFruitSalad => ConsumableSpec {
            category: Food,
            hunger: 24.0,
            thirst: 18.0,
            heal: 10.0,
            thermal: -10.0,
            buff: StaminaRegen(0.32),
            buff_duration_secs: 360.0,
            return_container: bowl,
        },
        Voxel::FoodMixedSalad => ConsumableSpec {
            category: Food,
            hunger: 24.0,
            thirst: 14.0,
            heal: 10.0,
            thermal: -8.0,
            buff: MoveSpeed(0.12),
            buff_duration_secs: 360.0,
            return_container: bowl,
        },
        Voxel::FoodMushroomStew => ConsumableSpec {
            category: Food,
            hunger: 30.0,
            thirst: 16.0,
            heal: 14.0,
            thermal: 14.0,
            buff: ColdResist(0.30),
            buff_duration_secs: 420.0,
            return_container: bowl,
        },
        Voxel::FoodBeetrootSoup => ConsumableSpec {
            category: Food,
            hunger: 28.0,
            thirst: 18.0,
            heal: 14.0,
            thermal: 14.0,
            buff: MaxHealth(28.0),
            buff_duration_secs: 420.0,
            return_container: bowl,
        },
        Voxel::FoodVegetableSoup => ConsumableSpec {
            category: Food,
            hunger: 32.0,
            thirst: 20.0,
            heal: 16.0,
            thermal: 16.0,
            buff: MiningSpeed(0.28),
            buff_duration_secs: 420.0,
            return_container: bowl,
        },
        _ => return None,
    };

    Some(spec)
}

/// Formats a compact, localized summary of a consumable's nutrition, thermal shift, and timed buff
/// for the expandable Journal Compendium cards.
pub fn format_consumable_journal_details(
    voxel: Voxel,
    loc: Option<&Localization>,
) -> Option<String> {
    let spec = consumable_spec(voxel)?;
    let mut parts: Vec<String> = Vec::new();
    if spec.hunger.abs() >= 0.5 {
        let lbl = loc.map_or("Hunger", |l| l.t("consumable.hunger"));
        parts.push(format!("{lbl} {:+.0}", spec.hunger));
    }
    if spec.thirst.abs() >= 0.5 {
        let lbl = loc.map_or("Thirst", |l| l.t("consumable.thirst"));
        parts.push(format!("{lbl} {:+.0}", spec.thirst));
    }
    if spec.heal.abs() >= 0.5 {
        let lbl = loc.map_or("Heal", |l| l.t("consumable.heal"));
        parts.push(format!("{lbl} {:+.0}", spec.heal));
    }
    if spec.thermal >= 3.0 {
        let val = format!("{:.0}", spec.thermal);
        parts.push(
            loc.map(|l| l.t_fmt("consumable.warming", &[&val]))
                .unwrap_or_else(|| format!("Warming (+{val}°)")),
        );
    } else if spec.thermal <= -3.0 {
        let val = format!("{:.0}", spec.thermal);
        parts.push(
            loc.map(|l| l.t_fmt("consumable.cooling", &[&val]))
                .unwrap_or_else(|| format!("Cooling ({val}°)")),
        );
    }

    let mins = (spec.buff_duration_secs / 60.0).floor() as u32;
    let secs = (spec.buff_duration_secs % 60.0).round() as u32;
    let dur = if mins > 0 && secs == 0 {
        format!("{mins}m")
    } else if mins > 0 {
        format!("{mins}m{secs:02}s")
    } else {
        format!("{secs}s")
    };

    let fmt_buff = |key: &str, val_str: &str, fallback: String| {
        loc.map(|l| l.t_fmt(key, &[val_str, &dur]))
            .unwrap_or(fallback)
    };

    let buff_str = match spec.buff {
        ConsumableBuff::None => None,
        ConsumableBuff::MaxHealth(v) => {
            let s = format!("{v:.0}");
            Some(fmt_buff(
                "consumable.buff.max_health",
                &s,
                format!("+{s} Max Health ({dur})"),
            ))
        }
        ConsumableBuff::MaxStamina(v) => {
            let s = format!("{v:.0}");
            Some(fmt_buff(
                "consumable.buff.max_stamina",
                &s,
                format!("+{s} Max Stamina ({dur})"),
            ))
        }
        ConsumableBuff::StaminaRegen(v) => {
            let s = format!("{:.0}", v * 100.0);
            Some(fmt_buff(
                "consumable.buff.stamina_regen",
                &s,
                format!("+{s}% Stamina Regen ({dur})"),
            ))
        }
        ConsumableBuff::MiningSpeed(v) => {
            let s = format!("{:.0}", v * 100.0);
            Some(fmt_buff(
                "consumable.buff.mining_speed",
                &s,
                format!("+{s}% Mining Speed ({dur})"),
            ))
        }
        ConsumableBuff::MoveSpeed(v) => {
            let s = format!("{:.0}", v * 100.0);
            Some(fmt_buff(
                "consumable.buff.move_speed",
                &s,
                format!("+{s}% Move Speed ({dur})"),
            ))
        }
        ConsumableBuff::ColdResist(v) => {
            let s = format!("{:.0}", v * 100.0);
            Some(fmt_buff(
                "consumable.buff.cold_resist",
                &s,
                format!("+{s}% Cold Resist ({dur})"),
            ))
        }
        ConsumableBuff::HeatResist(v) => {
            let s = format!("{:.0}", v * 100.0);
            Some(fmt_buff(
                "consumable.buff.heat_resist",
                &s,
                format!("+{s}% Heat Resist ({dur})"),
            ))
        }
        ConsumableBuff::Poisoned => Some(
            loc.map(|l| l.t_fmt("consumable.buff.poisoned", &[&dur]))
                .unwrap_or_else(|| format!("Food Poisoning ({dur})")),
        ),
    };

    let mut line = parts.join("  •  ");
    if let Some(b) = buff_str {
        if !line.is_empty() {
            line.push('\n');
        }
        line.push_str(loc.map_or("Buff", |l| l.t("consumable.buff_prefix")));
        line.push_str(": ");
        line.push_str(&b);
    }
    Some(line)
}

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
    target: Option<&super::CurrentTarget>,
    world: Option<&VoxelWorld>,
) -> bool {
    let Some(hit) = target.and_then(|t| t.hit) else {
        return false;
    };
    let Some(w) = world else {
        return false;
    };
    let existing = w.get_voxel(hit.hit_voxel);
    if super::crops::seed_to_crop(voxel).is_some() {
        return hit.face_normal == IVec3::Y && existing.is_some_and(super::crops::is_tilled_soil);
    }
    if voxel == Voxel::ItemCocoaBeans {
        return hit.face_normal.y == 0 && existing == Some(Voxel::MahoganyLog);
    }
    if voxel == Voxel::ItemCoconut {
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
    (world, current_target): (Option<Res<VoxelWorld>>, Option<Res<super::CurrentTarget>>),
    player_q: Query<&Transform, With<crate::player::Player>>,
    (mut selected, mut hotbar, mut player_inv, mut vitals, mut buffs, mut consuming): (
        ResMut<SelectedVoxel>,
        Option<ResMut<Hotbar>>,
        Option<ResMut<PlayerInventory>>,
        Option<ResMut<PlayerVitals>>,
        ResMut<ActiveConsumableBuffs>,
        ResMut<ConsumingState>,
    ),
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
    }

    let duration = match spec.category {
        ConsumableCategory::Food => EAT_DURATION_SECS,
        ConsumableCategory::Drink => DRINK_DURATION_SECS,
    };
    consuming.progress = (consuming.progress + time.delta_secs() / duration).min(1.0);

    if consuming.progress >= 1.0 {
        consuming.progress = 0.0;
        consuming.active_voxel = None;

        // Apply nutrition, healing, thermal shift, and timed Enshrouded-style buff
        if let Some(ref mut v) = vitals {
            v.hunger = (v.hunger + spec.hunger).clamp(0.0, 100.0);
            v.thirst = (v.thirst + spec.thirst).clamp(0.0, 100.0);
            if spec.heal > 0.0 {
                v.health = (v.health + spec.heal).min(v.max_health);
            } else if spec.heal < 0.0 {
                v.health = (v.health + spec.heal).max(5.0);
            }
            v.temperature = (v.temperature + spec.thermal).clamp(0.0, 100.0);
        }
        buffs.apply(voxel, spec.buff, spec.buff_duration_secs);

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
                    commands.trigger(super::SpawnItemDropEvent {
                        voxel: container,
                        position: ptf.translation + Vec3::Y * 0.9,
                        velocity: Vec3::new(0.0, 2.2, 0.0),
                        pickup_delay: 0.25,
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
            let is_drink = consumable_spec(voxel)
                .is_some_and(|s| s.category == ConsumableCategory::Drink);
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
