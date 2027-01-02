use std::borrow::Cow;

use bevy::{
    core_pipeline::{
        FullscreenShader,
        schedule::{Core3d, Core3dSystems},
        tonemapping::tonemapping,
    },
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
            UniformComponentPlugin,
        },
        render_resource::{
            binding_types::{sampler, texture_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::TextureCache,
        view::{ExtractedView, ViewTarget},
    },
};

use crate::{
    environment::{
        celestial::{CELESTIAL_DISTANCE, calculate_sun_direction},
        time::EnvironmentState,
    },
    player::{InspectorInteraction, PlayerCamera},
    world::{ChunkHomogeneity, VOXEL_SIZE, VoxelWorld},
};

pub const POST_PROCESS_SHADER_PATH: &str = "shaders/post_process.wesl";

/// Uniform settings for screen-space crepuscular rays (god rays), lens flare, and underwater volumetric shafts.
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Reflect, Debug)]
#[extract_app(RenderApp)]
pub struct PostProcessSettings {
    pub light_ndc_position: Vec2,
    pub light_screen_uv: Vec2,
    pub ray_tint: Vec3,
    pub aspect_ratio: f32,
    pub exposure: f32,
    pub decay: f32,
    pub density: f32,
    pub weight: f32,
    pub light_visible: f32,
    pub threshold: f32,
    pub max_radius: f32,
    pub wet_lens_strength: f32,
    /// x = underwater_factor [0..1], y = elapsed_time, z = sun_elevation [0..1], w = depth_attenuation [0..1]
    pub underwater_params: Vec4,
    /// x = damage_flash, y = ripple_strength, z = frost_strength, w = heat_strength
    pub screen_fx_params: Vec4,
    /// rgb = liquid/status edge tint, a = fluid_coat_strength
    pub screen_fx_tint: Vec4,
    /// x = half-underwater active [0..1], y = screen-space waterline UV Y, z = slope, w = elapsed_time
    pub waterline_params: Vec4,
    /// rgb = fluid submersion tint for half-submerged view, a = tint absorption strength
    pub waterline_tint: Vec4,
}

impl Default for PostProcessSettings {
    fn default() -> Self {
        Self {
            light_ndc_position: Vec2::ZERO,
            light_screen_uv: Vec2::new(0.5, 0.5),
            ray_tint: Vec3::new(1.04, 0.92, 0.76),
            aspect_ratio: 16.0 / 9.0,
            exposure: 0.45,
            decay: 0.985,
            density: 0.95,
            weight: 0.04,
            light_visible: 1.0,
            threshold: 1.95,
            max_radius: 0.22,
            wet_lens_strength: 0.0,
            underwater_params: Vec4::ZERO,
            screen_fx_params: Vec4::ZERO,
            screen_fx_tint: Vec4::ZERO,
            waterline_params: Vec4::ZERO,
            waterline_tint: Vec4::new(0.24, 0.62, 0.56, 0.72),
        }
    }
}

pub struct PostProcessPlugin;

impl Plugin for PostProcessPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<PostProcessSettings>::default(),
            UniformComponentPlugin::<PostProcessSettings>::default(),
        ))
        .add_systems(
            Update,
            update_post_process_light_position
                .after(crate::player::PlayerSet::Movement)
                .after(crate::environment::screen_visuals::ScreenVisualsSet),
        );

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
            .add_systems(RenderStartup, init_god_rays_pipeline)
            .add_systems(
                Core3d,
                post_process_system
                    .in_set(Core3dSystems::PostProcess)
                    .before(bevy::post_process::bloom::bloom)
                    .before(tonemapping),
            );
    }
}

/// Pipeline resource storing layouts, samplers, and pipeline IDs for the two-pass downsampling architecture.
#[derive(Resource)]
pub struct GodRaysPipelines {
    scatter_layout: BindGroupLayoutDescriptor,
    composite_layout: BindGroupLayoutDescriptor,
    linear_sampler: Sampler,
    scatter_pipeline_id: CachedRenderPipelineId,
    composite_hdr_pipeline_id: CachedRenderPipelineId,
    composite_srgb_pipeline_id: CachedRenderPipelineId,
    composite_bgra_pipeline_id: CachedRenderPipelineId,
}

fn init_god_rays_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
    pipeline_cache: Res<PipelineCache>,
) {
    // 1. Pass 1 Bind Group Layout: Scatter into downscaled buffer
    let scatter_layout = BindGroupLayoutDescriptor::new(
        "god_rays_scatter_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<PostProcessSettings>(true),
            ),
        ),
    );

    // 2. Pass 2 Bind Group Layout: High-res composite over native screen texture
    let composite_layout = BindGroupLayoutDescriptor::new(
        "god_rays_composite_bind_group_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<PostProcessSettings>(true),
            ),
        ),
    );

    let linear_sampler = render_device.create_sampler(&SamplerDescriptor {
        label: Some("god_rays_linear_sampler"),
        min_filter: FilterMode::Linear,
        mag_filter: FilterMode::Linear,
        address_mode_u: AddressMode::ClampToEdge,
        address_mode_v: AddressMode::ClampToEdge,
        ..default()
    });

    let shader = asset_server.load(POST_PROCESS_SHADER_PATH);

    // Pass 1 pipeline: renders scattering into half-resolution Rgba16Float intermediate texture
    let scatter_pipeline_id = pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("god_rays_scatter_pipeline".into()),
        layout: vec![scatter_layout.clone()],
        vertex: fullscreen_shader.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: shader.clone(),
            entry_point: Some(Cow::Borrowed("fragment_scatter")),
            targets: vec![Some(ColorTargetState {
                format: TextureFormat::Rgba16Float,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    });

    // Pass 2 pipelines: composite over native destination (specialized for target texture formats)
    let create_composite_pipeline = |format: TextureFormat, label: &'static str| {
        pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some(label.into()),
            layout: vec![composite_layout.clone()],
            vertex: fullscreen_shader.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: shader.clone(),
                entry_point: Some(Cow::Borrowed("fragment_composite")),
                targets: vec![Some(ColorTargetState {
                    format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            ..default()
        })
    };

    let composite_hdr_pipeline_id =
        create_composite_pipeline(TextureFormat::Rgba16Float, "god_rays_composite_hdr");
    let composite_srgb_pipeline_id =
        create_composite_pipeline(TextureFormat::Rgba8UnormSrgb, "god_rays_composite_srgb");
    let composite_bgra_pipeline_id =
        create_composite_pipeline(TextureFormat::Bgra8UnormSrgb, "god_rays_composite_bgra");

    commands.insert_resource(GodRaysPipelines {
        scatter_layout,
        composite_layout,
        linear_sampler,
        scatter_pipeline_id,
        composite_hdr_pipeline_id,
        composite_srgb_pipeline_id,
        composite_bgra_pipeline_id,
    });
}

fn post_process_system(
    view: ViewQuery<(
        &ViewTarget,
        &ExtractedView,
        &PostProcessSettings,
        &DynamicUniformIndex<PostProcessSettings>,
    )>,
    pipelines: Option<Res<GodRaysPipelines>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<PostProcessSettings>>,
    mut texture_cache: ResMut<TextureCache>,
    render_device: Res<RenderDevice>,
    mut ctx: RenderContext,
) {
    let Some(pipelines) = pipelines else {
        return;
    };

    let (view_target, extracted_view, settings, settings_index) = view.into_inner();

    // Early exit only if no underwater, screen FX, wet lens, or celestial rays are active
    let has_screen_fx = settings.wet_lens_strength > 0.001
        || settings.screen_fx_params.x > 0.001
        || settings.screen_fx_params.y > 0.001
        || settings.screen_fx_params.z > 0.001
        || settings.screen_fx_params.w > 0.001
        || settings.screen_fx_tint.w > 0.001;
    if settings.underwater_params.x <= 0.001
        && settings.waterline_params.x <= 0.01
        && !has_screen_fx
        && (settings.light_visible <= 0.0 || settings.exposure <= 0.0001)
    {
        return;
    }

    let Some(scatter_pipeline) = pipeline_cache.get_render_pipeline(pipelines.scatter_pipeline_id)
    else {
        return;
    };

    let composite_pipeline_id = match extracted_view.target_format {
        TextureFormat::Rgba16Float => pipelines.composite_hdr_pipeline_id,
        TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm => {
            pipelines.composite_srgb_pipeline_id
        }
        TextureFormat::Bgra8UnormSrgb | TextureFormat::Bgra8Unorm => {
            pipelines.composite_bgra_pipeline_id
        }
        _ => pipelines.composite_hdr_pipeline_id,
    };

    let Some(composite_pipeline) = pipeline_cache.get_render_pipeline(composite_pipeline_id) else {
        return;
    };

    let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
        return;
    };

    // 1. Allocate / fetch half-resolution intermediate texture from TextureCache
    let main_size = view_target.main_texture().size();
    let downscaled_width = (main_size.width / 2).max(1);
    let downscaled_height = (main_size.height / 2).max(1);

    let downscaled_texture = texture_cache.get(
        &render_device,
        TextureDescriptor {
            label: Some("god_rays_downscaled_texture"),
            size: Extent3d {
                width: downscaled_width,
                height: downscaled_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
    );

    // Flip view target to advance ping-pong state and obtain source/destination
    let post_process = view_target.post_process_write();

    // 2. Pass 1: Volumetric light scattering into downscaled buffer (half-resolution)
    let scatter_bind_group = ctx.render_device().create_bind_group(
        "god_rays_scatter_bind_group",
        &pipeline_cache.get_bind_group_layout(&pipelines.scatter_layout),
        &BindGroupEntries::sequential((
            post_process.source,
            &pipelines.linear_sampler,
            settings_binding.clone(),
        )),
    );

    {
        let mut scatter_pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("god_rays_scatter_pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &downscaled_texture.default_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations::default(),
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

        scatter_pass.set_pipeline(scatter_pipeline);
        scatter_pass.set_bind_group(0, &scatter_bind_group, &[settings_index.index()]);
        scatter_pass.draw(0..3, 0..1);
    }

    // 3. Pass 2: High-resolution native additive composite with bilinear upsampling
    let composite_bind_group = ctx.render_device().create_bind_group(
        "god_rays_composite_bind_group",
        &pipeline_cache.get_bind_group_layout(&pipelines.composite_layout),
        &BindGroupEntries::sequential((
            post_process.source,
            &pipelines.linear_sampler,
            &downscaled_texture.default_view,
            &pipelines.linear_sampler,
            settings_binding,
        )),
    );

    {
        let mut composite_pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("god_rays_composite_pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: post_process.destination,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations::default(),
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

        composite_pass.set_pipeline(composite_pipeline);
        composite_pass.set_bind_group(0, &composite_bind_group, &[settings_index.index()]);
        composite_pass.draw(0..3, 0..1);
    }
}

#[derive(Debug, Clone)]
pub struct CelestialVisibilityCache {
    pub last_pos: Vec3,
    pub last_dir: Vec3,
    pub frame_counter: u32,
    pub cached_visibility: f32,
    pub smoothed_visibility: f32,
}

impl Default for CelestialVisibilityCache {
    fn default() -> Self {
        Self {
            last_pos: Vec3::splat(f32::NAN),
            last_dir: Vec3::splat(f32::NAN),
            frame_counter: 0,
            cached_visibility: 1.0,
            smoothed_visibility: 1.0,
        }
    }
}

/// Computes the celestial light (Sun or Moon) 2D screen/NDC projection every frame, with aspect ratio, weather coupling, and radial edge fade.
pub fn update_post_process_light_position(
    time: Option<Res<Time>>,
    state: Res<EnvironmentState>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    inspector: Option<Res<InspectorInteraction>>,
    local_config: Option<Res<crate::core::config::LocalConfig>>,
    weather: Option<Res<crate::environment::weather::WeatherManager>>,
    env_status: Option<Res<crate::player::PlayerEnvironmentStatus>>,
    screen_fx: Option<Res<crate::environment::screen_visuals::ScreenVisualsState>>,
    world: Option<Res<VoxelWorld>>,
    camera_query: Query<
        (&Camera, &GlobalTransform, &Projection),
        (With<Camera3d>, With<PlayerCamera>),
    >,
    mut settings_query: Query<&mut PostProcessSettings, (With<Camera3d>, With<PlayerCamera>)>,
    mut vis_cache: Local<CelestialVisibilityCache>,
) {
    let Ok((camera, camera_global_transform, projection)) = camera_query.single() else {
        return;
    };
    let Ok(mut settings) = settings_query.single_mut() else {
        return;
    };

    let god_rays_enabled = local_config
        .as_ref()
        .map(|c| c.god_rays_enabled)
        .unwrap_or(true);

    let underground_factor = env_status.as_ref().map_or(0.0, |s| s.underground_factor);
    let is_underwater = env_status
        .as_ref()
        .is_some_and(|s| s.is_camera_fully_underwater);
    let elapsed_time = time.as_ref().map_or(0.0, |t| t.elapsed_secs());

    // Update underwater post-process parameters (volumetric light shafts, refraction wobble, Snell's window)
    let camera_translation = camera_global_transform.translation();
    let sun_dir = calculate_sun_direction(state.time_of_day);
    let sun_elevation = (sun_dir.y / 0.35).clamp(0.0, 1.0);
    if is_underwater {
        // Measure vertical water column above camera for physical depth attenuation
        let mut water_depth_blocks = 0u32;
        if let Some(ref w) = world {
            let base = IVec3::new(
                camera_translation.x.floor() as i32,
                camera_translation.y.floor() as i32,
                camera_translation.z.floor() as i32,
            );
            for dy in 1..=28 {
                if w.get_voxel(base + IVec3::Y * dy)
                    .is_some_and(|v| v.is_water())
                {
                    water_depth_blocks += 1;
                } else {
                    break;
                }
            }
        }
        let depth_attenuation = (1.0 - (water_depth_blocks as f32 / 22.0)).clamp(0.0, 1.0);
        let depth_atten_sq = depth_attenuation * depth_attenuation;
        settings.underwater_params = Vec4::new(1.0, elapsed_time, sun_elevation, depth_atten_sq);
    } else {
        settings.underwater_params = Vec4::new(0.0, elapsed_time, 0.0, 0.0);
    }

    // 1. Calculate dynamic aspect ratio from camera viewport BEFORE any early returns
    // so ripples, wet-lens droplets, waterline, and vignettes stay aligned in all views.
    let aspect_ratio = camera
        .logical_viewport_size()
        .map(|s| if s.y > 0.0 { s.x / s.y } else { 16.0 / 9.0 })
        .unwrap_or(16.0 / 9.0);
    settings.aspect_ratio = aspect_ratio;

    // Half-submerged lens view: exact near-plane intersection split for ALL liquids so sky stays sunlit above the waterline
    let mut waterline = Vec4::new(0.0, 0.5, 0.0, elapsed_time);
    let mut waterline_tint = Vec4::new(0.24, 0.62, 0.56, 0.72);
    if let Some(ref w) = world {
        let probe_x = camera_translation.x.floor() as i32;
        let probe_z = camera_translation.z.floor() as i32;
        let probe_y = camera_translation.y.floor() as i32;
        let (near, tan_half_fov) = match projection {
            Projection::Perspective(p) => (p.near.max(0.01), (p.fov * 0.5).tan()),
            _ => (0.05, 1.0),
        };
        for dy in -1..=1 {
            let p = IVec3::new(probe_x, probe_y + dy, probe_z);
            let Some(v) = w.get_voxel(p) else {
                continue;
            };
            let is_top_fluid = v.is_fluid()
                && !w
                    .get_voxel(p + IVec3::Y)
                    .is_some_and(crate::world::Voxel::is_fluid);
            if is_top_fluid {
                let offset = if v.is_water() {
                    crate::world::water_surface_height_offset(w, p)
                } else {
                    0.125
                };
                let surface_y = (p.y as f32 + 1.0) - offset;
                if (camera_translation.y - surface_y).abs() <= near * tan_half_fov + 0.08 {
                    let center_y =
                        (camera_translation + camera_global_transform.forward() * near).y;
                    let slope_y = camera_global_transform.up().y * (2.0 * near * tan_half_fov);
                    let slope_x = camera_global_transform.right().y
                        * (2.0 * near * tan_half_fov * aspect_ratio);
                    if slope_y.abs() > 0.001 {
                        let water_v = 0.5 - (surface_y - center_y) / slope_y;
                        if water_v > -0.12 && water_v < 1.12 {
                            waterline = Vec4::new(
                                1.0,
                                water_v,
                                (slope_x / slope_y).clamp(-1.0, 1.0),
                                elapsed_time,
                            );
                            waterline_tint = match v {
                                crate::world::Voxel::LiquidLava
                                | crate::world::Voxel::LiquidCoreMagma
                                | crate::world::Voxel::LiquidMolten => {
                                    Vec4::new(1.15, 0.34, 0.05, 0.88)
                                }
                                crate::world::Voxel::LiquidAcid => {
                                    Vec4::new(0.24, 0.88, 0.14, 0.80)
                                }
                                crate::world::Voxel::LiquidTar => {
                                    Vec4::new(0.09, 0.03, 0.16, 0.90)
                                }
                                crate::world::Voxel::LiquidBlood => {
                                    Vec4::new(0.58, 0.04, 0.05, 0.84)
                                }
                                crate::world::Voxel::LiquidMilk => {
                                    Vec4::new(0.94, 0.92, 0.86, 0.86)
                                }
                                crate::world::Voxel::LiquidSludge => {
                                    Vec4::new(0.28, 0.19, 0.11, 0.84)
                                }
                                crate::world::Voxel::LiquidOoze => {
                                    Vec4::new(0.30, 0.38, 0.08, 0.82)
                                }
                                _ => Vec4::new(0.24, 0.62, 0.56, 0.72),
                            };
                        }
                    }
                    break;
                }
            }
        }
    }
    settings.waterline_params = waterline;
    settings.waterline_tint = waterline_tint;

    // If game is in a menu, the inspector is open, god rays are disabled, or player is underground, disable celestial rays
    let in_menu = menu_state.is_some_and(|s| *s.get() != crate::menu::MenuState::None);
    let inspector_active = inspector.is_some_and(|i| i.active);
    let screen_fx_mult = local_config
        .as_ref()
        .map_or(1.0, |c| c.screen_effects.multiplier());
    if in_menu || inspector_active || screen_fx_mult <= 0.0 {
        settings.wet_lens_strength = 0.0;
        settings.screen_fx_params = Vec4::ZERO;
        settings.screen_fx_tint = Vec4::ZERO;
    } else if let Some(ref fx) = screen_fx {
        let damage_combined = (fx.damage_flash + fx.low_health_pulse * 0.65).clamp(0.0, 1.0);
        settings.wet_lens_strength = (fx.wet_lens_strength * screen_fx_mult).clamp(0.0, 1.0);
        settings.screen_fx_params = Vec4::new(
            damage_combined * screen_fx_mult,
            fx.ripple_strength * screen_fx_mult,
            fx.frost_strength * screen_fx_mult,
            fx.heat_strength * screen_fx_mult,
        );
        settings.screen_fx_tint = Vec4::new(
            fx.fluid_coat_tint[0],
            fx.fluid_coat_tint[1],
            fx.fluid_coat_tint[2],
            (fx.fluid_coat_strength * screen_fx_mult).clamp(0.0, 0.85),
        );
    } else {
        settings.wet_lens_strength = 0.0;
        settings.screen_fx_params = Vec4::ZERO;
        settings.screen_fx_tint = Vec4::ZERO;
    }

    if in_menu || inspector_active || !god_rays_enabled || underground_factor >= 0.40 {
        settings.light_visible = 0.0;
        settings.exposure = 0.0;
        if in_menu || inspector_active {
            settings.underwater_params.x = 0.0;
        }
        return;
    }

    // 2. Weather coupling (Milestone 15.7.2): modulate exposure and tint by atmospheric conditions
    let (weather_exposure_mult, weather_tint_mod) = if let Some(w) = weather {
        let rain = w.rain_intensity;
        let thunder = w.thunder_intensity;
        let snow = w.snow_intensity;
        let dust = w.dust_intensity;

        // Attenuate crepuscular shafts during precipitation; clear skies produce vivid shafts
        let storm_attenuation = (1.0 - rain * 0.65 - thunder * 0.85 - snow * 0.50).clamp(0.05, 1.0);
        let dust_attenuation = (1.0 - dust * 0.35).clamp(0.25, 1.0);
        let exposure_mult = storm_attenuation * dust_attenuation;

        let tint_mod = if dust > 0.1 {
            Vec3::new(1.15, 0.95, 0.70) // Warm desert dust haze
        } else if snow > 0.1 {
            Vec3::new(0.92, 0.96, 1.05) // Cool winter silver
        } else if rain > 0.1 || thunder > 0.1 {
            Vec3::new(0.85, 0.88, 0.95) // Overcast gloom
        } else {
            Vec3::ONE
        };

        (exposure_mult, tint_mod)
    } else {
        (1.0, Vec3::ONE)
    };

    let moon_dir = -sun_dir;

    // 3. Dual celestial body targeting: Sun during day/twilight (enhanced golden-hour shafts), Moon at night
    let (target_dir, base_exposure, target_tint, target_threshold, target_max_radius) =
        if sun_dir.y > -0.05 {
            let day_factor = (sun_dir.y / 0.12).clamp(0.0, 1.0);
            let sun_warmth = (sun_dir.y / 0.38).clamp(0.0, 1.0);
            let dawn_tint = Vec3::new(1.24, 0.86, 0.56); // Warm golden-hour amber without crushing blue
            let noon_tint = Vec3::new(1.05, 0.96, 0.88); // Crisp warm daylight at noon
            let base_tint = dawn_tint.lerp(noon_tint, sun_warmth);
            let dyn_exposure = 0.62 + (0.42 - 0.62) * sun_warmth;
            let dyn_threshold = 1.35 + (1.65 - 1.35) * sun_warmth;
            let dyn_radius = 0.30 + (0.24 - 0.30) * sun_warmth;

            if is_underwater {
                // Underwater god rays are rendered as 3D world-anchored volumetric quads
                (sun_dir, 0.0, Vec3::new(0.28, 0.84, 1.05), 1.95, 0.22)
            } else {
                (
                    sun_dir,
                    dyn_exposure * day_factor * weather_exposure_mult,
                    base_tint * weather_tint_mod,
                    dyn_threshold,
                    dyn_radius,
                )
            }
        } else if moon_dir.y > 0.0 {
            // Sun has set and Moon is active (HDR value ~1.35; threshold 0.85; radius 0.20 isolates moon disc)
            let moon_elevation_factor = (moon_dir.y / 0.15).clamp(0.0, 1.0);
            let phase_factor = state.moon_phase().illuminance_factor();
            let moon_exposure = 0.12 * moon_elevation_factor * phase_factor * weather_exposure_mult;
            (
                moon_dir,
                moon_exposure,
                Vec3::new(0.48, 0.60, 0.92) * weather_tint_mod,
                0.85,
                0.20,
            )
        } else {
            settings.light_visible = 0.0;
            settings.exposure = 0.0;
            return;
        };

    settings.ray_tint = target_tint;
    settings.threshold = target_threshold;
    settings.max_radius = target_max_radius;

    // 4. Frustum and projection check
    let forward = camera_global_transform.forward();
    let to_light = target_dir.normalize();
    let dot_forward = forward.dot(to_light);

    if dot_forward > 0.0 {
        let light_world_pos = camera_translation + target_dir * CELESTIAL_DISTANCE;
        if let Some(ndc) = camera.world_to_ndc(camera_global_transform, light_world_pos) {
            let ndc_2d = Vec2::new(ndc.x, ndc.y);
            settings.light_ndc_position = ndc_2d;

            // Convert NDC [-1, 1] to Screen UV [0, 1]:
            // Bevy NDC has -1 at bottom and +1 at top; UV has 0 at top and 1 at bottom.
            settings.light_screen_uv = Vec2::new(ndc.x * 0.5 + 0.5, -ndc.y * 0.5 + 0.5);

            // 5. Smooth radial fade across wider margin [0.90..1.45]
            let ndc_dist = ndc_2d.length();
            let radial_fade = (1.0 - ((ndc_dist - 0.90) / 0.55)).clamp(0.0, 1.0);
            let smooth_radial_fade = radial_fade * radial_fade * (3.0 - 2.0 * radial_fade);

            let dt = time.as_ref().map(|t| t.delta_secs()).unwrap_or(0.016);

            // Physical line-of-sight test through VoxelWorld:
            // Checks if any solid opaque blocks (such as cave ceilings, roofs, or closed boxes)
            // occlude the celestial body from the camera position.
            // Amortized over 4 frames or when camera moves >0.25m or celestial direction shifts.
            vis_cache.frame_counter = vis_cache.frame_counter.wrapping_add(1);
            let pos_moved = vis_cache.last_pos.is_nan()
                || camera_translation.distance_squared(vis_cache.last_pos) > 0.0625; // > 0.25m
            let dir_changed =
                vis_cache.last_dir.is_nan() || target_dir.dot(vis_cache.last_dir) < 0.9998;
            let should_recalculate =
                vis_cache.frame_counter.is_multiple_of(4) || pos_moved || dir_changed;

            if should_recalculate {
                vis_cache.last_pos = camera_translation;
                vis_cache.last_dir = target_dir;
                vis_cache.cached_visibility = if let Some(ref w) = world {
                    calculate_celestial_visibility(w, camera_translation, target_dir, 96.0)
                } else {
                    1.0
                };
            }

            let lerp_factor = (15.0 * dt).min(1.0);
            vis_cache.smoothed_visibility +=
                (vis_cache.cached_visibility - vis_cache.smoothed_visibility) * lerp_factor;
            let celestial_visibility = vis_cache.smoothed_visibility;

            let target_exposure = base_exposure
                * smooth_radial_fade
                * celestial_visibility
                * (1.0 - underground_factor * 2.5).max(0.0);

            // Fast, smooth eye adaptation when stepping behind occluders
            let adapt_rate = if target_exposure < settings.exposure {
                20.0
            } else {
                12.0
            };
            settings.exposure += (target_exposure - settings.exposure) * (adapt_rate * dt).min(1.0);

            if target_exposure <= 0.0001 && settings.exposure <= 0.001 {
                settings.exposure = 0.0;
            }

            settings.light_visible = if dot_forward > 0.0
                && ndc_dist < 1.45
                && settings.exposure > 0.0001
                && celestial_visibility > 0.001
            {
                1.0
            } else {
                0.0
            };
        } else {
            settings.light_visible = 0.0;
            settings.exposure = 0.0;
        }
    } else {
        settings.light_visible = 0.0;
        settings.exposure = 0.0;
    }
}

/// Traces multiple rays from the camera towards the celestial body through the voxel world.
/// Returns 1.0 if completely unoccluded (open sky), 0.0 if fully occluded by solid blocks
/// (such as inside a cave, behind a wall, or inside a ceiling/cube), with smooth multi-ray fractional values at edges.
pub fn calculate_celestial_visibility(
    world: &VoxelWorld,
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
) -> f32 {
    let dir = direction.normalize();
    let up_hint = if dir.y.abs() > 0.95 { Vec3::Z } else { Vec3::Y };
    let right = dir.cross(up_hint).normalize();
    let up = right.cross(dir).normalize();

    // 5-tap angular cone matching the celestial disc's physical footprint
    let ray_dirs = [
        dir,
        (dir + up * 0.045).normalize(),
        (dir - up * 0.045).normalize(),
        (dir + right * 0.045).normalize(),
        (dir - right * 0.045).normalize(),
    ];

    let mut clear_count = 0;
    for &r_dir in &ray_dirs {
        if !is_ray_occluded(world, origin, r_dir, max_distance) {
            clear_count += 1;
        }
    }

    clear_count as f32 / ray_dirs.len() as f32
}

fn is_ray_occluded(world: &VoxelWorld, origin: Vec3, direction: Vec3, max_distance: f32) -> bool {
    let grid_origin = origin / VOXEL_SIZE;
    let mut voxel = IVec3::new(
        grid_origin.x.floor() as i32,
        grid_origin.y.floor() as i32,
        grid_origin.z.floor() as i32,
    );

    let step = IVec3::new(
        direction.x.signum() as i32,
        direction.y.signum() as i32,
        direction.z.signum() as i32,
    );

    let delta_distance = Vec3::new(
        if direction.x.abs() < f32::EPSILON {
            f32::INFINITY
        } else {
            1.0 / direction.x.abs()
        },
        if direction.y.abs() < f32::EPSILON {
            f32::INFINITY
        } else {
            1.0 / direction.y.abs()
        },
        if direction.z.abs() < f32::EPSILON {
            f32::INFINITY
        } else {
            1.0 / direction.z.abs()
        },
    );

    let mut side_distance = Vec3::new(
        if step.x > 0 {
            (voxel.x as f32 + 1.0 - grid_origin.x) * delta_distance.x
        } else if step.x < 0 {
            (grid_origin.x - voxel.x as f32) * delta_distance.x
        } else {
            f32::INFINITY
        },
        if step.y > 0 {
            (voxel.y as f32 + 1.0 - grid_origin.y) * delta_distance.y
        } else if step.y < 0 {
            (grid_origin.y - voxel.y as f32) * delta_distance.y
        } else {
            f32::INFINITY
        },
        if step.z > 0 {
            (voxel.z as f32 + 1.0 - grid_origin.z) * delta_distance.z
        } else if step.z < 0 {
            (grid_origin.z - voxel.z as f32) * delta_distance.z
        } else {
            f32::INFINITY
        },
    );

    let max_grid_distance = max_distance / VOXEL_SIZE;
    let mut traveled_distance = 0.0;
    let mut cached_chunk_coord = IVec3::new(i32::MIN, i32::MIN, i32::MIN);
    let mut cached_chunk_homogeneity = ChunkHomogeneity::Mixed;

    // Check starting voxel in case camera origin is slightly embedded
    if let Some(start_v) = world.get_voxel(voxel)
        && start_v.is_solid_opaque()
    {
        return true;
    }

    while traveled_distance <= max_grid_distance {
        if side_distance.x <= side_distance.y && side_distance.x <= side_distance.z {
            voxel.x += step.x;
            traveled_distance = side_distance.x;
            side_distance.x += delta_distance.x;
        } else if side_distance.y <= side_distance.z {
            voxel.y += step.y;
            traveled_distance = side_distance.y;
            side_distance.y += delta_distance.y;
        } else {
            voxel.z += step.z;
            traveled_distance = side_distance.z;
            side_distance.z += delta_distance.z;
        }

        let (chunk_coord, _) = VoxelWorld::world_voxel_to_chunk(voxel);
        if chunk_coord != cached_chunk_coord {
            cached_chunk_coord = chunk_coord;
            cached_chunk_homogeneity = world
                .get_chunk(chunk_coord)
                .map_or(ChunkHomogeneity::Empty, |c| c.homogeneity());
        }

        match cached_chunk_homogeneity {
            ChunkHomogeneity::Empty => {}
            ChunkHomogeneity::Solid(solid_mat) => {
                if solid_mat.is_solid_opaque() {
                    return true;
                }
            }
            ChunkHomogeneity::Mixed => {
                if let Some(vox) = world.get_voxel(voxel)
                    && vox.is_solid_opaque()
                {
                    return true;
                }
            }
        }
    }

    false
}
