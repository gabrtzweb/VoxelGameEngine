use std::{collections::BTreeMap, fs};

use voxel_game_engine::core::{Locale, Localization};
use voxel_game_engine::world::Voxel;

fn load_translations(locale: &str) -> BTreeMap<String, String> {
    let path = format!("assets/lang/{locale}.json");
    let content =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("Failed to read {path}: {error}"));
    serde_json::from_str(&content).unwrap_or_else(|error| panic!("Failed to parse {path}: {error}"))
}

fn placeholders(template: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut remaining = template;

    while let Some(open) = remaining.find('{') {
        let after_open = &remaining[open + 1..];
        let Some(close) = after_open.find('}') else {
            break;
        };
        let candidate = &after_open[..close];
        if !candidate.is_empty()
            && candidate.chars().all(|ch| ch.is_ascii_digit())
            && let Ok(index) = candidate.parse()
        {
            found.push(index);
        }
        remaining = &after_open[close + 1..];
    }

    found.sort_unstable();
    found
}

#[test]
fn test_locale_cycling() {
    assert_eq!(Locale::EnUs.next(), Locale::PtBr);
    assert_eq!(Locale::PtBr.next(), Locale::EnUs);
    assert_eq!(Locale::EnUs.prev(), Locale::PtBr);
    assert_eq!(Locale::PtBr.prev(), Locale::EnUs);
}

#[test]
fn test_locale_from_code() {
    assert_eq!(Locale::from_code("en_us"), Locale::EnUs);
    assert_eq!(Locale::from_code("pt_br"), Locale::PtBr);
    assert_eq!(Locale::from_code("pt-BR"), Locale::PtBr);
    assert_eq!(Locale::from_code("portugues"), Locale::PtBr);
    assert_eq!(Locale::from_code("unknown"), Locale::EnUs);
}

#[test]
fn test_format_translation() {
    let loc = Localization::new(Locale::EnUs);
    let formatted = loc.t_fmt("map.player_pos", &["10", "64", "-25"]);
    assert_eq!(formatted, "Player: X: 10 Y: 64 Z: -25");
}

#[test]
fn test_locale_keys_and_placeholders_match() {
    let en_us = load_translations("en_us");
    let pt_br = load_translations("pt_br");

    let missing_in_pt_br: Vec<_> = en_us
        .keys()
        .filter(|key| !pt_br.contains_key(*key))
        .cloned()
        .collect();
    let missing_in_en_us: Vec<_> = pt_br
        .keys()
        .filter(|key| !en_us.contains_key(*key))
        .cloned()
        .collect();

    assert!(
        missing_in_pt_br.is_empty() && missing_in_en_us.is_empty(),
        "Locale key sets differ. Missing in pt_br: {missing_in_pt_br:?}; missing in en_us: {missing_in_en_us:?}"
    );

    for (key, en_template) in &en_us {
        let pt_template = &pt_br[key];
        assert_eq!(
            placeholders(en_template),
            placeholders(pt_template),
            "Placeholder mismatch for translation key {key}"
        );
    }
}

#[test]
fn test_fallback_and_block_translation() {
    let mut loc = Localization::new(Locale::PtBr);
    assert_eq!(loc.t_block(Voxel::LiquidWater), "Água");
    assert_eq!(loc.t_block(Voxel::VegeMossHangingTip), "Musgo Pendente");
    assert_eq!(loc.t_block(Voxel::VegeMossHangingBody), "Musgo Pendente");
    assert_eq!(loc.t_block(Voxel::Air), "air");

    // Switch to English
    loc.set_locale(Locale::EnUs);
    assert_eq!(loc.t_block(Voxel::LiquidWater), "Water");
    assert_eq!(loc.t_block(Voxel::VegeMossHangingTip), "Hanging Moss");
    assert_eq!(loc.t_block(Voxel::VegeMossHangingBody), "Hanging Moss");
    assert_eq!(loc.t_block(Voxel::Air), "air");

    // Every non-item block must be translated in both EN and PT with no component/stage suffix leaks
    let item_prefixes = ["craft_", "drop_", "equip_", "food_", "item_", "tool_"];
    let bad_suffixes = [
        " Tip",
        " Body",
        " Stage0",
        " Stage1",
        " Stage2",
        " Stage3",
        " Stage 1",
        " Stage 2",
        " Stage 3",
        " (Off)",
        " Plant",
        " Attached",
        " Supporting",
    ];
    for locale in [Locale::EnUs, Locale::PtBr] {
        loc.set_locale(locale);
        for voxel in Voxel::ALL {
            let id = voxel.id();
            if id == "air" || id == "occupied" || item_prefixes.iter().any(|p| id.starts_with(p)) {
                continue;
            }
            let label = loc.t_block(voxel);
            assert_ne!(
                label, id,
                "Missing block translation for {id} in {locale:?}"
            );
            for suffix in bad_suffixes {
                assert!(
                    !label.ends_with(suffix),
                    "Component/stage suffix '{suffix}' leaked into {locale:?} label '{label}' for {id}"
                );
            }
        }
    }

    // Key fallback to key itself if not found
    assert_eq!(loc.t("non.existent.key"), "non.existent.key");
}
