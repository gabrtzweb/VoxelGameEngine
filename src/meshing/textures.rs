use std::path::Path;
use std::sync::Arc;

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::greedy::FaceDirection;

use crate::world::Voxel;

pub const TEXTURE_RESOLUTION: u32 = 16;

pub const MAX_VOXEL_VARIANTS: usize = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]

pub struct FaceTextureInfo {
    pub start_layer: u16,

    pub variant_count: u16,

    pub frame_count: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]

pub struct VoxelTextureMapping {
    pub side: FaceTextureInfo,

    pub top: FaceTextureInfo,

    pub bottom: FaceTextureInfo,

    pub front: FaceTextureInfo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeleothemTextureLayers {
    pub down_base: u16,
    pub down_frustum: u16,
    pub down_middle: u16,
    pub down_tip: u16,
    pub down_tip_merge: u16,
    pub up_base: u16,
    pub up_frustum: u16,
    pub up_middle: u16,
    pub up_tip: u16,
    pub up_tip_merge: u16,
}

#[derive(Resource, Clone, Debug)]

pub struct VoxelTextureRegistry {
    mappings: Arc<[Option<VoxelTextureMapping>; MAX_VOXEL_VARIANTS]>,
    speleothems: Arc<[Option<SpeleothemTextureLayers>; MAX_VOXEL_VARIANTS]>,

    pub flower_carpet_stem: Option<FaceTextureInfo>,
    pub grass_overlay_layer: u16,

    pub full_grass: bool,

    pub leaf_culling: bool,

    pub connected_textures: bool,

    pub grass_enabled: bool,

    pub grass_density: u32,
}

impl Default for VoxelTextureRegistry {
    fn default() -> Self {
        Self {
            mappings: Arc::new([None; MAX_VOXEL_VARIANTS]),
            speleothems: Arc::new([None; MAX_VOXEL_VARIANTS]),

            flower_carpet_stem: None,
            grass_overlay_layer: 0,

            full_grass: false,

            leaf_culling: false,

            connected_textures: true,

            grass_enabled: true,

            grass_density: 32,
        }
    }
}

impl VoxelTextureRegistry {
    pub fn register_multi_face(
        &mut self,

        voxel: Voxel,

        side: FaceTextureInfo,

        top: FaceTextureInfo,

        bottom: FaceTextureInfo,
    ) {
        self.register_multi_face_directional(voxel, side, top, bottom, side);
    }

    pub fn register_speleothem(&mut self, voxel: Voxel, layers: SpeleothemTextureLayers) {
        let index = voxel as usize;
        if index < MAX_VOXEL_VARIANTS {
            Arc::make_mut(&mut self.speleothems)[index] = Some(layers);
        }
    }

    pub fn get_speleothem_layers(&self, voxel: Voxel) -> Option<&SpeleothemTextureLayers> {
        self.speleothems
            .get(voxel as usize)
            .and_then(|opt| opt.as_ref())
    }

    pub fn register_multi_face_directional(
        &mut self,

        voxel: Voxel,

        side: FaceTextureInfo,

        top: FaceTextureInfo,

        bottom: FaceTextureInfo,

        front: FaceTextureInfo,
    ) {
        let index = voxel as usize;

        if index < MAX_VOXEL_VARIANTS {
            Arc::make_mut(&mut self.mappings)[index] = Some(VoxelTextureMapping {
                side,

                top,

                bottom,

                front,
            });
        }
    }

    #[inline(always)]
    pub fn get_face_texture_info(
        &self,
        voxel: Voxel,
        world_voxel: IVec3,
        direction: FaceDirection,
    ) -> (u16, u16) {
        self.get_face_texture_info_oriented(voxel, world_voxel, direction, 0)
    }

    #[inline(always)]
    pub fn get_face_texture_info_oriented(
        &self,

        voxel: Voxel,

        world_voxel: IVec3,

        direction: FaceDirection,

        orientation: u8,
    ) -> (u16, u16) {
        let Some(m) = self.mappings.get(voxel as usize).and_then(|m| *m) else {
            return (0, 1);
        };

        let face = if voxel.is_axis_aligned() {
            match orientation % 3 {
                1 => match direction {
                    FaceDirection::PositiveX => m.top,

                    FaceDirection::NegativeX => m.bottom,

                    _ => m.side,
                },

                2 => match direction {
                    FaceDirection::PositiveZ => m.top,

                    FaceDirection::NegativeZ => m.bottom,

                    _ => m.side,
                },

                _ => match direction {
                    FaceDirection::PositiveY => m.top,

                    FaceDirection::NegativeY => m.bottom,

                    _ => m.side,
                },
            }
        } else {
            let front_dir = match orientation % 4 {
                1 => FaceDirection::PositiveX,

                2 => FaceDirection::NegativeZ,

                3 => FaceDirection::NegativeX,

                _ => FaceDirection::PositiveZ,
            };

            match direction {
                FaceDirection::PositiveY => m.top,

                FaceDirection::NegativeY => m.bottom,

                d if d == front_dir && voxel.front_texture_name().is_some() => m.front,

                _ => {
                    if voxel.is_grass_soil() && self.full_grass {
                        m.top
                    } else {
                        m.side
                    }
                }
            }
        };

        if face.variant_count <= 1 {
            return (face.start_layer, face.frame_count);
        }

        let bx = world_voxel.x;

        let by = if voxel.is_double_tall_top() {
            world_voxel.y - 1
        } else {
            world_voxel.y
        };

        let bz = world_voxel.z;

        let mut h = (bx as u32).wrapping_mul(0x85EB_CA6B);

        h ^= (by as u32).wrapping_mul(0xC2B2_AE35);

        h ^= (bz as u32).wrapping_mul(0x27D4_EB2D);

        h ^= h >> 16;

        h = h.wrapping_mul(0x1656_67B1);

        h ^= h >> 13;

        let variant = (h as usize % face.variant_count as usize) as u16;

        let start = face.start_layer + variant * face.frame_count;

        (start, face.frame_count)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]

struct FaceCacheKey {
    texture_name: String,

    overlay_name: Option<String>,

    tint: Option<[u8; 4]>,
}

/// Auto-detects whether `assets/textures/blocks/` uses 16x16 or 32x32 block textures
/// so 32x32 texture packs work automatically without extra configuration.
fn detect_block_texture_resolution() -> u32 {
    const PROBE_TEXTURES: [&str; 4] = [
        "assets/textures/blocks/rock_granite.png",
        "assets/textures/blocks/soil_loam.png",
        "assets/textures/blocks/soil_grass_top.png",
        "assets/textures/blocks/wood_oak_planks.png",
    ];
    for path in PROBE_TEXTURES {
        if let Ok((w, _)) = image::image_dimensions(path) {
            return if w >= 32 { 32 } else { 16 };
        }
    }
    TEXTURE_RESOLUTION
}

pub fn build_voxel_texture_array() -> (Image, VoxelTextureRegistry) {
    build_voxel_texture_array_with_resolution(detect_block_texture_resolution())
}

pub fn build_voxel_texture_array_with_resolution(
    requested_resolution: u32,
) -> (Image, VoxelTextureRegistry) {
    let target_res = if requested_resolution >= 32 { 32 } else { 16 };
    let mut raw_layers = Vec::new();

    let mut registry = VoxelTextureRegistry::default();

    let mut current_layer: u16 = 0;

    let mut cache: std::collections::HashMap<FaceCacheKey, FaceTextureInfo> =
        std::collections::HashMap::new();

    let mut get_or_load_face = |tex_name: &str,

                                overlay_name: Option<&str>,

                                tint: Option<[f32; 4]>,

                                backup_name: &str,
                                fallback: [u8; 4],

                                layers: &mut Vec<u8>,

                                layer_counter: &mut u16|
     -> FaceTextureInfo {
        let key = FaceCacheKey {
            texture_name: tex_name.to_string(),

            overlay_name: overlay_name.map(|s| s.to_string()),

            tint: tint.map(|t| {
                [
                    (t[0] * 255.0).round().clamp(0.0, 255.0) as u8,
                    (t[1] * 255.0).round().clamp(0.0, 255.0) as u8,
                    (t[2] * 255.0).round().clamp(0.0, 255.0) as u8,
                    (t[3] * 255.0).round().clamp(0.0, 255.0) as u8,
                ]
            }),
        };

        if let Some(&info) = cache.get(&key) {
            return info;
        }

        let mut variants = load_all_variants_for(tex_name, backup_name, fallback, target_res);

        if let Some(ov_name) = overlay_name
            && let Some(overlay) =
                try_load_image(&format!("assets/textures/blocks/{ov_name}.png"), target_res)
        {
            if ov_name == "soil_grass_side_overlay" || ov_name == "rock_grass_side_overlay" {
                if let Some(overlay_frame) = overlay.frames.first() {
                    let t = tint.unwrap_or([1.0, 1.0, 1.0, 1.0]);

                    for variant in &mut variants {
                        for frame in &mut variant.frames {
                            let pixel_count = (frame.len() / 4).min(overlay_frame.len() / 4);
                            for i in 0..pixel_count {
                                let idx = i * 4;

                                let ov_a = overlay_frame[idx + 3] as f32 / 255.0;

                                if ov_a > 0.0 {
                                    let ov_r = overlay_frame[idx] as f32 * t[0];

                                    let ov_g = overlay_frame[idx + 1] as f32 * t[1];

                                    let ov_b = overlay_frame[idx + 2] as f32 * t[2];

                                    let base_r = frame[idx] as f32;

                                    let base_g = frame[idx + 1] as f32;

                                    let base_b = frame[idx + 2] as f32;

                                    frame[idx] = (base_r * (1.0 - ov_a) + ov_r * ov_a)
                                        .round()
                                        .clamp(0.0, 255.0)
                                        as u8;

                                    frame[idx + 1] = (base_g * (1.0 - ov_a) + ov_g * ov_a)
                                        .round()
                                        .clamp(0.0, 255.0)
                                        as u8;

                                    frame[idx + 2] = (base_b * (1.0 - ov_a) + ov_b * ov_a)
                                        .round()
                                        .clamp(0.0, 255.0)
                                        as u8;
                                }
                            }
                        }
                    }
                }
            } else if overlay.frames.len() > 1 {
                // Multi-frame animated overlay (e.g. Onyx and Opal glimmering over host stone)

                for variant in &mut variants {
                    let base_frame = variant
                        .frames
                        .first()
                        .cloned()
                        .unwrap_or_else(|| solid_color_texture(fallback, target_res).frames[0].clone());

                    variant.frames.clear();

                    for ov_frame in &overlay.frames {
                        let mut blended = base_frame.clone();

                        blend_single_overlay_frame(&mut blended, ov_frame);

                        variant.frames.push(blended);
                    }
                }
            } else if ov_name.ends_with("_side_overlay") {
                let ov_variants = load_all_variants_for(ov_name, ov_name, [0, 0, 0, 0], target_res);
                for (v_idx, variant) in variants.iter_mut().enumerate() {
                    if let Some(ov_var) = ov_variants.get(v_idx % ov_variants.len())
                        && let Some(ov_frame) = ov_var.frames.first()
                    {
                        for frame in &mut variant.frames {
                            blend_single_overlay_frame(frame, ov_frame);
                        }
                    }
                }
            } else if let Some(overlay_frame) = overlay.frames.first() {
                composite_overlay(&mut variants, overlay_frame);
            }
        }

        let variant_count = variants.len() as u16;

        let frame_count = variants.first().map_or(1, |v| v.frames.len() as u16);

        let start_layer = *layer_counter;

        for variant in variants {
            for frame in variant.frames {
                layers.extend_from_slice(&frame);

                *layer_counter += 1;
            }
        }

        let info = FaceTextureInfo {
            start_layer,

            variant_count,

            frame_count,
        };

        cache.insert(key, info);

        info
    };

    // Layer 0 is reserved for the engine fallback texture (null_block.png)
    let _ = get_or_load_face(
        "null_block",
        None,
        None,
        "null_block",
        [255, 0, 255, 255],
        &mut raw_layers,
        &mut current_layer,
    );

    for &voxel in &Voxel::ALL {
        // Inventory-only items (drops, crafts, tools, equipment, foods, seeds) are never
        // meshed as world blocks and use 2D sprites from assets/textures/items/ instead.
        if voxel.is_inventory_only_item() {
            continue;
        }

        let backup_tex = voxel.backup_texture_name();

        let Some(base_name) = voxel.texture_name() else {
            continue;
        };

        let side_name = voxel.side_texture_name().unwrap_or(base_name);

        let side_overlay = voxel.overlay_texture_name();

        let side_tint = if matches!(
            side_overlay,
            Some("soil_grass_side_overlay" | "rock_grass_side_overlay")
        ) {
            Some(voxel.tint_color())
        } else {
            None
        };

        let side_info = get_or_load_face(
            side_name,
            side_overlay,
            side_tint,
            backup_tex,
            voxel.fallback_color(),
            &mut raw_layers,
            &mut current_layer,
        );

        let top_info = if let Some(top_name) = voxel.top_texture_name() {
            let top_overlay = voxel
                .overlay_texture_name()
                .filter(|&o| !o.ends_with("_side_overlay"));

            get_or_load_face(
                top_name,
                top_overlay,
                None,
                backup_tex,
                voxel.fallback_color(),
                &mut raw_layers,
                &mut current_layer,
            )
        } else if voxel.side_texture_name().is_some()
            && voxel.side_texture_name() != Some(base_name)
        {
            let top_overlay = voxel
                .overlay_texture_name()
                .filter(|&o| !o.ends_with("_side_overlay"));

            get_or_load_face(
                base_name,
                top_overlay,
                None,
                backup_tex,
                voxel.fallback_color(),
                &mut raw_layers,
                &mut current_layer,
            )
        } else {
            side_info
        };

        let bottom_info = if let Some(bot_name) = voxel.bottom_texture_name() {
            if Some(bot_name) == voxel.top_texture_name()
                || (voxel.top_texture_name().is_none() && Some(bot_name) == Some(base_name))
            {
                top_info
            } else if Some(bot_name) == voxel.side_texture_name() {
                side_info
            } else {
                let bot_overlay = voxel
                    .overlay_texture_name()
                    .filter(|&o| !o.ends_with("_side_overlay"));

                get_or_load_face(
                    bot_name,
                    bot_overlay,
                    None,
                    backup_tex,
                    voxel.fallback_color(),
                    &mut raw_layers,
                    &mut current_layer,
                )
            }
        } else if voxel.side_texture_name().is_some() || voxel.top_texture_name().is_some() {
            if voxel.side_texture_name() == Some(base_name) && voxel.top_texture_name().is_none() {
                side_info
            } else {
                let bot_overlay = voxel
                    .overlay_texture_name()
                    .filter(|&o| !o.ends_with("_side_overlay"));

                get_or_load_face(
                    base_name,
                    bot_overlay,
                    None,
                    backup_tex,
                    voxel.fallback_color(),
                    &mut raw_layers,
                    &mut current_layer,
                )
            }
        } else {
            side_info
        };

        let front_info = if let Some(front_name) = voxel.front_texture_name() {
            get_or_load_face(
                front_name,
                None,
                None,
                backup_tex,
                voxel.fallback_color(),
                &mut raw_layers,
                &mut current_layer,
            )
        } else {
            side_info
        };

        registry.register_multi_face_directional(
            voxel,
            side_info,
            top_info,
            bottom_info,
            front_info,
        );
    }

    let stem_info = get_or_load_face(
        "flower_carpet_stem",
        None,
        None,
        "null_crossmesh",
        [34, 139, 34, 255],
        &mut raw_layers,
        &mut current_layer,
    );

    registry.flower_carpet_stem = Some(stem_info);

    // Register modular Speleothem texture layers
    for (voxel, prefix) in [
        (Voxel::SpeleothemKarst, "speleothem_karst"),
        (Voxel::SpeleothemCalcite, "speleothem_calcite"),
        (Voxel::SpeleothemBlueIce, "speleothem_blue_ice"),
    ] {
        let down_base = get_or_load_face(
            &format!("{}_down_base", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let down_frustum = get_or_load_face(
            &format!("{}_down_frustum", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let down_middle = get_or_load_face(
            &format!("{}_down_middle", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let down_tip = get_or_load_face(
            &format!("{}_down_tip", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let down_tip_merge = get_or_load_face(
            &format!("{}_down_tip_merge", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;

        let up_base = get_or_load_face(
            &format!("{}_up_base", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let up_frustum = get_or_load_face(
            &format!("{}_up_frustum", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let up_middle = get_or_load_face(
            &format!("{}_up_middle", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let up_tip = get_or_load_face(
            &format!("{}_up_tip", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let up_tip_merge = get_or_load_face(
            &format!("{}_up_tip_merge", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;

        registry.register_speleothem(
            voxel,
            SpeleothemTextureLayers {
                down_base,
                down_frustum,
                down_middle,
                down_tip,
                down_tip_merge,
                up_base,
                up_frustum,
                up_middle,
                up_tip,
                up_tip_merge,
            },
        );
    }

    for (voxel, prefix) in [
        (Voxel::SpeleothemSaltStraw, "speleothem_pink_salt_straw"),
        (Voxel::ObsidianSpike, "speleothem_obsidian_spike"),
    ] {
        let down_bottom = get_or_load_face(
            &format!("{}_down_bottom", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let down_middle = get_or_load_face(
            &format!("{}_down_middle", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let down_top = get_or_load_face(
            &format!("{}_down_top", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;

        let up_bottom = get_or_load_face(
            &format!("{}_up_bottom", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let up_middle = get_or_load_face(
            &format!("{}_up_middle", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;
        let up_top = get_or_load_face(
            &format!("{}_up_top", prefix),
            None,
            None,
            "null_crossmesh",
            [128, 128, 128, 255],
            &mut raw_layers,
            &mut current_layer,
        )
        .start_layer;

        registry.register_speleothem(
            voxel,
            SpeleothemTextureLayers {
                down_base: down_bottom,
                down_frustum: down_middle,
                down_middle,
                down_tip: down_top,
                down_tip_merge: down_middle,
                up_base: up_bottom,
                up_frustum: up_middle,
                up_middle,
                up_tip: up_top,
                up_tip_merge: up_middle,
            },
        );
    }

    let grass_ov = get_or_load_face(
        "colored_grass",
        None,
        None,
        "soil_grass",
        [90, 140, 50, 255],
        &mut raw_layers,
        &mut current_layer,
    );
    registry.grass_overlay_layer = grass_ov.start_layer;

    let total_layers = current_layer.max(1) as u32;

    let mut image = Image::new(
        Extent3d {
            width: target_res,

            height: target_res,

            depth_or_array_layers: total_layers,
        },
        TextureDimension::D2,
        raw_layers,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );

    image.sampler = ImageSampler::nearest();

    (image, registry)
}

#[derive(Clone, Debug)]

pub struct LoadedTexture {
    pub frames: Vec<Vec<u8>>,
}

fn blend_single_overlay_frame(frame: &mut [u8], overlay_frame: &[u8]) {
    let pixel_count = (frame.len() / 4).min(overlay_frame.len() / 4);
    for i in 0..pixel_count {
        let idx = i * 4;

        let ov_a = overlay_frame[idx + 3] as f32 / 255.0;

        if ov_a > 0.0 {
            let ov_r = overlay_frame[idx] as f32;

            let ov_g = overlay_frame[idx + 1] as f32;

            let ov_b = overlay_frame[idx + 2] as f32;

            let base_r = frame[idx] as f32;

            let base_g = frame[idx + 1] as f32;

            let base_b = frame[idx + 2] as f32;

            frame[idx] = (base_r * (1.0 - ov_a) + ov_r * ov_a)
                .round()
                .clamp(0.0, 255.0) as u8;

            frame[idx + 1] = (base_g * (1.0 - ov_a) + ov_g * ov_a)
                .round()
                .clamp(0.0, 255.0) as u8;

            frame[idx + 2] = (base_b * (1.0 - ov_a) + ov_b * ov_a)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
}

fn composite_overlay(variants: &mut [LoadedTexture], overlay_frame: &[u8]) {
    for variant in variants {
        for frame in &mut variant.frames {
            blend_single_overlay_frame(frame, overlay_frame);
        }
    }
}

fn load_all_variants_for(
    base_name: &str,
    backup_name: &str,
    fallback_color: [u8; 4],
    target_res: u32,
) -> Vec<LoadedTexture> {
    let mut variants = Vec::new();

    let unprefixed = base_name.split_once('_').map(|(_, rest)| rest);

    let mut primary_paths = vec![
        format!("assets/textures/blocks/{base_name}.png"),
        format!("assets/textures/blocks/{base_name}0.png"),
        format!("assets/textures/items/{base_name}.png"),
    ];

    if base_name.ends_with("_still") {
        let stripped = base_name.trim_end_matches("_still");

        primary_paths.push(format!("assets/textures/blocks/{stripped}.png"));
    } else if base_name.starts_with("liquid_") {
        primary_paths.insert(0, format!("assets/textures/blocks/{base_name}_still.png"));
    }

    primary_paths.push(format!("assets/textures/blocks/block_{base_name}.png"));

    primary_paths.push(format!("assets/textures/blocks/block_{base_name}0.png"));

    let mut found_primary = false;

    for path in &primary_paths {
        if let Some(data) = try_load_image(path, target_res) {
            variants.push(data);

            found_primary = true;

            break;
        }
    }

    if !found_primary && let Some(suffix) = unprefixed {
        let legacy_paths = [
            format!("assets/textures/blocks/block_{suffix}.png"),
            format!("assets/textures/blocks/block_{suffix}0.png"),
        ];

        for path in &legacy_paths {
            if let Some(data) = try_load_image(path, target_res) {
                variants.push(data);

                break;
            }
        }
    }

    if !variants.is_empty() && variants[0].frames.len() > 1 {
        // Multi-frame animation strips only use their primary animation sequence

        return variants;
    }

    for i in 1..64 {
        let mut candidate_paths = vec![
            format!("assets/textures/blocks/{base_name}{i}.png"),
            format!("assets/textures/blocks/{base_name}_{i}.png"),
            format!("assets/textures/blocks/block_{base_name}{i}.png"),
            format!("assets/textures/blocks/block_{base_name}_{i}.png"),
        ];

        if let Some(suffix) = unprefixed {
            candidate_paths.push(format!("assets/textures/blocks/block_{suffix}{i}.png"));

            candidate_paths.push(format!("assets/textures/blocks/block_{suffix}_{i}.png"));
        }

        let mut found_variant = false;

        for path in &candidate_paths {
            if let Some(data) = try_load_image(path, target_res) {
                variants.push(data);

                found_variant = true;

                break;
            }
        }

        if !found_variant {
            break;
        }
    }

    if variants.is_empty() {
        let backup_paths = [
            format!("assets/textures/blocks/{backup_name}.png"),
            "assets/textures/blocks/null_block.png".to_string(),
        ];
        for path in &backup_paths {
            if let Some(data) = try_load_image(path, target_res) {
                variants.push(data);
                break;
            }
        }
        if variants.is_empty() {
            variants.push(solid_color_texture(fallback_color, target_res));
        }
    }

    variants
}

fn try_load_image(path: &str, target_res: u32) -> Option<LoadedTexture> {
    if !Path::new(path).exists() {
        return None;
    }

    let Ok(opened) = image::open(path) else {
        return None;
    };

    let mut rgba = opened.into_rgba8();

    let width = rgba.width();

    let height = rgba.height();

    if width == 0 || height == 0 {
        return None;
    }

    if width != target_res {
        if height % width == 0 {
            let frame_count = height / width;

            let target_height = frame_count * target_res;

            rgba = image::imageops::resize(
                &rgba,
                target_res,
                target_height,
                image::imageops::FilterType::Nearest,
            );
        } else {
            warn!(
                "Texture at {} was {}x{}, expected height multiple of width {}, ignoring",
                path, width, height, width
            );

            return None;
        }
    }

    let final_height = rgba.height();

    if final_height == 0 || final_height % target_res != 0 {
        warn!(
            "Texture at {} was {}x{}, expected height multiple of {}, ignoring",
            path, width, final_height, target_res
        );

        return None;
    }

    // Cap animation frames to max 8 to respect GPU texture array layer limits

    let frame_count = ((final_height / target_res) as usize).min(8);

    let mut frames = Vec::with_capacity(frame_count);

    let frame_pixel_count = (target_res * target_res) as usize;

    let raw = rgba.into_raw();

    for f in 0..frame_count {
        let mut frame_data = Vec::with_capacity(frame_pixel_count * 4);

        let start_y = f * target_res as usize;

        for y in 0..target_res as usize {
            let row_start = ((start_y + y) * target_res as usize) * 4;

            let row_end = row_start + (target_res as usize * 4);

            frame_data.extend_from_slice(&raw[row_start..row_end]);
        }

        frames.push(frame_data);
    }

    Some(LoadedTexture { frames })
}

fn solid_color_texture(color: [u8; 4], target_res: u32) -> LoadedTexture {
    let pixel_count = (target_res * target_res) as usize;

    let mut data = Vec::with_capacity(pixel_count * 4);

    for _ in 0..pixel_count {
        data.extend_from_slice(&color);
    }

    LoadedTexture { frames: vec![data] }
}

pub const MASK_VARIANTS_PER_CATEGORY: usize = 17;
pub const MASK_CATEGORIES: [&str; 5] = ["grass", "sand", "rocks", "snow", "moss"];
pub const TOTAL_MASK_COUNT: usize = MASK_CATEGORIES.len() * MASK_VARIANTS_PER_CATEGORY; // 85

pub fn build_mask_texture_array() -> Image {
    let mut raw_data = Vec::with_capacity(
        TOTAL_MASK_COUNT * (TEXTURE_RESOLUTION * TEXTURE_RESOLUTION * 4) as usize,
    );

    for cat in MASK_CATEGORIES {
        for i in 0..MASK_VARIANTS_PER_CATEGORY {
            let path = format!("assets/textures/masks/{}{}.png", cat, i);
            if let Some(loaded) = try_load_image(&path, TEXTURE_RESOLUTION)
                && let Some(frame) = loaded.frames.first() {
                    raw_data.extend_from_slice(frame);
                    continue;
                }
            raw_data
                .extend_from_slice(&[0u8; (TEXTURE_RESOLUTION * TEXTURE_RESOLUTION * 4) as usize]);
        }
    }

    let mut image = Image::new(
        Extent3d {
            width: TEXTURE_RESOLUTION,
            height: TEXTURE_RESOLUTION,
            depth_or_array_layers: TOTAL_MASK_COUNT as u32,
        },
        TextureDimension::D2,
        raw_data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}
