pub mod mesh;

pub use mesh::{generate_cloud_mesh, load_cloud_texture_map};

use std::sync::Arc;

use bevy::{
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::{AsBindGroup, Face, ShaderType},
    shader::ShaderRef,
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
};

use crate::player::PlayerCamera;

/// Active cloud layer count. Set to 1, 2, or 3 to easily adjust the number of visible layers.
pub const ACTIVE_LAYER_COUNT: usize = 2;

#[derive(Clone, Debug)]
pub struct CloudLayerConfig {
    pub altitude: f32,
    pub thickness: f32,
    pub cell_size: f32,
    pub base_alpha: f32,
    pub wind_speed: Vec2,
    pub texture_offset: IVec2,
}

pub const CLOUD_LAYER_CONFIGS: &[CloudLayerConfig] = &[
    // Layer 0: Lower cumulus layer (majestic, voluminous voxel cumulus)
    CloudLayerConfig {
        altitude: 168.0,
        thickness: 6.0,
        cell_size: 12.0,
        base_alpha: 0.85,
        wind_speed: Vec2::new(3.2, 1.0),
        texture_offset: IVec2::new(0, 0),
    },
    // Layer 1: Mid-altitude altocumulus layer (thicker billowy cloud blanket)
    CloudLayerConfig {
        altitude: 215.0,
        thickness: 8.0,
        cell_size: 16.0,
        base_alpha: 0.70,
        wind_speed: Vec2::new(2.1, 0.6),
        texture_offset: IVec2::new(128, 64),
    },
    // Layer 2: High cirrus layer (very high, deep atmospheric layer)
    CloudLayerConfig {
        altitude: 275.0,
        thickness: 7.0,
        cell_size: 20.0,
        base_alpha: 0.50,
        wind_speed: Vec2::new(1.4, 0.4),
        texture_offset: IVec2::new(64, 192),
    },
];

#[derive(Component)]
pub struct CloudLayerVisual {
    pub layer_index: usize,
}

#[derive(ShaderType, Debug, Clone, Copy)]
pub struct CloudUniform {
    pub base_color: Vec4,
    pub sun_color: Vec4,
    pub sun_dir_and_factor: Vec4,
    pub sunset_and_weather: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CloudMaterial {
    #[uniform(0)]
    pub data: CloudUniform,
}

impl Material for CloudMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/clouds.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &bevy::pbr::MaterialPipeline,
        descriptor: &mut bevy::render::render_resource::RenderPipelineDescriptor,
        _layout: &bevy::mesh::MeshVertexBufferLayoutRef,
        _key: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = Some(Face::Back);
        Ok(())
    }
}

#[derive(Resource)]
pub struct CloudMaterialHandle(pub Handle<CloudMaterial>);

#[derive(Resource, Clone)]
pub struct CloudTextureMap {
    pub width: u32,
    pub height: u32,
    pub data: Arc<[bool]>,
}

impl CloudTextureMap {
    #[inline]
    pub fn is_cloud(&self, x: i32, z: i32) -> bool {
        let u = x.rem_euclid(self.width as i32) as usize;
        let v = z.rem_euclid(self.height as i32) as usize;
        self.data[v * self.width as usize + u]
    }
}

pub struct SingleLayerState {
    pub current_cell_center: IVec2,
    pub mesh_handle: Handle<Mesh>,
    pub active_task: Option<Task<(IVec2, Mesh)>>,
    pub active_quality: crate::core::CloudQuality,
    pub active_distance: i32,
}

#[derive(Resource)]
pub struct CloudLayersResource {
    pub layers: Vec<SingleLayerState>,
}

pub fn setup_clouds(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CloudMaterial>>,
    local_config: Option<Res<crate::core::config::LocalConfig>>,
) {
    let cloud_quality = local_config
        .as_ref()
        .map(|c| c.cloud_quality)
        .unwrap_or(crate::core::CloudQuality::Fancy3D);
    let cloud_distance = local_config
        .as_ref()
        .map(|c| c.cloud_render_distance)
        .unwrap_or(64)
        .clamp(16, 128);
    let cloud_map = load_cloud_texture_map();

    let material_handle = materials.add(CloudMaterial {
        data: CloudUniform {
            base_color: Vec4::ONE,
            sun_color: Vec4::new(1.0, 0.90, 0.72, 1.0),
            sun_dir_and_factor: Vec4::new(0.0, 1.0, 0.0, 1.0),
            sunset_and_weather: Vec4::new(0.0, 0.0, 1.0, 0.0),
        },
    });

    let mut layer_states = Vec::new();
    let active_count = ACTIVE_LAYER_COUNT.clamp(1, CLOUD_LAYER_CONFIGS.len());
    let active_configs = &CLOUD_LAYER_CONFIGS[..active_count];

    for (index, config) in active_configs.iter().enumerate() {
        let initial_mesh = generate_cloud_mesh(
            &cloud_map,
            config,
            IVec2::ZERO,
            cloud_quality,
            cloud_distance,
        );
        let mesh_handle = meshes.add(initial_mesh);

        let initial_visibility = if cloud_quality == crate::core::CloudQuality::Off {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };

        commands.spawn((
            CloudLayerVisual { layer_index: index },
            Mesh3d(mesh_handle.clone()),
            MeshMaterial3d(material_handle.clone()),
            Transform::from_xyz(0.0, config.altitude, 0.0),
            initial_visibility,
            NotShadowCaster,
            NotShadowReceiver,
            bevy::camera::visibility::NoFrustumCulling,
        ));

        layer_states.push(SingleLayerState {
            current_cell_center: IVec2::ZERO,
            mesh_handle,
            active_task: None,
            active_quality: cloud_quality,
            active_distance: cloud_distance,
        });
    }

    commands.insert_resource(CloudMaterialHandle(material_handle));
    commands.insert_resource(CloudLayersResource {
        layers: layer_states,
    });
    commands.insert_resource(cloud_map);
}

pub type CloudLayerQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static CloudLayerVisual,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    Without<Camera3d>,
>;

pub type CameraTransformQuery<'w, 's> = Single<
    'w,
    's,
    (&'static Transform, &'static GlobalTransform),
    (With<Camera3d>, With<PlayerCamera>),
>;

pub fn sync_clouds(
    in_game_time_seconds: f64,
    camera: CameraTransformQuery,
    mut cloud_layers: CloudLayerQuery,
    material_handle: Res<CloudMaterialHandle>,
    mut materials: ResMut<Assets<CloudMaterial>>,
    meshes: &mut Assets<Mesh>,
    cloud_map: &CloudTextureMap,
    layers_res: &mut CloudLayersResource,
    time_of_day: f32,
    is_underwater: bool,
    cloud_quality: crate::core::CloudQuality,
    cloud_render_distance: i32,
    storm_darkening: f32,
    snow_intensity: f32,
    dust_intensity: f32,
    lightning_flash: f32,
    sky_palette: Option<&super::sky::SkyPaletteState>,
) {
    let camera_translation = camera.0.translation;
    let cloud_distance = cloud_render_distance.clamp(16, 128);
    // Smoothly fade clouds with water depth instead of hiding them instantaneously on submersion
    let underwater_fade = if is_underwater {
        let depth_t = ((10.0 - camera_translation.y) / 28.0).clamp(0.0, 1.0);
        (1.0 - depth_t).powf(1.4)
    } else {
        1.0
    };

    for (layer_visual, mut cloud_transform, mut visibility) in &mut cloud_layers {
        if cloud_quality == crate::core::CloudQuality::Off || underwater_fade <= 0.01 {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        }
        if *visibility != Visibility::Visible {
            *visibility = Visibility::Visible;
        }

        let index = layer_visual.layer_index;
        if index >= CLOUD_LAYER_CONFIGS.len() || index >= layers_res.layers.len() {
            continue;
        }
        let config = &CLOUD_LAYER_CONFIGS[index];
        let layer_state = &mut layers_res.layers[index];

        if layer_state.active_quality != cloud_quality
            || layer_state.active_distance != cloud_distance
        {
            layer_state.active_quality = cloud_quality;
            layer_state.active_distance = cloud_distance;
            layer_state.current_cell_center = IVec2::splat(i32::MIN);
        }

        // 1. Poll in-flight async cloud meshing task
        if let Some(mut task) = layer_state.active_task.take() {
            if let Some((completed_center, new_mesh)) = check_ready(&mut task) {
                layer_state.current_cell_center = completed_center;
                if let Some(mut mesh) = meshes.get_mut(&layer_state.mesh_handle) {
                    *mesh = new_mesh;
                }
            } else {
                layer_state.active_task = Some(task);
            }
        }

        let period_x = (cloud_map.width as f64) * (config.cell_size as f64);
        let period_z = (cloud_map.height as f64) * (config.cell_size as f64);

        let wind_x =
            (in_game_time_seconds * config.wind_speed.x as f64).rem_euclid(period_x) as f32;
        let wind_z =
            (in_game_time_seconds * config.wind_speed.y as f64).rem_euclid(period_z) as f32;

        let world_center_x = camera_translation.x - wind_x;
        let world_center_z = camera_translation.z - wind_z;

        let cell_x = (world_center_x / config.cell_size).floor() as i32;
        let cell_z = (world_center_z / config.cell_size).floor() as i32;

        let target_cell_center = IVec2::new(cell_x, cell_z);

        // 2. Spawn async task if target cell center has shifted and no task is in flight
        if target_cell_center != layer_state.current_cell_center
            && layer_state.active_task.is_none()
        {
            let pool = AsyncComputeTaskPool::get();
            let map_clone = cloud_map.clone();
            let config_clone = config.clone();
            layer_state.active_task = Some(pool.spawn(async move {
                let mesh = generate_cloud_mesh(
                    &map_clone,
                    &config_clone,
                    target_cell_center,
                    cloud_quality,
                    cloud_distance,
                );
                (target_cell_center, mesh)
            }));
        }

        let subcell_x =
            world_center_x - (layer_state.current_cell_center.x as f32 * config.cell_size);
        let subcell_z =
            world_center_z - (layer_state.current_cell_center.y as f32 * config.cell_size);

        cloud_transform.translation = Vec3::new(
            camera_translation.x - subcell_x,
            config.altitude,
            camera_translation.z - subcell_z,
        );
    }

    // Dynamic atmospheric cloud tinting across the day-night cycle + weather states.
    let mut lin = sample_cloud_color(time_of_day).to_linear();
    if storm_darkening > 0.001 {
        let dark_factor = (1.0 - storm_darkening * 0.80).clamp(0.10, 1.0);
        let storm_charcoal = LinearRgba::new(0.055, 0.068, 0.098, 0.97);
        let darkened = LinearRgba::new(
            lin.red * dark_factor * 0.86,
            lin.green * dark_factor * 0.89,
            lin.blue * dark_factor * 0.96,
            (lin.alpha + storm_darkening * 0.14).min(0.98),
        );
        lin = super::atmosphere::lerp_linear_rgba(darkened, storm_charcoal, storm_darkening * 0.58);
    }
    if snow_intensity > 0.001 {
        let w = snow_intensity.clamp(0.0, 1.0) * 0.60;
        let snow_col = LinearRgba::new(0.55, 0.62, 0.74, 0.95);
        lin = super::atmosphere::lerp_linear_rgba(lin, snow_col, w);
    }
    if dust_intensity > 0.001 {
        let w = dust_intensity.clamp(0.0, 1.0) * 0.75;
        let dust_col = LinearRgba::new(0.68, 0.48, 0.28, 0.95);
        lin = super::atmosphere::lerp_linear_rgba(lin, dust_col, w);
    }
    if lightning_flash > 0.01 {
        let f = (lightning_flash * 0.75).clamp(0.0, 1.0);
        let flash_col = LinearRgba::new(0.85, 0.90, 1.05, 0.98);
        lin = super::atmosphere::lerp_linear_rgba(lin, flash_col, f);
    }
    if is_underwater {
        // Heavily mute & tint clouds into deep watery teal-blue so they look like faint silhouettes through water
        let water_tint = LinearRgba::new(0.08, 0.24, 0.36, 1.0);
        lin = super::atmosphere::lerp_linear_rgba(lin, water_tint, 0.72);
        lin.red *= 0.42 * underwater_fade;
        lin.green *= 0.50 * underwater_fade;
        lin.blue *= 0.58 * underwater_fade;
        lin.alpha *= 0.28 * underwater_fade;
    }
    let target_base = Vec4::new(lin.red, lin.green, lin.blue, lin.alpha);
    let sp = sky_palette.copied().unwrap_or_default();
    let target_sun_col = Vec4::new(sp.sun_color.red, sp.sun_color.green, sp.sun_color.blue, 1.0);
    let target_sun_dir = Vec4::new(sp.sun_dir.x, sp.sun_dir.y, sp.sun_dir.z, sp.sun_factor);
    let target_weather = Vec4::new(sp.sunset_strength, storm_darkening, underwater_fade, 0.0);

    let needs_update = materials.get(&material_handle.0).is_some_and(|m| {
        let d = &m.data;
        (d.base_color - target_base).abs().max_element() > 0.002
            || (d.sun_color - target_sun_col).abs().max_element() > 0.004
            || (d.sun_dir_and_factor - target_sun_dir).abs().max_element() > 0.004
            || (d.sunset_and_weather - target_weather).abs().max_element() > 0.004
    });

    if needs_update && let Some(mut mat_mut) = materials.get_mut(&material_handle.0) {
        mat_mut.data = CloudUniform {
            base_color: target_base,
            sun_color: target_sun_col,
            sun_dir_and_factor: target_sun_dir,
            sunset_and_weather: target_weather,
        };
    }
}

pub fn sample_cloud_color(time_of_day: f32) -> Color {
    // Uses the shared sample_4stop curve so nocturnal clouds stay genuinely dark indigo all night
    let morning = LinearRgba::new(1.0, 0.82, 0.66, 0.94); // Dawn warm peach-gold
    let noon = LinearRgba::new(1.0, 1.0, 1.0, 0.96); // Midday crisp sunlit white
    let evening = LinearRgba::new(1.0, 0.58, 0.38, 0.94); // Sunset vibrant amber-rose
    let night = LinearRgba::new(0.022, 0.032, 0.062, 0.90); // True dark nocturnal navy clouds

    Color::LinearRgba(super::atmosphere::sample_4stop(
        time_of_day,
        morning,
        noon,
        evening,
        night,
        super::atmosphere::lerp_linear_rgba,
    ))
}
