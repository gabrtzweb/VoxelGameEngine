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
    // Block translations cleared: falls back to raw block id
    let water_label = loc.t_block(Voxel::LiquidWater);
    assert_eq!(water_label, "liquid_water");

    // Switch to English
    loc.set_locale(Locale::EnUs);
    let water_label_en = loc.t_block(Voxel::LiquidWater);
    assert_eq!(water_label_en, "liquid_water");

    // Key fallback to key itself if not found
    assert_eq!(loc.t("non.existent.key"), "non.existent.key");
}
