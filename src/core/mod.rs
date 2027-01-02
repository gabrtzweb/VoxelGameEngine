pub mod config;
pub mod controls;
pub mod dev_stats;
pub mod dynamic_fps;
pub mod font;
pub mod input_prompts;
pub mod localization;
pub mod math;
pub mod noise;
pub mod render_scale;
pub mod screenshot;
pub mod ui_scale;
pub mod window_aspect;
pub mod window_clip;

pub use config::{
    AntiAliasingMode, BloomMode, ChromaticAberrationMode, CloudQuality, CoatedTextureMode,
    LeavesStyle, LocalConfig, ScreenEffectsIntensity, ScreenMode, ScreenshotMode, ShadowQuality,
    TargetFpsLimit, VignetteMode,
};
pub use controls::{ActionCategory, ControlSettings, InputAction, InputBinding};
#[cfg(feature = "dev-tools")]
pub use dev_stats::DevStatsPlugin;
pub use dev_stats::{DebugHudMode, DebugHudSettings};
pub use dynamic_fps::{DynamicFpsPlugin, DynamicFpsSettings, DynamicFpsState};
pub use font::{AppFont, FontPlugin, FontSource, text_shadow_default};
pub use input_prompts::{
    DynamicInputPrompt, InputPromptAtlas, InputPromptDevice, InputPromptStyle, InputPromptTiles,
    InputPromptsPlugin, spawn_input_prompt,
};
pub use localization::{Locale, Localization, LocalizationPlugin, LocalizedVoxel};
pub use noise::FastRng;
pub use render_scale::{
    MainRenderCamera, RenderScalePlugin, RenderScaleState, RenderScaleUiCamera,
};
pub use screenshot::ScreenshotPlugin;
pub use ui_scale::AdaptiveUiPlugin;
pub use window_aspect::{WindowAspectPlugin, WindowAspectState};
pub use window_clip::WindowClipPlugin;

/// Decoupled UI/runtime state flags synced from menu and player interaction systems.
#[derive(bevy::prelude::Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoreRuntimeBridge {
    pub is_gameplay: bool,
    pub is_menu_open: bool,
    pub is_main_menu_flow: bool,
    pub is_inspector_open: bool,
}
