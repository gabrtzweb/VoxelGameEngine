use std::collections::BTreeMap;

pub const MAX_SKILL_RANK: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillAvailability {
    Available,
    ComingSoon {
        loc_key: &'static str,
        fallback: &'static str,
    },
}

/// Returns whether a skill can be unlocked right now or depends on an unimplemented future system.
pub fn skill_availability(id: &str) -> SkillAvailability {
    match id {
        "neat_joinery" | "stonecutter" | "smelter" | "masterwork" => {
            SkillAvailability::ComingSoon {
                loc_key: "skills.unavailable.crafting",
                fallback: "Unavailable — Coming in Phase 6 (Crafting)",
            }
        }
        "eagle_eye" | "ancestral_bow" => SkillAvailability::ComingSoon {
            loc_key: "skills.unavailable.archery",
            fallback: "Unavailable — Coming in Phase 7 (Archery & Magic)",
        },
        "ore_sense" => SkillAvailability::ComingSoon {
            loc_key: "skills.unavailable.caverns",
            fallback: "Unavailable — Coming in Phase 5 (Massive Caverns)",
        },
        "cartographer" => SkillAvailability::ComingSoon {
            loc_key: "skills.unavailable.landmarks",
            fallback: "Unavailable — Coming in Phase 8 (Lore & Landmarks)",
        },
        _ => SkillAvailability::Available,
    }
}

/// Pre-aggregated passive bonuses from all unlocked skills.
/// Recomputed strictly when skill ranks change or a character loads — zero per-frame cost.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveSkillBonuses {
    // Combat
    pub melee_damage_mult: f32,
    pub heavy_weapon_damage_mult: f32,
    pub crit_chance: f32,
    pub crit_damage_bonus: f32,
    pub stealth_crit_damage_bonus: f32,
    pub executioner_damage_bonus: f32,
    pub incoming_damage_reduction: f32,
    // Vitals & Defense
    pub max_health_flat: f32,
    pub max_health_mult: f32,
    pub max_stamina_flat: f32,
    pub max_mana_flat: f32,
    pub mana_regen_mult: f32,
    pub defense_flat: f32,
    pub heavy_armor_defense_flat: f32,
    pub knockback_resistance: f32,
    pub cold_resistance: f32,
    pub heat_resistance: f32,
    pub hazard_damage_reduction: f32,
    pub fire_lava_damage_reduction: f32,
    pub fall_damage_reduction: f32,
    pub oxygen_drain_mult: f32,
    pub stamina_drain_mult: f32,
    pub stamina_regen_mult: f32,
    pub outdoor_stamina_regen_mult: f32,
    pub cold_stamina_regen_mult: f32,
    pub heat_thirst_drain_mult: f32,
    // Movement & Stealth
    pub move_speed_mult: f32,
    pub swim_speed_mult: f32,
    pub jump_height_bonus: f32,
    pub cold_biome_speed_mult: f32,
    pub arid_biome_speed_mult: f32,
    pub forest_sprint_mult: f32,
    pub footstep_noise_mult: f32,
    pub crouch_detection_mult: f32,
    // Gathering & Durability
    pub mining_speed_mult: f32,
    pub stone_mining_mult: f32,
    pub deep_stone_mining_mult: f32,
    pub wood_mining_mult: f32,
    pub reach_bonus_blocks: f32,
    pub tool_wear_save_chance: f32,
    pub underground_wear_save_chance: f32,
    pub bonus_crop_drop_chance: f32,
    pub bonus_ore_drop_chance: f32,
    pub bonus_crystal_drop_chance: f32,
    pub bonus_rare_drop_chance: f32,
    // Utility, Exploration & XP
    pub xp_gain_mult: f32,
    pub food_buff_duration_mult: f32,
    pub food_restore_mult: f32,
    pub cave_vision_bonus: f32,
    pub map_reveal_bonus_chunks: i32,
}

impl Default for ActiveSkillBonuses {
    fn default() -> Self {
        Self {
            melee_damage_mult: 1.0,
            heavy_weapon_damage_mult: 1.0,
            crit_chance: 0.0,
            crit_damage_bonus: 0.0,
            stealth_crit_damage_bonus: 0.0,
            executioner_damage_bonus: 0.0,
            incoming_damage_reduction: 0.0,
            max_health_flat: 0.0,
            max_health_mult: 1.0,
            max_stamina_flat: 0.0,
            max_mana_flat: 0.0,
            mana_regen_mult: 1.0,
            defense_flat: 0.0,
            heavy_armor_defense_flat: 0.0,
            knockback_resistance: 0.0,
            cold_resistance: 0.0,
            heat_resistance: 0.0,
            hazard_damage_reduction: 0.0,
            fire_lava_damage_reduction: 0.0,
            fall_damage_reduction: 0.0,
            oxygen_drain_mult: 1.0,
            stamina_drain_mult: 1.0,
            stamina_regen_mult: 1.0,
            outdoor_stamina_regen_mult: 1.0,
            cold_stamina_regen_mult: 1.0,
            heat_thirst_drain_mult: 1.0,
            move_speed_mult: 1.0,
            swim_speed_mult: 1.0,
            jump_height_bonus: 0.0,
            cold_biome_speed_mult: 1.0,
            arid_biome_speed_mult: 1.0,
            forest_sprint_mult: 1.0,
            footstep_noise_mult: 1.0,
            crouch_detection_mult: 1.0,
            mining_speed_mult: 1.0,
            stone_mining_mult: 1.0,
            deep_stone_mining_mult: 1.0,
            wood_mining_mult: 1.0,
            reach_bonus_blocks: 0.0,
            tool_wear_save_chance: 0.0,
            underground_wear_save_chance: 0.0,
            bonus_crop_drop_chance: 0.0,
            bonus_ore_drop_chance: 0.0,
            bonus_crystal_drop_chance: 0.0,
            bonus_rare_drop_chance: 0.0,
            xp_gain_mult: 1.0,
            food_buff_duration_mult: 1.0,
            food_restore_mult: 1.0,
            cave_vision_bonus: 0.0,
            map_reveal_bonus_chunks: 0,
        }
    }
}

pub fn compute_skill_bonuses(ranks: &BTreeMap<String, u8>) -> ActiveSkillBonuses {
    let mut b = ActiveSkillBonuses::default();
    for (id, &raw_rank) in ranks {
        let rank = raw_rank.min(MAX_SKILL_RANK);
        if rank == 0 || matches!(skill_availability(id), SkillAvailability::ComingSoon { .. }) {
            continue;
        }
        let r = rank as f32;
        let f = r / (MAX_SKILL_RANK as f32);
        match id.as_str() {
            // Combat
            "steady_grip" => b.melee_damage_mult += 0.08 * r,
            "iron_guard" => b.incoming_damage_reduction += 0.10 * f,
            "precision_strike" => {
                b.crit_chance += 0.05 * f;
                b.crit_damage_bonus += 0.15 * f;
            }
            "second_wind" => b.stamina_regen_mult += 0.12 * f,
            "warlord_resolve" => {
                b.max_health_mult += 0.15 * f;
                b.knockback_resistance += 0.15 * f;
            }
            "executioner" => b.executioner_damage_bonus += 0.20 * f,
            // Gathering
            "keen_pick" => b.stone_mining_mult += 0.10 * f,
            "woodsman" => b.wood_mining_mult += 0.12 * f,
            "green_thumb" => b.bonus_crop_drop_chance += 0.25 * f,
            "prospector" => b.bonus_ore_drop_chance += 0.15 * f,
            "master_harvester" => b.bonus_crop_drop_chance += 0.20 * f,
            "deep_delver" => b.underground_wear_save_chance += 0.20 * f,
            // Crafting (active today via durability & buff duration)
            "artisan" => b.tool_wear_save_chance += 0.15 * f,
            "alchemist" => b.food_buff_duration_mult += 0.25 * f,
            // Exploration
            "lightfooted" => b.move_speed_mult += 0.05 * f,
            "pathfinder" => b.map_reveal_bonus_chunks += (rank as i32) * 2,
            "climber" => b.stamina_drain_mult *= 1.0 - 0.15 * f,
            "weatherproof" => {
                b.cold_resistance += 0.15 * f;
                b.heat_resistance += 0.15 * f;
            }
            "wayfarer" => b.outdoor_stamina_regen_mult += 0.20 * f,
            // Human Racial
            "versatility" => b.xp_gain_mult += 0.06 * f,
            "resolve" => {
                b.max_health_flat += 10.0 * f;
                b.max_stamina_flat += 10.0 * f;
            }
            "pioneer" => b.mining_speed_mult += 0.10 * f,
            "winter_blood" => {
                b.cold_resistance += 0.25 * f;
                b.cold_biome_speed_mult += 0.06 * f;
            }
            "bearhide" => {
                b.defense_flat += 3.0 * f;
                b.knockback_resistance += 0.15 * f;
            }
            "highland_stamina" => b.cold_stamina_regen_mult += 0.15 * f,
            "quick_mind" => b.xp_gain_mult += 0.10 * f,
            "dune_stride" => b.arid_biome_speed_mult += 0.08 * f,
            "sunborn" => {
                b.heat_resistance += 0.25 * f;
                b.heat_thirst_drain_mult *= 1.0 - 0.15 * f;
            }
            "tide_runner" => b.swim_speed_mult += 0.20 * f,
            "deep_breath" => b.oxygen_drain_mult *= 1.0 - 0.33 * f,
            "mariner_fortune" => b.bonus_rare_drop_chance += 0.20 * f,
            // Elf Racial
            "graceful_leap" => {
                b.jump_height_bonus += 0.25 * f;
                b.fall_damage_reduction += 0.15 * f;
            }
            "silent_tread" => b.footstep_noise_mult *= 1.0 - 0.15 * f,
            "canopy_sprint" => b.forest_sprint_mult += 0.10 * f,
            "forest_veil" => b.crouch_detection_mult *= 1.0 - 0.30 * f,
            "abyssal_sight" => b.cave_vision_bonus += 0.35 * f,
            "shadow_ambush" => b.stealth_crit_damage_bonus += 0.25 * f,
            "crystal_affinity" => b.bonus_crystal_drop_chance += 0.25 * f,
            "arcane_resonance" => {
                b.mana_regen_mult += 0.20 * f;
                b.max_mana_flat += 15.0 * f;
            }
            "starlight_aim" => b.crit_chance += 0.12 * f,
            "aether_ward" => {
                b.hazard_damage_reduction += 0.15 * f;
                b.incoming_damage_reduction += 0.08 * f;
            }
            // Dwarf Racial
            "stoneborn" => {
                b.mining_speed_mult += 0.10 * f;
                b.reach_bonus_blocks += 0.25 * f;
            }
            "stout_frame" => {
                b.max_health_flat += 15.0 * f;
                b.knockback_resistance += 0.15 * f;
            }
            "forge_master" => b.tool_wear_save_chance += 0.10 * f,
            "granite_bulwark" => b.heavy_armor_defense_flat += 4.0 * f,
            "seismic_blow" => b.heavy_weapon_damage_mult += 0.18 * f,
            "peak_endurance" => {
                b.cold_resistance += 0.20 * f;
                b.stamina_drain_mult *= 1.0 - 0.15 * f;
            }
            "magma_ward" => {
                b.heat_resistance += 0.30 * f;
                b.fire_lava_damage_reduction += 0.30 * f;
            }
            "relentless_pick" => b.deep_stone_mining_mult += 0.15 * f,
            "golden_hammer" => b.tool_wear_save_chance += 0.20 * f,
            "hearty_brew" => {
                b.food_buff_duration_mult += 0.35 * f;
                b.food_restore_mult += 0.15 * f;
            }
            "rich_vein" => {
                b.bonus_ore_drop_chance += 0.15 * f;
                b.bonus_crystal_drop_chance += 0.15 * f;
            }
            _ => {}
        }
    }

    b.tool_wear_save_chance = b.tool_wear_save_chance.clamp(0.0, 0.65);
    b.underground_wear_save_chance = b.underground_wear_save_chance.clamp(0.0, 0.50);
    b.incoming_damage_reduction = b.incoming_damage_reduction.clamp(0.0, 0.50);
    b.hazard_damage_reduction = b.hazard_damage_reduction.clamp(0.0, 0.75);
    b.fire_lava_damage_reduction = b.fire_lava_damage_reduction.clamp(0.0, 0.75);
    b.fall_damage_reduction = b.fall_damage_reduction.clamp(0.0, 0.90);
    b.knockback_resistance = b.knockback_resistance.clamp(0.0, 0.85);
    b.crit_chance = b.crit_chance.clamp(0.0, 0.75);
    b.stamina_drain_mult = b.stamina_drain_mult.clamp(0.35, 1.0);
    b.oxygen_drain_mult = b.oxygen_drain_mult.clamp(0.25, 1.0);
    b.heat_thirst_drain_mult = b.heat_thirst_drain_mult.clamp(0.35, 1.0);
    b.footstep_noise_mult = b.footstep_noise_mult.clamp(0.25, 1.0);
    b.crouch_detection_mult = b.crouch_detection_mult.clamp(0.20, 1.0);
    b
}
