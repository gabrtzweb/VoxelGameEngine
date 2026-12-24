use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::core::LocalConfig;

/// Supported language locales in the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default, Reflect)]
pub enum Locale {
    #[default]
    EnUs,
    PtBr,
}

impl Locale {
    pub fn code(self) -> &'static str {
        match self {
            Self::EnUs => "en_us",
            Self::PtBr => "pt_br",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::EnUs => "English",
            Self::PtBr => "Português",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code.to_lowercase().replace(['-', '.'], "_").as_str() {
            "pt_br" | "pt" | "portugues" | "português" => Self::PtBr,
            _ => Self::EnUs,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::EnUs => Self::PtBr,
            Self::PtBr => Self::EnUs,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::EnUs => Self::PtBr,
            Self::PtBr => Self::EnUs,
        }
    }
}

/// Central localization manager holding translation tables for active locale and fallback.
#[derive(Resource, Debug, Clone)]
pub struct Localization {
    pub active_locale: Locale,
    translations: HashMap<String, String>,
    fallback: HashMap<String, String>,
}

impl Default for Localization {
    fn default() -> Self {
        let mut loc = Self {
            active_locale: Locale::EnUs,
            translations: HashMap::new(),
            fallback: HashMap::new(),
        };
        loc.reload();
        loc
    }
}

impl Localization {
    pub fn new(locale: Locale) -> Self {
        let mut loc = Self {
            active_locale: locale,
            translations: HashMap::new(),
            fallback: HashMap::new(),
        };
        loc.reload();
        loc
    }

    /// Switches the active locale and reloads translation mapping immediately.
    pub fn set_locale(&mut self, locale: Locale) {
        if self.active_locale != locale {
            self.active_locale = locale;
            self.reload_active();
        }
    }

    /// Full reload of fallback (`en_us`) and active locale dictionaries from disk.
    pub fn reload(&mut self) {
        self.fallback = Self::load_file("en_us");
        self.reload_active();
    }

    fn reload_active(&mut self) {
        if self.active_locale == Locale::EnUs {
            self.translations.clear();
        } else {
            self.translations = Self::load_file(self.active_locale.code());
        }
    }

    fn load_file(code: &str) -> HashMap<String, String> {
        let paths = [
            format!("assets/lang/{}.json", code),
            format!("assets/lang/{}.json", code.replace('_', ".")),
        ];

        for path in &paths {
            if Path::new(path).exists()
                && let Ok(content) = fs::read_to_string(path)
                && let Ok(map) = serde_json::from_str::<HashMap<String, String>>(&content)
            {
                return map;
            }
        }
        HashMap::new()
    }

    /// Translates a key, falling back to English, then returning the key itself.
    #[inline]
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        if let Some(val) = self.translations.get(key) {
            val.as_str()
        } else if let Some(val) = self.fallback.get(key) {
            val.as_str()
        } else {
            key
        }
    }

    /// Formats a template string replacing `{0}`, `{1}`, etc. with corresponding arguments.
    pub fn t_fmt(&self, key: &str, args: &[&str]) -> String {
        let template = self.t(key);
        let extra: usize = args.iter().map(|a| a.len()).sum();
        let mut out = String::with_capacity(template.len() + extra);
        let bytes = template.as_bytes();
        let mut i = 0;
        let mut last = 0;
        while i < bytes.len() {
            if bytes[i] == b'{'
                && let Some(close_rel) = bytes[i + 1..].iter().position(|&b| b == b'}')
                && close_rel > 0
                && let Ok(idx_str) = std::str::from_utf8(&bytes[i + 1..i + 1 + close_rel])
                && let Ok(arg_idx) = idx_str.parse::<usize>()
                && let Some(arg) = args.get(arg_idx)
            {
                out.push_str(&template[last..i]);
                out.push_str(arg);
                i += 1 + close_rel + 1;
                last = i;
                continue;
            }
            i += 1;
        }
        out.push_str(&template[last..]);
        out
    }
}

/// Decoupled trait implemented by block/voxel types for localized display lookups.
pub trait LocalizedVoxel: Copy {
    fn block_id(self) -> &'static str;
    fn fallback_label(self) -> &'static str;
    fn is_item(self) -> bool {
        false
    }
}

impl Localization {
    /// Translates a voxel block (`"block.<id>"`) or inventory-only item (`"item.<id>"`) label,
    /// falling back to `voxel.block_id()`.
    #[inline]
    pub fn t_block<V: LocalizedVoxel>(&self, voxel: V) -> &str {
        let prefix: &[u8] = if voxel.is_item() {
            b"item."
        } else {
            b"block."
        };
        let id = voxel.block_id().as_bytes();
        let total = prefix.len() + id.len();
        let mut stack_buf = [0u8; 64];
        if total <= stack_buf.len() {
            stack_buf[..prefix.len()].copy_from_slice(prefix);
            stack_buf[prefix.len()..total].copy_from_slice(id);
            if let Ok(key) = std::str::from_utf8(&stack_buf[..total]) {
                if let Some(val) = self.translations.get(key) {
                    return val.as_str();
                } else if let Some(val) = self.fallback.get(key) {
                    return val.as_str();
                }
                return voxel.block_id();
            }
        }
        let prefix_str = if voxel.is_item() { "item." } else { "block." };
        let key = format!("{prefix_str}{}", voxel.block_id());
        if let Some(val) = self.translations.get(&key) {
            val.as_str()
        } else if let Some(val) = self.fallback.get(&key) {
            val.as_str()
        } else {
            voxel.block_id()
        }
    }
}

pub struct LocalizationPlugin;

impl Plugin for LocalizationPlugin {
    fn build(&self, app: &mut App) {
        let initial_locale = app
            .world()
            .get_resource::<LocalConfig>()
            .map(|c| Locale::from_code(&c.language))
            .unwrap_or_default();

        app.insert_resource(Localization::new(initial_locale));
    }
}
