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
    AntiAliasingMode, CloudQuality, CoatedTextureMode, LocalConfig, PerformancePreset,
    ScreenshotMode, ShadowQuality, TargetFpsLimit, UpscalingFilter,
};
pub use controls::{ActionCategory, ControlSettings, InputAction, InputBinding};
pub use dev_stats::{DebugHudMode, DebugHudSettings, DevStatsPlugin};
pub use dynamic_fps::{DynamicFpsPlugin, DynamicFpsSettings, DynamicFpsState};
pub use font::{AppFont, FontPlugin, FontSource, text_shadow_default};
pub use input_prompts::{
    DynamicInputPrompt, InputPromptAtlas, InputPromptDevice, InputPromptStyle, InputPromptTiles,
    InputPromptsPlugin, spawn_input_prompt,
};
pub use localization::{Locale, Localization, LocalizationPlugin};
pub use render_scale::{RenderScalePlugin, RenderScaleState, RenderScaleUiCamera};
pub use screenshot::ScreenshotPlugin;
pub use ui_scale::AdaptiveUiPlugin;
pub use window_aspect::{WindowAspectPlugin, WindowAspectState};
pub use window_clip::WindowClipPlugin;
