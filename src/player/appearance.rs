use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use serde::{Deserialize, Serialize};

use super::CharacterSubrace;

pub const SKIN_ATLAS_SIZE: u32 = 128;

/// Subtle 3-option body silhouette modifier layered on top of each Race's base proportions.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum BodyBuild {
    Slim,
    #[default]
    Standard,
    Broad,
}

impl BodyBuild {
    pub const ALL: [Self; 3] = [Self::Slim, Self::Standard, Self::Broad];

    pub fn loc_key(self) -> &'static str {
        match self {
            Self::Slim => "menu.char_creator.build.slim",
            Self::Standard => "menu.char_creator.build.standard",
            Self::Broad => "menu.char_creator.build.broad",
        }
    }

    pub fn fallback_label(self) -> &'static str {
        match self {
            Self::Slim => "Slim",
            Self::Standard => "Standard",
            Self::Broad => "Broad",
        }
    }

    /// (torso_width_x, arm_width_xz, shoulder_spread_mult)
    pub fn width_multipliers(self) -> (f32, f32, f32) {
        match self {
            Self::Slim => (0.91, 0.84, 0.93),
            Self::Standard => (1.00, 1.00, 1.00),
            Self::Broad => (1.10, 1.12, 1.08),
        }
    }
}

/// Tasteful voxel gender expression: subtle 16x16 face nuance + gentle shoulder taper.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum CharacterGender {
    #[default]
    Masculine,
    Feminine,
}

impl CharacterGender {
    pub const ALL: [Self; 2] = [Self::Masculine, Self::Feminine];

    pub fn loc_key(self) -> &'static str {
        match self {
            Self::Masculine => "menu.char_creator.gender.masculine",
            Self::Feminine => "menu.char_creator.gender.feminine",
        }
    }

    pub fn fallback_label(self) -> &'static str {
        match self {
            Self::Masculine => "Masculine",
            Self::Feminine => "Feminine",
        }
    }

    /// Subtle shoulder/arm taper for feminine builds without uncanny geometry distortion.
    pub fn shoulder_multiplier(self) -> f32 {
        match self {
            Self::Masculine => 1.00,
            Self::Feminine => 0.94,
        }
    }
}

/// Selectable player voice profile (3 masculine tones + 3 feminine tones).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum VoiceProfile {
    MaleDeep,
    #[default]
    MaleStandard,
    MaleLight,
    FemaleDeep,
    FemaleStandard,
    FemaleLight,
}

impl VoiceProfile {
    pub const ALL: [Self; 6] = [
        Self::MaleDeep,
        Self::MaleStandard,
        Self::MaleLight,
        Self::FemaleDeep,
        Self::FemaleStandard,
        Self::FemaleLight,
    ];

    pub const fn is_female(self) -> bool {
        matches!(
            self,
            Self::FemaleDeep | Self::FemaleStandard | Self::FemaleLight
        )
    }

    pub const fn pitch_multiplier(self) -> f32 {
        match self {
            Self::MaleDeep => 0.86,
            Self::MaleStandard => 1.00,
            Self::MaleLight => 1.14,
            Self::FemaleDeep => 0.88,
            Self::FemaleStandard => 1.00,
            Self::FemaleLight => 1.14,
        }
    }

    pub const fn fallback_label(self) -> &'static str {
        match self {
            Self::MaleDeep => "M1 Deep",
            Self::MaleStandard => "M2 Std",
            Self::MaleLight => "M3 Light",
            Self::FemaleDeep => "F1 Deep",
            Self::FemaleStandard => "F2 Std",
            Self::FemaleLight => "F3 Light",
        }
    }
}

/// 3-stop skin shading ramp (highlight, midtone, shadow) + optional sheen.
#[derive(Clone, Copy, Debug)]
pub struct SkinRamp {
    pub highlight: [u8; 3],
    pub mid: [u8; 3],
    pub shadow: [u8; 3],
    pub perceptual_roughness: f32,
}

impl SkinRamp {
    pub const fn new(highlight: [u8; 3], mid: [u8; 3], shadow: [u8; 3]) -> Self {
        Self {
            highlight,
            mid,
            shadow,
            perceptual_roughness: 0.84,
        }
    }

    pub const fn with_sheen(mut self, roughness: f32) -> Self {
        self.perceptual_roughness = roughness;
        self
    }

    pub fn swatch_color(self) -> Color {
        Color::srgb_u8(self.mid[0], self.mid[1], self.mid[2])
    }

    /// Evaluates the 3-stop ramp at `t` in `[0.0 .. 1.0]` (0 = deep shadow, 0.5 = midtone, 1 = highlight).
    pub fn sample(self, t: f32) -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        if t < 0.5 {
            lerp_rgb(self.shadow, self.mid, t * 2.0)
        } else {
            lerp_rgb(self.mid, self.highlight, (t - 0.5) * 2.0)
        }
    }
}

/// Returns the 3 locked curated skin tone ramps for each Origin (27 total), matching the `TONS DE PELE` palette.
pub fn skin_ramps_for_origin(origin: CharacterSubrace) -> [SkinRamp; 3] {
    match origin {
        // HUMANOS — Nortenhos (fair ivory, warm peach, rosy fair)
        CharacterSubrace::Nordling => [
            SkinRamp::new([250, 228, 214], [240, 208, 190], [210, 170, 152]),
            SkinRamp::new([248, 214, 202], [236, 192, 178], [202, 152, 138]),
            SkinRamp::new([240, 194, 188], [224, 168, 160], [188, 130, 124]),
        ],
        // HUMANOS — Costeiros (olive sunlit, warm tan, golden bronze)
        CharacterSubrace::CoastalHuman => [
            SkinRamp::new([182, 172, 118], [156, 146, 94], [116, 108, 66]),
            SkinRamp::new([194, 154, 112], [166, 124, 84], [124, 88, 56]),
            SkinRamp::new([222, 186, 110], [194, 154, 82], [148, 112, 54]),
        ],
        // HUMANOS — Solarinos (rich umber, deep ebony, warm mahogany)
        CharacterSubrace::Sunlander => [
            SkinRamp::new([130, 98, 82], [104, 74, 60], [72, 48, 38]),
            SkinRamp::new([74, 68, 66], [52, 46, 46], [30, 26, 26]),
            SkinRamp::new([116, 78, 58], [88, 56, 40], [58, 34, 24]),
        ],
        // ELFOS — Altos Elfos (alabaster, warm cream, pearlescent ivory)
        CharacterSubrace::HighElf => [
            SkinRamp::new([246, 242, 236], [232, 224, 216], [198, 188, 180]).with_sheen(0.72),
            SkinRamp::new([252, 240, 218], [242, 224, 194], [206, 184, 154]).with_sheen(0.72),
            SkinRamp::new([248, 236, 224], [228, 210, 194], [190, 168, 154]).with_sheen(0.58),
        ],
        // ELFOS — Elfos da Floresta (pale moss, mist sage, woodland olive)
        CharacterSubrace::WoodElf => [
            SkinRamp::new([214, 212, 174], [188, 186, 148], [144, 142, 108]),
            SkinRamp::new([224, 232, 218], [198, 208, 192], [156, 168, 150]),
            SkinRamp::new([148, 162, 114], [122, 136, 88], [86, 98, 60]),
        ],
        // ELFOS — Elfos Sombrios (ash charcoal, twilight slate, dusk violet)
        CharacterSubrace::DarkElf => [
            SkinRamp::new([112, 114, 128], [88, 90, 102], [58, 60, 70]),
            SkinRamp::new([108, 122, 144], [82, 94, 114], [52, 62, 78]),
            SkinRamp::new([116, 98, 138], [90, 74, 110], [58, 46, 76]),
        ],
        // ANÕES — Anões das Colinas (warm clay, ochre gold, burnished copper)
        CharacterSubrace::HillDwarf => [
            SkinRamp::new([188, 158, 132], [160, 130, 104], [120, 94, 72]),
            SkinRamp::new([218, 180, 112], [190, 152, 86], [142, 110, 58]),
            SkinRamp::new([214, 148, 102], [184, 118, 76], [136, 82, 50]),
        ],
        // ANÕES — Anões da Montanha (terracotta, ruddy copper, ironstone brown)
        CharacterSubrace::MountainDwarf => [
            SkinRamp::new([222, 146, 118], [194, 116, 90], [144, 80, 60]),
            SkinRamp::new([180, 114, 94], [150, 88, 70], [108, 58, 46]),
            SkinRamp::new([168, 122, 106], [138, 96, 82], [98, 64, 54]),
        ],
        // ANÕES — Anões das Profundezas (pale granite, ash lilac, slate silver)
        CharacterSubrace::DeepDwarf => [
            SkinRamp::new([218, 212, 206], [192, 186, 180], [148, 142, 136]).with_sheen(0.76),
            SkinRamp::new([216, 208, 218], [190, 180, 192], [146, 136, 150]).with_sheen(0.76),
            SkinRamp::new([176, 184, 190], [148, 156, 162], [106, 114, 120]).with_sheen(0.70),
        ],
    }
}

pub const EYE_COLORS: [[u8; 3]; 10] = [
    [68, 46, 32],    // Dark Brown
    [122, 86, 44],   // Hazel / Amber
    [54, 118, 62],   // Forest Green
    [52, 108, 168],  // Ocean Blue
    [118, 178, 212], // Ice Blue
    [112, 120, 132], // Storm Gray
    [36, 36, 42],    // Obsidian
    [224, 182, 68],  // Golden Glow (High Elf)
    [146, 76, 196],  // Amethyst (Dark Elf)
    [196, 84, 52],   // Copper Ember (Dwarf)
];

pub const HAIR_COLORS: [[u8; 3]; 10] = [
    [34, 32, 36],    // Jet Black
    [68, 46, 34],    // Espresso Brown
    [112, 72, 46],   // Chestnut
    [156, 78, 44],   // Auburn / Copper
    [212, 176, 104], // Honey Blonde
    [232, 224, 206], // Platinum / Ivory
    [148, 152, 160], // Ash Gray
    [196, 208, 226], // Silver-Blue
    [82, 98, 64],    // Moss Brown
    [94, 68, 122],   // Dusk Violet
];

pub const OUTFIT_COLORS: [[u8; 3]; 10] = [
    [64, 96, 66],    // Forest Green
    [54, 78, 116],   // Navy Blue
    [128, 52, 52],   // Crimson Red
    [164, 128, 64],  // Ochre Gold
    [56, 60, 68],    // Charcoal
    [108, 78, 56],   // Warm Leather
    [118, 124, 134], // Slate Gray
    [188, 182, 168], // Linen Ivory
    [92, 62, 114],   // Royal Plum
    [52, 102, 104],  // Deep Teal
];

/// 3D Voxel Hairstyle options attached directly to the character's head mesh.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum HairStyle {
    Bald,
    ShortCropped,
    #[default]
    Adventurer,
    LongFlowing,
    HighPonytail,
    WarriorBun,
}

impl HairStyle {
    pub const ALL: [Self; 6] = [
        Self::Bald,
        Self::ShortCropped,
        Self::Adventurer,
        Self::LongFlowing,
        Self::HighPonytail,
        Self::WarriorBun,
    ];

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&h| h == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&h| h == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn loc_key(self) -> &'static str {
        match self {
            Self::Bald => "menu.char_creator.hair.bald",
            Self::ShortCropped => "menu.char_creator.hair.short",
            Self::Adventurer => "menu.char_creator.hair.adventurer",
            Self::LongFlowing => "menu.char_creator.hair.long",
            Self::HighPonytail => "menu.char_creator.hair.ponytail",
            Self::WarriorBun => "menu.char_creator.hair.bun",
        }
    }

    pub fn fallback_label(self) -> &'static str {
        match self {
            Self::Bald => "Bald",
            Self::ShortCropped => "Short",
            Self::Adventurer => "Adventurer",
            Self::LongFlowing => "Long Flowing",
            Self::HighPonytail => "Ponytail",
            Self::WarriorBun => "Warrior Bun",
        }
    }
}

/// 3D Voxel Beard options (available to all races, including clean-shaven Dwarves!).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum BeardStyle {
    #[default]
    None,
    ShortTrim,
    Goatee,
    FullBeard,
    BraidedDwarf,
}

impl BeardStyle {
    pub const ALL: [Self; 5] = [
        Self::None,
        Self::ShortTrim,
        Self::Goatee,
        Self::FullBeard,
        Self::BraidedDwarf,
    ];

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&b| b == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&b| b == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn loc_key(self) -> &'static str {
        match self {
            Self::None => "menu.char_creator.beard.none",
            Self::ShortTrim => "menu.char_creator.beard.short",
            Self::Goatee => "menu.char_creator.beard.goatee",
            Self::FullBeard => "menu.char_creator.beard.full",
            Self::BraidedDwarf => "menu.char_creator.beard.dwarf",
        }
    }

    pub fn fallback_label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::ShortTrim => "Short Beard",
            Self::Goatee => "Goatee",
            Self::FullBeard => "Full Beard",
            Self::BraidedDwarf => "Dwarf Beard",
        }
    }
}

/// Complete visual customization state for the active player character.
#[derive(Resource, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CharacterAppearance {
    pub name: String,
    /// Index `0..3` into `skin_ramps_for_origin(origin)`.
    pub skin_tone: u8,
    pub body_build: BodyBuild,
    pub gender: CharacterGender,
    #[serde(default)]
    pub voice: VoiceProfile,
    pub hair_style: HairStyle,
    pub beard_style: BeardStyle,
    pub eye_color: u8,
    pub hair_color: u8,
    pub outfit_primary: u8,
    pub outfit_secondary: u8,
}

impl Default for CharacterAppearance {
    fn default() -> Self {
        Self {
            name: "Adventurer".to_string(),
            skin_tone: 0,
            body_build: BodyBuild::Standard,
            gender: CharacterGender::Masculine,
            voice: VoiceProfile::MaleStandard,
            hair_style: HairStyle::Adventurer,
            beard_style: BeardStyle::None,
            eye_color: 3,        // Ocean Blue
            hair_color: 2,       // Chestnut
            outfit_primary: 1,   // Navy Blue
            outfit_secondary: 5, // Warm Leather
        }
    }
}

impl CharacterAppearance {
    /// Applies sensible default hair/eye/outfit/beard harmony when switching Origins (preserves gender/build/name).
    pub fn apply_origin_defaults(&mut self, origin: CharacterSubrace) {
        self.skin_tone = self.skin_tone.min(2);
        let is_fem = self.gender == CharacterGender::Feminine;
        match origin {
            CharacterSubrace::Nordling => {
                self.eye_color = 4;
                self.hair_color = 4;
                self.hair_style = if is_fem {
                    HairStyle::HighPonytail
                } else {
                    HairStyle::Adventurer
                };
                self.beard_style = if is_fem {
                    BeardStyle::None
                } else {
                    BeardStyle::ShortTrim
                };
                self.outfit_primary = 1;
                self.outfit_secondary = 5;
            }
            CharacterSubrace::CoastalHuman => {
                self.eye_color = 3;
                self.hair_color = 1;
                self.hair_style = if is_fem {
                    HairStyle::LongFlowing
                } else {
                    HairStyle::ShortCropped
                };
                self.beard_style = BeardStyle::None;
                self.outfit_primary = 9;
                self.outfit_secondary = 7;
            }
            CharacterSubrace::Sunlander => {
                self.eye_color = 1;
                self.hair_color = 0;
                self.hair_style = if is_fem {
                    HairStyle::WarriorBun
                } else {
                    HairStyle::ShortCropped
                };
                self.beard_style = if is_fem {
                    BeardStyle::None
                } else {
                    BeardStyle::Goatee
                };
                self.outfit_primary = 3;
                self.outfit_secondary = 2;
            }
            CharacterSubrace::HighElf => {
                self.eye_color = 7;
                self.hair_color = 5;
                self.hair_style = HairStyle::LongFlowing;
                self.beard_style = BeardStyle::None;
                self.outfit_primary = 7;
                self.outfit_secondary = 3;
            }
            CharacterSubrace::WoodElf => {
                self.eye_color = 2;
                self.hair_color = 8;
                self.hair_style = if is_fem {
                    HairStyle::HighPonytail
                } else {
                    HairStyle::Adventurer
                };
                self.beard_style = BeardStyle::None;
                self.outfit_primary = 0;
                self.outfit_secondary = 5;
            }
            CharacterSubrace::DarkElf => {
                self.eye_color = 8;
                self.hair_color = 7;
                self.hair_style = HairStyle::LongFlowing;
                self.beard_style = BeardStyle::None;
                self.outfit_primary = 8;
                self.outfit_secondary = 4;
            }
            CharacterSubrace::HillDwarf => {
                self.eye_color = 1;
                self.hair_color = 3;
                self.hair_style = if is_fem {
                    HairStyle::WarriorBun
                } else {
                    HairStyle::ShortCropped
                };
                self.beard_style = if is_fem {
                    BeardStyle::None
                } else {
                    BeardStyle::FullBeard
                };
                self.outfit_primary = 0;
                self.outfit_secondary = 5;
            }
            CharacterSubrace::MountainDwarf => {
                self.eye_color = 9;
                self.hair_color = 2;
                self.hair_style = if is_fem {
                    HairStyle::HighPonytail
                } else {
                    HairStyle::WarriorBun
                };
                self.beard_style = if is_fem {
                    BeardStyle::None
                } else {
                    BeardStyle::BraidedDwarf
                };
                self.outfit_primary = 2;
                self.outfit_secondary = 4;
            }
            CharacterSubrace::DeepDwarf => {
                self.eye_color = 9;
                self.hair_color = 6;
                self.hair_style = if is_fem {
                    HairStyle::LongFlowing
                } else {
                    HairStyle::Bald
                };
                self.beard_style = if is_fem {
                    BeardStyle::None
                } else {
                    BeardStyle::BraidedDwarf
                };
                self.outfit_primary = 4;
                self.outfit_secondary = 6;
            }
        }
    }

    pub fn active_skin_ramp(&self, origin: CharacterSubrace) -> SkinRamp {
        let ramps = skin_ramps_for_origin(origin);
        ramps[(self.skin_tone as usize).min(2)]
    }

    pub fn active_eye_rgb(&self) -> [u8; 3] {
        EYE_COLORS[(self.eye_color as usize) % EYE_COLORS.len()]
    }

    pub fn active_hair_rgb(&self) -> [u8; 3] {
        HAIR_COLORS[(self.hair_color as usize) % HAIR_COLORS.len()]
    }

    pub fn active_outfit_primary_rgb(&self) -> [u8; 3] {
        OUTFIT_COLORS[(self.outfit_primary as usize) % OUTFIT_COLORS.len()]
    }

    pub fn active_outfit_secondary_rgb(&self) -> [u8; 3] {
        OUTFIT_COLORS[(self.outfit_secondary as usize) % OUTFIT_COLORS.len()]
    }
}

/// Shared handle to the live composited `128x128` pixel-art character texture & PBR material.
/// Used identically by the world player model, campfire diorama, and inventory 3D preview!
#[derive(Resource)]
pub struct PlayerCharacterMaterial {
    pub image: Handle<Image>,
    pub material: Handle<StandardMaterial>,
}

pub const MAX_SAVED_CHARACTERS: usize = 3;
pub const CHARACTERS_FILE_PATH: &str = "characters.json";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CharacterLifetimeStats {
    #[serde(default)]
    pub time_played_secs: f32,
    #[serde(default)]
    pub days_survived: u64,
    #[serde(default)]
    pub blocks_placed: u64,
    #[serde(default)]
    pub blocks_broken: u64,
    #[serde(default)]
    pub ores_mined: u64,
    #[serde(default)]
    pub timber_chopped: u64,
    #[serde(default)]
    pub crops_harvested: u64,
    #[serde(default)]
    pub items_dropped: u64,
    #[serde(default)]
    pub distance_traveled: f32,
    #[serde(default)]
    pub distance_swum: f32,
    #[serde(default)]
    pub jumps_performed: u64,
    #[serde(default)]
    pub deaths: u64,
    #[serde(default)]
    pub damage_taken: f32,
    #[serde(default)]
    pub max_altitude: Option<i32>,
    #[serde(default)]
    pub min_altitude: Option<i32>,
}

fn default_char_level() -> u32 {
    1
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterProgressionData {
    #[serde(default = "default_char_level")]
    pub level: u32,
    #[serde(default)]
    pub xp: u32,
    #[serde(default)]
    pub skill_points: u32,
    #[serde(default)]
    pub total_xp: u64,
    #[serde(default)]
    pub discovered_biomes: Vec<String>,
    #[serde(default)]
    pub discovered_voxels: Vec<String>,
    #[serde(default)]
    pub discovered_mobs: Vec<String>,
    #[serde(default)]
    pub skill_ranks: std::collections::BTreeMap<String, u8>,
    #[serde(default)]
    pub stats: CharacterLifetimeStats,
}

impl Default for CharacterProgressionData {
    fn default() -> Self {
        Self {
            level: 1,
            xp: 0,
            skill_points: 0,
            total_xp: 0,
            discovered_biomes: Vec::new(),
            discovered_voxels: Vec::new(),
            discovered_mobs: Vec::new(),
            skill_ranks: std::collections::BTreeMap::new(),
            stats: CharacterLifetimeStats::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedCharacter {
    pub id: u64,
    pub origin: CharacterSubrace,
    pub appearance: CharacterAppearance,
    #[serde(default)]
    pub progression: CharacterProgressionData,
}

/// Persistent roster of up to 3 saved player characters stored in `characters.json`.
#[derive(Resource, Clone, Debug, Default, Serialize, Deserialize)]
pub struct CharacterRoster {
    pub characters: Vec<SavedCharacter>,
    pub active_index: Option<usize>,
    #[serde(default = "default_next_char_id")]
    pub next_id: u64,
}

fn default_next_char_id() -> u64 {
    1
}

impl CharacterRoster {
    pub fn load_from_disk() -> Self {
        let Ok(raw) = std::fs::read_to_string(CHARACTERS_FILE_PATH) else {
            return Self {
                characters: Vec::new(),
                active_index: None,
                next_id: 1,
            };
        };
        let mut roster: Self = serde_json::from_str(&raw).unwrap_or_default();
        if roster.characters.len() > MAX_SAVED_CHARACTERS {
            roster.characters.truncate(MAX_SAVED_CHARACTERS);
        }
        if roster.characters.is_empty() {
            roster.active_index = None;
        } else if roster
            .active_index
            .is_none_or(|i| i >= roster.characters.len())
        {
            roster.active_index = Some(0);
        }
        if roster.next_id == 0 {
            roster.next_id = roster.characters.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        }
        roster
    }

    pub fn save_to_disk(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            bevy::tasks::IoTaskPool::get()
                .spawn(async move {
                    let _ = std::fs::write(CHARACTERS_FILE_PATH, json);
                })
                .detach();
        }
    }

    pub fn active(&self) -> Option<&SavedCharacter> {
        self.active_index.and_then(|i| self.characters.get(i))
    }

    pub fn active_mut(&mut self) -> Option<&mut SavedCharacter> {
        self.active_index.and_then(|i| self.characters.get_mut(i))
    }

    pub fn add_character(
        &mut self,
        origin: CharacterSubrace,
        appearance: CharacterAppearance,
    ) -> usize {
        if self.characters.len() >= MAX_SAVED_CHARACTERS {
            let idx = self
                .active_index
                .unwrap_or(0)
                .min(self.characters.len() - 1);
            self.characters[idx].origin = origin;
            self.characters[idx].appearance = appearance;
            self.characters[idx].progression = CharacterProgressionData::default();
            self.active_index = Some(idx);
            self.save_to_disk();
            return idx;
        }
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        self.characters.push(SavedCharacter {
            id,
            origin,
            appearance,
            progression: CharacterProgressionData::default(),
        });
        let idx = self.characters.len() - 1;
        self.active_index = Some(idx);
        self.save_to_disk();
        idx
    }

    pub fn update_character(&mut self, idx: usize, appearance: CharacterAppearance) {
        if let Some(slot) = self.characters.get_mut(idx) {
            // Origin/Race intentionally preserved when editing an existing character!
            slot.appearance = appearance;
            self.active_index = Some(idx);
            self.save_to_disk();
        }
    }

    pub fn delete_character(&mut self, idx: usize) {
        if idx < self.characters.len() {
            self.characters.remove(idx);
            if self.characters.is_empty() {
                self.active_index = None;
            } else {
                let next = self
                    .active_index
                    .unwrap_or(0)
                    .min(self.characters.len() - 1);
                self.active_index = Some(next);
            }
            self.save_to_disk();
        }
    }
}

// ---------------------------------------------------------------------------
// Procedural 128x128 (16x16 head face) Pixel-Art Skin Atlas Compositor
// ---------------------------------------------------------------------------

/// Generates a crisp `Nearest`-sampled `128x128` RGBA8 skin texture for the character.
pub fn compose_character_skin_image(
    appearance: &CharacterAppearance,
    origin: CharacterSubrace,
) -> Image {
    let data = compose_character_skin_bytes(appearance, origin);
    let mut img = Image::new(
        Extent3d {
            width: SKIN_ATLAS_SIZE,
            height: SKIN_ATLAS_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Nearest,
        ..default()
    });
    img
}

/// Real-time facial expression rendered directly into the 16x16 face region of the character skin atlas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FacialExpression {
    #[default]
    Neutral,
    Blink,
    Pain,
    Attack,
    Underwater,
    Cold,
    Exhausted,
}

/// Dynamic condition shared between the 3D world model and the 3D HUD portrait.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CharacterFaceState {
    pub expression: FacialExpression,
    /// `0` = clean (75–100% HP), `1` = light scuff (50–74%), `2` = bruised/cut (25–49%), `3` = battered (<25%).
    pub injury_tier: u8,
}

/// Fills a `128x128x4` RGBA8 byte buffer with shaded skin, 16x16 expressive face, hair cap, and starter outfit.
pub fn compose_character_skin_bytes(
    appearance: &CharacterAppearance,
    origin: CharacterSubrace,
) -> Vec<u8> {
    compose_character_skin_bytes_with_condition(appearance, origin, CharacterFaceState::default())
}

/// Fills a `128x128x4` RGBA8 byte buffer with dynamic facial expression and progressive injury overlays.
pub fn compose_character_skin_bytes_with_condition(
    appearance: &CharacterAppearance,
    origin: CharacterSubrace,
    face: CharacterFaceState,
) -> Vec<u8> {
    let w = SKIN_ATLAS_SIZE as usize;
    let mut buf = vec![0u8; w * w * 4];

    let skin = appearance.active_skin_ramp(origin);
    let eye_rgb = appearance.active_eye_rgb();
    let hair_rgb = appearance.active_hair_rgb();
    let hair_hi = brighten(hair_rgb, 1.18);
    let hair_sh = darken(hair_rgb, 0.72);
    let tunic_rgb = appearance.active_outfit_primary_rgb();
    let trim_rgb = appearance.active_outfit_secondary_rgb();
    let pants_rgb = darken(trim_rgb, 0.72);
    let boot_rgb = [54, 40, 32];
    let belt_rgb = [66, 46, 32];
    let buckle_rgb = [212, 178, 92];

    let set_px = |buf: &mut [u8], x: usize, y: usize, rgb: [u8; 3]| {
        if x < w && y < w {
            let i = (y * w + x) * 4;
            buf[i] = rgb[0];
            buf[i + 1] = rgb[1];
            buf[i + 2] = rgb[2];
            buf[i + 3] = 255;
        }
    };

    // Helper: fill a rectangle with organic dappled skin shading (never flat!)
    let fill_skin_rect = |buf: &mut [u8], rx: usize, ry: usize, rw: usize, rh: usize, seed: u32| {
        for ly in 0..rh {
            for lx in 0..rw {
                let gx = rx + lx;
                let gy = ry + ly;
                let n = smooth_noise(lx as f32 * 0.42, ly as f32 * 0.42, seed);
                // Subtle top-to-bottom natural ambient occlusion + organic warmth
                let v_grad = 1.0 - (ly as f32 / (rh.max(1) as f32)) * 0.18;
                let edge_ao = if lx == 0 || lx + 1 == rw { -0.07 } else { 0.0 };
                let t = (0.48 + (n - 0.5) * 0.34 + (v_grad - 0.91) + edge_ao).clamp(0.08, 0.96);
                let rgb = skin.sample(t);
                let i = (gy * w + gx) * 4;
                buf[i] = rgb[0];
                buf[i + 1] = rgb[1];
                buf[i + 2] = rgb[2];
                buf[i + 3] = 255;
            }
        }
    };

    // 1. HEAD (6 faces of 16x16): Top(16,0), Bottom(32,0), Right(0,16), Front(16,16), Left(32,16), Back(48,16)
    fill_skin_rect(&mut buf, 16, 0, 16, 16, 11);
    fill_skin_rect(&mut buf, 32, 0, 16, 16, 12);
    fill_skin_rect(&mut buf, 0, 16, 16, 16, 13);
    fill_skin_rect(&mut buf, 16, 16, 16, 16, 14);
    fill_skin_rect(&mut buf, 32, 16, 16, 16, 15);
    fill_skin_rect(&mut buf, 48, 16, 16, 16, 16);

    // Paint hair base cap on Top, Back, and upper Sides ONLY when not Bald!
    let paint_hair_rect =
        |buf: &mut [u8], rx: usize, ry: usize, rw: usize, rh: usize, seed: u32| {
            let hi_soft = lerp_rgb(hair_rgb, hair_hi, 0.72);
            let sh_soft = lerp_rgb(hair_rgb, hair_sh, 0.72);
            for ly in 0..rh {
                let v_grad = -0.12 * (ly as f32 / rh.max(1) as f32);
                for lx in 0..rw {
                    let strand = smooth_noise(lx as f32 * 0.45, ly as f32 * 0.16, seed);
                    let t = (0.50 + (strand - 0.5) * 0.70 + v_grad).clamp(0.15, 0.85);
                    let rgb = if t < 0.5 {
                        lerp_rgb(sh_soft, hair_rgb, t * 2.0)
                    } else {
                        lerp_rgb(hair_rgb, hi_soft, (t - 0.5) * 2.0)
                    };
                    let i = ((ry + ly) * w + (rx + lx)) * 4;
                    buf[i] = rgb[0];
                    buf[i + 1] = rgb[1];
                    buf[i + 2] = rgb[2];
                    buf[i + 3] = 255;
                }
            }
        };
    if appearance.hair_style != HairStyle::Bald {
        paint_hair_rect(&mut buf, 16, 0, 16, 16, 21); // Top of head
        paint_hair_rect(&mut buf, 48, 16, 16, 12, 22); // Back of head
        paint_hair_rect(&mut buf, 0, 16, 16, 5, 23); // Right temple/hairline
        paint_hair_rect(&mut buf, 32, 16, 16, 5, 24); // Left temple/hairline
        // Sideburns / back-edge locks on left & right head faces
        paint_hair_rect(&mut buf, 0, 21, 5, 7, 25);
        paint_hair_rect(&mut buf, 43, 21, 5, 7, 26);

        // Front forehead hairline fringe (16, 16)
        for lx in 0..16 {
            let fringe_h = match lx {
                0 | 1 | 14 | 15 => 4,
                2 | 3 | 12 | 13 => 3,
                4 | 5 | 9 | 10 | 11 => 2,
                _ => 3,
            };
            for ly in 0..fringe_h {
                let strand = smooth_noise(lx as f32 * 0.85, ly as f32 * 0.4, 27);
                let rgb = if strand > 0.6 {
                    hair_hi
                } else if strand < 0.35 {
                    hair_sh
                } else {
                    hair_rgb
                };
                set_px(&mut buf, 16 + lx, 16 + ly, rgb);
            }
        }
    }

    // 16x16 EXPRESSIVE FACE at (fx = 16, fy = 16)
    let fx = 16usize;
    let fy = 16usize;
    let is_fem = appearance.gender == CharacterGender::Feminine;
    let brow_rgb = darken(hair_rgb, 0.78);
    let sclera = [242, 242, 246];
    let sclera_sh = [212, 216, 224];
    let iris_dark = darken(eye_rgb, 0.58);
    let iris_hi = brighten(eye_rgb, 1.35);
    let lid_sh = skin.sample(0.24);
    let cheek_tint = lerp_rgb(skin.mid, [224, 142, 138], if is_fem { 0.22 } else { 0.08 });
    let mouth_rgb = skin.sample(0.28);

    // Eyebrows (row 5, symmetric at x=2..6 and x=10..14)
    for lx in [2, 3, 4, 5, 10, 11, 12, 13] {
        set_px(&mut buf, fx + lx, fy + 5, brow_rgb);
        if !is_fem && (lx == 3 || lx == 4 || lx == 11 || lx == 12) {
            set_px(
                &mut buf,
                fx + lx,
                fy + 4,
                lerp_rgb(skin.mid, brow_rgb, 0.55),
            );
        }
    }

    // Left Eye (x=2..6, y=6..10) & Right Eye (x=10..14, y=6..10) — inspired by user's 16x16 eye test!
    for &(ex, is_left) in &[(2usize, true), (10usize, false)] {
        // Upper eyelid crease (y=6)
        for dx in 0..4 {
            set_px(&mut buf, fx + ex + dx, fy + 6, lid_sh);
        }
        // Subtle outer eyelash accent on Feminine
        if is_fem {
            let lash_x = if is_left {
                ex.saturating_sub(1)
            } else {
                ex + 4
            };
            set_px(&mut buf, fx + lash_x, fy + 6, darken(brow_rgb, 0.65));
            set_px(
                &mut buf,
                fx + lash_x,
                fy + 7,
                lerp_rgb(skin.mid, brow_rgb, 0.45),
            );
        }
        // Eye white + iris (rows 7..9, 4x3 crisp pixel eye)
        for dy in 0..3 {
            for dx in 0..4 {
                let px_rgb = match (dx, dy) {
                    // Outer & inner sclera corners
                    (0, 0) | (3, 0) => sclera_sh,
                    (0, 1) | (3, 1) | (0, 2) | (3, 2) => sclera,
                    // Iris + pupil + specular highlight
                    (1, 0) => iris_hi, // top-left catchlight!
                    (2, 0) => eye_rgb,
                    (1, 1) | (2, 1) => iris_dark, // deep pupil core
                    (1, 2) | (2, 2) => eye_rgb,   // lower iris glow
                    _ => sclera,
                };
                set_px(&mut buf, fx + ex + dx, fy + 7 + dy, px_rgb);
            }
        }
        // Subtle under-eye softness (y=10)
        set_px(&mut buf, fx + ex + 1, fy + 10, skin.sample(0.42));
        set_px(&mut buf, fx + ex + 2, fy + 10, skin.sample(0.42));
    }

    // Subtle cheek warmth (x=2..4 & 12..14, y=10..11)
    for lx in [2, 3, 12, 13] {
        set_px(&mut buf, fx + lx, fy + 10, cheek_tint);
    }

    // Subtle nose bridge & tip shadow (x=7..9, y=9..11)
    set_px(&mut buf, fx + 7, fy + 9, skin.sample(0.68));
    set_px(&mut buf, fx + 8, fy + 9, skin.sample(0.68));
    set_px(&mut buf, fx + 7, fy + 10, skin.sample(0.36));
    set_px(&mut buf, fx + 8, fy + 10, skin.sample(0.36));

    // Gentle mouth contour (x=6..10, y=13)
    set_px(
        &mut buf,
        fx + 6,
        fy + 13,
        lerp_rgb(skin.mid, mouth_rgb, 0.55),
    );
    set_px(&mut buf, fx + 7, fy + 13, mouth_rgb);
    set_px(&mut buf, fx + 8, fy + 13, mouth_rgb);
    set_px(
        &mut buf,
        fx + 9,
        fy + 13,
        lerp_rgb(skin.mid, mouth_rgb, 0.55),
    );

    // 2. TORSO (Top 40,32 16x8 | Bot 56,32 16x8 | R 32,40 8x24 | F 40,40 16x24 | L 56,40 8x24 | B 64,40 16x24)
    let paint_fabric_rect =
        |buf: &mut [u8], rx: usize, ry: usize, rw: usize, rh: usize, base: [u8; 3], seed: u32| {
            let hi = brighten(base, 1.15);
            let sh = darken(base, 0.72);
            for ly in 0..rh {
                for lx in 0..rw {
                    let weave = smooth_noise(lx as f32 * 0.7, ly as f32 * 0.7, seed);
                    let fold =
                        ((lx as f32 * 0.65).sin() * 0.08) - (ly as f32 / rh.max(1) as f32) * 0.14;
                    let t = (0.52 + (weave - 0.5) * 0.24 + fold).clamp(0.0, 1.0);
                    let rgb = if t < 0.5 {
                        lerp_rgb(sh, base, t * 2.0)
                    } else {
                        lerp_rgb(base, hi, (t - 0.5) * 2.0)
                    };
                    let i = ((ry + ly) * w + (rx + lx)) * 4;
                    buf[i] = rgb[0];
                    buf[i + 1] = rgb[1];
                    buf[i + 2] = rgb[2];
                    buf[i + 3] = 255;
                }
            }
        };

    paint_fabric_rect(&mut buf, 40, 32, 16, 8, tunic_rgb, 31);
    paint_fabric_rect(&mut buf, 56, 32, 16, 8, darken(tunic_rgb, 0.8), 32);
    paint_fabric_rect(&mut buf, 32, 40, 8, 24, tunic_rgb, 33);
    paint_fabric_rect(&mut buf, 40, 40, 16, 24, tunic_rgb, 34);
    paint_fabric_rect(&mut buf, 56, 40, 8, 24, tunic_rgb, 35);
    paint_fabric_rect(&mut buf, 64, 40, 16, 24, tunic_rgb, 36);

    // Front V-neck collar showing shaded neck skin + trim border
    for ly in 0..4 {
        let half = 3usize.saturating_sub(ly);
        for lx in (8 - half)..(8 + half) {
            set_px(
                &mut buf,
                40 + lx,
                40 + ly,
                skin.sample(0.45 - ly as f32 * 0.05),
            );
        }
        if 8 > half {
            set_px(&mut buf, 40 + 8 - half - 1, 40 + ly, trim_rgb);
        }
        if 8 + half < 16 {
            set_px(&mut buf, 40 + 8 + half, 40 + ly, trim_rgb);
        }
    }
    // Tunic vertical center seam + bottom trim hem + leather belt with brass buckle (rows 18..21)
    for ly in 4..18 {
        set_px(&mut buf, 47, 40 + ly, darken(tunic_rgb, 0.80));
        set_px(&mut buf, 48, 40 + ly, brighten(tunic_rgb, 1.06));
    }
    for gx in 32..80 {
        set_px(&mut buf, gx, 40 + 18, darken(belt_rgb, 0.78));
        set_px(&mut buf, gx, 40 + 19, belt_rgb);
        set_px(&mut buf, gx, 40 + 20, darken(belt_rgb, 0.84));
        set_px(&mut buf, gx, 40 + 23, trim_rgb);
    }
    // Brass belt buckle on front center
    for by in 18..21 {
        for bx in 6..10 {
            let is_center = (bx == 7 || bx == 8) && by == 19;
            set_px(
                &mut buf,
                40 + bx,
                40 + by,
                if is_center { belt_rgb } else { buckle_rgb },
            );
        }
    }

    // 3. ARMS (Right Arm at 80..112, 32..64 | Left Arm at 64..96, 96..128)
    for &(ax, ay, seed) in &[(80usize, 32usize, 41u32), (64usize, 96usize, 51u32)] {
        // Sleeve top & upper half (rows 0..11), cuffed trim (row 11..13), bare shaded forearm & hand (rows 13..24)
        paint_fabric_rect(&mut buf, ax + 8, ay, 8, 8, tunic_rgb, seed);
        fill_skin_rect(&mut buf, ax + 16, ay, 8, 8, seed + 1); // palm underside
        for side in 0..4 {
            let sx = ax + side * 8;
            paint_fabric_rect(
                &mut buf,
                sx,
                ay + 8,
                8,
                11,
                tunic_rgb,
                seed + 2 + side as u32,
            );
            paint_fabric_rect(&mut buf, sx, ay + 19, 8, 2, trim_rgb, seed + 6);
            fill_skin_rect(&mut buf, sx, ay + 21, 8, 11, seed + 10 + side as u32);
            // Subtle wrist & knuckle shading at bottom of hand
            for lx in 0..8 {
                set_px(&mut buf, sx + lx, ay + 21, skin.sample(0.28)); // sleeve shadow on wrist
                if lx % 2 == 1 {
                    set_px(&mut buf, sx + lx, ay + 30, skin.sample(0.32)); // subtle fingers
                }
            }
        }
    }

    // 4. LEGS (Right Leg at 0..32, 32..64 | Left Leg at 32..64, 96..128)
    for &(lx_base, ly_base, seed) in &[(0usize, 32usize, 61u32), (32usize, 96usize, 71u32)] {
        paint_fabric_rect(&mut buf, lx_base + 8, ly_base, 8, 8, pants_rgb, seed);
        paint_fabric_rect(
            &mut buf,
            lx_base + 16,
            ly_base,
            8,
            8,
            darken(boot_rgb, 0.7),
            seed + 1,
        );
        for side in 0..4 {
            let sx = lx_base + side * 8;
            // Trousers (rows 0..16)
            paint_fabric_rect(
                &mut buf,
                sx,
                ly_base + 8,
                8,
                16,
                pants_rgb,
                seed + 2 + side as u32,
            );
            // Knee highlight / crease
            for lx in 1..7 {
                set_px(&mut buf, sx + lx, ly_base + 16, brighten(pants_rgb, 1.12));
                set_px(&mut buf, sx + lx, ly_base + 18, darken(pants_rgb, 0.78));
            }
            // Boot cuff & leather boot (rows 16..24)
            paint_fabric_rect(&mut buf, sx, ly_base + 24, 8, 2, trim_rgb, seed + 8);
            paint_fabric_rect(&mut buf, sx, ly_base + 26, 8, 6, boot_rgb, seed + 9);
            // Boot sole
            for lx in 0..8 {
                set_px(&mut buf, sx + lx, ly_base + 31, [28, 22, 20]);
            }
        }
    }

    // 5. EXTRAS SWATCHES (0..16, 96..112 = Shaded Skin for Elf Ears/Nose; 16..32, 96..112 = Shaded Hair/Beard)
    fill_skin_rect(&mut buf, 0, 96, 16, 16, 91);
    paint_hair_rect(&mut buf, 16, 96, 16, 16, 92);

    // 6. DYNAMIC FACIAL EXPRESSION OVERLAY (16x16 face at fx=16, fy=16)
    let clear_eye_box = |buf: &mut [u8], ex: usize| {
        for ly in 4..11 {
            for lx in (ex.saturating_sub(1))..(ex + 5).min(16) {
                let n = smooth_noise(lx as f32 * 0.42, ly as f32 * 0.42, 14);
                let v_grad = 1.0 - (ly as f32 / 16.0) * 0.18;
                let t = (0.48 + (n - 0.5) * 0.34 + (v_grad - 0.91)).clamp(0.08, 0.96);
                set_px(buf, fx + lx, fy + ly, skin.sample(t));
            }
        }
    };
    let clear_mouth_box = |buf: &mut [u8]| {
        for ly in 12..15 {
            for lx in 5..11 {
                let n = smooth_noise(lx as f32 * 0.42, ly as f32 * 0.42, 14);
                let v_grad = 1.0 - (ly as f32 / 16.0) * 0.18;
                let t = (0.48 + (n - 0.5) * 0.34 + (v_grad - 0.91)).clamp(0.08, 0.96);
                set_px(buf, fx + lx, fy + ly, skin.sample(t));
            }
        }
    };

    match face.expression {
        FacialExpression::Neutral => {}
        FacialExpression::Blink => {
            clear_eye_box(&mut buf, 2);
            clear_eye_box(&mut buf, 10);
            for lx in [2, 3, 4, 5, 10, 11, 12, 13] {
                set_px(&mut buf, fx + lx, fy + 5, brow_rgb);
                set_px(&mut buf, fx + lx, fy + 8, lid_sh);
                set_px(&mut buf, fx + lx, fy + 9, skin.sample(0.32));
            }
        }
        FacialExpression::Pain => {
            clear_eye_box(&mut buf, 2);
            clear_eye_box(&mut buf, 10);
            clear_mouth_box(&mut buf);
            // Furrowed angled brows
            for (dx, y_off) in [(0, 0), (1, 1), (2, 1), (3, 2)] {
                set_px(&mut buf, fx + 2 + dx, fy + 4 + y_off, brow_rgb);
                set_px(&mut buf, fx + 13 - dx, fy + 4 + y_off, brow_rgb);
            }
            // Wincing squinted eyes ("> <" pixel style)
            for &(ex, is_left) in &[(2usize, true), (10usize, false)] {
                set_px(&mut buf, fx + ex + 1, fy + 8, lid_sh);
                set_px(&mut buf, fx + ex + 2, fy + 8, lid_sh);
                if is_left {
                    set_px(&mut buf, fx + ex, fy + 7, darken(brow_rgb, 0.7));
                    set_px(&mut buf, fx + ex + 3, fy + 8, darken(brow_rgb, 0.7));
                    set_px(&mut buf, fx + ex, fy + 9, darken(brow_rgb, 0.7));
                } else {
                    set_px(&mut buf, fx + ex + 3, fy + 7, darken(brow_rgb, 0.7));
                    set_px(&mut buf, fx + ex, fy + 8, darken(brow_rgb, 0.7));
                    set_px(&mut buf, fx + ex + 3, fy + 9, darken(brow_rgb, 0.7));
                }
            }
            // Open grimacing mouth
            let dark_mouth = [68, 22, 24];
            let teeth = [232, 226, 214];
            for lx in 6..10 {
                set_px(&mut buf, fx + lx, fy + 12, dark_mouth);
                set_px(&mut buf, fx + lx, fy + 14, dark_mouth);
            }
            set_px(&mut buf, fx + 6, fy + 13, teeth);
            set_px(&mut buf, fx + 7, fy + 13, dark_mouth);
            set_px(&mut buf, fx + 8, fy + 13, dark_mouth);
            set_px(&mut buf, fx + 9, fy + 13, teeth);
        }
        FacialExpression::Attack => {
            // Lowered focused brows
            for (dx, y_off) in [(0, 0), (1, 0), (2, 1), (3, 1)] {
                set_px(&mut buf, fx + 2 + dx, fy + 5 + y_off, brow_rgb);
                set_px(&mut buf, fx + 13 - dx, fy + 5 + y_off, brow_rgb);
            }
            // Determined clenched mouth
            clear_mouth_box(&mut buf);
            for lx in 6..10 {
                set_px(&mut buf, fx + lx, fy + 13, darken(mouth_rgb, 0.65));
            }
            set_px(
                &mut buf,
                fx + 7,
                fy + 12,
                lerp_rgb(skin.mid, mouth_rgb, 0.5),
            );
            set_px(
                &mut buf,
                fx + 8,
                fy + 12,
                lerp_rgb(skin.mid, mouth_rgb, 0.5),
            );
        }
        FacialExpression::Underwater => {
            // Puffed cheeks & tight shut mouth holding breath
            clear_mouth_box(&mut buf);
            let puff = lerp_rgb(skin.mid, [238, 178, 170], 0.28);
            for lx in [2, 3, 4, 11, 12, 13] {
                set_px(&mut buf, fx + lx, fy + 11, puff);
                set_px(&mut buf, fx + lx, fy + 12, puff);
            }
            set_px(&mut buf, fx + 7, fy + 13, darken(mouth_rgb, 0.72));
            set_px(&mut buf, fx + 8, fy + 13, darken(mouth_rgb, 0.72));
            set_px(&mut buf, fx + 6, fy + 12, lid_sh);
            set_px(&mut buf, fx + 9, fy + 12, lid_sh);
        }
        FacialExpression::Cold => {
            let frost_skin = lerp_rgb(skin.mid, [158, 198, 232], 0.36);
            let frost_nose = lerp_rgb(skin.mid, [214, 146, 158], 0.48);
            for lx in [2, 3, 4, 11, 12, 13] {
                set_px(&mut buf, fx + lx, fy + 10, frost_skin);
                set_px(
                    &mut buf,
                    fx + lx,
                    fy + 11,
                    lerp_rgb(skin.mid, frost_skin, 0.6),
                );
            }
            set_px(&mut buf, fx + 7, fy + 10, frost_nose);
            set_px(&mut buf, fx + 8, fy + 10, frost_nose);
            // Slightly worried raised inner brows
            for (dx, y_off) in [(0, 1), (1, 0), (2, 0), (3, 0)] {
                set_px(&mut buf, fx + 2 + dx, fy + 4 + y_off, brow_rgb);
                set_px(&mut buf, fx + 13 - dx, fy + 4 + y_off, brow_rgb);
            }
        }
        FacialExpression::Exhausted => {
            // Heavy half-closed eyelids + weary frown
            for &(ex, _) in &[(2usize, true), (10usize, false)] {
                for dx in 0..4 {
                    set_px(&mut buf, fx + ex + dx, fy + 7, lid_sh);
                }
                set_px(
                    &mut buf,
                    fx + ex + 1,
                    fy + 10,
                    lerp_rgb(skin.mid, [104, 72, 92], 0.35),
                );
                set_px(
                    &mut buf,
                    fx + ex + 2,
                    fy + 10,
                    lerp_rgb(skin.mid, [104, 72, 92], 0.35),
                );
            }
            clear_mouth_box(&mut buf);
            set_px(&mut buf, fx + 6, fy + 14, mouth_rgb);
            set_px(&mut buf, fx + 7, fy + 13, mouth_rgb);
            set_px(&mut buf, fx + 8, fy + 13, mouth_rgb);
            set_px(&mut buf, fx + 9, fy + 14, mouth_rgb);
        }
    }

    // 7. PROGRESSIVE INJURIES (synced on face AND exposed forearms/hands!)
    let bruise_soft = lerp_rgb(skin.mid, [118, 66, 108], 0.45);
    let bruise_deep = lerp_rgb(skin.mid, [84, 38, 76], 0.68);
    let scratch_rgb = [148, 42, 46];
    let blood_dark = [112, 18, 22];
    let blood_bright = [176, 34, 38];

    if face.injury_tier >= 1 {
        // Tier 1 (50-74% HP): cheek scratch + light forearm scuff
        set_px(&mut buf, fx + 12, fy + 10, scratch_rgb);
        set_px(&mut buf, fx + 13, fy + 11, scratch_rgb);
        set_px(&mut buf, 80 + 2, 32 + 24, scratch_rgb);
        set_px(&mut buf, 80 + 3, 32 + 25, bruise_soft);
    }
    if face.injury_tier >= 2 {
        // Tier 2 (25-49% HP): under-eye bruise, forehead cut, scraped knuckles
        set_px(&mut buf, fx + 2, fy + 10, bruise_soft);
        set_px(&mut buf, fx + 3, fy + 10, bruise_deep);
        set_px(&mut buf, fx + 4, fy + 10, bruise_soft);
        set_px(&mut buf, fx + 3, fy + 11, bruise_soft);
        set_px(&mut buf, fx + 5, fy + 3, blood_bright);
        set_px(&mut buf, fx + 5, fy + 4, scratch_rgb);
        set_px(&mut buf, fx + 6, fy + 4, blood_dark);
        for &(ax, ay) in &[(80usize, 32usize), (64usize, 96usize)] {
            for lx in [1, 3, 5] {
                set_px(&mut buf, ax + lx, ay + 29, scratch_rgb);
                set_px(&mut buf, ax + 8 + lx, ay + 28, bruise_soft);
            }
        }
    }
    if face.injury_tier >= 3 {
        // Tier 3 (<25% HP): deep bruising, split lip, dried blood streak on jaw, battered forearms
        set_px(&mut buf, fx + 11, fy + 10, bruise_deep);
        set_px(&mut buf, fx + 12, fy + 10, bruise_deep);
        set_px(&mut buf, fx + 12, fy + 11, blood_bright);
        set_px(&mut buf, fx + 12, fy + 12, blood_dark);
        set_px(&mut buf, fx + 12, fy + 13, blood_dark);
        set_px(&mut buf, fx + 7, fy + 14, blood_bright);
        set_px(&mut buf, fx + 8, fy + 14, blood_dark);
        set_px(&mut buf, fx + 4, fy + 3, blood_dark);
        set_px(&mut buf, fx + 4, fy + 4, blood_bright);
        for &(ax, ay) in &[(80usize, 32usize), (64usize, 96usize)] {
            for side in 0..4 {
                set_px(&mut buf, ax + side * 8 + 2, ay + 25, blood_dark);
                set_px(&mut buf, ax + side * 8 + 3, ay + 26, blood_bright);
                set_px(&mut buf, ax + side * 8 + 5, ay + 27, bruise_deep);
            }
        }
    }

    buf
}

fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t).round() as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t).round() as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t).round() as u8,
    ]
}

fn brighten(c: [u8; 3], factor: f32) -> [u8; 3] {
    [
        ((c[0] as f32 * factor).min(255.0)) as u8,
        ((c[1] as f32 * factor).min(255.0)) as u8,
        ((c[2] as f32 * factor).min(255.0)) as u8,
    ]
}

fn darken(c: [u8; 3], factor: f32) -> [u8; 3] {
    [
        ((c[0] as f32 * factor).max(0.0)) as u8,
        ((c[1] as f32 * factor).max(0.0)) as u8,
        ((c[2] as f32 * factor).max(0.0)) as u8,
    ]
}

fn hash2d(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393)
        ^ (y as u32).wrapping_mul(668265263)
        ^ seed.wrapping_mul(1442695041);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}

fn smooth_noise(x: f32, y: f32, seed: u32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let xf = x - xi as f32;
    let yf = y - yi as f32;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let a = hash2d(xi, yi, seed);
    let b = hash2d(xi + 1, yi, seed);
    let c = hash2d(xi, yi + 1, seed);
    let d = hash2d(xi + 1, yi + 1, seed);
    let ab = a + (b - a) * u;
    let cd = c + (d - c) * u;
    ab + (cd - ab) * v
}
