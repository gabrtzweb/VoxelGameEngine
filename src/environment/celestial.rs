use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    image::ImageSampler,
    light::{CascadeShadowConfigBuilder, NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::player::PlayerCamera;

pub const CELESTIAL_DISTANCE: f32 = 800.0;
pub const SUN_SIZE: f32 = 416.0;
pub const MOON_SIZE: f32 = 320.0;

#[derive(Component)]
pub struct SunVisual;

#[derive(Component)]
pub struct MoonVisual;

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct MoonLight;

#[derive(Resource)]
pub struct MoonPhaseTextures(pub [Handle<Image>; 8]);

#[derive(Resource)]
pub struct CelestialMaterials {
    pub sun: Handle<StandardMaterial>,
    pub moon: Handle<StandardMaterial>,
}

pub fn build_sun_cascade_config(
    quality: crate::core::ShadowQuality,
) -> bevy::light::CascadeShadowConfig {
    match quality {
        crate::core::ShadowQuality::Off | crate::core::ShadowQuality::Low => {
            CascadeShadowConfigBuilder {
                num_cascades: 1,
                minimum_distance: 0.1,
                maximum_distance: 32.0,
                first_cascade_far_bound: 32.0,
                overlap_proportion: 0.0,
            }
            .build()
        }
        crate::core::ShadowQuality::Medium => CascadeShadowConfigBuilder {
            num_cascades: 3,
            minimum_distance: 0.1,
            maximum_distance: 96.0,
            first_cascade_far_bound: 16.0,
            overlap_proportion: 0.22,
        }
        .build(),
        crate::core::ShadowQuality::High => CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 0.1,
            maximum_distance: 144.0,
            first_cascade_far_bound: 14.0,
            overlap_proportion: 0.25,
        }
        .build(),
        crate::core::ShadowQuality::Ultra => CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 0.1,
            maximum_distance: 192.0,
            first_cascade_far_bound: 16.0,
            overlap_proportion: 0.25,
        }
        .build(),
    }
}

pub fn build_moon_cascade_config(
    quality: crate::core::ShadowQuality,
) -> bevy::light::CascadeShadowConfig {
    match quality {
        crate::core::ShadowQuality::Off | crate::core::ShadowQuality::Low => {
            CascadeShadowConfigBuilder {
                num_cascades: 1,
                minimum_distance: 0.1,
                maximum_distance: 24.0,
                first_cascade_far_bound: 24.0,
                overlap_proportion: 0.0,
            }
            .build()
        }
        crate::core::ShadowQuality::Medium => CascadeShadowConfigBuilder {
            num_cascades: 3,
            minimum_distance: 0.1,
            maximum_distance: 72.0,
            first_cascade_far_bound: 14.0,
            overlap_proportion: 0.22,
        }
        .build(),
        crate::core::ShadowQuality::High => CascadeShadowConfigBuilder {
            num_cascades: 3,
            minimum_distance: 0.1,
            maximum_distance: 112.0,
            first_cascade_far_bound: 12.0,
            overlap_proportion: 0.25,
        }
        .build(),
        crate::core::ShadowQuality::Ultra => CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 0.1,
            maximum_distance: 160.0,
            first_cascade_far_bound: 14.0,
            overlap_proportion: 0.25,
        }
        .build(),
    }
}

pub fn setup_celestial(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    local_config: Option<Res<crate::core::config::LocalConfig>>,
) {
    let shadow_quality = local_config
        .as_ref()
        .map(|c| c.shadow_quality)
        .unwrap_or(crate::core::ShadowQuality::Medium);
    let shadows_enabled = shadow_quality != crate::core::ShadowQuality::Off;
    let (sun_image, moon_images) = load_celestial_images();

    let sun_handle = images.add(sun_image);
    let moon_handles = moon_images.map(|img| images.add(img));

    commands.insert_resource(MoonPhaseTextures(moon_handles.clone()));

    let sun_mesh = meshes.add(Rectangle::new(SUN_SIZE, SUN_SIZE));
    let moon_mesh = meshes.add(Rectangle::new(MOON_SIZE, MOON_SIZE));

    let sun_material = materials.add(StandardMaterial {
        base_color: Color::LinearRgba(LinearRgba::new(2.6, 2.2, 1.45, 1.0)),
        base_color_texture: Some(sun_handle),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        double_sided: true,
        fog_enabled: false,
        ..default()
    });

    let moon_material = materials.add(StandardMaterial {
        base_color: Color::LinearRgba(LinearRgba::new(1.3, 1.35, 1.5, 1.0)),
        base_color_texture: Some(moon_handles[0].clone()),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        double_sided: true,
        fog_enabled: false,
        ..default()
    });

    commands.insert_resource(CelestialMaterials {
        sun: sun_material.clone(),
        moon: moon_material.clone(),
    });

    commands.spawn((
        SunVisual,
        Mesh3d(sun_mesh),
        MeshMaterial3d(sun_material),
        Transform::default(),
        Visibility::Visible,
        NotShadowCaster,
        NotShadowReceiver,
        NoFrustumCulling,
    ));

    commands.spawn((
        MoonVisual,
        Mesh3d(moon_mesh),
        MeshMaterial3d(moon_material),
        Transform::default(),
        Visibility::Visible,
        NotShadowCaster,
        NotShadowReceiver,
        NoFrustumCulling,
    ));

    commands.spawn((
        SunLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.85),
            illuminance: 6_500.0,
            shadow_maps_enabled: shadows_enabled,
            shadow_depth_bias: 0.025,
            shadow_normal_bias: 1.6,
            ..default()
        },
        build_sun_cascade_config(shadow_quality),
        Transform::default(),
    ));

    commands.spawn((
        MoonLight,
        DirectionalLight {
            color: Color::srgb(0.48, 0.56, 0.88),
            illuminance: 0.0,
            shadow_maps_enabled: shadows_enabled,
            shadow_depth_bias: 0.025,
            shadow_normal_bias: 1.6,
            ..default()
        },
        build_moon_cascade_config(shadow_quality),
        Visibility::Hidden,
        Transform::default(),
    ));
}

pub fn sync_celestial_shadow_quality(
    local_config: Option<Res<crate::core::config::LocalConfig>>,
    sun_query: Query<Entity, With<SunLight>>,
    moon_query: Query<Entity, With<MoonLight>>,
    mut commands: Commands,
) {
    let Some(local_config) = local_config else {
        return;
    };
    if !local_config.is_changed() {
        return;
    }

    let quality = local_config.shadow_quality;
    if let Ok(sun_entity) = sun_query.single() {
        commands
            .entity(sun_entity)
            .insert(build_sun_cascade_config(quality));
    }
    if let Ok(moon_entity) = moon_query.single() {
        commands
            .entity(moon_entity)
            .insert(build_moon_cascade_config(quality));
    }
}

pub fn calculate_sun_direction(time_of_day: f32) -> Vec3 {
    let angle = (time_of_day - 0.25) * core::f32::consts::TAU;
    let tilt = 0.22;
    Vec3::new(-angle.sin(), angle.cos(), -angle.cos() * tilt).normalize()
}

pub fn sync_celestial_transforms(
    camera: Single<&Transform, (With<Camera3d>, With<PlayerCamera>)>,
    sun_visual: Single<
        (&mut Transform, &mut Visibility),
        (With<SunVisual>, Without<MoonVisual>, Without<Camera3d>),
    >,
    moon_visual: Single<
        (&mut Transform, &mut Visibility),
        (With<MoonVisual>, Without<SunVisual>, Without<Camera3d>),
    >,
    sun_light: Single<
        (&mut DirectionalLight, &mut Transform, &mut Visibility),
        (
            With<SunLight>,
            Without<MoonLight>,
            Without<Camera3d>,
            Without<SunVisual>,
            Without<MoonVisual>,
        ),
    >,
    moon_light: Single<
        (&mut DirectionalLight, &mut Transform, &mut Visibility),
        (
            With<MoonLight>,
            Without<SunLight>,
            Without<Camera3d>,
            Without<SunVisual>,
            Without<MoonVisual>,
        ),
    >,
    celestial_materials: Res<CelestialMaterials>,
    moon_textures: Res<MoonPhaseTextures>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    time_of_day: f32,
    moon_texture_index: usize,
    moon_phase_illuminance_factor: f32,
    day_sun_illuminance: f32,
    night_moon_illuminance: f32,
    shadows_enabled: bool,
    underground_factor: f32,
    sun_visibility: f32,
    moon_visibility: f32,
    climate_temp: f32,
    underwater_celestial_fade: f32,
) {
    let camera_translation = camera.translation;
    let sun_dir = calculate_sun_direction(time_of_day);
    let moon_dir = -sun_dir;

    let (mut sun_trans, mut sun_vis) = sun_visual.into_inner();
    let (mut moon_trans, mut moon_vis) = moon_visual.into_inner();
    let (mut sun_l, mut sun_lt, mut sun_light_vis) = sun_light.into_inner();
    let (mut moon_l, mut moon_lt, mut moon_light_vis) = moon_light.into_inner();

    // Position sun billboard quad on the celestial sphere, facing the camera.
    // Hide billboard when underground or occluded by solid blocks to ensure no celestial discs bleed through ceilings.
    sun_trans.translation = camera_translation + sun_dir * CELESTIAL_DISTANCE;
    *sun_trans = sun_trans.looking_to(sun_dir, Vec3::Y);
    *sun_vis = if sun_dir.y > -0.20 && underground_factor < 0.50 && sun_visibility > 0.001 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    // Position moon billboard quad opposite to the sun, facing the camera.
    moon_trans.translation = camera_translation + moon_dir * CELESTIAL_DISTANCE;
    *moon_trans = moon_trans.looking_to(moon_dir, Vec3::Y);
    *moon_vis = if moon_dir.y > -0.20 && underground_factor < 0.50 && moon_visibility > 0.001 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    // Smoothly fade sun & moon additive glow as player dives deeper underwater (no sudden pop-out)
    let fade = underwater_celestial_fade.clamp(0.0, 1.0);
    let target_sun_color =
        Color::LinearRgba(LinearRgba::new(2.6 * fade, 2.2 * fade, 1.45 * fade, 1.0));
    if materials
        .get(&celestial_materials.sun)
        .is_some_and(|m| m.base_color != target_sun_color)
        && let Some(mut sun_mat) = materials.get_mut(&celestial_materials.sun)
    {
        sun_mat.base_color = target_sun_color;
    }
    let target_moon_color =
        Color::LinearRgba(LinearRgba::new(1.35 * fade, 1.45 * fade, 1.65 * fade, 1.0));
    if materials
        .get(&celestial_materials.moon)
        .is_some_and(|m| m.base_color != target_moon_color)
        && let Some(mut moon_mat) = materials.get_mut(&celestial_materials.moon)
    {
        moon_mat.base_color = target_moon_color;
    }

    // Update active moon phase texture if needed.
    let target_handle = &moon_textures.0[moon_texture_index % 8];
    if let Some(mat) = materials.get(&celestial_materials.moon)
        && mat.base_color_texture.as_ref() != Some(target_handle)
        && let Some(mut mat_mut) = materials.get_mut(&celestial_materials.moon)
    {
        mat_mut.base_color_texture = Some(target_handle.clone());
    }

    // Quantize shadow-casting light orientation to discrete steps (480 steps/day = 0.75 deg / ~3s per step)
    // so the cascaded shadow-map texel grid stays rock-solid instead of shimmering/flickering every frame.
    // The visual sun/moon discs, sky dome, and light color still use the smooth continuous `sun_dir`.
    const SHADOW_TIME_STEPS_PER_DAY: f32 = 480.0;
    let quantized_time =
        (time_of_day * SHADOW_TIME_STEPS_PER_DAY).round() / SHADOW_TIME_STEPS_PER_DAY;
    let shadow_sun_dir = calculate_sun_direction(quantized_time);
    let shadow_moon_dir = -shadow_sun_dir;

    // Directional sunlight shining from sun towards the world (-sun_dir).
    // Smooth midday overhead radiance boost (sun_elev > 0.35) leaves dawn & dusk 100% untouched.
    let sun_elev = sun_dir.y.max(0.0);
    let midday_t = ((sun_elev - 0.35) / 0.57).clamp(0.0, 1.0);
    let midday_smooth = midday_t * midday_t * (3.0 - 2.0 * midday_t);
    let sun_illum = sun_elev.powf(0.6) * day_sun_illuminance * (1.0 + midday_smooth * 0.48);
    sun_l.illuminance = sun_illum;
    sun_l.shadow_maps_enabled = shadows_enabled && sun_elev > 0.04;
    let target_sun_tf = Transform::default().looking_to(-shadow_sun_dir, Vec3::Y);
    if sun_lt.rotation.dot(target_sun_tf.rotation).abs() < 0.999999 {
        *sun_lt = target_sun_tf;
    }
    *sun_light_vis = if sun_illum <= 0.01 {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };

    // Dynamic sun color: rich golden-amber at dawn/dusk, warm golden-cream sunlight at noon,
    // modulated smoothly by climate zone (Cold -> crisp icy white, Warm -> gentle extra golden warmth)
    let sun_warmth = (sun_elev / 0.42).clamp(0.0, 1.0);
    let dawn_color = Vec3::new(1.0, 0.56, 0.24);
    let base_midday = Vec3::new(1.0, 0.91, 0.74);
    let midday_color = if climate_temp < 0.0 {
        base_midday.lerp(
            Vec3::new(0.92, 0.96, 1.0),
            (-climate_temp).clamp(0.0, 1.0) * 0.82,
        )
    } else {
        base_midday.lerp(
            Vec3::new(1.0, 0.87, 0.65),
            climate_temp.clamp(0.0, 1.0) * 0.55,
        )
    };
    let current_sun_color = dawn_color.lerp(midday_color, sun_warmth.powf(0.68));
    sun_l.color = Color::srgb(
        current_sun_color.x,
        current_sun_color.y,
        current_sun_color.z,
    );

    // Directional moonlight shining from moon towards the world (-moon_dir).
    let moon_elev = moon_dir.y.max(0.0);
    let moon_illum = moon_elev.powf(0.6) * (moon_phase_illuminance_factor * night_moon_illuminance);
    moon_l.illuminance = moon_illum;
    moon_l.shadow_maps_enabled =
        shadows_enabled && moon_elev > 0.04 && moon_phase_illuminance_factor > 0.20;
    let target_moon_tf = Transform::default().looking_to(-shadow_moon_dir, Vec3::Y);
    if moon_lt.rotation.dot(target_moon_tf.rotation).abs() < 0.999999 {
        *moon_lt = target_moon_tf;
    }
    *moon_light_vis = if moon_illum <= 0.01 {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
}

fn load_celestial_images() -> (Image, [Image; 8]) {
    let sun_image = load_sun_image();
    let moon_images = load_moon_phase_images();
    (sun_image, moon_images)
}

fn load_sun_image() -> Image {
    let path = "assets/textures/environments/celestial/sun.png";
    if let Ok(opened) = image::open(path) {
        let rgba = opened.into_rgba8();
        let (width, height) = (rgba.width(), rgba.height());
        let mut data = Vec::with_capacity((width * height * 4) as usize);

        for pixel in rgba.pixels() {
            let [r, g, b, _] = pixel.0;
            let max_b = r.max(g).max(b);
            if max_b <= 2 {
                data.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                // Boost coronal midtones and rays so the glowing ring is vividly visible against bright daylight sky:
                let norm = max_b as f32 / 255.0;
                let boost = (norm.powf(0.36) / norm).clamp(1.0, 4.5);
                let br = ((r as f32 * boost * 1.35).min(255.0)) as u8;
                let bg = ((g as f32 * boost * 1.25).min(255.0)) as u8;
                let bb = ((b as f32 * boost * 1.10).min(255.0)) as u8;
                data.extend_from_slice(&[br, bg, bb, 255]);
            }
        }

        let mut img = Image::new(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        img.sampler = ImageSampler::nearest();
        return img;
    }

    warn!(
        "Failed to load sun texture at {}, using solid fallback",
        path
    );
    solid_color_image(32, 32, [255, 230, 120, 255])
}

pub const MOON_PHASE_PATHS: [&str; 8] = [
    "assets/textures/environments/celestial/moon/full_moon.png",
    "assets/textures/environments/celestial/moon/waning_gibbous.png",
    "assets/textures/environments/celestial/moon/third_quarter.png",
    "assets/textures/environments/celestial/moon/waning_crescent.png",
    "assets/textures/environments/celestial/moon/new_moon.png",
    "assets/textures/environments/celestial/moon/waxing_crescent.png",
    "assets/textures/environments/celestial/moon/first_quarter.png",
    "assets/textures/environments/celestial/moon/waxing_gibbous.png",
];

fn load_moon_phase_images() -> [Image; 8] {
    core::array::from_fn(|i| load_single_moon_phase(MOON_PHASE_PATHS[i]))
}

fn load_single_moon_phase(path: &str) -> Image {
    if let Ok(opened) = image::open(path) {
        let rgba = opened.into_rgba8();
        let (width, height) = (rgba.width(), rgba.height());
        let mut data = Vec::with_capacity((width * height * 4) as usize);

        for pixel in rgba.pixels() {
            let [r, g, b, a] = pixel.0;
            let max_b = r.max(g).max(b);

            if a == 0 || max_b == 0 {
                data.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let boost = if max_b < 60 {
                    (max_b as f32 / 60.0).powf(0.6) / (max_b as f32 / 60.0)
                } else {
                    1.0
                };
                let br = ((r as f32 * boost * 1.25).min(255.0)) as u8;
                let bg = ((g as f32 * boost * 1.25).min(255.0)) as u8;
                let bb = ((b as f32 * boost * 1.25).min(255.0)) as u8;
                data.extend_from_slice(&[br, bg, bb, 255]);
            }
        }

        let mut img = Image::new(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        img.sampler = ImageSampler::nearest();
        return img;
    }

    warn!(
        "Failed to load moon phase texture at {}, using fallback",
        path
    );
    solid_color_image(32, 32, [220, 230, 255, 255])
}

fn solid_color_image(width: u32, height: u32, color: [u8; 4]) -> Image {
    let count = (width * height) as usize;
    let mut data = Vec::with_capacity(count * 4);
    for _ in 0..count {
        data.extend_from_slice(&color);
    }

    let mut img = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    img
}
