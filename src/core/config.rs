use bevy::prelude::{MessageReader, Reflect, Resource, UVec2};
use bevy::render::settings::Backends;
use bevy::window::{Monitor, MonitorSelection, PresentMode, VideoModeSelection, WindowMode};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Reflect)]
pub enum ScreenMode {
    #[default]
    Windowed,
    ExclusiveFullscreen,
    BorderlessFullscreen,
}

impl ScreenMode {
    pub fn from_config_str(s: &str) -> Self {
        match s.to_lowercase().trim() {
            "borderless" | "borderlessfullscreen" | "borderless fullscreen" => {
                Self::BorderlessFullscreen
            }
            "fullscreen" | "exclusivefullscreen" | "exclusive fullscreen" => {
                Self::ExclusiveFullscreen
            }
            _ => Self::Windowed,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Windowed => "Windowed",
            Self::ExclusiveFullscreen => "Exclusive Fullscreen",
            Self::BorderlessFullscreen => "Borderless Fullscreen",
        }
    }

    pub fn to_window_mode(self) -> WindowMode {
        self.to_window_mode_with_resolution([0, 0], None)
    }

    pub fn to_window_mode_with_resolution(
        self,
        res: [u32; 2],
        monitor: Option<&Monitor>,
    ) -> WindowMode {
        match self {
            Self::Windowed => WindowMode::Windowed,
            Self::ExclusiveFullscreen => {
                if let Some(mon) = monitor {
                    let native = mon.physical_size();
                    let target = if res[0] > 0 && res[1] > 0 {
                        UVec2::new(res[0], res[1])
                    } else {
                        native
                    };
                    if target == native {
                        return WindowMode::BorderlessFullscreen(MonitorSelection::Primary);
                    }
                    let selection = mon
                        .video_modes
                        .iter()
                        .filter(|vm| vm.physical_size == target)
                        .max_by_key(|vm| (vm.refresh_rate_millihertz, vm.bit_depth))
                        .copied()
                        .map_or(VideoModeSelection::Current, VideoModeSelection::Specific);
                    WindowMode::Fullscreen(MonitorSelection::Primary, selection)
                } else {
                    WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
                }
            }
            Self::BorderlessFullscreen => {
                WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
            }
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Windowed => Self::ExclusiveFullscreen,
            Self::ExclusiveFullscreen => Self::BorderlessFullscreen,
            Self::BorderlessFullscreen => Self::Windowed,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Windowed => Self::BorderlessFullscreen,
            Self::ExclusiveFullscreen => Self::Windowed,
            Self::BorderlessFullscreen => Self::ExclusiveFullscreen,
        }
    }
}

fn pending_config_save() -> &'static Mutex<Option<(String, Instant)>> {
    static SLOT: OnceLock<Mutex<Option<(String, Instant)>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

/// Flushes debounced `local_config.json` writes off-thread (or synchronously on exit).
pub fn flush_debounced_config_saves(mut app_exit: MessageReader<bevy::app::AppExit>) {
    let exiting = !app_exit.is_empty();
    app_exit.clear();
    let payload = {
        let mut slot = pending_config_save()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        match slot.as_ref() {
            Some((_, ts)) if exiting || ts.elapsed() >= Duration::from_millis(350) => {
                slot.take().map(|(json, _)| json)
            }
            _ => None,
        }
    };
    if let Some(json) = payload {
        if exiting {
            let _ = fs::write(CONFIG_PATH, json);
        } else {
            bevy::tasks::IoTaskPool::get()
                .spawn(async move {
                    let _ = fs::write(CONFIG_PATH, json);
                })
                .detach();
        }
    }
}

pub const CONFIG_PATH: &str = "local_config.json";

/// Anti-Aliasing technique for edge smoothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AntiAliasingMode {
    Off,
    #[default]
    Fxaa,
    Msaa2x,
    Msaa4x,
}

impl AntiAliasingMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Fxaa => "FXAA",
            Self::Msaa2x => "MSAA 2x",
            Self::Msaa4x => "MSAA 4x",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Fxaa,
            Self::Fxaa => Self::Msaa2x,
            Self::Msaa2x => Self::Msaa4x,
            Self::Msaa4x => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::Msaa4x,
            Self::Fxaa => Self::Off,
            Self::Msaa2x => Self::Fxaa,
            Self::Msaa4x => Self::Msaa2x,
        }
    }
}

/// Directional shadow quality and cascade fidelity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ShadowQuality {
    Off,
    Low,
    #[default]
    Medium,
    High,
    Ultra,
}

impl ShadowQuality {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Ultra => "Ultra",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Low,
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Ultra,
            Self::Ultra => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::Ultra,
            Self::Low => Self::Off,
            Self::Medium => Self::Low,
            Self::High => Self::Medium,
            Self::Ultra => Self::High,
        }
    }
}

/// Leaf geometry style: classic blocky cubes, volumetric 3D bushy cards, or hybrid (blocky core + bushy outer shell).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LeavesStyle {
    Blocky,
    #[default]
    Fancy,
    Hybrid,
}

impl LeavesStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::Blocky => "Blocky",
            Self::Fancy => "Fancy",
            Self::Hybrid => "Hybrid",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Blocky => Self::Fancy,
            Self::Fancy => Self::Hybrid,
            Self::Hybrid => Self::Blocky,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Blocky => Self::Hybrid,
            Self::Fancy => Self::Blocky,
            Self::Hybrid => Self::Fancy,
        }
    }
}

/// Cloud rendering quality: Off, 2D flat planar, 3D volumetric blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CloudQuality {
    Off,
    Fast2D,
    #[default]
    Fancy3D,
}

impl CloudQuality {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Fast2D => "Fast (2D)",
            Self::Fancy3D => "Fancy (3D)",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Fast2D,
            Self::Fast2D => Self::Fancy3D,
            Self::Fancy3D => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::Fancy3D,
            Self::Fast2D => Self::Off,
            Self::Fancy3D => Self::Fast2D,
        }
    }
}

/// Target frame rate limit for active gameplay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TargetFpsLimit {
    Fps30,
    #[default]
    Fps60,
    Fps120,
    Fps144,
    Unlocked,
}

impl TargetFpsLimit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fps30 => "30 FPS",
            Self::Fps60 => "60 FPS",
            Self::Fps120 => "120 FPS",
            Self::Fps144 => "144 FPS",
            Self::Unlocked => "Unlocked",
        }
    }

    pub fn to_fps(self) -> Option<u32> {
        match self {
            Self::Fps30 => Some(30),
            Self::Fps60 => Some(60),
            Self::Fps120 => Some(120),
            Self::Fps144 => Some(144),
            Self::Unlocked => None,
        }
    }

    pub fn from_fps(fps: u32) -> Self {
        match fps {
            30 => Self::Fps30,
            60 => Self::Fps60,
            120 => Self::Fps120,
            144 => Self::Fps144,
            _ => Self::Unlocked,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Fps30 => Self::Fps60,
            Self::Fps60 => Self::Fps120,
            Self::Fps120 => Self::Fps144,
            Self::Fps144 => Self::Unlocked,
            Self::Unlocked => Self::Fps30,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Fps30 => Self::Unlocked,
            Self::Fps60 => Self::Fps30,
            Self::Fps120 => Self::Fps60,
            Self::Fps144 => Self::Fps120,
            Self::Unlocked => Self::Fps144,
        }
    }
}

/// HDR Bloom optical glow intensity mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BloomMode {
    Off,
    Subtle,
    #[default]
    Standard,
    Rich,
}

impl BloomMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Subtle => "Subtle",
            Self::Standard => "Standard",
            Self::Rich => "Rich",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Subtle,
            Self::Subtle => Self::Standard,
            Self::Standard => Self::Rich,
            Self::Rich => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::Rich,
            Self::Subtle => Self::Off,
            Self::Standard => Self::Subtle,
            Self::Rich => Self::Standard,
        }
    }
}

/// Camera edge vignette darkness intensity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum VignetteMode {
    #[default]
    Off,
    Low,
    Medium,
    High,
}

impl VignetteMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Low,
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::High,
            Self::Low => Self::Off,
            Self::Medium => Self::Low,
            Self::High => Self::Medium,
        }
    }
}

/// Optional subtle camera chromatic aberration intensity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ChromaticAberrationMode {
    #[default]
    Off,
    Subtle,
    High,
}

impl ChromaticAberrationMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Subtle => "Subtle",
            Self::High => "High",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Subtle,
            Self::Subtle => Self::High,
            Self::High => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::High,
            Self::Subtle => Self::Off,
            Self::High => Self::Subtle,
        }
    }
}

/// Hybrid PBR material intensity (presets + optional normal/specular sidecar maps).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HybridPbrMode {
    Off,
    Subtle,
    Standard,
    #[default]
    Rich,
}

impl HybridPbrMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Subtle => "Subtle",
            Self::Standard => "Standard",
            Self::Rich => "Rich",
        }
    }

    pub fn strength(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Subtle => 0.55,
            Self::Standard => 1.0,
            Self::Rich => 1.40,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Subtle,
            Self::Subtle => Self::Standard,
            Self::Standard => Self::Rich,
            Self::Rich => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::Rich,
            Self::Subtle => Self::Off,
            Self::Standard => Self::Subtle,
            Self::Rich => Self::Standard,
        }
    }
}

/// Coated texture tactile micro-variation intensity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CoatedTextureMode {
    Off,
    Low,
    #[default]
    Medium,
    High,
    Ultra,
}

impl CoatedTextureMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Low => "Low (15%)",
            Self::Medium => "Medium (28%)",
            Self::High => "High (42%)",
            Self::Ultra => "Ultra (58%)",
        }
    }

    pub fn strength(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Low => 0.15,
            Self::Medium => 0.28,
            Self::High => 0.42,
            Self::Ultra => 0.58,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Low,
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Ultra,
            Self::Ultra => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::Ultra,
            Self::Low => Self::Off,
            Self::Medium => Self::Low,
            Self::High => Self::Medium,
            Self::Ultra => Self::High,
        }
    }
}

/// Menu background blur depth of field intensity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MenuBlurIntensity {
    Off,
    Low,
    Medium,
    #[default]
    High,
    Ultra,
}

impl MenuBlurIntensity {
    pub const ALL: [Self; 5] = [Self::Off, Self::Low, Self::Medium, Self::High, Self::Ultra];

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Low,
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Ultra,
            Self::Ultra => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::Ultra,
            Self::Low => Self::Off,
            Self::Medium => Self::Low,
            Self::High => Self::Medium,
            Self::Ultra => Self::High,
        }
    }

    pub fn params(self) -> (f32, f32) {
        match self {
            Self::Off => (0.0, 32.0),
            Self::Low => (16.0, 1.4),
            Self::Medium => (32.0, 1.0),
            Self::High => (48.0, 0.7),
            Self::Ultra => (64.0, 0.5),
        }
    }
}

/// Controls when opening in-game menus pauses the world simulation clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MenuPauseMode {
    #[default]
    SystemOnly,
    AllMenus,
    Never,
}

impl MenuPauseMode {
    pub fn next(self) -> Self {
        match self {
            Self::SystemOnly => Self::AllMenus,
            Self::AllMenus => Self::Never,
            Self::Never => Self::SystemOnly,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::SystemOnly => Self::Never,
            Self::AllMenus => Self::SystemOnly,
            Self::Never => Self::AllMenus,
        }
    }
}

/// Menu background dimming (darkening opacity).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BackgroundDimming {
    Off,
    Light,
    Medium,
    #[default]
    Dark,
    Heavy,
}

impl BackgroundDimming {
    pub const ALL: [Self; 5] = [
        Self::Off,
        Self::Light,
        Self::Medium,
        Self::Dark,
        Self::Heavy,
    ];

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Light,
            Self::Light => Self::Medium,
            Self::Medium => Self::Dark,
            Self::Dark => Self::Heavy,
            Self::Heavy => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::Heavy,
            Self::Light => Self::Off,
            Self::Medium => Self::Light,
            Self::Dark => Self::Medium,
            Self::Heavy => Self::Dark,
        }
    }

    pub fn alpha(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Light => 0.35,
            Self::Medium => 0.55,
            Self::Dark => 0.75,
            Self::Heavy => 0.90,
        }
    }
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct LocalConfig {
    /// Preferred graphics backend: "auto" (default, uses PRIMARY/Vulkan), "dx12", "vulkan", "gl"
    #[serde(default = "default_backend")]
    pub backend: String,

    /// Chunk render distance in full 16m chunks (e.g. 2..=16).
    #[serde(default = "default_render_distance")]
    pub render_distance: i32,

    /// Chunk LOD render distance in full 16m chunk columns (e.g. 0..=32).
    #[serde(default = "default_lod_render_distance")]
    pub lod_render_distance: i32,

    /// Chunk simulation distance in full 16m chunks (e.g. 2..=8).
    #[serde(default = "default_simulation_distance")]
    pub simulation_distance: i32,

    /// Vertical field of view in degrees (60.0 ..= 110.0).
    #[serde(default = "default_fov_degrees")]
    pub fov_degrees: f32,

    /// Dynamic FOV kick on sprint (can be disabled for motion-sensitive players).
    #[serde(default = "default_dynamic_fov_enabled")]
    pub dynamic_fov_enabled: bool,

    /// Whether chunk border horizon fog is enabled.
    #[serde(default = "default_fog_enabled")]
    pub fog_enabled: bool,

    /// Whether altitude-aware atmospheric & per-biome fog is enabled.
    #[serde(default = "default_atmospheric_fog_enabled")]
    pub atmospheric_fog_enabled: bool,

    /// Whether real screen-space water reflections (SSR) are enabled (false = Sky Only).
    #[serde(default = "default_water_reflections_ssr")]
    pub water_reflections_ssr: bool,

    /// Whether procedural cloud shadows are projected onto terrain and grass.
    #[serde(default = "default_cloud_shadows")]
    pub cloud_shadows: bool,

    /// Whether backlit foliage & grass translucency (fake SSS) is enabled.
    #[serde(default = "default_foliage_sss")]
    pub foliage_sss: bool,

    /// Whether procedural Aurora Borealis renders in the night sky of polar/cold biomes.
    #[serde(default = "default_aurora_borealis")]
    pub aurora_borealis: bool,

    /// Whether wet ground and reflective procedural rain puddles appear during and after rain.
    #[serde(default = "default_rain_puddles")]
    pub rain_puddles: bool,

    /// Head bobbing during walking/sprinting.
    #[serde(default = "default_view_bobbing")]
    pub view_bobbing: bool,

    /// Render side texture on grass as full grass instead of dual-layer outcrop.

    /// VSync presentation mode.
    #[serde(default = "default_vsync_enabled")]
    pub vsync_enabled: bool,

    /// Dynamic frame throttling (15 FPS unfocused, 30 FPS idle, unconstrained active).
    #[serde(default = "default_dynamic_fps_enabled")]
    pub dynamic_fps_enabled: bool,

    /// Target frame rate limiter during active gameplay (Fps30, Fps60, Fps120, Fps144, Unlocked).
    #[serde(default = "default_target_fps")]
    pub target_fps: TargetFpsLimit,

    /// Per-frame limit on chunk mesh buffer uploads to the GPU.
    #[serde(default = "default_mesh_upload_budget")]
    pub mesh_upload_budget: usize,

    /// Display screen mode: "windowed", "borderless", "fullscreen".
    #[serde(default = "default_screen_mode")]
    pub screen_mode: String,

    /// Preferred Exclusive Fullscreen resolution `[width, height]`. `[0, 0]` = monitor native.
    #[serde(default)]
    pub fullscreen_resolution: [u32; 2],

    /// Whether screen-space transmission is enabled (disabled on Low-Spec / Medium to prevent costly framebuffer blits).
    #[serde(default = "default_transmission_enabled")]
    pub transmission_enabled: bool,

    /// Directional shadow quality (Off, Low, Medium, High, Ultra).
    #[serde(default = "default_shadow_quality")]
    pub shadow_quality: ShadowQuality,

    /// Cloud rendering fidelity (Off, Fast2D, Fancy3D).
    #[serde(default = "default_cloud_quality")]
    pub cloud_quality: CloudQuality,

    /// Leaf rendering geometry style (Blocky, Fancy, Hybrid).
    #[serde(default)]
    pub leaves_style: LeavesStyle,

    /// Cloud horizontal render radius in chunks (16..=128, default 64).
    #[serde(default = "default_cloud_render_distance")]
    pub cloud_render_distance: i32,

    /// Anti-aliasing mode (Off, FXAA, MSAA 2x, MSAA 4x).
    #[serde(default = "default_anti_aliasing")]
    pub anti_aliasing: AntiAliasingMode,

    /// Whether volumetric god rays / crepuscular rays post-processing is enabled.
    #[serde(default = "default_god_rays_enabled")]
    pub god_rays_enabled: bool,

    /// Render scale factor for 3D world rendering (0.50 ..= 1.00).
    /// 1.00 = Native resolution (100%)
    /// 0.85 = Ultra Quality (85%)
    /// 0.75 = Quality (75%)
    /// 0.66 = Balanced (66%)
    /// 0.50 = Performance (50%)
    #[serde(default = "default_render_scale")]
    pub render_scale: f32,

    /// Whether natural in-game time flow is paused.
    #[serde(
        default = "default_display_world_time_paused",
        alias = "is_time_paused",
        alias = "time_paused"
    )]
    pub display_world_time_paused: bool,

    /// Master volume level (0.0 ..= 1.0).
    #[serde(default = "default_master_volume")]
    pub master_volume: f32,

    /// Weather audio volume level (0.0 ..= 1.0).
    #[serde(default = "default_weather_volume")]
    pub weather_volume: f32,

    /// SFX audio volume level (0.0 ..= 1.0).
    #[serde(default = "default_sfx_volume")]
    pub sfx_volume: f32,

    /// Gameplay and soundtrack music volume level (0.0 ..= 1.0).
    #[serde(default = "default_music_volume")]
    pub music_volume: f32,

    /// Ambient nature murmurs volume level (0.0 ..= 1.0).
    #[serde(default = "default_ambient_volume")]
    pub ambient_volume: f32,

    /// Selected UI and gameplay language locale (e.g. "en_us", "pt_br").
    #[serde(default = "default_language")]
    pub language: String,

    /// Background blur intensity applied while in menus.
    #[serde(default = "default_menu_blur_intensity")]
    pub menu_blur_intensity: MenuBlurIntensity,

    /// Background darkness/dimming opacity applied while in menus.
    #[serde(default = "default_background_dimming")]
    pub background_dimming: BackgroundDimming,

    /// Mouse sensitivity multiplier (0.2 ..= 3.0, default: 1.0).
    #[serde(default = "default_mouse_sensitivity")]
    pub mouse_sensitivity: f32,

    /// Invert mouse look Y-axis (default: false).
    #[serde(default = "default_invert_mouse_y")]
    pub invert_mouse_y: bool,

    /// Custom keybindings overrides map: action_name -> "Key:KeyCode" / "Mouse:MouseButton".
    #[serde(default)]
    pub custom_keybindings: std::collections::BTreeMap<String, String>,

    /// Whether procedural foliage / grass blades are enabled.
    #[serde(default = "default_grass_enabled")]
    pub grass_enabled: bool,

    /// Procedural grass density (blades per block: 16, 32, 48, 64).
    #[serde(default = "default_grass_density")]
    pub grass_density: u32,

    /// Dynamic wind-blown loose grass blade particles.
    #[serde(default = "default_grass_particles")]
    pub grass_particles: bool,

    /// Coated texture strength (Off, Low, Medium, High, Ultra).
    #[serde(default = "default_coated_textures")]
    pub coated_textures: CoatedTextureMode,

    /// Hybrid PBR material intensity (Off, Subtle, Standard, Rich).
    #[serde(default = "default_hybrid_pbr")]
    pub hybrid_pbr: HybridPbrMode,

    /// Experimental painterly (anisotropic Kuwahara) post-processing filter.
    #[serde(default)]
    pub painterly_enabled: bool,

    /// Procedural wind waving on flora, crops, and tree leaves.
    #[serde(default = "default_waving_foliage")]
    pub waving_foliage: bool,

    /// Cull hidden interior core faces inside dense leaf canopies.
    #[serde(default = "default_leaf_culling")]
    pub leaf_culling: bool,

    /// Organic connected texture transitions between adjacent terrain blocks.
    #[serde(default = "default_connected_textures")]
    pub connected_textures: bool,

    /// Controls when opening in-game menus pauses the world simulation.
    #[serde(default)]
    pub menu_pause_mode: MenuPauseMode,

    /// Confine mouse cursor to the window while in Borderless Fullscreen menus.
    #[serde(default = "default_mouse_lock_borderless")]
    pub mouse_lock_borderless: bool,

    /// Camera movement smoothing level (0 = Off, 1 = Low, 2 = Medium, 3 = High).
    #[serde(default)]
    pub camera_smoothing: u32,

    /// Third-person camera distance in meters (1.5 ..= 8.0).
    #[serde(default = "default_third_person_distance")]
    pub third_person_distance: f32,

    /// Third-person camera over-the-shoulder offset (false = centered, true = over right shoulder).
    #[serde(default)]
    pub third_person_over_shoulder: bool,

    /// Allow 360-degree free camera orbit in third person without turning the character.
    #[serde(default)]
    pub third_person_free_orbit: bool,

    /// World Map layer: show player marker.
    #[serde(default = "default_true")]
    pub map_show_player_marker: bool,

    /// World Map layer: show waypoint pins.
    #[serde(default = "default_true")]
    pub map_show_waypoints: bool,

    /// World Map layer: show 16x16 chunk grid.
    #[serde(default)]
    pub map_show_chunk_grid: bool,

    /// World Map layer: tint terrain according to day/night time.
    #[serde(default = "default_true")]
    pub map_follow_day_night: bool,

    /// World Map layer: draw topographic elevation contours.
    #[serde(default = "default_true")]
    pub map_show_elevation: bool,

    /// UI sound effects volume (0.0 ..= 1.0).
    #[serde(default = "default_ui_volume")]
    pub ui_volume: f32,

    /// Mute all game audio when window loses focus.
    #[serde(default)]
    pub mute_on_unfocus: bool,

    /// Preferred audio output device name (`None` = follow OS System Default live).
    #[serde(default)]
    pub audio_output_device: Option<String>,

    /// Auto-save interval in minutes (0 = Off, 5, 10, 15).
    #[serde(default = "default_auto_save_minutes")]
    pub auto_save_minutes: u32,

    /// High-contrast crosshair visibility option.
    #[serde(default)]
    pub high_contrast_crosshair: bool,

    /// Dynamic crosshair that fades out when not targeting an interactable block.
    #[serde(default)]
    pub dynamic_crosshair: bool,

    /// Left-handed mode: swaps main hand / off-hand arms and over-the-shoulder camera side.
    #[serde(default)]
    pub left_handed: bool,

    /// Subtitles / audio cues accessibility option.
    #[serde(default)]
    pub subtitles_enabled: bool,

    /// Performance / FPS HUD display mode.
    #[serde(default)]
    pub fps_hud_mode: crate::core::DebugHudMode,

    /// Pixelated shadows snapped to block texel grid.
    #[serde(default = "default_pixelated_shadows")]
    pub pixelated_shadows: bool,

    /// HDR bloom optical glow for torches, lava, and glowing blocks.
    #[serde(default = "default_hdr_bloom")]
    pub hdr_bloom: bool,

    /// Configurable HDR bloom intensity preset (`Off / Subtle / Standard / Rich`).
    #[serde(default)]
    pub bloom_mode: BloomMode,

    /// Subtle auto-focus depth-of-field blur during gameplay.
    #[serde(default)]
    pub depth_blur: bool,

    /// Camera edge vignette darkness preset (`Off / Low / Medium / High`).
    #[serde(default)]
    pub vignette: VignetteMode,

    /// Optional subtle chromatic aberration preset (`Off / Subtle / High`).
    #[serde(default)]
    pub chromatic_aberration: ChromaticAberrationMode,

    /// Dynamic handheld lighting from torches, lanterns, and light sources.
    #[serde(default = "default_dynamic_lighting")]
    pub dynamic_lighting: bool,

    /// Show undiscovered entries dimmed in the Journal Compendium (testing / reference toggle).
    #[serde(default)]
    pub show_undiscovered_compendium: bool,

    /// Preload the bounded world map overview immediately on world entry without needing to explore.
    #[serde(default)]
    pub preload_full_world_map: bool,

    /// Screenshot capture mode (`Clean` hides gameplay HUD; `Full` includes HUD).
    #[serde(default)]
    pub screenshot_mode: ScreenshotMode,

    /// Intensity of pixel-art screen & portrait camera effects (`Off`, `Subtle`, `Full`).
    #[serde(default)]
    pub screen_effects: ScreenEffectsIntensity,
}

/// Intensity of environmental & damage camera overlays / pixel-art screen particles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScreenEffectsIntensity {
    Off,
    Subtle,
    #[default]
    Full,
}

impl ScreenEffectsIntensity {
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Subtle => 0.48,
            Self::Full => 1.0,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Subtle,
            Self::Subtle => Self::Full,
            Self::Full => Self::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Off => Self::Full,
            Self::Subtle => Self::Off,
            Self::Full => Self::Subtle,
        }
    }

    pub fn loc_key(self) -> &'static str {
        match self {
            Self::Off => "common.off",
            Self::Subtle => "common.subtle",
            Self::Full => "common.full",
        }
    }
}

/// Controls whether in-game screenshots hide gameplay HUD (`Clean`) or capture everything (`Full`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScreenshotMode {
    #[default]
    Clean,
    Full,
}

impl ScreenshotMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Clean => Self::Full,
            Self::Full => Self::Clean,
        }
    }
}

fn default_coated_textures() -> CoatedTextureMode {
    CoatedTextureMode::Medium
}

fn default_hybrid_pbr() -> HybridPbrMode {
    HybridPbrMode::Rich
}

fn default_waving_foliage() -> bool {
    true
}

fn default_leaf_culling() -> bool {
    true
}

fn default_connected_textures() -> bool {
    true
}

fn default_mouse_lock_borderless() -> bool {
    true
}

fn default_true() -> bool {
    true
}

fn default_third_person_distance() -> f32 {
    3.5
}

fn default_ui_volume() -> f32 {
    0.75
}

fn default_auto_save_minutes() -> u32 {
    10
}

fn default_pixelated_shadows() -> bool {
    true
}

fn default_hdr_bloom() -> bool {
    true
}

fn default_dynamic_lighting() -> bool {
    true
}

fn default_grass_enabled() -> bool {
    true
}

fn default_grass_density() -> u32 {
    32
}

fn default_grass_particles() -> bool {
    true
}

pub fn next_grass_density(density: u32) -> u32 {
    match density {
        0..=16 => 32,
        17..=32 => 48,
        33..=48 => 64,
        _ => 16,
    }
}

pub fn prev_grass_density(density: u32) -> u32 {
    match density {
        0..=16 => 64,
        17..=32 => 16,
        33..=48 => 32,
        _ => 48,
    }
}

fn default_mouse_sensitivity() -> f32 {
    1.0
}

fn default_invert_mouse_y() -> bool {
    false
}

fn default_menu_blur_intensity() -> MenuBlurIntensity {
    MenuBlurIntensity::High
}

fn default_background_dimming() -> BackgroundDimming {
    BackgroundDimming::Dark
}

fn default_backend() -> String {
    "auto".to_string()
}

fn default_render_distance() -> i32 {
    12
}

fn default_lod_render_distance() -> i32 {
    52
}

fn default_simulation_distance() -> i32 {
    8
}

fn default_fov_degrees() -> f32 {
    90.0
}

fn default_dynamic_fov_enabled() -> bool {
    true
}

fn default_fog_enabled() -> bool {
    true
}

fn default_atmospheric_fog_enabled() -> bool {
    true
}

fn default_water_reflections_ssr() -> bool {
    true
}

fn default_cloud_shadows() -> bool {
    true
}

fn default_foliage_sss() -> bool {
    true
}

fn default_aurora_borealis() -> bool {
    true
}

fn default_rain_puddles() -> bool {
    true
}

fn default_view_bobbing() -> bool {
    true
}

fn default_vsync_enabled() -> bool {
    false
}

fn default_dynamic_fps_enabled() -> bool {
    true
}

fn default_screen_mode() -> String {
    "borderless".to_string()
}

fn default_transmission_enabled() -> bool {
    true
}

fn default_shadow_quality() -> ShadowQuality {
    ShadowQuality::Medium
}

fn default_cloud_quality() -> CloudQuality {
    CloudQuality::Fancy3D
}

fn default_cloud_render_distance() -> i32 {
    64
}

fn default_anti_aliasing() -> AntiAliasingMode {
    AntiAliasingMode::Fxaa
}

fn default_god_rays_enabled() -> bool {
    true
}

fn default_render_scale() -> f32 {
    0.75
}

fn default_target_fps() -> TargetFpsLimit {
    TargetFpsLimit::Unlocked
}

fn default_mesh_upload_budget() -> usize {
    24
}

fn default_display_world_time_paused() -> bool {
    false
}

fn default_master_volume() -> f32 {
    0.75
}

fn default_weather_volume() -> f32 {
    0.75
}

fn default_sfx_volume() -> f32 {
    0.75
}

fn default_music_volume() -> f32 {
    0.25
}

fn default_ambient_volume() -> f32 {
    0.75
}

fn default_language() -> String {
    "en_us".to_string()
}

pub fn format_volume(volume: f32) -> String {
    format!("{:.0}%", (volume.clamp(0.0, 1.0) * 100.0).round())
}

pub fn step_volume_up(volume: f32) -> f32 {
    let steps = (volume * 20.0).round() + 1.0;
    (steps / 20.0).clamp(0.0, 1.0)
}

pub fn step_volume_down(volume: f32) -> f32 {
    let steps = (volume * 20.0).round() - 1.0;
    (steps / 20.0).clamp(0.0, 1.0)
}

impl Default for LocalConfig {
    fn default() -> Self {
        Self {
            backend: default_backend(),
            render_distance: default_render_distance(),
            lod_render_distance: default_lod_render_distance(),
            simulation_distance: default_simulation_distance(),
            fov_degrees: default_fov_degrees(),
            dynamic_fov_enabled: default_dynamic_fov_enabled(),
            fog_enabled: default_fog_enabled(),
            atmospheric_fog_enabled: default_atmospheric_fog_enabled(),
            water_reflections_ssr: default_water_reflections_ssr(),
            cloud_shadows: default_cloud_shadows(),
            foliage_sss: default_foliage_sss(),
            aurora_borealis: default_aurora_borealis(),
            rain_puddles: default_rain_puddles(),
            view_bobbing: default_view_bobbing(),
            vsync_enabled: default_vsync_enabled(),
            dynamic_fps_enabled: default_dynamic_fps_enabled(),
            target_fps: default_target_fps(),
            mesh_upload_budget: default_mesh_upload_budget(),
            screen_mode: default_screen_mode(),
            fullscreen_resolution: [0, 0],
            transmission_enabled: default_transmission_enabled(),
            shadow_quality: default_shadow_quality(),
            cloud_quality: default_cloud_quality(),
            cloud_render_distance: default_cloud_render_distance(),
            anti_aliasing: default_anti_aliasing(),
            god_rays_enabled: default_god_rays_enabled(),
            render_scale: default_render_scale(),
            display_world_time_paused: default_display_world_time_paused(),
            master_volume: default_master_volume(),
            weather_volume: default_weather_volume(),
            sfx_volume: default_sfx_volume(),
            music_volume: default_music_volume(),
            ambient_volume: default_ambient_volume(),
            language: default_language(),
            menu_blur_intensity: default_menu_blur_intensity(),
            background_dimming: default_background_dimming(),
            mouse_sensitivity: default_mouse_sensitivity(),
            invert_mouse_y: default_invert_mouse_y(),
            custom_keybindings: std::collections::BTreeMap::new(),
            grass_enabled: default_grass_enabled(),
            grass_density: default_grass_density(),
            grass_particles: default_grass_particles(),
            coated_textures: default_coated_textures(),
            hybrid_pbr: default_hybrid_pbr(),
            painterly_enabled: false,
            waving_foliage: default_waving_foliage(),
            leaf_culling: default_leaf_culling(),
            leaves_style: LeavesStyle::default(),
            connected_textures: default_connected_textures(),
            menu_pause_mode: MenuPauseMode::default(),
            mouse_lock_borderless: default_mouse_lock_borderless(),
            camera_smoothing: 0,
            third_person_distance: default_third_person_distance(),
            third_person_over_shoulder: false,
            third_person_free_orbit: false,
            map_show_player_marker: true,
            map_show_waypoints: true,
            map_show_chunk_grid: false,
            map_follow_day_night: true,
            map_show_elevation: true,
            ui_volume: default_ui_volume(),
            mute_on_unfocus: false,
            audio_output_device: None,
            auto_save_minutes: default_auto_save_minutes(),
            high_contrast_crosshair: false,
            dynamic_crosshair: false,
            left_handed: false,
            subtitles_enabled: false,
            fps_hud_mode: crate::core::DebugHudMode::Minimal,
            pixelated_shadows: default_pixelated_shadows(),
            hdr_bloom: default_hdr_bloom(),
            bloom_mode: BloomMode::default(),
            depth_blur: false,
            vignette: VignetteMode::default(),
            chromatic_aberration: ChromaticAberrationMode::default(),
            dynamic_lighting: default_dynamic_lighting(),
            show_undiscovered_compendium: false,
            preload_full_world_map: false,
            screenshot_mode: ScreenshotMode::Clean,
            screen_effects: ScreenEffectsIntensity::Full,
        }
    }
}

impl LocalConfig {
    /// Constructs a `ControlSettings` resource reflecting persisted bindings and mouse options.
    pub fn to_control_settings(&self) -> crate::core::ControlSettings {
        let mut controls = crate::core::ControlSettings {
            mouse_sensitivity: self.mouse_sensitivity,
            invert_mouse_y: self.invert_mouse_y,
            ..Default::default()
        };

        for (action_key, binding_str) in &self.custom_keybindings {
            if let Some(action) = crate::core::InputAction::from_config_key(action_key)
                && let Some(binding) = crate::core::InputBinding::from_config_str(binding_str)
            {
                controls.set_binding(action, binding);
            }
        }
        controls
    }

    /// Updates internal config properties from active `ControlSettings`.
    pub fn update_from_control_settings(&mut self, controls: &crate::core::ControlSettings) {
        self.mouse_sensitivity = controls.mouse_sensitivity;
        self.invert_mouse_y = controls.invert_mouse_y;

        let defaults = crate::core::ControlSettings::default();
        self.custom_keybindings.clear();

        for &action in crate::core::InputAction::ALL {
            let current_binding = controls.get_binding(action);
            let default_binding = defaults.get_binding(action);
            if current_binding != default_binding {
                self.custom_keybindings.insert(
                    action.config_key().to_string(),
                    current_binding.to_config_str(),
                );
            }
        }
    }

    /// Loads `local_config.json` if it exists, otherwise creates and saves default settings.
    pub fn load_or_default() -> Self {
        if Path::new(CONFIG_PATH).exists()
            && let Ok(content) = fs::read_to_string(CONFIG_PATH)
            && let Ok(config) = serde_json::from_str::<LocalConfig>(&content)
        {
            return config;
        }
        let default_config = Self::default();
        let _ = default_config.save();
        default_config
    }

    /// Saves the current configuration to `local_config.json`.
    pub fn save(&self) -> Result<(), std::io::Error> {
        let serialized = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        fs::write(CONFIG_PATH, serialized)
    }

    /// Serializes `self` and schedules a debounced asynchronous disk write (~0.35s).
    pub fn save_debounced(&self) {
        if let Ok(serialized) = serde_json::to_string_pretty(self) {
            let mut slot = pending_config_save()
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            *slot = Some((serialized, std::time::Instant::now()));
        }
    }

    /// Resolves the WGPU graphics backends based on:
    /// 1. `backend` in `local_config.json` (if explicitly set to "dx12", "vulkan", etc.)
    /// 2. `WGPU_BACKEND` environment variable
    /// 3. Default fallback: `Backends::PRIMARY` (Vulkan on desktop/Linux)
    pub fn resolve_backends(&self) -> Backends {
        match self.backend.to_lowercase().trim() {
            "dx12" | "directx12" | "d3d12" => Backends::DX12,
            "vulkan" | "vk" => Backends::VULKAN,
            "gl" | "opengl" => Backends::GL,
            "metal" => Backends::METAL,
            _ => Backends::from_env().unwrap_or(Backends::PRIMARY),
        }
    }

    #[inline]
    pub fn screen_mode_enum(&self) -> ScreenMode {
        ScreenMode::from_config_str(&self.screen_mode)
    }

    #[inline]
    pub fn set_screen_mode(&mut self, mode: ScreenMode) {
        self.screen_mode = mode.label().to_lowercase();
    }

    #[inline]
    pub fn present_mode(&self) -> PresentMode {
        if self.vsync_enabled {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        }
    }

    /// Resolves frame-0 window mode so Exclusive Fullscreen starts as Borderless before monitor enumeration.
    #[inline]
    pub fn initial_window_mode(&self) -> WindowMode {
        match self.screen_mode_enum() {
            ScreenMode::ExclusiveFullscreen => {
                WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
            }
            other => other.to_window_mode(),
        }
    }
}

pub const RENDER_SCALE_PRESETS: [f32; 5] = [0.50, 0.66, 0.75, 0.85, 1.00];

pub fn next_render_scale(current: f32) -> f32 {
    for &step in &RENDER_SCALE_PRESETS {
        if step > current + 0.02 {
            return step;
        }
    }
    1.00
}

pub fn prev_render_scale(current: f32) -> f32 {
    for &step in RENDER_SCALE_PRESETS.iter().rev() {
        if step < current - 0.02 {
            return step;
        }
    }
    0.50
}

pub fn format_render_scale(scale: f32) -> String {
    if (scale - 1.00).abs() < 0.02 {
        "100% (Native)".to_string()
    } else if (scale - 0.85).abs() < 0.02 {
        "85% (Ultra Quality)".to_string()
    } else if (scale - 0.75).abs() < 0.02 {
        "75% (Quality)".to_string()
    } else if (scale - 0.66).abs() < 0.02 {
        "66% (Balanced)".to_string()
    } else if (scale - 0.50).abs() < 0.02 {
        "50% (Performance)".to_string()
    } else {
        format!("{:.0}%", scale * 100.0)
    }
}

pub const MESH_UPLOAD_BUDGET_STEPS: [usize; 5] = [3, 6, 12, 24, 64];

pub fn next_mesh_upload_budget(current: usize) -> usize {
    for &step in &MESH_UPLOAD_BUDGET_STEPS {
        if step > current {
            return step;
        }
    }
    64
}

pub fn prev_mesh_upload_budget(current: usize) -> usize {
    for &step in MESH_UPLOAD_BUDGET_STEPS.iter().rev() {
        if step < current {
            return step;
        }
    }
    3
}
