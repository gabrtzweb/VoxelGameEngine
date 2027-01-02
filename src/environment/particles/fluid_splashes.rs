use bevy::{
    asset::RenderAssetUsages,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::{
        mesh::{Indices, PrimitiveTopology},
        render_resource::{AsBindGroup, ShaderType},
    },
    shader::ShaderRef,
};

use crate::{
    core::FastRng,
    environment::{
        DayPhase, EnvironmentState, celestial::calculate_sun_direction, sky::SkyPaletteState,
    },
    world::Voxel,
};

// =============================================================================
// 3D PROCEDURAL FLUID SPLASHES (1-draw-call batched flared crowns + foam rings)
// =============================================================================

const MAX_SPLASH_3D_WAVES: usize = 48;
const CROWN_SEGMENTS: usize = 8;

#[derive(ShaderType, Debug, Clone, Copy)]
pub struct FluidSplashUniform {
    pub sun_dir_and_day: Vec4,
    pub time_and_unused: Vec4,
    pub sky_tint: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FluidSplashMaterial {
    #[uniform(0)]
    pub data: FluidSplashUniform,
}

impl Material for FluidSplashMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/fluid_splash.wesl".into()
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
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// Returns `(curtain_rgb, foam_rgb, ring_rgb, ring_alpha, is_emissive)` tailored to each liquid's visual palette.
pub(super) fn fluid_splash_palette(
    fluid: Voxel,
    biome_water_tint: [f32; 3],
) -> ([f32; 3], [f32; 3], [f32; 3], f32, bool) {
    match fluid {
        Voxel::LiquidLava | Voxel::LiquidCoreMagma | Voxel::LiquidMolten => (
            [1.65, 0.44, 0.06],
            [2.05, 1.38, 0.28],
            [1.35, 0.34, 0.05],
            0.82,
            true,
        ),
        Voxel::LiquidAcid => (
            [0.22, 0.92, 0.14],
            [0.68, 1.25, 0.36],
            [0.24, 0.82, 0.16],
            0.72,
            true,
        ),
        Voxel::LiquidTar => (
            [0.14, 0.04, 0.22],
            [0.36, 0.16, 0.48],
            [0.18, 0.06, 0.28],
            0.80,
            false,
        ),
        Voxel::LiquidBlood => (
            [0.44, 0.04, 0.05],
            [0.76, 0.16, 0.16],
            [0.42, 0.05, 0.06],
            0.76,
            false,
        ),
        Voxel::LiquidMilk => (
            [0.94, 0.92, 0.86],
            [1.00, 0.99, 0.96],
            [0.90, 0.88, 0.82],
            0.84,
            false,
        ),
        Voxel::LiquidSludge => (
            [0.24, 0.16, 0.10],
            [0.40, 0.29, 0.19],
            [0.22, 0.15, 0.09],
            0.78,
            false,
        ),
        Voxel::LiquidOoze => (
            [0.28, 0.34, 0.07],
            [0.46, 0.52, 0.12],
            [0.28, 0.33, 0.08],
            0.76,
            false,
        ),
        _ => (
            // Muted translucent slate-teal matching voxel_transparent.wesl water & wakes
            [
                biome_water_tint[0] * 0.30 + 0.06,
                biome_water_tint[1] * 0.44 + 0.10,
                biome_water_tint[2] * 0.52 + 0.14,
            ],
            [0.82, 0.90, 0.94],
            [
                biome_water_tint[0] * 0.36 + 0.28,
                biome_water_tint[1] * 0.42 + 0.32,
                biome_water_tint[2] * 0.46 + 0.36,
            ],
            0.46,
            false,
        ),
    }
}

#[derive(Component)]
pub struct WaterSplash3DBatchMesh;

#[derive(Clone, Copy, Default)]
struct WaterSplash3DWave {
    position: Vec3,
    width: f32,
    height: f32,
    yaw: f32,
    seed_bucket: u8,
    curtain_tint: [f32; 3],
    ring_tint: [f32; 3],
    ring_alpha: f32,
    is_emissive: bool,
    age: f32,
    delay: f32,
    max_age: f32,
    alive: bool,
}

#[derive(Resource)]
pub struct WaterSplash3DPool {
    waves: Vec<WaterSplash3DWave>,
    cursor: usize,
    rng: u64,
    mesh_handle: Handle<Mesh>,
    material_handle: Handle<FluidSplashMaterial>,
}

impl WaterSplash3DPool {
    /// Immediately retires all active 3D splashes (used on world switch / session teardown).
    pub fn clear(&mut self) {
        for w in self.waves.iter_mut() {
            w.alive = false;
        }
        self.cursor = 0;
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn spawn_wave(
        &mut self,
        position: Vec3,
        width: f32,
        height: f32,
        curtain_tint: [f32; 3],
        _foam_tint: [f32; 3],
        ring_tint: [f32; 3],
        ring_alpha: f32,
        is_emissive: bool,
        delay: f32,
        max_age: f32,
    ) {
        let yaw = FastRng::step_f32(&mut self.rng) * std::f32::consts::TAU;
        let seed_bucket = (FastRng::step_u32(&mut self.rng) % 16) as u8;
        let slot = self.cursor;
        self.cursor = (self.cursor + 1) % MAX_SPLASH_3D_WAVES;
        self.waves[slot] = WaterSplash3DWave {
            position,
            width,
            height,
            yaw,
            seed_bucket,
            curtain_tint,
            ring_tint,
            ring_alpha,
            is_emissive,
            age: 0.0,
            delay,
            max_age,
            alive: true,
        };
    }
}

pub fn setup_water_splashes_3d(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FluidSplashMaterial>>,
) {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32, 0.0, 0.0]; 3]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; 3]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; 3]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32, 0.0, 0.0, 0.0]; 3]);
    mesh.insert_indices(Indices::U32(vec![0, 1, 2]));
    let mesh_handle = meshes.add(mesh);

    let material_handle = materials.add(FluidSplashMaterial {
        data: FluidSplashUniform {
            sun_dir_and_day: Vec4::new(0.0, 1.0, 0.0, 1.0),
            time_and_unused: Vec4::ZERO,
            sky_tint: Vec4::new(0.42, 0.72, 1.02, 1.0),
        },
    });

    commands.spawn((
        WaterSplash3DBatchMesh,
        Mesh3d(mesh_handle.clone()),
        MeshMaterial3d(material_handle.clone()),
        Transform::IDENTITY,
        Visibility::Hidden,
        NotShadowCaster,
        NotShadowReceiver,
        bevy::camera::visibility::NoFrustumCulling,
    ));

    commands.insert_resource(WaterSplash3DPool {
        waves: vec![WaterSplash3DWave::default(); MAX_SPLASH_3D_WAVES],
        cursor: 0,
        rng: 0x51A5_4F1D_9C3B_2E71,
        mesh_handle,
        material_handle,
    });
}

#[allow(clippy::too_many_arguments)]
pub fn update_water_splashes_3d(
    time: Res<Time>,
    mut pool: ResMut<WaterSplash3DPool>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FluidSplashMaterial>>,
    env_state: Option<Res<EnvironmentState>>,
    sky_palette: Option<Res<SkyPaletteState>>,
    mut batch_query: Query<&mut Visibility, With<WaterSplash3DBatchMesh>>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok(mut batch_vis) = batch_query.single_mut() else {
        return;
    };
    if !pool.waves.iter().any(|w| w.alive) {
        if *batch_vis != Visibility::Hidden {
            *batch_vis = Visibility::Hidden;
        }
        return;
    }

    let (day_light, sun_dir) = env_state.as_ref().map_or((1.0, Vec3::Y), |e| {
        let dl = match DayPhase::from_time(e.time_of_day) {
            DayPhase::Night => 0.35,
            DayPhase::Evening | DayPhase::Morning => 0.85,
            DayPhase::Noon => 1.0,
        };
        (dl, calculate_sun_direction(e.time_of_day))
    });

    let sky_tint = sky_palette.as_ref().map_or_else(
        || Vec4::new(0.42 * day_light, 0.72 * day_light, 1.02 * day_light, 1.0),
        |p| {
            let mid = p.middle_color;
            let up = p.up_color;
            Vec4::new(
                (mid.red * 0.65 + up.red * 0.35).clamp(0.05, 1.35),
                (mid.green * 0.65 + up.green * 0.35).clamp(0.05, 1.35),
                (mid.blue * 0.65 + up.blue * 0.35).clamp(0.08, 1.45),
                1.0,
            )
        },
    );

    if let Some(mut mat) = materials.get_mut(&pool.material_handle) {
        mat.data.sun_dir_and_day = Vec4::new(sun_dir.x, sun_dir.y, sun_dir.z, day_light);
        mat.data.time_and_unused = Vec4::new(time.elapsed_secs(), 0.0, 0.0, 0.0);
        mat.data.sky_tint = sky_tint;
    }

    let Some(mut mesh) = meshes.get_mut(&pool.mesh_handle) else {
        return;
    };
    let super::ParticleMeshBuffers {
        mut positions,
        mut normals,
        mut uvs,
        mut colors,
        mut indices,
    } = super::take_particle_mesh_buffers(&mut mesh);
    let mut v_cursor = 0u32;

    for w in pool.waves.iter_mut() {
        if !w.alive {
            continue;
        }
        w.age += dt;
        if w.age < w.delay {
            continue;
        }
        let local_age = w.age - w.delay;
        if local_age >= w.max_age {
            w.alive = false;
            continue;
        }

        let progress = (local_age / w.max_age).clamp(0.0, 0.999);
        // Constant UV metadata packed across all 4 vertices of each quad (immune to interpolation):
        // uv.x: u in [0,1] + 2.0 if ring + 4.0 if emissive + seed_bucket * 8.0
        // uv.y: v in [0,1] + floor(progress * 100.0) * 2.0
        let prog_offset = (progress * 100.0).floor() * 2.0;
        let emissive_offset = if w.is_emissive { 4.0 } else { 0.0 };
        let seed_offset = (w.seed_bucket as f32) * 8.0;

        let alpha_fade = if progress > 0.70 {
            1.0 - (progress - 0.70) / 0.30
        } else {
            1.0
        };

        let cx = w.position.x;
        let cy = w.position.y;
        let cz = w.position.z;
        let hw = w.width * 0.5;
        let r_base = hw * (0.68 + progress * 0.32);
        let r_top = hw * (1.08 + progress * 0.72);
        let top_y = cy + w.height * 0.95;

        let crown_col = [
            w.curtain_tint[0],
            w.curtain_tint[1],
            w.curtain_tint[2],
            alpha_fade,
        ];
        let ring_col = [
            w.ring_tint[0],
            w.ring_tint[1],
            w.ring_tint[2],
            w.ring_alpha * alpha_fade,
        ];

        // 1. 8-sided flared hollow cylindrical splash crown (rotated by per-splash yaw)
        let seg_f = CROWN_SEGMENTS as f32;
        for i in 0..CROWN_SEGMENTS {
            let u0 = i as f32 / seg_f;
            let u1 = (i + 1) as f32 / seg_f;
            let a0 = w.yaw + u0 * std::f32::consts::TAU;
            let a1 = w.yaw + u1 * std::f32::consts::TAU;
            let (s0, c0) = a0.sin_cos();
            let (s1, c1) = a1.sin_cos();

            let mid_a = (a0 + a1) * 0.5;
            let (sm, cm) = mid_a.sin_cos();
            let norm = [cm, 0.34, sm];
            let crown_u_off = emissive_offset + seed_offset;

            positions.extend_from_slice(&[
                [cx + c0 * r_base, cy, cz + s0 * r_base],
                [cx + c1 * r_base, cy, cz + s1 * r_base],
                [cx + c1 * r_top, top_y, cz + s1 * r_top],
                [cx + c0 * r_top, top_y, cz + s0 * r_top],
            ]);
            normals.extend_from_slice(&[norm; 4]);
            uvs.extend_from_slice(&[
                [u0 + crown_u_off, prog_offset],
                [u1 + crown_u_off, prog_offset],
                [u1 + crown_u_off, 1.0 + prog_offset],
                [u0 + crown_u_off, 1.0 + prog_offset],
            ]);
            colors.extend_from_slice(&[crown_col; 4]);
            indices.extend_from_slice(&[
                v_cursor,
                v_cursor + 1,
                v_cursor + 2,
                v_cursor,
                v_cursor + 2,
                v_cursor + 3,
            ]);
            v_cursor += 4;
        }

        // 2. Expanding circular frothy surface foam ring (corners discarded in shader)
        let rw = w.width * (0.95 + progress * 0.62);
        let ry = cy + 0.032;
        let ring_u_off = 2.0 + emissive_offset + seed_offset;
        positions.extend_from_slice(&[
            [cx - rw, ry, cz - rw],
            [cx + rw, ry, cz - rw],
            [cx + rw, ry, cz + rw],
            [cx - rw, ry, cz + rw],
        ]);
        normals.extend_from_slice(&[[0.0, 1.0, 0.0]; 4]);
        uvs.extend_from_slice(&[
            [ring_u_off, prog_offset],
            [1.0 + ring_u_off, prog_offset],
            [1.0 + ring_u_off, 1.0 + prog_offset],
            [ring_u_off, 1.0 + prog_offset],
        ]);
        colors.extend_from_slice(&[ring_col; 4]);
        indices.extend_from_slice(&[
            v_cursor,
            v_cursor + 1,
            v_cursor + 2,
            v_cursor,
            v_cursor + 2,
            v_cursor + 3,
        ]);
        v_cursor += 4;
    }

    super::commit_particle_mesh_buffers(
        &mut mesh,
        &mut batch_vis,
        super::ParticleMeshBuffers {
            positions,
            normals,
            uvs,
            colors,
            indices,
        },
    );
}
