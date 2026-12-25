use crate::{
    core::Localization,
    entities::{MobDisposition, MobKind},
    generation::BiomeType,
    player::{CharacterRace, CharacterSubrace},
    world::Voxel,
};

fn trim_secs(secs: f32) -> String {
    let s = format!("{secs:.2}");
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    format!("{trimmed}s")
}

fn best_tool_label(voxel: Voxel, loc: Option<&Localization>) -> String {
    let t = |key: &str, fallback: &str| -> String {
        loc.map_or_else(|| fallback.to_string(), |l| l.t(key).to_string())
    };
    if voxel.is_fluid() {
        return t("journal.tip.tool.bucket", "Bucket");
    }
    if voxel.is_unbreakable() {
        return t("journal.tip.tool.unbreakable", "Unbreakable");
    }
    let id = voxel.id();
    if id.starts_with("rock_")
        || id.starts_with("ore_")
        || id.starts_with("crystal_")
        || id.starts_with("liquid_frost_")
    {
        return t("journal.tip.tool.pickaxe", "Pickaxe");
    }
    if id.starts_with("deco_") && !id.starts_with("deco_path_") {
        return t("journal.tip.tool.hammer", "Hammer / Pickaxe");
    }
    if voxel.is_leaves_const() || voxel.is_shearable_vegetation() {
        return t("journal.tip.tool.shears", "Shears");
    }
    if id.starts_with("tree_") || id.starts_with("util_") || voxel.is_campfire() {
        return t("journal.tip.tool.axe", "Axe");
    }
    if id.starts_with("soil_") || id.starts_with("deco_path_") {
        return t("journal.tip.tool.shovel", "Shovel");
    }
    if voxel.is_crop_billboard() || id.starts_with("wild_") {
        return t("journal.tip.tool.hoe", "Hoe / Hand");
    }
    if id.starts_with("organic_") || id.starts_with("nest_") {
        return t("journal.tip.tool.knife", "Knife / Hand");
    }
    t("journal.tip.tool.hand", "Any / Hand")
}

pub(super) fn format_journal_voxel_tooltip(
    voxel: Voxel,
    is_discovered: bool,
    loc: Option<&Localization>,
) -> String {
    let t = |key: &str, fallback: &str| -> String {
        loc.map_or_else(|| fallback.to_string(), |l| l.t(key).to_string())
    };

    let base = crate::menu::inventory::tooltip::format_item_tooltip(voxel, None, loc);
    let mut lines: Vec<String> = vec![base];

    if let Some(spec) = crate::gameplay::consumables::consumable_spec(voxel) {
        lines.push(format!(
            "{}: {}",
            t("journal.tip.consume_time", "Consume Time"),
            trim_secs(spec.consume_secs)
        ));
        if let Some(container) = spec.return_container {
            let cname = loc.map_or_else(
                || container.label().to_string(),
                |l| l.t_block(container).to_string(),
            );
            lines.push(format!(
                "{}: {cname}",
                t("journal.tip.returns", "Returns")
            ));
        }
    }

    if crate::gameplay::crops::seed_to_crop(voxel).is_some() {
        lines.push(t("journal.tip.plant_on", "Plant on: Tilled Soil"));
    }

    if !voxel.is_inventory_only_item() {
        lines.push(format!(
            "{}: {}",
            t("journal.tip.best_tool", "Best Tool"),
            best_tool_label(voxel, loc)
        ));
        if !voxel.is_fluid() && !voxel.is_unbreakable() {
            let bt = voxel.base_break_time_secs();
            if bt.is_finite() {
                let bt_str = if bt <= 0.2 {
                    t("journal.tip.instant", "Instant")
                } else {
                    format!("{bt:.1}s")
                };
                lines.push(format!(
                    "{}: {bt_str}",
                    t("journal.tip.break_time", "Break Time")
                ));
            }
        }
        let light = voxel.emission_level();
        if light > 0 {
            lines.push(format!(
                "{}: {light}",
                t("journal.tip.light_level", "Light Level")
            ));
        }
    }

    if !is_discovered {
        lines.push(String::new());
        lines.push(t("journal.tip.undiscovered", "Not yet discovered"));
    }

    lines.join("\n")
}

pub(super) fn format_journal_biome_tooltip(
    biome: BiomeType,
    is_discovered: bool,
    loc: Option<&Localization>,
) -> String {
    let t = |key: &str, fallback: &str| -> String {
        loc.map_or_else(|| fallback.to_string(), |l| l.t(key).to_string())
    };
    let cfg = biome.config();
    let name = t(biome.translation_key(), biome.name());
    let cat = t(biome.category_key(), biome.category_key());
    let surf = loc.map_or_else(
        || cfg.surface_material.label().to_string(),
        |l| l.t_block(cfg.surface_material).to_string(),
    );
    let stone = loc.map_or_else(
        || cfg.primary_stone.label().to_string(),
        |l| l.t_block(cfg.primary_stone).to_string(),
    );

    let mut lines = vec![
        name,
        format!("{}: {cat}", t("journal.tip.category", "Category")),
        format!(
            "{}: {surf}  •  {}: {stone}",
            t("journal.tip.surface", "Surface"),
            t("journal.tip.stone", "Stone")
        ),
    ];

    let desc_key = format!("{}.desc", biome.translation_key());
    let desc = loc.map_or_else(String::new, |l| l.t(&desc_key).to_string());
    if !desc.is_empty() && desc != desc_key {
        lines.push(String::new());
        lines.push(desc);
    }

    if !is_discovered {
        lines.push(String::new());
        lines.push(t("journal.tip.undiscovered", "Not yet discovered"));
    }

    lines.join("\n")
}

pub(super) fn format_journal_subrace_tooltip(
    subrace: CharacterSubrace,
    is_discovered: bool,
    loc: Option<&Localization>,
) -> String {
    let t = |key: &str, fallback: &str| -> String {
        loc.map_or_else(|| fallback.to_string(), |l| l.t(key).to_string())
    };
    let parent_race = subrace.parent_race();
    let race_label = match parent_race {
        CharacterRace::Human => t("menu.race.human", "Human"),
        CharacterRace::Elf => t("menu.race.elf", "Elf"),
        CharacterRace::Dwarf => t("menu.race.dwarf", "Dwarf"),
    };
    let name = subrace.display_name(loc).to_string();
    let spec = MobKind::Npc(subrace).spec();
    let attrs = subrace.attributes();
    let disp = t("journal.disposition.neutral", "Neutral");

    let mut lines = vec![
        format!("{name} ({race_label})"),
        format!("{}: {disp}", t("journal.tip.disposition", "Disposition")),
        format!(
            "{}: {:.0}  •  {}: {:.0}",
            t("journal.tip.health", "Health"),
            spec.max_health,
            t("journal.tip.attack", "Attack"),
            spec.attack_damage
        ),
        format!(
            "{}: {}  •  {}: {}",
            t("journal.tip.stamina", "Stamina"),
            attrs.max_stamina,
            t("journal.tip.defense", "Defense"),
            attrs.defense
        ),
        format!(
            "{}: {:.2}x",
            t("journal.tip.speed", "Speed"),
            attrs.move_speed_multiplier
        ),
    ];

    let desc_key = subrace.desc_key();
    let desc = t(desc_key, "");
    if !desc.is_empty() && desc != desc_key {
        lines.push(String::new());
        lines.push(desc);
    }

    if !is_discovered {
        lines.push(String::new());
        lines.push(t("journal.tip.undiscovered", "Not yet discovered"));
    }

    lines.join("\n")
}

pub(super) fn format_journal_mob_tooltip(
    kind: MobKind,
    is_discovered: bool,
    loc: Option<&Localization>,
) -> String {
    let t = |key: &str, fallback: &str| -> String {
        loc.map_or_else(|| fallback.to_string(), |l| l.t(key).to_string())
    };
    let name = kind.display_name(loc);
    let spec = kind.spec();
    let disp = match spec.disposition {
        MobDisposition::Passive => t("journal.disposition.passive", "Passive"),
        MobDisposition::Skittish => t("journal.disposition.skittish", "Skittish"),
        MobDisposition::Neutral => t("journal.disposition.neutral", "Neutral"),
        MobDisposition::Hostile => t("journal.disposition.hostile", "Hostile"),
    };
    let habitat = if kind.is_aquatic() {
        t("journal.tip.habitat.aquatic", "Aquatic")
    } else if kind.is_aerial() {
        t("journal.tip.habitat.aerial", "Aerial")
    } else {
        t("journal.tip.habitat.terrestrial", "Land")
    };

    let mut stat_parts = vec![format!(
        "{}: {:.0}",
        t("journal.tip.health", "Health"),
        spec.max_health
    )];
    if spec.attack_damage > 0.0 {
        stat_parts.push(format!(
            "{}: {:.0}",
            t("journal.tip.attack", "Attack"),
            spec.attack_damage
        ));
    }
    stat_parts.push(format!(
        "{}: {:.1} m/s",
        t("journal.tip.speed", "Speed"),
        spec.run_speed
    ));

    let mut lines = vec![
        name,
        format!(
            "{}: {disp}  •  {}: {habitat}",
            t("journal.tip.disposition", "Disposition"),
            t("journal.tip.habitat", "Habitat")
        ),
        stat_parts.join("  •  "),
    ];

    if !spec.drops.is_empty() {
        let drop_names: Vec<String> = spec
            .drops
            .iter()
            .map(|(v, _, _)| {
                loc.map_or_else(|| v.label().to_string(), |l| l.t_block(*v).to_string())
            })
            .collect();
        lines.push(format!(
            "{}: {}",
            t("journal.tip.drops", "Drops"),
            drop_names.join(", ")
        ));
    }

    let desc_key = format!("mob.{}.desc", kind.id());
    let desc = loc.map_or_else(String::new, |l| l.t(&desc_key).to_string());
    if !desc.is_empty() && desc != desc_key {
        lines.push(String::new());
        lines.push(desc);
    }

    if !is_discovered {
        lines.push(String::new());
        lines.push(t("journal.tip.undiscovered", "Not yet discovered"));
    }

    lines.join("\n")
}
