use voxel_game_engine::core::{
    AntiAliasingMode, BloomMode, ChromaticAberrationMode, CloudQuality, DebugHudMode,
    DebugHudSettings, LocalConfig, ShadowQuality, TargetFpsLimit, VignetteMode,
    config::HybridPbrMode,
};

#[test]
fn test_default_config() {
    let config = LocalConfig::default();
    assert_eq!(config.backend, "auto");
    assert_eq!(config.render_distance, 12);
    assert_eq!(config.lod_render_distance, 52);
    assert_eq!(config.simulation_distance, 8);
    assert!(config.fog_enabled);
    assert!(config.transmission_enabled);
    assert_eq!(config.shadow_quality, ShadowQuality::Medium);
    assert_eq!(config.cloud_quality, CloudQuality::Fancy3D);
    assert_eq!(config.anti_aliasing, AntiAliasingMode::Fxaa);
    assert!(config.dynamic_fov_enabled);
    assert!(config.god_rays_enabled);
    assert_eq!(config.render_scale, 0.75);
    assert_eq!(config.target_fps, TargetFpsLimit::Unlocked);
    assert_eq!(config.mesh_upload_budget, 24);
    assert!(config.pixelated_shadows);
    assert!(config.hdr_bloom);
    assert_eq!(config.bloom_mode, BloomMode::Standard);
    assert!(!config.depth_blur);
    assert_eq!(config.vignette, VignetteMode::Off);
    assert_eq!(config.chromatic_aberration, ChromaticAberrationMode::Off);
    assert!(config.dynamic_lighting);
    assert_eq!(config.hybrid_pbr, HybridPbrMode::Rich);
}

#[test]
fn test_json_roundtrip() {
    let config = LocalConfig {
        render_distance: 6,
        shadow_quality: ShadowQuality::Off,
        cloud_quality: CloudQuality::Off,
        anti_aliasing: AntiAliasingMode::Off,
        god_rays_enabled: false,
        render_scale: 0.50,
        target_fps: TargetFpsLimit::Fps30,
        mesh_upload_budget: 3,
        hybrid_pbr: HybridPbrMode::Rich,
        ..Default::default()
    };
    let json = serde_json::to_string(&config).expect("Serialize failed");
    let parsed: LocalConfig = serde_json::from_str(&json).expect("Deserialize failed");
    assert_eq!(parsed.render_distance, 6);
    assert_eq!(parsed.shadow_quality, ShadowQuality::Off);
    assert_eq!(parsed.cloud_quality, CloudQuality::Off);
    assert_eq!(parsed.anti_aliasing, AntiAliasingMode::Off);
    assert!(parsed.dynamic_fov_enabled);
    assert!(!parsed.god_rays_enabled);
    assert_eq!(parsed.render_scale, 0.50);
    assert_eq!(parsed.target_fps, TargetFpsLimit::Fps30);
    assert_eq!(parsed.mesh_upload_budget, 3);
    assert_eq!(parsed.hybrid_pbr, HybridPbrMode::Rich);
    assert_eq!(HybridPbrMode::Off.next(), HybridPbrMode::Subtle);
    assert_eq!(HybridPbrMode::Subtle.next(), HybridPbrMode::Standard);
    assert_eq!(HybridPbrMode::Standard.next(), HybridPbrMode::Rich);
    assert_eq!(HybridPbrMode::Rich.next(), HybridPbrMode::Off);
    assert_eq!(HybridPbrMode::Off.prev(), HybridPbrMode::Rich);
    assert_eq!(BloomMode::Off.next(), BloomMode::Subtle);
    assert_eq!(BloomMode::Subtle.next(), BloomMode::Standard);
    assert_eq!(BloomMode::Standard.next(), BloomMode::Rich);
    assert_eq!(BloomMode::Rich.next(), BloomMode::Off);
    assert_eq!(BloomMode::Off.prev(), BloomMode::Rich);
    assert_eq!(VignetteMode::Off.next(), VignetteMode::Low);
    assert_eq!(VignetteMode::Low.next(), VignetteMode::Medium);
    assert_eq!(VignetteMode::Medium.next(), VignetteMode::High);
    assert_eq!(VignetteMode::High.next(), VignetteMode::Off);
    assert_eq!(VignetteMode::Off.prev(), VignetteMode::High);
    assert_eq!(ChromaticAberrationMode::Off.next(), ChromaticAberrationMode::Subtle);
    assert_eq!(ChromaticAberrationMode::Subtle.next(), ChromaticAberrationMode::High);
    assert_eq!(ChromaticAberrationMode::High.next(), ChromaticAberrationMode::Off);
    assert_eq!(ChromaticAberrationMode::Off.prev(), ChromaticAberrationMode::High);
}

#[test]
fn test_graphics_enums_navigation() {
    assert_eq!(AntiAliasingMode::Off.next(), AntiAliasingMode::Fxaa);
    assert_eq!(AntiAliasingMode::Fxaa.next(), AntiAliasingMode::Msaa2x);
    assert_eq!(AntiAliasingMode::Msaa2x.next(), AntiAliasingMode::Msaa4x);
    assert_eq!(AntiAliasingMode::Msaa4x.next(), AntiAliasingMode::Off);
    assert_eq!(AntiAliasingMode::Off.prev(), AntiAliasingMode::Msaa4x);

    assert_eq!(ShadowQuality::Off.next(), ShadowQuality::Low);
    assert_eq!(ShadowQuality::Low.next(), ShadowQuality::Medium);
    assert_eq!(ShadowQuality::Medium.next(), ShadowQuality::High);
    assert_eq!(ShadowQuality::High.next(), ShadowQuality::Ultra);
    assert_eq!(ShadowQuality::Ultra.next(), ShadowQuality::Off);
    assert_eq!(ShadowQuality::Off.prev(), ShadowQuality::Ultra);

    assert_eq!(CloudQuality::Off.next(), CloudQuality::Fast2D);
    assert_eq!(CloudQuality::Fast2D.next(), CloudQuality::Fancy3D);
    assert_eq!(CloudQuality::Fancy3D.next(), CloudQuality::Off);
    assert_eq!(CloudQuality::Off.prev(), CloudQuality::Fancy3D);

    assert_eq!(TargetFpsLimit::Fps30.next(), TargetFpsLimit::Fps60);
    assert_eq!(TargetFpsLimit::Fps60.next(), TargetFpsLimit::Fps120);
    assert_eq!(TargetFpsLimit::Fps120.next(), TargetFpsLimit::Fps144);
    assert_eq!(TargetFpsLimit::Fps144.next(), TargetFpsLimit::Unlocked);
    assert_eq!(TargetFpsLimit::Unlocked.next(), TargetFpsLimit::Fps30);
    assert_eq!(TargetFpsLimit::Fps30.prev(), TargetFpsLimit::Unlocked);

    assert_eq!(TargetFpsLimit::Fps30.to_fps(), Some(30));
    assert_eq!(TargetFpsLimit::Fps60.to_fps(), Some(60));
    assert_eq!(TargetFpsLimit::Fps120.to_fps(), Some(120));
    assert_eq!(TargetFpsLimit::Fps144.to_fps(), Some(144));
    assert_eq!(TargetFpsLimit::Unlocked.to_fps(), None);

    assert_eq!(TargetFpsLimit::from_fps(30), TargetFpsLimit::Fps30);
    assert_eq!(TargetFpsLimit::from_fps(60), TargetFpsLimit::Fps60);
    assert_eq!(TargetFpsLimit::from_fps(120), TargetFpsLimit::Fps120);
    assert_eq!(TargetFpsLimit::from_fps(144), TargetFpsLimit::Fps144);
    assert_eq!(TargetFpsLimit::from_fps(999), TargetFpsLimit::Unlocked);
}

#[test]
fn test_render_scale_steps() {
    use voxel_game_engine::core::config::{
        format_render_scale, next_render_scale, prev_render_scale,
    };

    assert_eq!(next_render_scale(0.50), 0.66);
    assert_eq!(next_render_scale(0.66), 0.75);
    assert_eq!(next_render_scale(0.75), 0.85);
    assert_eq!(next_render_scale(0.85), 1.00);
    assert_eq!(next_render_scale(1.00), 1.00);

    assert_eq!(prev_render_scale(1.00), 0.85);
    assert_eq!(prev_render_scale(0.85), 0.75);
    assert_eq!(prev_render_scale(0.75), 0.66);
    assert_eq!(prev_render_scale(0.66), 0.50);
    assert_eq!(prev_render_scale(0.50), 0.50);

    assert_eq!(format_render_scale(1.00), "100% (Native)");
    assert_eq!(format_render_scale(0.75), "75% (Quality)");
    assert_eq!(format_render_scale(0.50), "50% (Performance)");
}

#[test]
fn test_mesh_upload_budget_steps() {
    use voxel_game_engine::core::config::{next_mesh_upload_budget, prev_mesh_upload_budget};

    assert_eq!(next_mesh_upload_budget(3), 6);
    assert_eq!(next_mesh_upload_budget(6), 12);
    assert_eq!(next_mesh_upload_budget(12), 24);
    assert_eq!(next_mesh_upload_budget(24), 64);
    assert_eq!(next_mesh_upload_budget(64), 64);

    assert_eq!(prev_mesh_upload_budget(64), 24);
    assert_eq!(prev_mesh_upload_budget(24), 12);
    assert_eq!(prev_mesh_upload_budget(12), 6);
    assert_eq!(prev_mesh_upload_budget(6), 3);
    assert_eq!(prev_mesh_upload_budget(3), 3);
}

#[test]
fn test_aa_components_on_camera() {
    let mut app = bevy::app::App::new();
    let entity = app
        .world_mut()
        .spawn((
            bevy::camera::Camera3d::default(),
            bevy::render::view::Msaa::Sample4,
            bevy::anti_alias::fxaa::Fxaa::default(),
        ))
        .id();

    let msaa = app.world().get::<bevy::render::view::Msaa>(entity);
    assert_eq!(msaa, Some(&bevy::render::view::Msaa::Sample4));

    let fxaa = app.world().get::<bevy::anti_alias::fxaa::Fxaa>(entity);
    assert!(fxaa.is_some());
}

#[test]
fn test_render_scale_ui_camera_properties() {
    use bevy::camera::{Camera2d, ClearColorConfig};
    use voxel_game_engine::core::RenderScaleUiCamera;

    let mut app = bevy::app::App::new();
    let entity = app
        .world_mut()
        .spawn((
            Camera2d,
            bevy::prelude::Camera {
                order: 1,
                clear_color: ClearColorConfig::None,
                ..bevy::prelude::default()
            },
            RenderScaleUiCamera,
        ))
        .id();

    let camera = app.world().get::<bevy::prelude::Camera>(entity).unwrap();
    assert!(camera.is_active);
    assert_eq!(camera.order, 1);
    match camera.clear_color {
        ClearColorConfig::None => {}
        _ => panic!("UI Camera must have ClearColorConfig::None to preserve 3D render"),
    }
}

#[test]
fn test_debug_hud_settings_from_mode() {
    let fps_only = DebugHudSettings::from_mode(DebugHudMode::FpsOnly);
    assert_eq!(fps_only.mode, DebugHudMode::FpsOnly);
    assert_eq!(fps_only.prev_mode, DebugHudMode::FpsOnly);

    let hidden = DebugHudSettings::from_mode(DebugHudMode::Hidden);
    assert_eq!(hidden.mode, DebugHudMode::Hidden);
    assert_eq!(hidden.prev_mode, DebugHudMode::Minimal);
}
