pub mod mesh_sync;
pub mod shader_sync;

pub use mesh_sync::{
    apply_chunk_mesh, apply_lod_mesh, remove_chunk_render, remove_lod_render, sync_chunk_render,
};
pub use shader_sync::sync_voxel_shader_settings;

use bevy::platform::collections::HashMap;

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::*,
    shader::ShaderRef,
};

use super::{
    culling::CaveCullingState,
    greedy::ChunkMesher,
    textures::{VoxelTextureRegistry, build_mask_texture_array, build_voxel_texture_array_with_pbr},
};
use crate::environment::foliage::GrassChunkMaterial;
use crate::world::{Chunk, VoxelWorld};

pub const OPAQUE_VOXEL_SHADER_PATH: &str = "shaders/voxel_opaque.wesl";
pub const TRANSPARENT_VOXEL_SHADER_PATH: &str = "shaders/voxel_transparent.wesl";
pub const MAX_SHADOW_CASTER_CHUNKS: i32 = 6;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct OpaqueVoxelMaterial {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub texture_array: Handle<Image>,
    #[texture(102)]
    #[sampler(103)]
    pub noise_texture: Handle<Image>,
    #[uniform(104)]
    pub params: Vec4,
    #[uniform(105)]
    pub anim_params: Vec4,
    #[texture(106, dimension = "2d_array")]
    #[sampler(107)]
    pub mask_texture_array: Handle<Image>,
    #[uniform(108)]
    pub sun_dir_and_factor: Vec4,
    #[uniform(109)]
    pub sun_color_and_cloud: Vec4,
    #[uniform(110)]
    pub player_push_pos: Vec4,
    #[uniform(111)]
    pub border_fog_color: Vec4,
    #[uniform(112)]
    pub border_fog_range: Vec4,
    #[texture(113)]
    pub pbr_material_lut: Handle<Image>,
    #[texture(114, dimension = "2d_array")]
    #[sampler(116)]
    pub pbr_normal_array: Handle<Image>,
    #[texture(115, dimension = "2d_array")]
    pub pbr_spec_array: Handle<Image>,
    #[uniform(117)]
    pub footprints: [Vec4; 12],
}

impl MaterialExtension for OpaqueVoxelMaterial {
    fn vertex_shader() -> ShaderRef {
        OPAQUE_VOXEL_SHADER_PATH.into()
    }

    fn deferred_vertex_shader() -> ShaderRef {
        OPAQUE_VOXEL_SHADER_PATH.into()
    }

    fn fragment_shader() -> ShaderRef {
        OPAQUE_VOXEL_SHADER_PATH.into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        OPAQUE_VOXEL_SHADER_PATH.into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "shaders/voxel_prepass.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/voxel_prepass.wesl".into()
    }
}

pub type OpaqueChunkMaterial = ExtendedMaterial<StandardMaterial, OpaqueVoxelMaterial>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct TransparentVoxelMaterial {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub texture_array: Handle<Image>,
    #[uniform(102)]
    pub sky_up_color: Vec4,
    #[uniform(103)]
    pub sky_middle_color: Vec4,
    #[uniform(104)]
    pub sky_sunset_color: Vec4,
    #[uniform(105)]
    pub sun_dir_and_factor: Vec4,
    #[uniform(106)]
    pub border_fog_color: Vec4,
    #[uniform(107)]
    pub border_fog_range: Vec4,
    #[uniform(108)]
    pub water_wakes: [Vec4; 16],
}

impl MaterialExtension for TransparentVoxelMaterial {
    fn vertex_shader() -> ShaderRef {
        TRANSPARENT_VOXEL_SHADER_PATH.into()
    }

    fn deferred_vertex_shader() -> ShaderRef {
        TRANSPARENT_VOXEL_SHADER_PATH.into()
    }

    fn fragment_shader() -> ShaderRef {
        TRANSPARENT_VOXEL_SHADER_PATH.into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        TRANSPARENT_VOXEL_SHADER_PATH.into()
    }

    // Transparent water reads the opaque depth prepass and should not write into prepass or shadow maps
    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

pub type TransparentChunkMaterial = ExtendedMaterial<StandardMaterial, TransparentVoxelMaterial>;

/// Shadow-only extension emitted solely for chunks containing `DecoGlassTinted`.
/// Uses `ExtendedMaterial<StandardMaterial, _>` so Bevy's PBR shadow pipeline binds
/// cleanly while writing neither color nor depth during the main camera pass.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct TintedGlassShadowExtension {}

impl MaterialExtension for TintedGlassShadowExtension {
    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        true
    }

    fn specialize(
        _pipeline: &bevy::pbr::MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &bevy::mesh::MeshVertexBufferLayoutRef,
        _key: bevy::pbr::MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(ref mut fragment) = descriptor.fragment {
            for target in fragment.targets.iter_mut().flatten() {
                target.write_mask = ColorWrites::empty();
            }
        }
        if let Some(ref mut depth) = descriptor.depth_stencil {
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}

pub type TintedGlassShadowMaterial = ExtendedMaterial<StandardMaterial, TintedGlassShadowExtension>;

pub struct ChunkRenderPart {
    pub entity: Entity,
    pub mesh_handle: Handle<Mesh>,
    pub vertex_count: usize,
    pub triangle_count: usize,
}

#[derive(Default)]
pub struct ChunkRenderData {
    pub opaque: Option<ChunkRenderPart>,
    pub transparent: Option<ChunkRenderPart>,
    pub glass: Option<ChunkRenderPart>,
    pub glass_colored: Option<ChunkRenderPart>,
    pub tinted_glass_shadow: Option<ChunkRenderPart>,
    pub grass: Option<ChunkRenderPart>,
    pub visibility_mask: u64,
    pub is_subterranean: bool,
}

impl ChunkRenderData {
    pub fn is_empty(&self) -> bool {
        self.opaque.is_none()
            && self.transparent.is_none()
            && self.glass.is_none()
            && self.glass_colored.is_none()
            && self.tinted_glass_shadow.is_none()
            && self.grass.is_none()
    }

    pub fn vertex_count(&self) -> usize {
        self.opaque.as_ref().map_or(0, |part| part.vertex_count)
            + self
                .transparent
                .as_ref()
                .map_or(0, |part| part.vertex_count)
            + self.glass.as_ref().map_or(0, |part| part.vertex_count)
            + self
                .glass_colored
                .as_ref()
                .map_or(0, |part| part.vertex_count)
            + self
                .tinted_glass_shadow
                .as_ref()
                .map_or(0, |part| part.vertex_count)
            + self.grass.as_ref().map_or(0, |part| part.vertex_count)
    }

    pub fn triangle_count(&self) -> usize {
        self.opaque.as_ref().map_or(0, |part| part.triangle_count)
            + self
                .transparent
                .as_ref()
                .map_or(0, |part| part.triangle_count)
            + self.glass.as_ref().map_or(0, |part| part.triangle_count)
            + self
                .glass_colored
                .as_ref()
                .map_or(0, |part| part.triangle_count)
            + self
                .tinted_glass_shadow
                .as_ref()
                .map_or(0, |part| part.triangle_count)
            + self.grass.as_ref().map_or(0, |part| part.triangle_count)
    }
}

#[derive(Resource, Default)]
pub struct ChunkMeshRegistry {
    entries: HashMap<IVec3, ChunkRenderData>,
    surface_columns: HashMap<IVec2, usize>,
    total_vertices: usize,
    total_triangles: usize,
}

impl ChunkMeshRegistry {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[inline]
    pub fn total_vertices(&self) -> usize {
        self.total_vertices
    }

    #[inline]
    pub fn total_triangles(&self) -> usize {
        self.total_triangles
    }

    pub fn contains(&self, coordinate: &IVec3) -> bool {
        self.entries.contains_key(coordinate)
    }

    pub fn get_visibility_mask_opt(&self, coordinate: &IVec3) -> Option<u64> {
        self.entries.get(coordinate).map(|d| d.visibility_mask)
    }

    pub fn get_render_data(&self, coordinate: &IVec3) -> Option<&ChunkRenderData> {
        self.entries.get(coordinate)
    }

    pub fn is_subterranean(&self, coordinate: &IVec3) -> bool {
        self.entries
            .get(coordinate)
            .is_some_and(|d| d.is_subterranean)
    }

    #[inline]
    pub fn has_column_surface_mesh(&self, column: IVec2) -> bool {
        self.surface_columns
            .get(&column)
            .is_some_and(|&count| count > 0)
    }

    pub fn iter_coordinates(&self) -> impl Iterator<Item = &IVec3> {
        self.entries.keys()
    }

    pub fn clear(&mut self, commands: &mut Commands) {
        for (_, data) in self.entries.drain() {
            if let Some(part) = data.opaque {
                commands.entity(part.entity).despawn();
            }
            if let Some(part) = data.transparent {
                commands.entity(part.entity).despawn();
            }
            if let Some(part) = data.glass {
                commands.entity(part.entity).despawn();
            }
            if let Some(part) = data.glass_colored {
                commands.entity(part.entity).despawn();
            }
            if let Some(part) = data.tinted_glass_shadow {
                commands.entity(part.entity).despawn();
            }
            if let Some(part) = data.grass {
                commands.entity(part.entity).despawn();
            }
        }
        self.surface_columns.clear();
        self.total_vertices = 0;
        self.total_triangles = 0;
    }
}

/// Registry of distant LOD surface meshes for chunk columns (cx, cz).
#[derive(Resource, Default)]
pub struct LodMeshRegistry {
    entries: HashMap<IVec2, ChunkRenderData>,
    lods: HashMap<IVec2, super::lod::ChunkLod>,
    mod_revisions: HashMap<IVec2, u64>,
    total_vertices: usize,
    total_triangles: usize,
}

impl LodMeshRegistry {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[inline]
    pub fn total_vertices(&self) -> usize {
        self.total_vertices
    }

    #[inline]
    pub fn total_triangles(&self) -> usize {
        self.total_triangles
    }

    pub fn contains(&self, coordinate: &IVec2) -> bool {
        self.entries.contains_key(coordinate)
    }

    pub fn get_lod(&self, coordinate: &IVec2) -> Option<super::lod::ChunkLod> {
        self.lods.get(coordinate).copied()
    }

    pub fn get_mod_revision(&self, coordinate: &IVec2) -> u64 {
        self.mod_revisions.get(coordinate).copied().unwrap_or(0)
    }

    pub fn clear(&mut self, commands: &mut Commands) {
        for (_, data) in self.entries.drain() {
            if let Some(part) = data.opaque {
                commands.entity(part.entity).despawn();
            }
            if let Some(part) = data.transparent {
                commands.entity(part.entity).despawn();
            }
            if let Some(part) = data.glass {
                commands.entity(part.entity).despawn();
            }
            if let Some(part) = data.glass_colored {
                commands.entity(part.entity).despawn();
            }
        }
        self.lods.clear();
        self.mod_revisions.clear();
        self.total_vertices = 0;
        self.total_triangles = 0;
    }

    pub fn lod_count(&self, lod: super::lod::ChunkLod) -> usize {
        self.lods.values().filter(|&&l| l == lod).count()
    }

    pub fn iter_coordinates(&self) -> impl Iterator<Item = &IVec2> {
        self.entries.keys()
    }
}

#[derive(Resource)]
pub struct ChunkMaterial {
    pub opaque: Handle<OpaqueChunkMaterial>,
    /// Dedicated opaque material for distant LOD meshes so per-walk `player_push_pos` updates
    /// never trigger Bevy material re-specialization on thousands of far LOD entities.
    pub lod_opaque: Handle<OpaqueChunkMaterial>,
    pub transparent: Handle<TransparentChunkMaterial>,
    /// Dedicated depth-sorted transmissive material for Connected Glass so hardware Z-buffering
    /// eliminates pane-over-pane sorting artifacts across all viewing angles and colors.
    pub glass: Handle<TransparentChunkMaterial>,
    pub tinted_glass_shadow: Handle<TintedGlassShadowMaterial>,
    pub grass: Option<Handle<GrassChunkMaterial>>,
    pub texture_registry: VoxelTextureRegistry,
}

pub fn setup_chunk_material(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut opaque_materials: ResMut<Assets<OpaqueChunkMaterial>>,
    mut transparent_materials: ResMut<Assets<TransparentChunkMaterial>>,
    mut tinted_glass_shadow_materials: ResMut<Assets<TintedGlassShadowMaterial>>,
    grass_material_handle: Option<Res<crate::environment::foliage::GrassMaterialHandle>>,
    local_config: Option<Res<crate::core::config::LocalConfig>>,
) {
    let (texture_array_image, mut texture_registry, pbr_assets) = build_voxel_texture_array_with_pbr();
    if let Some(cfg) = &local_config {
        texture_registry.leaf_culling = cfg.leaf_culling;
        texture_registry.leaves_style = cfg.leaves_style;
        texture_registry.connected_textures = cfg.connected_textures;
        texture_registry.grass_enabled = cfg.grass_enabled;
        texture_registry.grass_density = cfg.grass_density;
    }
    let texture_array = images.add(texture_array_image);
    let mask_texture_array_image = build_mask_texture_array();
    let mask_texture_array = images.add(mask_texture_array_image);
    let pbr_material_lut = images.add(pbr_assets.material_lut);
    let pbr_normal_array = images.add(pbr_assets.normal_array);
    let pbr_spec_array = images.add(pbr_assets.spec_array);
    let noise_texture = asset_server.load("textures/shaders/voxel_detile_noise.png");

    let coat_strength = local_config
        .as_ref()
        .map_or(0.28, |cfg| cfg.coated_textures.strength());
    let hybrid_pbr_strength = local_config
        .as_ref()
        .map_or(1.0, |cfg| cfg.hybrid_pbr.strength());
    let waving_foliage_flag = local_config
        .as_ref()
        .map_or(1.0, |cfg| if cfg.waving_foliage { 1.0 } else { 0.0 });
    let pixelated_shadows_flag = local_config
        .as_ref()
        .map_or(1.0, |cfg| if cfg.pixelated_shadows { 1.0 } else { 0.0 });

    let params = Vec4::new(
        coat_strength,
        waving_foliage_flag,
        pixelated_shadows_flag,
        0.0,
    );
    let anim_params = Vec4::new(0.0, 1.0, 0.44, 0.0);

    let opaque_mat = ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Mask(0.5),
            perceptual_roughness: 0.9,
            ..default()
        },
        extension: OpaqueVoxelMaterial {
            texture_array: texture_array.clone(),
            noise_texture,
            params,
            anim_params,
            mask_texture_array,
            sun_dir_and_factor: Vec4::new(0.0, 1.0, 0.0, 1.0),
            sun_color_and_cloud: Vec4::new(1.0, 0.88, 0.66, 0.22),
            player_push_pos: Vec4::ZERO,
            border_fog_color: Vec4::ZERO,
            border_fog_range: Vec4::new(256.0, 384.0, 0.0, hybrid_pbr_strength),
            pbr_material_lut,
            pbr_normal_array,
            pbr_spec_array,
            footprints: [Vec4::ZERO; 12],
        },
    };
    let opaque = opaque_materials.add(opaque_mat.clone());
    let lod_opaque = opaque_materials.add(opaque_mat);

    let shared_transparent_ext = TransparentVoxelMaterial {
        texture_array,
        sky_up_color: Vec4::new(0.08, 0.32, 0.88, 1.0),
        sky_middle_color: Vec4::new(0.44, 0.74, 1.04, 1.0),
        sky_sunset_color: Vec4::new(1.38, 0.64, 0.28, 0.0),
        sun_dir_and_factor: Vec4::new(0.0, 1.0, 0.0, 1.0),
        border_fog_color: Vec4::ZERO,
        border_fog_range: Vec4::new(256.0, 384.0, 0.0, 0.0),
        water_wakes: [Vec4::ZERO; 16],
    };

    let need_transmission = local_config
        .as_ref()
        .is_none_or(|c| c.transmission_enabled || c.water_reflections_ssr);

    // Non-zero specular_transmission enables Bevy's Transmissive3d pass to copy the lit opaque
    // scene into `view_transmission_texture` so Water SSR, Ice SSR, and Glass Refraction all read
    // the real framebuffer instead of a blank 1x1 dummy texture.
    let transparent = transparent_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.85),
            alpha_mode: AlphaMode::Blend,
            specular_transmission: if need_transmission { 0.01 } else { 0.0 },
            cull_mode: None,
            double_sided: false,
            perceptual_roughness: 0.04,
            reflectance: 0.9,
            ..default()
        },
        extension: shared_transparent_ext.clone(),
    });

    let glass = transparent_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Blend,
            specular_transmission: if need_transmission { 0.5 } else { 0.0 },
            cull_mode: Some(Face::Back),
            double_sided: false,
            perceptual_roughness: 0.05,
            reflectance: 0.65,
            ..default()
        },
        extension: shared_transparent_ext,
    });

    let tinted_glass_shadow = tinted_glass_shadow_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::BLACK,
            alpha_mode: AlphaMode::Opaque,
            unlit: true,
            ..default()
        },
        extension: TintedGlassShadowExtension {},
    });
    let grass = grass_material_handle.as_ref().map(|h| h.material.clone());

    commands.insert_resource(texture_registry.clone());
    commands.insert_resource(ChunkMaterial {
        opaque,
        lod_opaque,
        transparent,
        glass,
        tinted_glass_shadow,
        grass,
        texture_registry,
    });
}
