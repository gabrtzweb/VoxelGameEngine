pub mod handlers;
pub mod ui;
use bevy::prelude::*;
use handlers::*;
use ui::*;

use crate::core::{
    Localization,
    config::{
        AntiAliasingMode, CloudQuality, CoatedTextureMode, HybridPbrMode, LeavesStyle,
        ShadowQuality, TargetFpsLimit,
    },
};

use super::{BackgroundDimming, MenuBlurIntensity, MenuPauseMode, MenuState, ScreenMode};

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    World,
    Graphics,
    Shaders,
    Camera,
    Audio,
    Accessibility,
}

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsDetailOpen(pub bool);

#[derive(Component)]
pub(super) struct SettingsMenuRoot;

#[derive(Component)]
pub struct SettingsMenuCard;

#[derive(Component)]
pub(super) struct SettingsDetailPanel;

#[derive(Component, Clone, Copy)]
pub(super) struct SettingsSection(pub(super) SettingsTab);

#[derive(Component)]
pub(super) struct TabButton(pub(super) SettingsTab);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(super) enum SettingsAction {
    SwitchTab(SettingsTab),
    DecLanguage,
    IncLanguage,
    PrevAudioOutput,
    NextAudioOutput,
    DecMasterVol,
    IncMasterVol,
    DecMusicVol,
    IncMusicVol,
    DecWeatherVol,
    IncWeatherVol,
    DecSfxVol,
    IncSfxVol,
    DecAmbientVol,
    IncAmbientVol,
    DecRenderScale,
    IncRenderScale,
    DecTargetFps,
    IncTargetFps,
    DecMeshUploadBudget,
    IncMeshUploadBudget,
    ToggleGodRays,
    ToggleTransmission,
    DecAntiAliasing,
    IncAntiAliasing,
    DecShadowQuality,
    IncShadowQuality,
    DecCloudQuality,
    IncCloudQuality,
    DecLeavesStyle,
    IncLeavesStyle,
    DecCloudDistance,
    IncCloudDistance,
    DecScreenMode,
    IncScreenMode,
    DecFullscreenRes,
    IncFullscreenRes,
    DecRenderDistance,
    IncRenderDistance,
    DecLodDistance,
    IncLodDistance,
    DecSimulationDistance,
    IncSimulationDistance,
    DecFov,
    IncFov,
    ToggleDynamicFov,
    ToggleFog,
    ToggleAtmosphericFog,
    ToggleViewBobbing,
    DecScreenEffects,
    IncScreenEffects,
    ToggleProceduralGrass,
    DecGrassDensity,
    IncGrassDensity,
    ToggleVsync,
    ToggleDynamicFps,
    DecMenuBlur,
    IncMenuBlur,
    DecBackgroundDimming,
    IncBackgroundDimming,
    DecCoatedTextures,
    IncCoatedTextures,
    DecHybridPbr,
    IncHybridPbr,
    TogglePainterlyMode,
    ToggleWavingFoliage,
    ToggleLeafCulling,
    ToggleConnectedTextures,
    DecMenuPause,
    IncMenuPause,
    ToggleMouseLockBorderless,
    DecAutoSave,
    IncAutoSave,
    DecCameraSmoothing,
    IncCameraSmoothing,
    DecThirdPersonDist,
    IncThirdPersonDist,
    ToggleThirdPersonShoulder,
    ToggleThirdPersonFreeOrbit,
    DecUiVol,
    IncUiVol,
    ToggleMuteUnfocus,
    DecFpsHud,
    IncFpsHud,
    ToggleScreenshotMode,
    ToggleHighContrastCrosshair,
    ToggleDynamicCrosshair,
    ToggleMainHand,
    TogglePixelatedShadows,
    DecBloomMode,
    IncBloomMode,
    ToggleDepthBlur,
    DecVignette,
    IncVignette,
    DecChromaticAberration,
    IncChromaticAberration,
    ToggleDynamicLighting,
    ToggleWaterReflections,
    ToggleCloudShadows,
    ToggleFoliageSss,
    ToggleAuroraBorealis,
    ToggleRainPuddles,
    Back,
    EditDiorama,
}

#[derive(Component)]
pub(super) struct DynamicLightingLabel;

#[derive(Component)]
pub(super) struct WaterReflectionsLabel;

#[derive(Component)]
pub(super) struct CloudShadowsLabel;

#[derive(Component)]
pub(super) struct FoliageSssLabel;

#[derive(Component)]
pub(super) struct AuroraBorealisLabel;

#[derive(Component)]
pub(super) struct RainPuddlesLabel;

#[derive(Component)]
pub(super) struct CoatedTexturesLabel;

#[derive(Component)]
pub(super) struct HybridPbrLabel;

#[derive(Component)]
pub(super) struct PainterlyModeLabel;

#[derive(Component)]
pub(super) struct WavingFoliageLabel;

#[derive(Component)]
pub(super) struct LeafCullingLabel;

#[derive(Component)]
pub(super) struct ConnectedTexturesLabel;

#[derive(Component)]
pub(super) struct MenuPauseLabel;

#[derive(Component)]
pub(super) struct BorderlessMouseLockRow;

#[derive(Component)]
pub(super) struct MouseLockBorderlessLabel;

#[derive(Component)]
pub(super) struct FullscreenResolutionRow;

#[derive(Component)]
pub(super) struct FullscreenResolutionLabel;

#[derive(Component)]
pub(super) struct AutoSaveLabel;

#[derive(Component)]
pub(super) struct CameraSmoothingLabel;

#[derive(Component)]
pub(super) struct ThirdPersonDistLabel;

#[derive(Component)]
pub(super) struct ThirdPersonShoulderLabel;

#[derive(Component)]
pub(super) struct ThirdPersonFreeOrbitLabel;

#[derive(Component)]
pub(super) struct UiVolLabel;

#[derive(Component)]
pub(super) struct MuteUnfocusLabel;

#[derive(Component)]
pub(super) struct AudioOutputLabel;

#[derive(Component)]
pub(super) struct FpsHudLabel;

#[derive(Component)]
pub(super) struct ScreenshotModeLabel;

#[derive(Component)]
pub(super) struct HighContrastCrosshairLabel;

#[derive(Component)]
pub(super) struct DynamicCrosshairLabel;

#[derive(Component)]
pub(super) struct MainHandLabel;

#[derive(Component)]
pub(super) struct PixelatedShadowsLabel;

#[derive(Component)]
pub(super) struct HdrBloomLabel;

#[derive(Component)]
pub(super) struct DepthBlurLabel;

#[derive(Component)]
pub(super) struct VignetteLabel;

#[derive(Component)]
pub(super) struct ChromaticAberrationLabel;

#[derive(Component)]
pub(super) struct ProceduralGrassLabel;

#[derive(Component)]
pub(super) struct GrassDensityLabel;

#[derive(Component)]
pub(super) struct MenuBlurLabel;

#[derive(Component)]
pub(super) struct BackgroundDimmingLabel;

#[derive(Component)]
pub(super) struct RenderScaleLabel;

#[derive(Component)]
pub(super) struct TargetFpsLabel;

#[derive(Component)]
pub(super) struct MeshUploadBudgetLabel;

#[derive(Component)]
pub(super) struct GodRaysLabel;

#[derive(Component)]
pub(super) struct TransmissionLabel;

#[derive(Component)]
pub(super) struct AntiAliasingLabel;

#[derive(Component)]
pub(super) struct ShadowQualityLabel;

#[derive(Component)]
pub(super) struct CloudQualityLabel;

#[derive(Component)]
pub(super) struct LeavesStyleLabel;

#[derive(Component)]
pub(super) struct CloudDistanceLabel;

#[derive(Component)]
pub(super) struct ScreenModeLabel;

#[derive(Component)]
pub(super) struct RenderDistanceLabel;

#[derive(Component)]
pub(super) struct LodDistanceLabel;

#[derive(Component)]
pub(super) struct SimulationDistanceLabel;

#[derive(Component)]
pub(super) struct FovLabel;

#[derive(Component)]
pub(super) struct DynamicFovLabel;

#[derive(Component)]
pub(super) struct FogLabel;

#[derive(Component)]
pub(super) struct AtmosphericFogLabel;

#[derive(Component)]
pub(super) struct ViewBobbingLabel;

#[derive(Component)]
pub(super) struct ScreenEffectsLabel;

#[derive(Component)]
pub(super) struct VsyncLabel;

#[derive(Component)]
pub(super) struct DynamicFpsLabel;

#[derive(Component)]
pub(super) struct MasterVolLabel;

#[derive(Component)]
pub(super) struct MusicVolLabel;

#[derive(Component)]
pub(super) struct WeatherVolLabel;

#[derive(Component)]
pub(super) struct SfxVolLabel;

#[derive(Component)]
pub(super) struct AmbientVolLabel;

#[derive(Component)]
pub(super) struct LanguageLabel;

pub(super) fn format_coated_textures(mode: CoatedTextureMode, loc: &Localization) -> String {
    match mode {
        CoatedTextureMode::Off => loc.t("coated_textures.off").to_string(),
        CoatedTextureMode::Low => loc.t("coated_textures.low").to_string(),
        CoatedTextureMode::Medium => loc.t("coated_textures.medium").to_string(),
        CoatedTextureMode::High => loc.t("coated_textures.high").to_string(),
        CoatedTextureMode::Ultra => loc.t("coated_textures.ultra").to_string(),
    }
}

pub(super) fn format_hybrid_pbr(mode: HybridPbrMode, loc: &Localization) -> String {
    match mode {
        HybridPbrMode::Off => loc.t("hybrid_pbr.off").to_string(),
        HybridPbrMode::Subtle => loc.t("hybrid_pbr.subtle").to_string(),
        HybridPbrMode::Standard => loc.t("hybrid_pbr.standard").to_string(),
        HybridPbrMode::Rich => loc.t("hybrid_pbr.rich").to_string(),
    }
}

pub(super) fn format_bloom_mode(
    mode: crate::core::BloomMode,
    loc: &Localization,
) -> String {
    match mode {
        crate::core::BloomMode::Off => loc.t("bloom.off").to_string(),
        crate::core::BloomMode::Subtle => loc.t("bloom.subtle").to_string(),
        crate::core::BloomMode::Standard => loc.t("bloom.standard").to_string(),
        crate::core::BloomMode::Rich => loc.t("bloom.rich").to_string(),
    }
}

pub(super) fn format_vignette(
    mode: crate::core::VignetteMode,
    loc: &Localization,
) -> String {
    match mode {
        crate::core::VignetteMode::Off => loc.t("vignette.off").to_string(),
        crate::core::VignetteMode::Low => loc.t("vignette.low").to_string(),
        crate::core::VignetteMode::Medium => loc.t("vignette.medium").to_string(),
        crate::core::VignetteMode::High => loc.t("vignette.high").to_string(),
    }
}

pub(super) fn format_chromatic_aberration(
    mode: crate::core::ChromaticAberrationMode,
    loc: &Localization,
) -> String {
    match mode {
        crate::core::ChromaticAberrationMode::Off => loc.t("chromatic_aberration.off").to_string(),
        crate::core::ChromaticAberrationMode::Subtle => {
            loc.t("chromatic_aberration.subtle").to_string()
        }
        crate::core::ChromaticAberrationMode::High => {
            loc.t("chromatic_aberration.high").to_string()
        }
    }
}

pub(super) fn available_fullscreen_resolutions(
    monitor: Option<&bevy::window::Monitor>,
) -> Vec<[u32; 2]> {
    let (max_w, max_h) = monitor.map_or((1920, 1080), |m| {
        let sz = m.physical_size();
        (sz.x.max(1280), sz.y.max(720))
    });
    let standards: [[u32; 2]; 4] = [[1280, 720], [1920, 1080], [2560, 1440], [3840, 2160]];
    let mut list: Vec<[u32; 2]> = standards
        .into_iter()
        .filter(|&[w, h]| w <= max_w && h <= max_h)
        .collect();
    let native = [max_w, max_h];
    if !list.contains(&native) {
        list.push(native);
    }
    list.sort_by_key(|&[w, h]| (w as u64) * (h as u64));
    list
}

pub(super) fn format_fullscreen_resolution(
    res: [u32; 2],
    monitor: Option<&bevy::window::Monitor>,
    _loc: &Localization,
) -> String {
    let list = available_fullscreen_resolutions(monitor);
    let native = *list.last().unwrap_or(&[1920, 1080]);
    let active = if res[0] > 0 && res[1] > 0 && list.contains(&res) {
        res
    } else {
        native
    };
    format!("{}x{}", active[0], active[1])
}

pub(super) fn format_screen_mode(mode: ScreenMode, loc: &Localization) -> String {
    match mode {
        ScreenMode::Windowed => loc.t("screen_mode.windowed").to_string(),
        ScreenMode::ExclusiveFullscreen => loc.t("screen_mode.exclusive").to_string(),
        ScreenMode::BorderlessFullscreen => loc.t("screen_mode.borderless").to_string(),
    }
}

pub(super) fn format_target_fps(fps: TargetFpsLimit, loc: &Localization) -> String {
    match fps {
        TargetFpsLimit::Unlocked => loc.t("common.unlocked").to_string(),
        _ => fps.label().to_string(),
    }
}

pub(super) fn format_clouds(clouds: CloudQuality, loc: &Localization) -> String {
    match clouds {
        CloudQuality::Off => loc.t("clouds.off").to_string(),
        CloudQuality::Fast2D => loc.t("clouds.fast").to_string(),
        CloudQuality::Fancy3D => loc.t("clouds.fancy").to_string(),
    }
}

pub(super) fn format_leaves_style(style: LeavesStyle, loc: &Localization) -> String {
    match style {
        LeavesStyle::Blocky => loc.t("menu.settings.leaves_blocky").to_string(),
        LeavesStyle::Fancy => loc.t("menu.settings.leaves_fancy").to_string(),
        LeavesStyle::Hybrid => loc.t("menu.settings.leaves_hybrid").to_string(),
    }
}

pub(super) fn format_shadows(shadows: ShadowQuality, loc: &Localization) -> String {
    match shadows {
        ShadowQuality::Off => loc.t("shadows.off").to_string(),
        ShadowQuality::Low => loc.t("shadows.low").to_string(),
        ShadowQuality::Medium => loc.t("shadows.medium").to_string(),
        ShadowQuality::High => loc.t("shadows.high").to_string(),
        ShadowQuality::Ultra => loc.t("shadows.ultra").to_string(),
    }
}

pub(super) fn format_anti_aliasing(aa: AntiAliasingMode, loc: &Localization) -> String {
    match aa {
        AntiAliasingMode::Off => loc.t("antialiasing.off").to_string(),
        AntiAliasingMode::Fxaa => "FXAA".to_string(),
        AntiAliasingMode::Msaa2x => loc.t("antialiasing.msaa2x").to_string(),
        AntiAliasingMode::Msaa4x => loc.t("antialiasing.msaa4x").to_string(),
    }
}

pub(super) fn format_blur(blur: MenuBlurIntensity, loc: &Localization) -> String {
    match blur {
        MenuBlurIntensity::Off => loc.t("blur.off").to_string(),
        MenuBlurIntensity::Low => loc.t("blur.low").to_string(),
        MenuBlurIntensity::Medium => loc.t("blur.medium").to_string(),
        MenuBlurIntensity::High => loc.t("blur.high").to_string(),
        MenuBlurIntensity::Ultra => loc.t("blur.ultra").to_string(),
    }
}

pub(super) fn format_dimming(dimming: BackgroundDimming, loc: &Localization) -> String {
    match dimming {
        BackgroundDimming::Off => loc.t("dimming.off").to_string(),
        BackgroundDimming::Light => loc.t("dimming.light").to_string(),
        BackgroundDimming::Medium => loc.t("dimming.medium").to_string(),
        BackgroundDimming::Dark => loc.t("dimming.dark").to_string(),
        BackgroundDimming::Heavy => loc.t("dimming.heavy").to_string(),
    }
}

pub(super) fn format_grass_density(density: u32, loc: &Localization) -> String {
    match density {
        0..=16 => loc.t("grass.density_low").to_string(),
        17..=32 => loc.t("grass.density_medium").to_string(),
        33..=48 => loc.t("grass.density_high").to_string(),
        _ => loc.t("grass.density_ultra").to_string(),
    }
}

pub(super) fn format_menu_pause(mode: MenuPauseMode, loc: &Localization) -> String {
    match mode {
        MenuPauseMode::SystemOnly => loc.t("menu_pause.system_only").to_string(),
        MenuPauseMode::AllMenus => loc.t("menu_pause.all_menus").to_string(),
        MenuPauseMode::Never => loc.t("menu_pause.never").to_string(),
    }
}

pub(super) fn format_fps_hud(mode: crate::core::DebugHudMode, loc: &Localization) -> String {
    match mode {
        crate::core::DebugHudMode::Hidden => loc.t("fps_hud.off").to_string(),
        crate::core::DebugHudMode::FpsOnly => loc.t("fps_hud.fps_only").to_string(),
        crate::core::DebugHudMode::Minimal => loc.t("fps_hud.compact").to_string(),
        crate::core::DebugHudMode::Extended => loc.t("fps_hud.full").to_string(),
    }
}

pub(super) fn format_camera_smoothing(level: u32, loc: &Localization) -> String {
    match level {
        0 => loc.t("smoothing.off").to_string(),
        1 => loc.t("smoothing.low").to_string(),
        2 => loc.t("smoothing.medium").to_string(),
        _ => loc.t("smoothing.high").to_string(),
    }
}

pub(super) fn format_auto_save(minutes: u32, loc: &Localization) -> String {
    if minutes == 0 {
        loc.t("common.disabled").to_string()
    } else {
        format!("{minutes} min")
    }
}

pub struct SettingsMenuPlugin;

impl Plugin for SettingsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsTab>()
            .init_resource::<SettingsDetailOpen>()
            .add_systems(OnEnter(MenuState::Settings), spawn_settings_menu)
            .add_systems(OnExit(MenuState::Settings), despawn_settings_menu)
            .add_systems(
                Update,
                (
                    handle_settings_buttons,
                    handle_language_changed,
                    update_settings_labels,
                    update_extended_settings_labels,
                    update_audio_settings_labels,
                    update_audio_output_label,
                    update_language_label,
                    update_settings_tab_view,
                )
                    .run_if(in_state(MenuState::Settings)),
            );
    }
}

pub(super) fn despawn_settings_menu(
    mut commands: Commands,
    mut detail_open: ResMut<SettingsDetailOpen>,
    query: Query<Entity, With<SettingsMenuRoot>>,
) {
    detail_open.0 = false;
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
