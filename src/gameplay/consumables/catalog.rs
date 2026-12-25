use super::*;
use bevy::prelude::*;

use crate::{core::Localization, world::Voxel};

/// Returns the complete nutritional, thermal, and Enshrouded-style buff profile for any edible/drinkable voxel.
pub fn consumable_spec(voxel: Voxel) -> Option<ConsumableSpec> {
    use ConsumableBuff::{
        ColdResist, HeatResist, ManaRegen, MaxHealth, MaxMana, MaxStamina, MiningSpeed, MoveSpeed,
        Poisoned, StaminaRegen,
    };
    use ConsumableCategory::*;
    let bowl = Some(Voxel::CraftBowl);
    let bottle = Some(Voxel::CraftGlassBottle);
    let jar = Some(Voxel::CraftGlassJar);

    let spec = match voxel {
        // ==================== DRINKS ====================
        Voxel::FoodDrinkWaterBottle => ConsumableSpec {
            category: Drink,
            hunger: 0.0,
            thirst: 36.0,
            heal: 2.0,
            thermal: -10.0,
            buff: HeatResist(0.20),
            buff_duration_secs: 180.0,
            consume_secs: 1.00,
            return_container: bottle,
        },
        Voxel::FoodDrinkMilkJar => ConsumableSpec {
            category: Drink,
            hunger: 8.0,
            thirst: 28.0,
            heal: 4.0,
            thermal: -6.0,
            buff: MaxHealth(10.0),
            buff_duration_secs: 240.0,
            consume_secs: 1.20,
            return_container: jar,
        },
        Voxel::FoodDrinkHoneyBottle => ConsumableSpec {
            category: Drink,
            hunger: 12.0,
            thirst: 18.0,
            heal: 6.0,
            thermal: 2.0,
            buff: StaminaRegen(0.30),
            buff_duration_secs: 240.0,
            consume_secs: 1.30,
            return_container: bottle,
        },
        Voxel::FoodDrinkCactusJuice | Voxel::FoodDrinkAppleJuice => ConsumableSpec {
            category: Drink,
            hunger: 6.0,
            thirst: 36.0,
            heal: 4.0,
            thermal: -10.0,
            buff: HeatResist(0.30),
            buff_duration_secs: 240.0,
            consume_secs: 1.00,
            return_container: None,
        },
        Voxel::FoodDrinkBerryJuice => ConsumableSpec {
            category: Drink,
            hunger: 6.0,
            thirst: 32.0,
            heal: 4.0,
            thermal: -8.0,
            buff: MoveSpeed(0.10),
            buff_duration_secs: 240.0,
            consume_secs: 1.00,
            return_container: None,
        },
        Voxel::FoodDrinkMelonJuice => ConsumableSpec {
            category: Drink,
            hunger: 6.0,
            thirst: 38.0,
            heal: 3.0,
            thermal: -12.0,
            buff: HeatResist(0.28),
            buff_duration_secs: 240.0,
            consume_secs: 1.00,
            return_container: None,
        },
        Voxel::FoodDrinkLemonJuice => ConsumableSpec {
            category: Drink,
            hunger: 6.0,
            thirst: 36.0,
            heal: 4.0,
            thermal: -10.0,
            buff: ManaRegen(2.8),
            buff_duration_secs: 240.0,
            consume_secs: 1.00,
            return_container: None,
        },
        Voxel::FoodDrinkOrangeJuice => ConsumableSpec {
            category: Drink,
            hunger: 8.0,
            thirst: 36.0,
            heal: 5.0,
            thermal: -10.0,
            buff: StaminaRegen(0.28),
            buff_duration_secs: 240.0,
            consume_secs: 1.00,
            return_container: None,
        },
        Voxel::FoodDrinkPearJuice => ConsumableSpec {
            category: Drink,
            hunger: 6.0,
            thirst: 34.0,
            heal: 4.0,
            thermal: -8.0,
            buff: MaxMana(28.0),
            buff_duration_secs: 270.0,
            consume_secs: 1.00,
            return_container: None,
        },
        Voxel::FoodDrinkHotChocolate => ConsumableSpec {
            category: Drink,
            hunger: 10.0,
            thirst: 26.0,
            heal: 5.0,
            thermal: 16.0,
            buff: ColdResist(0.35),
            buff_duration_secs: 360.0,
            consume_secs: 1.25,
            return_container: None,
        },
        Voxel::FoodDrinkWaterCanteen => ConsumableSpec {
            category: Drink,
            hunger: 0.0,
            thirst: 35.0,
            heal: 2.0,
            thermal: -6.0,
            buff: ConsumableBuff::None,
            buff_duration_secs: 0.0,
            consume_secs: 0.95,
            return_container: Some(Voxel::FoodDrinkWaterCanteenEmpty),
        },

        // ==================== FRESH FRUITS, BERRIES & RAW CROPS ====================
        Voxel::FoodSweetBerries => ConsumableSpec {
            category: Food,
            hunger: 8.0,
            thirst: 6.0,
            heal: 2.0,
            thermal: -2.0,
            buff: StaminaRegen(0.15),
            buff_duration_secs: 120.0,
            consume_secs: 0.75,
            return_container: None,
        },
        Voxel::FoodApple => ConsumableSpec {
            category: Food,
            hunger: 10.0,
            thirst: 8.0,
            heal: 3.0,
            thermal: -2.0,
            buff: StaminaRegen(0.18),
            buff_duration_secs: 150.0,
            consume_secs: 0.90,
            return_container: None,
        },
        Voxel::FoodLemon => ConsumableSpec {
            category: Food,
            hunger: 6.0,
            thirst: 10.0,
            heal: 2.0,
            thermal: -4.0,
            buff: ManaRegen(1.5),
            buff_duration_secs: 150.0,
            consume_secs: 0.85,
            return_container: None,
        },
        Voxel::FoodOrange => ConsumableSpec {
            category: Food,
            hunger: 10.0,
            thirst: 12.0,
            heal: 3.0,
            thermal: -4.0,
            buff: HeatResist(0.16),
            buff_duration_secs: 150.0,
            consume_secs: 0.95,
            return_container: None,
        },
        Voxel::FoodPear => ConsumableSpec {
            category: Food,
            hunger: 10.0,
            thirst: 10.0,
            heal: 3.0,
            thermal: -2.0,
            buff: MaxMana(15.0),
            buff_duration_secs: 180.0,
            consume_secs: 0.90,
            return_container: None,
        },
        Voxel::FoodMelonSlice => ConsumableSpec {
            category: Food,
            hunger: 8.0,
            thirst: 14.0,
            heal: 2.0,
            thermal: -6.0,
            buff: HeatResist(0.15),
            buff_duration_secs: 120.0,
            consume_secs: 0.85,
            return_container: None,
        },
        Voxel::FoodCoconutOpen => ConsumableSpec {
            category: Food,
            hunger: 14.0,
            thirst: 18.0,
            heal: 3.0,
            thermal: -6.0,
            buff: HeatResist(0.18),
            buff_duration_secs: 150.0,
            consume_secs: 1.15,
            return_container: None,
        },
        Voxel::FoodCarrot
        | Voxel::FoodPotato
        | Voxel::FoodBeetroot
        | Voxel::FoodOnion
        | Voxel::FoodCabbage
        | Voxel::FoodTomato
        | Voxel::FoodPumpkinSlice => ConsumableSpec {
            category: Food,
            hunger: 8.0,
            thirst: 3.0,
            heal: 1.0,
            thermal: 0.0,
            buff: ConsumableBuff::None,
            buff_duration_secs: 0.0,
            consume_secs: 1.10,
            return_container: None,
        },
        Voxel::CraftSugar => ConsumableSpec {
            category: Food,
            hunger: 4.0,
            thirst: -2.0,
            heal: 0.0,
            thermal: 0.0,
            buff: StaminaRegen(0.22),
            buff_duration_secs: 90.0,
            consume_secs: 0.75,
            return_container: None,
        },

        // ==================== RAW MEATS, FISH & EGGS ====================
        Voxel::FoodBeefRaw
        | Voxel::FoodPorkchopRaw
        | Voxel::FoodMutton
        | Voxel::FoodChickenRaw
        | Voxel::FoodRabbitRaw
        | Voxel::FoodHamRaw
        | Voxel::FoodBaconRaw
        | Voxel::FoodChickenCuts
        | Voxel::FoodMuttonChops => ConsumableSpec {
            category: Food,
            hunger: 10.0,
            thirst: 0.0,
            heal: 0.0,
            thermal: 0.0,
            buff: Poisoned,
            buff_duration_secs: 12.0,
            consume_secs: 1.20,
            return_container: None,
        },
        Voxel::FoodCodRaw
        | Voxel::FoodSalmonRaw
        | Voxel::FoodSalmonSlice
        | Voxel::FoodTropicalFish
        | Voxel::FoodFishFilletRaw => ConsumableSpec {
            category: Food,
            hunger: 8.0,
            thirst: 2.0,
            heal: 0.0,
            thermal: -2.0,
            buff: Poisoned,
            buff_duration_secs: 12.0,
            consume_secs: 1.15,
            return_container: None,
        },
        Voxel::DropEgg => ConsumableSpec {
            category: Food,
            hunger: 6.0,
            thirst: 0.0,
            heal: 0.0,
            thermal: 0.0,
            buff: ConsumableBuff::None,
            buff_duration_secs: 0.0,
            consume_secs: 0.90,
            return_container: None,
        },
        Voxel::FoodRottenFlesh => ConsumableSpec {
            category: Food,
            hunger: 10.0,
            thirst: -8.0,
            heal: -6.0,
            thermal: 0.0,
            buff: Poisoned,
            buff_duration_secs: 20.0,
            consume_secs: 1.25,
            return_container: None,
        },

        // ==================== COOKED MEATS & FISH ====================
        Voxel::FoodBeefCooked | Voxel::FoodPorkchopCooked | Voxel::FoodHamCooked => {
            ConsumableSpec {
                category: Food,
                hunger: 32.0,
                thirst: -2.0,
                heal: 12.0,
                thermal: 8.0,
                buff: MaxHealth(25.0),
                buff_duration_secs: 360.0,
                consume_secs: 1.50,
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
                consume_secs: 1.40,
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
                consume_secs: 1.25,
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
            consume_secs: 1.30,
            return_container: None,
        },
        Voxel::FoodFishFilletCooked => ConsumableSpec {
            category: Food,
            hunger: 22.0,
            thirst: 2.0,
            heal: 8.0,
            thermal: 4.0,
            buff: MaxStamina(16.0),
            buff_duration_secs: 270.0,
            consume_secs: 1.25,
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
            consume_secs: 1.15,
            return_container: None,
        },

        // ==================== BAKED GOODS, ROASTS & SWEETS ====================
        Voxel::FoodPotatoBaked => ConsumableSpec {
            category: Food,
            hunger: 20.0,
            thirst: 0.0,
            heal: 6.0,
            thermal: 8.0,
            buff: MaxStamina(20.0),
            buff_duration_secs: 270.0,
            consume_secs: 1.30,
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
            consume_secs: 1.25,
            return_container: None,
        },
        Voxel::FoodChocolateBar => ConsumableSpec {
            category: Food,
            hunger: 18.0,
            thirst: -2.0,
            heal: 5.0,
            thermal: 3.0,
            buff: ManaRegen(2.2),
            buff_duration_secs: 270.0,
            consume_secs: 0.95,
            return_container: None,
        },
        Voxel::FoodCookie => ConsumableSpec {
            category: Food,
            hunger: 12.0,
            thirst: -2.0,
            heal: 3.0,
            thermal: 2.0,
            buff: StaminaRegen(0.22),
            buff_duration_secs: 180.0,
            consume_secs: 0.75,
            return_container: None,
        },
        Voxel::FoodCheeseSlice => ConsumableSpec {
            category: Food,
            hunger: 16.0,
            thirst: -2.0,
            heal: 4.0,
            thermal: 3.0,
            buff: StaminaRegen(0.25),
            buff_duration_secs: 240.0,
            consume_secs: 0.90,
            return_container: None,
        },
        Voxel::FoodCheeseWheel => ConsumableSpec {
            category: Food,
            hunger: 28.0,
            thirst: -4.0,
            heal: 6.0,
            thermal: 3.0,
            buff: MaxHealth(15.0),
            buff_duration_secs: 240.0,
            consume_secs: 3.20,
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
            consume_secs: 1.30,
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
            consume_secs: 1.50,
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
            consume_secs: 1.70,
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
            consume_secs: 1.70,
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
            consume_secs: 1.55,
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
            consume_secs: 1.80,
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
            consume_secs: 1.80,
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
            consume_secs: 1.80,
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
        ConsumableBuff::MaxMana(v) => {
            let s = format!("{v:.0}");
            Some(fmt_buff(
                "consumable.buff.max_mana",
                &s,
                format!("+{s} Max Mana ({dur})"),
            ))
        }
        ConsumableBuff::ManaRegen(v) => {
            let s = format!("{v:.1}");
            Some(fmt_buff(
                "consumable.buff.mana_regen",
                &s,
                format!("+{s}/s Mana Regen ({dur})"),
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
