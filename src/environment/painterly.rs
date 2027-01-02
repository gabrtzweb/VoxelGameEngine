use std::borrow::Cow;

use bevy::{
    core_pipeline::{
        FullscreenShader,
        schedule::{Core3d, Core3dSystems},
    },
    prelude::*,
    render::{
        GpuResourceAppExt, Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
            UniformComponentPlugin,
        },
        render_resource::{
            binding_types::{
                sampler, texture_2d, texture_depth_2d, texture_depth_2d_multisampled,
                uniform_buffer,
            },
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::TextureCache,
        view::{ExtractedView, Msaa, ViewDepthStencilTexture, ViewTarget, prepare_view_targets},
    },
};

use crate::{core::config::LocalConfig, player::PlayerCamera};

pub const PAINTERLY_POST_SHADER_PATH: &str = "shaders/painterly_post.wesl";

/// Uniform settings for the 4-pass depth-aware anisotropic Kuwahara painterly filter.
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Reflect, Debug)]
#[extract_app(RenderApp)]
pub struct PainterlyPostProcessSettings {
    /// x = enabled_strength [0.0 or 1.0], y = fov_scale (tan(fov/2)), z = camera_near, w = menu_blur_active [0|1]
    pub params: Vec4,
    /// x = radius_scale, y = edge_crispness, z = sky_depth_cutoff, w = reserved
    pub tuning: Vec4,
    /// xyz = camera forward unit vector, w = 0.0
    pub cam_forward: Vec4,
    /// xyz = camera right vector scaled by tan(fov/2) * aspect_ratio, w = 0.0
    pub cam_right: Vec4,
    /// xyz = camera up vector scaled by tan(fov/2), w = 0.0
    pub cam_up: Vec4,
}

impl Default for PainterlyPostProcessSettings {
    fn default() -> Self {
        Self {
            params: Vec4::new(0.0, 1.0, 0.05, 0.0),
            tuning: Vec4::new(1.0, 0.24, 1500.0, 0.0),
            cam_forward: Vec4::new(0.0, 0.0, -1.0, 0.0),
            cam_right: Vec4::new(16.0 / 9.0, 0.0, 0.0, 0.0),
            cam_up: Vec4::new(0.0, 1.0, 0.0, 0.0),
        }
    }
}

pub struct PainterlyPostProcessPlugin;

impl Plugin for PainterlyPostProcessPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractComponentPlugin::<PainterlyPostProcessSettings>::default(),
            UniformComponentPlugin::<PainterlyPostProcessSettings>::default(),
        ))
        .add_systems(Update, sync_painterly_post_process_settings);

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
            .init_gpu_resource::<SpecializedRenderPipelines<PainterlyPipeline>>()
            .add_systems(RenderStartup, init_painterly_pipeline)
            .add_systems(
                Render,
                configure_painterly_depth_targets
                    .after(prepare_view_targets)
                    .in_set(RenderSystems::PrepareViews)
                    .ambiguous_with(RenderSystems::PrepareViews),
            )
            .add_systems(
                Render,
                prepare_painterly_pipelines.in_set(RenderSystems::Prepare),
            )
            // Runs strictly BEFORE bloom, DepthOfField (pause/inventory blur), god rays,
            // tonemapping, FXAA, and the Camera2d UI pass so menus blur the already-painted
            // world cleanly with zero shimmering or edge feedback.
            .add_systems(
                Core3d,
                painterly_post_process_system
                    .in_set(Core3dSystems::EarlyPostProcess)
                    .before(bevy::post_process::bloom::bloom),
            );
    }
}

fn sync_painterly_post_process_settings(
    local_config: Option<Res<LocalConfig>>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    mut query: Query<
        (
            &mut PainterlyPostProcessSettings,
            &Projection,
            &GlobalTransform,
            &Camera,
        ),
        (With<Camera3d>, With<PlayerCamera>),
    >,
) {
    let enabled = local_config.as_ref().is_some_and(|c| c.painterly_enabled);
    let menu_blur_active = if menu_state.as_ref().is_some_and(|s| {
        !matches!(
            s.get(),
            crate::menu::MenuState::None | crate::menu::MenuState::Loading
        )
    }) {
        1.0
    } else {
        0.0
    };

    for (mut settings, projection, global_tf, camera) in &mut query {
        let (camera_near, fov_scale) = match projection {
            Projection::Perspective(p) => {
                // Reference 90 deg vertical FOV -> tan(45 deg) = 1.0.
                // Zooming in (narrowing FOV) reduces fov_scale proportionally so apparent distance
                // matches screen-space feature size and brushstrokes stay intact when zooming.
                let scale = (p.fov * 0.5).tan().clamp(0.05, 2.0);
                (p.near.max(0.001), scale)
            }
            _ => (0.05, 1.0),
        };
        let aspect = camera.logical_viewport_size().map_or(16.0 / 9.0, |s| {
            if s.y > 0.0 { s.x / s.y } else { 16.0 / 9.0 }
        });
        let forward = global_tf.forward().as_vec3();
        let right = global_tf.right().as_vec3() * fov_scale * aspect;
        let up = global_tf.up().as_vec3() * fov_scale;

        settings.params = Vec4::new(
            if enabled { 1.0 } else { 0.0 },
            fov_scale,
            camera_near,
            menu_blur_active,
        );
        settings.tuning = Vec4::new(1.0, 0.24, 1500.0, 0.0);
        settings.cam_forward = forward.extend(0.0);
        settings.cam_right = right.extend(0.0);
        settings.cam_up = up.extend(0.0);
    }
}

#[derive(Resource, Clone)]
pub struct PainterlyPipeline {
    tensor_layout: BindGroupLayoutDescriptor,
    tensor_layout_msaa: BindGroupLayoutDescriptor,
    tensor_blur_layout: BindGroupLayoutDescriptor,
    kuwahara_layout: BindGroupLayoutDescriptor,
    kuwahara_layout_msaa: BindGroupLayoutDescriptor,
    linear_sampler: Sampler,
    fullscreen_shader: FullscreenShader,
    fragment_shader: Handle<Shader>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PainterlyPipelineKey {
    pass: PainterlyPass,
    target_format: TextureFormat,
    multisample: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum PainterlyPass {
    StructureTensor,
    TensorBlurH,
    TensorBlurV,
    Kuwahara,
}

#[derive(Component)]
pub struct ViewPainterlyPipelines {
    tensor_pipeline_id: CachedRenderPipelineId,
    tensor_blur_h_pipeline_id: CachedRenderPipelineId,
    tensor_blur_v_pipeline_id: CachedRenderPipelineId,
    kuwahara_pipeline_id: CachedRenderPipelineId,
}

fn init_painterly_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    asset_server: Res<AssetServer>,
    fullscreen_shader: Res<FullscreenShader>,
) {
    let make_tensor_layout = |multisample: bool, label: &'static str| {
        BindGroupLayoutDescriptor::new(
            label,
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                    if multisample {
                        texture_depth_2d_multisampled()
                    } else {
                        texture_depth_2d()
                    },
                    uniform_buffer::<PainterlyPostProcessSettings>(true),
                ),
            ),
        )
    };

    let tensor_blur_layout = BindGroupLayoutDescriptor::new(
        "painterly_tensor_blur_bgl",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
            ),
        ),
    );

    let make_kuwahara_layout = |multisample: bool, label: &'static str| {
        BindGroupLayoutDescriptor::new(
            label,
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                    if multisample {
                        texture_depth_2d_multisampled()
                    } else {
                        texture_depth_2d()
                    },
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                    uniform_buffer::<PainterlyPostProcessSettings>(true),
                ),
            ),
        )
    };

    let linear_sampler = render_device.create_sampler(&SamplerDescriptor {
        label: Some("painterly_linear_sampler"),
        min_filter: FilterMode::Linear,
        mag_filter: FilterMode::Linear,
        address_mode_u: AddressMode::ClampToEdge,
        address_mode_v: AddressMode::ClampToEdge,
        ..default()
    });

    commands.insert_resource(PainterlyPipeline {
        tensor_layout: make_tensor_layout(false, "painterly_tensor_bgl"),
        tensor_layout_msaa: make_tensor_layout(true, "painterly_tensor_msaa_bgl"),
        tensor_blur_layout,
        kuwahara_layout: make_kuwahara_layout(false, "painterly_kuwahara_bgl"),
        kuwahara_layout_msaa: make_kuwahara_layout(true, "painterly_kuwahara_msaa_bgl"),
        linear_sampler,
        fullscreen_shader: fullscreen_shader.clone(),
        fragment_shader: asset_server.load(PAINTERLY_POST_SHADER_PATH),
    });
}

impl SpecializedRenderPipeline for PainterlyPipeline {
    type Key = PainterlyPipelineKey;

    fn specialize(&self, key: Self::Key) -> RenderPipelineDescriptor {
        let mut shader_defs = Vec::new();
        if key.multisample {
            shader_defs.push("MULTISAMPLED".into());
        }

        let (label, layout, entry_point) = match key.pass {
            PainterlyPass::StructureTensor => (
                "painterly_structure_tensor_pipeline",
                if key.multisample {
                    self.tensor_layout_msaa.clone()
                } else {
                    self.tensor_layout.clone()
                },
                "fragment_structure_tensor",
            ),
            PainterlyPass::TensorBlurH => (
                "painterly_tensor_blur_h_pipeline",
                self.tensor_blur_layout.clone(),
                "fragment_tensor_blur_h",
            ),
            PainterlyPass::TensorBlurV => (
                "painterly_tensor_blur_v_pipeline",
                self.tensor_blur_layout.clone(),
                "fragment_tensor_blur_v",
            ),
            PainterlyPass::Kuwahara => (
                "painterly_kuwahara_pipeline",
                if key.multisample {
                    self.kuwahara_layout_msaa.clone()
                } else {
                    self.kuwahara_layout.clone()
                },
                "fragment_painterly",
            ),
        };

        RenderPipelineDescriptor {
            label: Some(label.into()),
            layout: vec![layout],
            vertex: self.fullscreen_shader.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.fragment_shader.clone(),
                shader_defs,
                entry_point: Some(Cow::Borrowed(entry_point)),
                targets: vec![Some(ColorTargetState {
                    format: key.target_format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                constants: vec![],
            }),
            ..default()
        }
    }
}

fn configure_painterly_depth_targets(
    mut views: Query<&mut Camera3d, With<PainterlyPostProcessSettings>>,
) {
    for mut camera_3d in &mut views {
        let mut depth_texture_usages = TextureUsages::from(camera_3d.depth_texture_usages);
        depth_texture_usages |= TextureUsages::TEXTURE_BINDING;
        camera_3d.depth_texture_usages = depth_texture_usages.into();
    }
}

fn prepare_painterly_pipelines(
    mut commands: Commands,
    pipeline_cache: Res<PipelineCache>,
    mut pipelines: ResMut<SpecializedRenderPipelines<PainterlyPipeline>>,
    painterly_pipeline: Option<Res<PainterlyPipeline>>,
    views: Query<(Entity, &ExtractedView, &Msaa), With<PainterlyPostProcessSettings>>,
) {
    let Some(painterly_pipeline) = painterly_pipeline else {
        return;
    };

    for (entity, view, msaa) in &views {
        let multisample = *msaa != Msaa::Off;
        let tensor_pipeline_id = pipelines.specialize(
            &pipeline_cache,
            &painterly_pipeline,
            PainterlyPipelineKey {
                pass: PainterlyPass::StructureTensor,
                target_format: TextureFormat::Rgba16Float,
                multisample,
            },
        );
        let tensor_blur_h_pipeline_id = pipelines.specialize(
            &pipeline_cache,
            &painterly_pipeline,
            PainterlyPipelineKey {
                pass: PainterlyPass::TensorBlurH,
                target_format: TextureFormat::Rgba16Float,
                multisample: false,
            },
        );
        let tensor_blur_v_pipeline_id = pipelines.specialize(
            &pipeline_cache,
            &painterly_pipeline,
            PainterlyPipelineKey {
                pass: PainterlyPass::TensorBlurV,
                target_format: TextureFormat::Rgba16Float,
                multisample: false,
            },
        );
        let kuwahara_pipeline_id = pipelines.specialize(
            &pipeline_cache,
            &painterly_pipeline,
            PainterlyPipelineKey {
                pass: PainterlyPass::Kuwahara,
                target_format: view.target_format,
                multisample,
            },
        );

        commands.entity(entity).insert(ViewPainterlyPipelines {
            tensor_pipeline_id,
            tensor_blur_h_pipeline_id,
            tensor_blur_v_pipeline_id,
            kuwahara_pipeline_id,
        });
    }
}

fn painterly_post_process_system(
    view: ViewQuery<(
        &ViewTarget,
        &ViewDepthStencilTexture,
        &PainterlyPostProcessSettings,
        &DynamicUniformIndex<PainterlyPostProcessSettings>,
        &ViewPainterlyPipelines,
        &Msaa,
    )>,
    painterly_pipeline: Option<Res<PainterlyPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<PainterlyPostProcessSettings>>,
    mut texture_cache: ResMut<TextureCache>,
    render_device: Res<RenderDevice>,
    mut ctx: RenderContext,
) {
    let Some(painterly_pipeline) = painterly_pipeline else {
        return;
    };

    let (view_target, view_depth_texture, settings, settings_index, view_pipelines, msaa) =
        view.into_inner();

    // Immediate zero-cost exit when painterly mode is disabled
    if settings.params.x <= 0.001 {
        return;
    }

    let Some(depth_view) = view_depth_texture
        .attachment
        .depth_stencil_views()
        .depth_only_view()
    else {
        return;
    };

    let (
        Some(tensor_pipeline),
        Some(tensor_blur_h_pipeline),
        Some(tensor_blur_v_pipeline),
        Some(kuwahara_pipeline),
        Some(settings_binding),
    ) = (
        pipeline_cache.get_render_pipeline(view_pipelines.tensor_pipeline_id),
        pipeline_cache.get_render_pipeline(view_pipelines.tensor_blur_h_pipeline_id),
        pipeline_cache.get_render_pipeline(view_pipelines.tensor_blur_v_pipeline_id),
        pipeline_cache.get_render_pipeline(view_pipelines.kuwahara_pipeline_id),
        settings_uniforms.uniforms().binding(),
    )
    else {
        return;
    };

    let main_size = view_target.main_texture().size();
    let half_w = (main_size.width / 2).max(1);
    let half_h = (main_size.height / 2).max(1);
    let half_size = Extent3d {
        width: half_w,
        height: half_h,
        depth_or_array_layers: 1,
    };

    let tensor_a = texture_cache.get(
        &render_device,
        TextureDescriptor {
            label: Some("painterly_tensor_a"),
            size: half_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
    );

    let tensor_b = texture_cache.get(
        &render_device,
        TextureDescriptor {
            label: Some("painterly_tensor_b"),
            size: half_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
    );

    let multisample = *msaa != Msaa::Off;
    let tensor_bgl = if multisample {
        &painterly_pipeline.tensor_layout_msaa
    } else {
        &painterly_pipeline.tensor_layout
    };
    let kuwahara_bgl = if multisample {
        &painterly_pipeline.kuwahara_layout_msaa
    } else {
        &painterly_pipeline.kuwahara_layout
    };

    let post_process = view_target.post_process_write();

    // Pass 1: Domain-tagged depth-gated Sobel structure tensor (half resolution) -> tensor_a
    let tensor_bind_group = ctx.render_device().create_bind_group(
        "painterly_tensor_bind_group",
        &pipeline_cache.get_bind_group_layout(tensor_bgl),
        &BindGroupEntries::sequential((
            post_process.source,
            &painterly_pipeline.linear_sampler,
            depth_view,
            settings_binding.clone(),
        )),
    );

    {
        let mut pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("painterly_tensor_pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &tensor_a.default_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations::default(),
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

        pass.set_pipeline(tensor_pipeline);
        pass.set_bind_group(0, &tensor_bind_group, &[settings_index.index()]);
        pass.draw(0..3, 0..1);
    }

    // Pass 2a: Separable 9-tap Horizontal Gaussian tensor smoothing (half res) -> tensor_b
    let blur_h_bind_group = ctx.render_device().create_bind_group(
        "painterly_tensor_blur_h_bind_group",
        &pipeline_cache.get_bind_group_layout(&painterly_pipeline.tensor_blur_layout),
        &BindGroupEntries::sequential((&tensor_a.default_view, &painterly_pipeline.linear_sampler)),
    );

    {
        let mut pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("painterly_tensor_blur_h_pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &tensor_b.default_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations::default(),
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

        pass.set_pipeline(tensor_blur_h_pipeline);
        pass.set_bind_group(0, &blur_h_bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    // Pass 2b: Separable 9-tap Vertical Gaussian tensor smoothing (half res) -> tensor_a
    let blur_v_bind_group = ctx.render_device().create_bind_group(
        "painterly_tensor_blur_v_bind_group",
        &pipeline_cache.get_bind_group_layout(&painterly_pipeline.tensor_blur_layout),
        &BindGroupEntries::sequential((&tensor_b.default_view, &painterly_pipeline.linear_sampler)),
    );

    {
        let mut pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("painterly_tensor_blur_v_pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &tensor_a.default_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations::default(),
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

        pass.set_pipeline(tensor_blur_v_pipeline);
        pass.set_bind_group(0, &blur_v_bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    // Pass 3: Depth-aware anisotropic generalized Kuwahara filter (full resolution)
    let kuwahara_bind_group = ctx.render_device().create_bind_group(
        "painterly_kuwahara_bind_group",
        &pipeline_cache.get_bind_group_layout(kuwahara_bgl),
        &BindGroupEntries::sequential((
            post_process.source,
            &painterly_pipeline.linear_sampler,
            depth_view,
            &tensor_a.default_view,
            &painterly_pipeline.linear_sampler,
            settings_binding,
        )),
    );

    {
        let mut pass = ctx
            .command_encoder()
            .begin_render_pass(&RenderPassDescriptor {
                label: Some("painterly_kuwahara_pass"),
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

        pass.set_pipeline(kuwahara_pipeline);
        pass.set_bind_group(0, &kuwahara_bind_group, &[settings_index.index()]);
        pass.draw(0..3, 0..1);
    }
}
