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

static AUTO_MAP_COLORS: std::sync::OnceLock<[[u8; 4]; MAX_VOXEL_VARIANTS]> =
    std::sync::OnceLock::new();

/// Returns the average opaque sRGB color extracted from the voxel's loaded texture for map rendering.
#[inline(always)]
pub fn auto_voxel_map_color(voxel: Voxel) -> Option<[u8; 4]> {
    let table = AUTO_MAP_COLORS.get()?;
    let c = table.get(voxel as usize).copied()?;
    (c[3] > 0).then_some(c)
}

fn compute_layer_avg_rgba(raw_layers: &[u8], layer_idx: u16, res: u32) -> Option<[u8; 4]> {
    let px_count = (res * res) as usize;
    let byte_len = px_count * 4;
    let start = layer_idx as usize * byte_len;
    let slice = raw_layers.get(start..start + byte_len)?;
    let (mut sr, mut sg, mut sb, mut n) = (0u64, 0u64, 0u64, 0u64);
    for px in slice.as_chunks::<4>().0 {
        if px[3] >= 128 {
            sr += px[0] as u64;
            sg += px[1] as u64;
            sb += px[2] as u64;
            n += 1;
        }
    }
    if n < 4 {
        return None;
    }
    Some([(sr / n) as u8, (sg / n) as u8, (sb / n) as u8, 255])
}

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

#[derive(Clone, Copy, Debug)]
pub struct PadSideQuad {
    /// Outward face direction: 0 = -Z (North), 1 = +Z (South), 2 = -X (West), 3 = +X (East).
    pub normal_dir: u8,
    pub x0: f32,
    pub z0: f32,
    pub x1: f32,
    pub z1: f32,
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ElephantEarLayers {
    pub bottom_cross: u16,
    pub west_bottom: u16,
    pub east_bottom: u16,
    pub west_top: u16,
    pub east_top: u16,
    pub leaf_big: u16,
    pub leaf_torn: u16,
    pub leaf_small: u16,
    pub leaf_mid: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct BanyanRootLayers {
    pub base: FaceTextureInfo,
    pub middle: FaceTextureInfo,
    pub frustum: FaceTextureInfo,
    pub tip: FaceTextureInfo,
    pub tip_merge: FaceTextureInfo,
}

/// Texture infos for the 10 quadrant connection states of a 2x2 connected sheet:
/// 0=full, 1=inner, 2=_w, 3=_e, 4=_u, 5=_d, 6=_wu, 7=_eu, 8=_wd, 9=_ed.
#[derive(Clone, Copy, Debug)]
pub struct ConnectedSheetQuads {
    pub parts: [FaceTextureInfo; 10],
}

#[derive(Clone, Copy, Debug)]
pub struct ConnectedSheetLayers {
    pub algae: Option<ConnectedSheetQuads>,
    pub algae_tuft: Option<FaceTextureInfo>,
    pub moss_clump: Option<ConnectedSheetQuads>,
    pub moss_clump_tuft: Option<FaceTextureInfo>,
    pub arctic_moss_clump: Option<ConnectedSheetQuads>,
    pub arctic_moss_clump_tuft: Option<FaceTextureInfo>,
    pub lichen: Option<ConnectedSheetQuads>,
    pub lichen_sprouted: Option<FaceTextureInfo>,
    pub pondweed_mat: Option<ConnectedSheetQuads>,
    pub pondweed_mat_fronds: Option<FaceTextureInfo>,
    pub pondweed_mat_underside: Option<FaceTextureInfo>,
    pub pondweed_mat_bottom: Option<FaceTextureInfo>,
    pub pondweed_plant: Option<FaceTextureInfo>,
    pub ivy_base: Option<FaceTextureInfo>,
    pub ivy_front: Option<FaceTextureInfo>,
    pub ivy_top: Option<FaceTextureInfo>,
    pub ivy_top_front: Option<FaceTextureInfo>,
    pub ivy_flowers: Option<FaceTextureInfo>,
    pub ivy_flowers_top: Option<FaceTextureInfo>,
    pub ivy_bush: Option<FaceTextureInfo>,
}

impl ConnectedSheetLayers {
    #[inline]
    pub fn pick_variant(info: FaceTextureInfo, world_pos: IVec3, face_idx: u8) -> (u16, f32) {
        let vc = info.variant_count.max(1) as u32;
        let fc = info.frame_count.max(1);
        let h = (world_pos.x as u32)
            .wrapping_mul(73_856_093)
            .wrapping_add((world_pos.y as u32).wrapping_mul(19_349_663))
            .wrapping_add((world_pos.z as u32).wrapping_mul(83_492_791))
            .wrapping_add((face_idx as u32).wrapping_mul(0x9E37_79B9));
        let h = h ^ (h >> 15);
        let vi = (h % vc) as u16;
        (info.start_layer + vi * fc, fc as f32)
    }
}

pub const CONNECTED_GLASS_VOXELS: [Voxel; 11] = [
    Voxel::DecoGlass,
    Voxel::DecoGlassTinted,
    Voxel::DecoGlassBlue,
    Voxel::DecoGlassGreen,
    Voxel::DecoGlassOrange,
    Voxel::DecoGlassPink,
    Voxel::DecoGlassPurple,
    Voxel::DecoGlassRed,
    Voxel::DecoGlassYellow,
    Voxel::DecoGlassWhite,
    Voxel::DecoGlassBlack,
];

#[inline]
pub const fn connected_glass_index(voxel: Voxel) -> Option<usize> {
    match voxel {
        Voxel::DecoGlass => Some(0),
        Voxel::DecoGlassTinted => Some(1),
        Voxel::DecoGlassBlue => Some(2),
        Voxel::DecoGlassGreen => Some(3),
        Voxel::DecoGlassOrange => Some(4),
        Voxel::DecoGlassPink => Some(5),
        Voxel::DecoGlassPurple => Some(6),
        Voxel::DecoGlassRed => Some(7),
        Voxel::DecoGlassYellow => Some(8),
        Voxel::DecoGlassWhite => Some(9),
        Voxel::DecoGlassBlack => Some(10),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ConnectedGlassLayers {
    pub isolated: u16,
    pub interior: u16,
    pub vertical: u16,
    pub horizontal: u16,
    pub corner: u16,
}

#[derive(Resource, Clone, Debug)]

pub struct VoxelTextureRegistry {
    mappings: Arc<[Option<VoxelTextureMapping>; MAX_VOXEL_VARIANTS]>,
    speleothems: Arc<[Option<SpeleothemTextureLayers>; MAX_VOXEL_VARIANTS]>,
    bushy_leaves: Arc<[Option<FaceTextureInfo>; MAX_VOXEL_VARIANTS]>,
    pub pad_side_edges: Arc<std::collections::HashMap<u16, Vec<PadSideQuad>>>,

    pub flower_carpet_stem: Option<FaceTextureInfo>,
    pub lily_pad_roots: [Option<u16>; 2],
    pub lily_pad_lotus: [Option<u16>; 2],
    pub duckweed_roots: [Option<u16>; 2],
    pub water_lilies_stem: Option<FaceTextureInfo>,
    pub dirt_patch_overlay: Option<FaceTextureInfo>,
    pub torch_flame: Option<FaceTextureInfo>,
    pub pumpkin_growing: Option<FaceTextureInfo>,
    pub pumpkin_stem_bottom: Option<FaceTextureInfo>,
    pub watermelon_growing: Option<FaceTextureInfo>,
    pub watermelon_stem_bottom: Option<FaceTextureInfo>,
    pub bamboo_single_leaf: Option<FaceTextureInfo>,
    pub bamboo_small_leaves: Option<FaceTextureInfo>,
    pub bamboo_large_leaves: Option<FaceTextureInfo>,
    pub sugarcane_leaves: Option<FaceTextureInfo>,
    pub vine_flaps: Option<FaceTextureInfo>,
    pub elephant_ear: Option<ElephantEarLayers>,
    pub banyan_root: Option<BanyanRootLayers>,
    pub connected_sheets: Option<ConnectedSheetLayers>,
    pub connected_glass: [Option<ConnectedGlassLayers>; 11],
    pub grass_overlay_layer: u16,

    pub leaf_culling: bool,

    pub leaves_style: crate::core::LeavesStyle,

    pub connected_textures: bool,

    pub grass_enabled: bool,

    pub grass_density: u32,
}

impl Default for VoxelTextureRegistry {
    fn default() -> Self {
        Self {
            mappings: Arc::new([None; MAX_VOXEL_VARIANTS]),
            speleothems: Arc::new([None; MAX_VOXEL_VARIANTS]),
            bushy_leaves: Arc::new([None; MAX_VOXEL_VARIANTS]),
            pad_side_edges: Arc::new(std::collections::HashMap::new()),

            flower_carpet_stem: None,
            lily_pad_roots: [None; 2],
            lily_pad_lotus: [None; 2],
            duckweed_roots: [None; 2],
            water_lilies_stem: None,
            dirt_patch_overlay: None,
            torch_flame: None,
            pumpkin_growing: None,
            pumpkin_stem_bottom: None,
            watermelon_growing: None,
            watermelon_stem_bottom: None,
            bamboo_single_leaf: None,
            bamboo_small_leaves: None,
            bamboo_large_leaves: None,
            sugarcane_leaves: None,
            vine_flaps: None,
            elephant_ear: None,
            banyan_root: None,
            connected_sheets: None,
            connected_glass: [None; 11],
            grass_overlay_layer: 0,

            leaf_culling: false,

            leaves_style: crate::core::LeavesStyle::Fancy,

            connected_textures: true,

            grass_enabled: true,

            grass_density: 32,
        }
    }
}

impl VoxelTextureRegistry {
    #[inline]
    pub fn get_connected_glass(&self, voxel: Voxel) -> Option<ConnectedGlassLayers> {
        let idx = connected_glass_index(voxel)?;
        self.connected_glass[idx]
    }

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

    pub fn register_bushy_leaf(&mut self, voxel: Voxel, info: FaceTextureInfo) {
        let index = voxel as usize;
        if index < MAX_VOXEL_VARIANTS {
            Arc::make_mut(&mut self.bushy_leaves)[index] = Some(info);
        }
    }

    #[inline(always)]
    pub fn get_bushy_leaf_info(&self, voxel: Voxel, world_voxel: IVec3) -> (u16, u16) {
        let Some(face) = self.bushy_leaves.get(voxel as usize).and_then(|f| *f) else {
            return self.get_face_texture_info(voxel, world_voxel, FaceDirection::PositiveY);
        };
        if face.variant_count <= 1 {
            return (face.start_layer, face.frame_count);
        }
        let mut h = (world_voxel.x as u32).wrapping_mul(0x85EB_CA6B);
        h ^= (world_voxel.y as u32).wrapping_mul(0xC2B2_AE35);
        h ^= (world_voxel.z as u32).wrapping_mul(0x27D4_EB2D);
        h ^= h >> 16;
        let variant = (h as usize % face.variant_count as usize) as u16;
        (
            face.start_layer + variant * face.frame_count,
            face.frame_count,
        )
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
    pub fn has_mapping(&self, voxel: Voxel) -> bool {
        self.mappings.get(voxel as usize).and_then(|m| *m).is_some()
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

                _ => m.side,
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

    /// Selects the exact contextual `BanyanRoot` segment layer (`0=base`, `1=middle`, `2=frustum`,
    /// `3=tip`, `4=tip_merge`) with deterministic spatial hash variant sampling.
    pub fn get_banyan_root_layer(&self, segment: u8, world_voxel: IVec3) -> (u16, u16) {
        let Some(ref br) = self.banyan_root else {
            return (0, 1);
        };
        let face = match segment {
            0 => br.base,
            2 => br.frustum,
            3 => br.tip,
            4 => br.tip_merge,
            _ => br.middle,
        };
        if face.variant_count <= 1 {
            return (face.start_layer, face.frame_count);
        }
        let mut h = (world_voxel.x as u32).wrapping_mul(0x85EB_CA6B);
        h ^= (world_voxel.y as u32).wrapping_mul(0xC2B2_AE35);
        h ^= (world_voxel.z as u32).wrapping_mul(0x27D4_EB2D);
        h ^= h >> 16;
        h = h.wrapping_mul(0x1656_67B1);
        h ^= h >> 13;
        let variant = (h as usize % face.variant_count as usize) as u16;
        (
            face.start_layer + variant * face.frame_count,
            face.frame_count,
        )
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
    if Path::new("assets/textures/blocks/tree_oak_leaves_bushy.png").exists() {
        return 32;
    }
    const PROBE_TEXTURES: [&str; 4] = [
        "assets/textures/blocks/rock_granite.png",
        "assets/textures/blocks/soil_loam_dirt.png",
        "assets/textures/blocks/soil_grass.png",
        "assets/textures/blocks/tree_oak_planks.png",
    ];
    for path in PROBE_TEXTURES {
        if let Ok((w, _)) = image::image_dimensions(path) {
            return if w >= 32 { 32 } else { 16 };
        }
    }
    TEXTURE_RESOLUTION
}

pub struct VoxelPbrAssets {
    pub material_lut: Image,
    pub normal_array: Image,
    pub spec_array: Image,
}

/// Classifies a block texture into Hybrid PBR material preset bytes:
/// `[roughness, metallic, bump_strength, sheen_flag]` (each `0..=255`).
pub fn classify_pbr_preset(tex_name: &str) -> [u8; 4] {
    let n = tex_name.trim_start_matches("block_");
    let to_u8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;

    let (r, m, b, s) = if n.starts_with("deco_glass") || n.starts_with("deco_lamp") {
        (0.10, 0.0, 0.20, 0.94)
    } else if n.starts_with("crystal_") {
        (0.16, 0.04, 0.52, 0.88)
    } else if n.starts_with("liquid_frost_") || n.starts_with("frost_ice") {
        (0.14, 0.0, 0.28, 0.92)
    } else if n == "rock_obsidian" {
        (0.16, 0.04, 0.40, 0.86)
    } else if n.starts_with("ore_gem_") {
        (0.22, 0.06, 0.65, 0.82)
    } else if n.starts_with("ore_metal_")
        || n.starts_with("deco_iron_")
        || n == "deco_bucket_iron"
    {
        let metal_r = if n.contains("gold") || n.contains("silver") || n.contains("copper") {
            0.26
        } else {
            0.34
        };
        (metal_r, 0.78, 0.65, 0.78)
    } else if n == "organic_pearl" {
        (0.18, 0.06, 0.30, 0.88)
    } else if n.starts_with("organic_slime")
        || n.starts_with("organic_honey")
        || n.starts_with("organic_jelly")
    {
        (0.22, 0.0, 0.28, 0.70)
    } else if n.starts_with("organic_flesh") {
        (0.48, 0.0, 0.42, 0.36)
    } else if n.starts_with("ore_chem_") {
        (0.56, 0.08, 0.72, 0.25)
    } else if n.starts_with("soil_snow") {
        (0.48, 0.0, 0.22, 0.34)
    } else if n.starts_with("soil_mud") || n.starts_with("soil_clay") {
        (0.44, 0.0, 0.38, 0.52)
    } else if n.starts_with("soil_terracotta") {
        (0.66, 0.0, 0.48, 0.14)
    } else if n.starts_with("deco_candle") {
        (0.44, 0.0, 0.28, 0.34)
    } else if n.starts_with("deco_globe") {
        (0.36, 0.22, 0.48, 0.56)
    } else if n.contains("brick")
        || n.starts_with("rock_marble")
        || n.starts_with("deco_ceramic")
        || n == "deco_bucket_ceramic"
        || n.starts_with("deco_flower_pot")
        || n == "deco_gravestone"
        || n.contains("cobbl")
        || n.starts_with("deco_shingles")
        || n.starts_with("deco_path")
        || n.starts_with("organic_fossil")
        || n.starts_with("organic_bone")
    {
        let cut_r = if n.starts_with("deco_ceramic")
            || n == "deco_bucket_ceramic"
            || n.starts_with("rock_marble")
        {
            0.52
        } else {
            0.76
        };
        (cut_r, 0.0, 0.74, 0.20)
    } else if n.starts_with("rock_")
        || n.starts_with("pebble_")
        || n.starts_with("rubble_")
        || n.starts_with("spike_")
    {
        (0.86, 0.0, 0.76, 0.06)
    } else if n.starts_with("deco_plaster") {
        (0.88, 0.0, 0.36, 0.02)
    } else if (n.starts_with("tree_") && !n.contains("leaves") && !n.contains("sapling"))
        || n.starts_with("util_barrel")
        || n.starts_with("util_crate")
        || n.starts_with("util_bookshelf")
        || n == "deco_bucket_wood"
        || n.starts_with("deco_campfire")
        || n.starts_with("deco_torch")
        || n.starts_with("deco_book")
        || n == "deco_throwable_explosives"
        || n.starts_with("util_tnt")
    {
        (0.82, 0.0, 0.58, 0.04)
    } else if n.starts_with("mushroom_") {
        (0.68, 0.0, 0.30, 0.16)
    } else if n.starts_with("organic_poop") {
        (0.68, 0.0, 0.42, 0.12)
    } else if n.contains("leaves")
        || n.contains("sapling")
        || n.starts_with("vege_")
        || n.starts_with("flower_")
        || n.starts_with("crops_")
        || n.starts_with("wild_")
        || n.starts_with("aqua_")
        || n.starts_with("deco_fabric")
        || n.starts_with("deco_wool")
        || n.starts_with("deco_thatch")
        || n.starts_with("deco_wicker")
        || n.starts_with("util_hay")
        || n.starts_with("util_rice")
        || n.starts_with("util_straw")
        || n.starts_with("nest_")
        || n.starts_with("organic_fur")
        || n.starts_with("organic_cobweb")
        || n.starts_with("soil_")
    {
        let flora_b = if n.starts_with("soil_") {
            0.28
        } else if n.starts_with("deco_wool")
            || n.starts_with("deco_thatch")
            || n.starts_with("deco_wicker")
            || n.starts_with("util_hay")
            || n.starts_with("util_rice")
            || n.starts_with("util_straw")
        {
            0.24
        } else {
            0.0
        };
        (0.94, 0.0, flora_b, 0.0)
    } else {
        (0.90, 0.0, 0.24, 0.0)
    };

    [to_u8(r), to_u8(m), to_u8(b), to_u8(s)]
}

fn try_load_linear_sidecar(path: &str, target_res: u32) -> Option<Vec<u8>> {
    if !Path::new(path).exists() {
        return None;
    }
    let opened = image::open(path).ok()?;
    let mut rgba = opened.into_rgba8();
    if rgba.width() != target_res || rgba.height() != target_res {
        // Crop top tile if vertical strip, then nearest-resize to target_res
        if rgba.height() > rgba.width() {
            rgba = image::imageops::crop_imm(&rgba, 0, 0, rgba.width(), rgba.width()).to_image();
        }
        rgba = image::imageops::resize(
            &rgba,
            target_res,
            target_res,
            image::imageops::FilterType::Nearest,
        );
    }
    Some(rgba.into_raw())
}

pub fn build_voxel_texture_array() -> (Image, VoxelTextureRegistry) {
    let (img, reg, _) = build_voxel_texture_array_with_pbr_resolution(detect_block_texture_resolution());
    (img, reg)
}

pub fn build_voxel_texture_array_with_pbr() -> (Image, VoxelTextureRegistry, VoxelPbrAssets) {
    build_voxel_texture_array_with_pbr_resolution(detect_block_texture_resolution())
}

pub fn build_voxel_texture_array_with_resolution(
    requested_resolution: u32,
) -> (Image, VoxelTextureRegistry) {
    let (img, reg, _) = build_voxel_texture_array_with_pbr_resolution(requested_resolution);
    (img, reg)
}

pub fn build_voxel_texture_array_with_pbr_resolution(
    requested_resolution: u32,
) -> (Image, VoxelTextureRegistry, VoxelPbrAssets) {
    let target_res = if requested_resolution >= 32 { 32 } else { 16 };
    let mut raw_layers = Vec::new();
    let mut map_colors = [[0u8; 4]; MAX_VOXEL_VARIANTS];

    // Hybrid PBR LUT (2048x2): row 0 = preset [rough, metal, bump, sheen],
    // row 1 = 1-based sidecar array indices [norm_lo, norm_hi, spec_lo, spec_hi].
    let mut pbr_lut_row0 = vec![[230u8, 0, 0, 0]; MAX_VOXEL_VARIANTS];
    let mut pbr_lut_row1 = vec![[0u8, 0, 0, 0]; MAX_VOXEL_VARIANTS];
    let tile_px = (target_res * target_res) as usize;
    let mut pbr_normal_layers: Vec<u8> = Vec::with_capacity(tile_px * 4 * 8);
    let mut pbr_spec_layers: Vec<u8> = Vec::with_capacity(tile_px * 4 * 8);
    // Layer 0 reserved neutral entries for both sidecar arrays
    for _ in 0..tile_px {
        pbr_normal_layers.extend_from_slice(&[128, 128, 255, 255]);
        pbr_spec_layers.extend_from_slice(&[0, 0, 0, 255]);
    }
    let mut pbr_normal_count: u16 = 1;
    let mut pbr_spec_count: u16 = 1;
    let mut pbr_norm_cache: std::collections::HashMap<String, u16> =
        std::collections::HashMap::new();
    let mut pbr_spec_cache: std::collections::HashMap<String, u16> =
        std::collections::HashMap::new();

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

        // Render Liquid Tar as thick, dark, opaque pitch in-memory without altering PNG files on disk
        if tex_name.starts_with("liquid_tar") {
            for variant in &mut variants {
                for frame in &mut variant.frames {
                    for px in frame.as_chunks_mut::<4>().0 {
                        px[0] = ((px[0] as f32) * 0.58).round().clamp(0.0, 255.0) as u8;
                        px[1] = ((px[1] as f32) * 0.58).round().clamp(0.0, 255.0) as u8;
                        px[2] = ((px[2] as f32) * 0.58).round().clamp(0.0, 255.0) as u8;
                        px[3] = 255;
                    }
                }
            }
        }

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
                    let base_frame = variant.frames.first().cloned().unwrap_or_else(|| {
                        solid_color_texture(fallback, target_res).frames[0].clone()
                    });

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
        let preset = classify_pbr_preset(tex_name);

        let norm_idx = if let Some(&cached) = pbr_norm_cache.get(tex_name) {
            cached
        } else {
            let loaded =
                try_load_linear_sidecar(&format!("assets/textures/blocks/{tex_name}_n.png"), target_res)
                    .or_else(|| {
                        tex_name.strip_prefix("crystal_glinted_solid_").and_then(|rest| {
                            try_load_linear_sidecar(
                                &format!("assets/textures/blocks/crystal_solid_{rest}_n.png"),
                                target_res,
                            )
                        })
                    });
            let idx = if let Some(bytes) = loaded {
                let id = pbr_normal_count;
                pbr_normal_layers.extend_from_slice(&bytes);
                pbr_normal_count = pbr_normal_count.saturating_add(1);
                id
            } else {
                0
            };
            pbr_norm_cache.insert(tex_name.to_string(), idx);
            idx
        };

        let spec_idx = if let Some(&cached) = pbr_spec_cache.get(tex_name) {
            cached
        } else {
            let loaded =
                try_load_linear_sidecar(&format!("assets/textures/blocks/{tex_name}_s.png"), target_res)
                    .or_else(|| {
                        tex_name.strip_prefix("crystal_glinted_solid_").and_then(|rest| {
                            try_load_linear_sidecar(
                                &format!("assets/textures/blocks/crystal_solid_{rest}_s.png"),
                                target_res,
                            )
                        })
                    });
            let idx = if let Some(bytes) = loaded {
                let id = pbr_spec_count;
                pbr_spec_layers.extend_from_slice(&bytes);
                pbr_spec_count = pbr_spec_count.saturating_add(1);
                id
            } else {
                0
            };
            pbr_spec_cache.insert(tex_name.to_string(), idx);
            idx
        };

        for variant in variants {
            for frame in variant.frames {
                let li = *layer_counter as usize;
                if li < MAX_VOXEL_VARIANTS {
                    pbr_lut_row0[li] = preset;
                    pbr_lut_row1[li] = [
                        (norm_idx & 0xFF) as u8,
                        (norm_idx >> 8) as u8,
                        (spec_idx & 0xFF) as u8,
                        (spec_idx >> 8) as u8,
                    ];
                }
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

        if let Some(avg) = compute_layer_avg_rgba(&raw_layers, top_info.start_layer, target_res)
            .or_else(|| compute_layer_avg_rgba(&raw_layers, side_info.start_layer, target_res))
            && (voxel as usize) < MAX_VOXEL_VARIANTS
        {
            map_colors[voxel as usize] = avg;
        }

        // Load dedicated 32x32 dedicated 32x32 bushy leaf texture when available,
        // falling back to procedural starburst masking of the native 16x16 texture.
        if voxel.is_leaves_const() {
            let bushy_path = format!("assets/textures/blocks/{base_name}_bushy.png");
            if let Some(bushy) = try_load_image(&bushy_path, target_res) {
                let start_layer = current_layer;
                let frame_count = bushy.frames.len() as u16;
                for frame in bushy.frames {
                    raw_layers.extend_from_slice(&frame);
                    current_layer += 1;
                }
                registry.register_bushy_leaf(
                    voxel,
                    FaceTextureInfo {
                        start_layer,
                        variant_count: 1,
                        frame_count,
                    },
                );
            } else {
                let variants = load_all_variants_for(
                    base_name,
                    backup_tex,
                    voxel.fallback_color(),
                    target_res,
                );
                let start_layer = current_layer;
                let variant_count = variants.len() as u16;
                let frame_count = variants.first().map_or(1, |v| v.frames.len() as u16);
                for variant in variants {
                    for frame in variant.frames {
                        let masked = apply_bushy_leaf_mask(&frame, target_res);
                        raw_layers.extend_from_slice(&masked);
                        current_layer += 1;
                    }
                }
                registry.register_bushy_leaf(
                    voxel,
                    FaceTextureInfo {
                        start_layer,
                        variant_count,
                        frame_count,
                    },
                );
            }
        }
    }

    let grass_ov = get_or_load_face(
        "soil_grass",
        None,
        None,
        "soil_grass",
        [90, 140, 50, 255],
        &mut raw_layers,
        &mut current_layer,
    );
    registry.grass_overlay_layer = grass_ov.start_layer;

    let mut push_32x32_quadrant = |path: &str, qx: u32, qy: u32| -> Option<u16> {
        let data = load_32x32_quadrant(path, qx, qy, target_res)?;
        let layer_idx = current_layer;
        raw_layers.extend_from_slice(&data);
        current_layer += 1;
        Some(layer_idx)
    };

    registry.lily_pad_lotus = [
        push_32x32_quadrant("assets/textures/blocks/aqua_lily_pad_extra.png", 0, 0),
        push_32x32_quadrant("assets/textures/blocks/aqua_lily_pad_extra.png", 1, 0),
    ];
    registry.lily_pad_roots = [
        push_32x32_quadrant("assets/textures/blocks/aqua_lily_pad_extra.png", 0, 1),
        push_32x32_quadrant("assets/textures/blocks/aqua_lily_pad_extra.png", 1, 1),
    ];
    registry.duckweed_roots = [
        push_32x32_quadrant("assets/textures/blocks/aqua_duckweed_extra.png", 0, 1),
        push_32x32_quadrant("assets/textures/blocks/aqua_duckweed_extra.png", 1, 1),
    ];

    if Path::new("assets/textures/blocks/aqua_water_lilies_stem.png").exists() {
        registry.water_lilies_stem = Some(get_or_load_face(
            "aqua_water_lilies_stem",
            None,
            None,
            "aqua_water_lilies_stem",
            [70, 115, 40, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }

    if Path::new("assets/textures/blocks/soil_dirt_patch_overlay.png").exists() {
        registry.dirt_patch_overlay = Some(get_or_load_face(
            "soil_dirt_patch_overlay",
            None,
            None,
            "soil_dirt_patch_overlay",
            [115, 85, 58, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }

    if Path::new("assets/textures/blocks/deco_torch_fire_flame.png").exists() {
        registry.torch_flame = Some(get_or_load_face(
            "deco_torch_fire_flame",
            None,
            None,
            "deco_torch_fire_flame",
            [255, 190, 60, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }

    if Path::new("assets/textures/blocks/crops_pumpkin_growing.png").exists() {
        registry.pumpkin_growing = Some(get_or_load_face(
            "crops_pumpkin_growing",
            None,
            None,
            "crops_pumpkin_growing",
            [210, 120, 40, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }
    if Path::new("assets/textures/blocks/crops_pumpkin_stem_bottom.png").exists() {
        registry.pumpkin_stem_bottom = Some(get_or_load_face(
            "crops_pumpkin_stem_bottom",
            None,
            None,
            "crops_pumpkin_stem_bottom",
            [110, 140, 50, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }
    if Path::new("assets/textures/blocks/crops_watermelon_growing.png").exists() {
        registry.watermelon_growing = Some(get_or_load_face(
            "crops_watermelon_growing",
            None,
            None,
            "crops_watermelon_growing",
            [90, 160, 60, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }
    if Path::new("assets/textures/blocks/crops_watermelon_stem_bottom.png").exists() {
        registry.watermelon_stem_bottom = Some(get_or_load_face(
            "crops_watermelon_stem_bottom",
            None,
            None,
            "crops_watermelon_stem_bottom",
            [110, 140, 50, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }

    if Path::new("assets/textures/blocks/wild_bamboo_singleleaf.png").exists() {
        registry.bamboo_single_leaf = Some(get_or_load_face(
            "wild_bamboo_singleleaf",
            None,
            None,
            "wild_bamboo_singleleaf",
            [90, 145, 55, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }
    if Path::new("assets/textures/blocks/wild_bamboo_small_leaves.png").exists() {
        registry.bamboo_small_leaves = Some(get_or_load_face(
            "wild_bamboo_small_leaves",
            None,
            None,
            "wild_bamboo_small_leaves",
            [90, 145, 55, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }
    if Path::new("assets/textures/blocks/wild_bamboo_large_leaves.png").exists() {
        registry.bamboo_large_leaves = Some(get_or_load_face(
            "wild_bamboo_large_leaves",
            None,
            None,
            "wild_bamboo_large_leaves",
            [90, 145, 55, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }
    if Path::new("assets/textures/blocks/wild_sugar_cane_leaves.png").exists() {
        registry.sugarcane_leaves = Some(get_or_load_face(
            "wild_sugar_cane_leaves",
            None,
            None,
            "wild_sugar_cane_leaves",
            [95, 165, 65, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }
    if Path::new("assets/textures/blocks/vege_vines1.png").exists() {
        registry.vine_flaps = Some(get_or_load_face(
            "vege_vines1",
            None,
            None,
            "vege_vines1",
            [80, 120, 50, 255],
            &mut raw_layers,
            &mut current_layer,
        ));
    }

    if Path::new("assets/textures/blocks/vege_elephant_ear_bottom.png").exists() {
        let mut load_ee = |name: &str| {
            get_or_load_face(
                name,
                None,
                None,
                name,
                [145, 145, 145, 255],
                &mut raw_layers,
                &mut current_layer,
            )
            .start_layer
        };
        registry.elephant_ear = Some(ElephantEarLayers {
            bottom_cross: load_ee("vege_elephant_ear_bottom"),
            west_bottom: load_ee("vege_elephant_ear_west_bottom"),
            east_bottom: load_ee("vege_elephant_ear_east_bottom"),
            west_top: load_ee("vege_elephant_ear_west_top"),
            east_top: load_ee("vege_elephant_ear_east_top"),
            leaf_big: load_ee("vege_elephant_ear_leaf_big"),
            leaf_torn: load_ee("vege_elephant_ear_leaf_torn"),
            leaf_small: load_ee("vege_elephant_ear_leaf_small"),
            leaf_mid: load_ee("vege_elephant_ear_leaf"),
        });
    }

    if Path::new("assets/textures/blocks/tree_banyan_root_middle.png").exists() {
        let mut load_br = |name: &str| {
            get_or_load_face(
                name,
                None,
                None,
                name,
                [95, 75, 41, 255],
                &mut raw_layers,
                &mut current_layer,
            )
        };
        registry.banyan_root = Some(BanyanRootLayers {
            base: load_br("tree_banyan_root_base"),
            middle: load_br("tree_banyan_root_middle"),
            frustum: load_br("tree_banyan_root_frustum"),
            tip: load_br("tree_banyan_root_tip"),
            tip_merge: load_br("tree_banyan_root_tip_merge"),
        });
    }

    {
        let mut load_cs = |name: &str, fb: [u8; 4]| -> FaceTextureInfo {
            get_or_load_face(
                name,
                None,
                None,
                name,
                fb,
                &mut raw_layers,
                &mut current_layer,
            )
        };
        let mut load_quads = |base: &str, fb: [u8; 4]| -> ConnectedSheetQuads {
            const SUFFIXES: [&str; 10] = [
                "", "_inner", "_w", "_e", "_u", "_d", "_wu", "_eu", "_wd", "_ed",
            ];
            let mut parts = [FaceTextureInfo {
                start_layer: 0,
                variant_count: 1,
                frame_count: 1,
            }; 10];
            for (i, suf) in SUFFIXES.iter().enumerate() {
                let name = format!("{base}{suf}");
                parts[i] = load_cs(&name, fb);
            }
            ConnectedSheetQuads { parts }
        };
        let algae = Path::new("assets/textures/blocks/aqua_algae.png")
            .exists()
            .then(|| load_quads("aqua_algae", [140, 140, 140, 255]));
        let moss_clump = Path::new("assets/textures/blocks/vege_moss_clump.png")
            .exists()
            .then(|| load_quads("vege_moss_clump", [77, 92, 47, 255]));
        let arctic_moss_clump = Path::new("assets/textures/blocks/vege_arctic_moss_clump.png")
            .exists()
            .then(|| load_quads("vege_arctic_moss_clump", [181, 133, 42, 255]));
        let lichen = Path::new("assets/textures/blocks/vege_lichen.png")
            .exists()
            .then(|| load_quads("vege_lichen", [168, 180, 164, 255]));
        let pondweed_mat = Path::new("assets/textures/blocks/aqua_pondweed_mat.png")
            .exists()
            .then(|| load_quads("aqua_pondweed_mat", [88, 121, 52, 255]));
        drop(load_quads);
        let algae_tuft = Path::new("assets/textures/blocks/aqua_algae_tuft.png")
            .exists()
            .then(|| load_cs("aqua_algae_tuft", [140, 140, 140, 255]));
        let moss_clump_tuft = Path::new("assets/textures/blocks/vege_moss_clump_tuft.png")
            .exists()
            .then(|| load_cs("vege_moss_clump_tuft", [77, 92, 47, 255]));
        let arctic_moss_clump_tuft =
            Path::new("assets/textures/blocks/vege_arctic_moss_clump_tuft.png")
                .exists()
                .then(|| load_cs("vege_arctic_moss_clump_tuft", [181, 133, 42, 255]));
        let lichen_sprouted = Path::new("assets/textures/blocks/vege_lichen_sprouted.png")
            .exists()
            .then(|| load_cs("vege_lichen_sprouted", [168, 180, 164, 255]));
        let pondweed_mat_fronds = Path::new("assets/textures/blocks/aqua_pondweed_mat_fronds.png")
            .exists()
            .then(|| load_cs("aqua_pondweed_mat_fronds", [103, 125, 55, 255]));
        let pondweed_mat_underside =
            Path::new("assets/textures/blocks/aqua_pondweed_mat_underside.png")
                .exists()
                .then(|| load_cs("aqua_pondweed_mat_underside", [81, 98, 45, 255]));
        let pondweed_mat_bottom = Path::new("assets/textures/blocks/aqua_pondweed_mat_bottom.png")
            .exists()
            .then(|| load_cs("aqua_pondweed_mat_bottom", [131, 140, 78, 255]));
        let pondweed_plant = Path::new("assets/textures/blocks/aqua_pondweed_plant.png")
            .exists()
            .then(|| load_cs("aqua_pondweed_plant", [88, 121, 52, 255]));
        let ivy_base = Path::new("assets/textures/blocks/vege_ivy.png")
            .exists()
            .then(|| load_cs("vege_ivy", [52, 84, 57, 255]));
        let ivy_front = Path::new("assets/textures/blocks/vege_ivy_front.png")
            .exists()
            .then(|| load_cs("vege_ivy_front", [84, 117, 60, 255]));
        let ivy_top = Path::new("assets/textures/blocks/vege_ivy_top.png")
            .exists()
            .then(|| load_cs("vege_ivy_top", [55, 86, 57, 255]));
        let ivy_top_front = Path::new("assets/textures/blocks/vege_ivy_top_front.png")
            .exists()
            .then(|| load_cs("vege_ivy_top_front", [84, 117, 60, 255]));
        let ivy_flowers = Path::new("assets/textures/blocks/vege_ivy_flowers.png")
            .exists()
            .then(|| load_cs("vege_ivy_flowers", [171, 178, 87, 255]));
        let ivy_flowers_top = Path::new("assets/textures/blocks/vege_ivy_flowers_top.png")
            .exists()
            .then(|| load_cs("vege_ivy_flowers_top", [171, 178, 87, 255]));
        let ivy_bush = Path::new("assets/textures/blocks/vege_ivy_bush.png")
            .exists()
            .then(|| load_cs("vege_ivy_bush", [69, 101, 59, 255]));
        registry.connected_sheets = Some(ConnectedSheetLayers {
            algae,
            algae_tuft,
            moss_clump,
            moss_clump_tuft,
            arctic_moss_clump,
            arctic_moss_clump_tuft,
            lichen,
            lichen_sprouted,
            pondweed_mat,
            pondweed_mat_fronds,
            pondweed_mat_underside,
            pondweed_mat_bottom,
            pondweed_plant,
            ivy_base,
            ivy_front,
            ivy_top,
            ivy_top_front,
            ivy_flowers,
            ivy_flowers_top,
            ivy_bush,
        });
    }

    // Load compact 5-tile Connected Glass CTM sets for all 11 glass blocks (reusing each base layer as tile 0).
    for (idx, &glass_voxel) in CONNECTED_GLASS_VOXELS.iter().enumerate() {
        let Some(base_name) = glass_voxel.texture_name() else {
            continue;
        };
        if let Some(Some(glass_map)) = registry.mappings.get(glass_voxel as usize) {
            let isolated = glass_map.side.start_layer;
            let fallback = glass_voxel.fallback_color();
            let mut load_cg = |suffix: &str| {
                let name = format!("{base_name}_{suffix}");
                get_or_load_face(
                    &name,
                    None,
                    None,
                    base_name,
                    fallback,
                    &mut raw_layers,
                    &mut current_layer,
                )
                .start_layer
            };
            registry.connected_glass[idx] = Some(ConnectedGlassLayers {
                isolated,
                interior: load_cg("ctm_interior"),
                vertical: load_cg("ctm_vertical"),
                horizontal: load_cg("ctm_horizontal"),
                corner: load_cg("ctm_corner"),
            });
        }
    }

    // Build greedy-merged extruded side pixel quads for the 7 floating aquatic surface pads
    // so they render as true 1-pixel-thick 3D meshes matching their exact alpha silhouette.
    let mut pad_edges_map: std::collections::HashMap<u16, Vec<PadSideQuad>> =
        std::collections::HashMap::new();
    let res = target_res as usize;
    let r = target_res as f32;
    let layer_stride = res * res * 4;
    let is_solid_px = |layer_idx: usize, px: isize, py: isize| -> bool {
        if px < 0 || py < 0 || px >= res as isize || py >= res as isize {
            return false;
        }
        let off = layer_idx * layer_stride + (py as usize * res + px as usize) * 4 + 3;
        raw_layers.get(off).is_some_and(|&a| a > 128)
    };
    const AQUATIC_PADS: [Voxel; 6] = [
        Voxel::LilyPad,
        Voxel::Duckweed,
        Voxel::VictoriaAmazonica,
        Voxel::WaterLiliesPink,
        Voxel::WaterLiliesWhite,
        Voxel::WaterLiliesYellow,
    ];
    for pad_voxel in AQUATIC_PADS {
        if let Some(Some(mapping)) = registry.mappings.get(pad_voxel as usize) {
            let side = mapping.side;
            for v_idx in 0..side.variant_count {
                let layer_u16 = side.start_layer + v_idx * side.frame_count;
                if pad_edges_map.contains_key(&layer_u16) {
                    continue;
                }
                let layer_idx = layer_u16 as usize;
                let mut quads = Vec::new();
                // 0 = -Z (North), 1 = +Z (South): scan rows py, merge contiguous px runs
                for py in 0..res {
                    let pyi = py as isize;
                    for (normal_dir, ny, z_edge) in [
                        (0u8, pyi - 1, py as f32 / r),
                        (1u8, pyi + 1, (py + 1) as f32 / r),
                    ] {
                        let mut px = 0usize;
                        while px < res {
                            let pxi = px as isize;
                            if is_solid_px(layer_idx, pxi, pyi) && !is_solid_px(layer_idx, pxi, ny)
                            {
                                let start = px;
                                px += 1;
                                while px < res
                                    && is_solid_px(layer_idx, px as isize, pyi)
                                    && !is_solid_px(layer_idx, px as isize, ny)
                                {
                                    px += 1;
                                }
                                let u0 = start as f32 / r;
                                let u1 = px as f32 / r;
                                quads.push(PadSideQuad {
                                    normal_dir,
                                    x0: u0,
                                    z0: z_edge,
                                    x1: u1,
                                    z1: z_edge,
                                    u0,
                                    v0: (py as f32 + 0.05) / r,
                                    u1,
                                    v1: (py as f32 + 0.95) / r,
                                });
                            } else {
                                px += 1;
                            }
                        }
                    }
                }
                // 2 = -X (West), 3 = +X (East): scan cols px, merge contiguous py runs
                for px in 0..res {
                    let pxi = px as isize;
                    for (normal_dir, nx, x_edge) in [
                        (2u8, pxi - 1, px as f32 / r),
                        (3u8, pxi + 1, (px + 1) as f32 / r),
                    ] {
                        let mut py = 0usize;
                        while py < res {
                            let pyi = py as isize;
                            if is_solid_px(layer_idx, pxi, pyi) && !is_solid_px(layer_idx, nx, pyi)
                            {
                                let start = py;
                                py += 1;
                                while py < res
                                    && is_solid_px(layer_idx, pxi, py as isize)
                                    && !is_solid_px(layer_idx, nx, py as isize)
                                {
                                    py += 1;
                                }
                                let v0 = start as f32 / r;
                                let v1 = py as f32 / r;
                                quads.push(PadSideQuad {
                                    normal_dir,
                                    x0: x_edge,
                                    z0: v0,
                                    x1: x_edge,
                                    z1: v1,
                                    u0: (px as f32 + 0.05) / r,
                                    v0,
                                    u1: (px as f32 + 0.95) / r,
                                    v1,
                                });
                            } else {
                                py += 1;
                            }
                        }
                    }
                }
                pad_edges_map.insert(layer_u16, quads);
            }
        }
    }
    registry.pad_side_edges = Arc::new(pad_edges_map);

    let _ = AUTO_MAP_COLORS.get_or_init(|| map_colors);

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
        RenderAssetUsages::RENDER_WORLD,
    );

    image.sampler = ImageSampler::nearest();

    // Ensure both sidecar D2Array textures have at least 2 layers for WGPU/DX12 compatibility
    if pbr_normal_count < 2 {
        for _ in 0..tile_px {
            pbr_normal_layers.extend_from_slice(&[128, 128, 255, 255]);
        }
        pbr_normal_count = 2;
    }
    if pbr_spec_count < 2 {
        for _ in 0..tile_px {
            pbr_spec_layers.extend_from_slice(&[0, 0, 0, 255]);
        }
        pbr_spec_count = 2;
    }

    let mut lut_bytes = Vec::with_capacity(MAX_VOXEL_VARIANTS * 2 * 4);
    for px in &pbr_lut_row0 {
        lut_bytes.extend_from_slice(px);
    }
    for px in &pbr_lut_row1 {
        lut_bytes.extend_from_slice(px);
    }
    let mut material_lut = Image::new(
        Extent3d {
            width: MAX_VOXEL_VARIANTS as u32,
            height: 2,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        lut_bytes,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    material_lut.sampler = ImageSampler::nearest();

    let mut normal_array = Image::new(
        Extent3d {
            width: target_res,
            height: target_res,
            depth_or_array_layers: pbr_normal_count as u32,
        },
        TextureDimension::D2,
        pbr_normal_layers,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    normal_array.sampler = ImageSampler::nearest();

    let mut spec_array = Image::new(
        Extent3d {
            width: target_res,
            height: target_res,
            depth_or_array_layers: pbr_spec_count as u32,
        },
        TextureDimension::D2,
        pbr_spec_layers,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    spec_array.sampler = ImageSampler::nearest();

    let pbr_assets = VoxelPbrAssets {
        material_lut,
        normal_array,
        spec_array,
    };

    (image, registry, pbr_assets)
}

#[derive(Clone, Debug)]

pub struct LoadedTexture {
    pub frames: Vec<Vec<u8>>,
}

fn apply_bushy_leaf_mask(frame: &[u8], res: u32) -> Vec<u8> {
    let mut out = frame.to_vec();
    let r_f = res as f32;
    for y in 0..res {
        for x in 0..res {
            let u = ((x as f32) + 0.5) / r_f * 2.0 - 1.0;
            let v = ((y as f32) + 0.5) / r_f * 2.0 - 1.0;
            let dist = (u * u + v * v).sqrt();
            let angle = v.atan2(u);
            // Organic starburst edge (bushy canopy silhouette):
            // keeps core intact while clipping harsh 90-degree square corners into feathery tufts.
            let lobe = 0.11 * (angle * 5.0).sin() + 0.08 * (angle * 7.0 + 1.1).cos();
            let pixel_hash =
                (((x.wrapping_mul(374761393)) ^ (y.wrapping_mul(668265263))) >> 8) & 15;
            let jitter = ((pixel_hash as f32) / 15.0 - 0.5) * 0.14;
            let cutoff = 0.80 + lobe + jitter;
            if dist > cutoff {
                let idx = ((y * res + x) * 4) as usize;
                if idx + 3 < out.len() {
                    out[idx + 3] = 0;
                }
            }
        }
    }
    out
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
            // Allow `base.png`, `base2.png`, `base3.png` numbering that skips `1`.
            if i == 1 {
                continue;
            }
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

/// Extracts a native 16x16 sub-tile (qx, qy in 0..=1) from a 32x32 texture sheet
/// without downscaling the whole sheet, preserving 1-pixel root and petal detail.
fn load_32x32_quadrant(path: &str, qx: u32, qy: u32, target_res: u32) -> Option<Vec<u8>> {
    if !Path::new(path).exists() {
        return None;
    }
    let opened = image::open(path).ok()?;
    let rgba = opened.into_rgba8();
    if rgba.width() < 32 || rgba.height() < 32 {
        return None;
    }
    let mut sub = image::imageops::crop_imm(&rgba, qx * 16, qy * 16, 16, 16).to_image();
    if target_res != 16 {
        sub = image::imageops::resize(
            &sub,
            target_res,
            target_res,
            image::imageops::FilterType::Nearest,
        );
    }
    Some(sub.into_raw())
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

    // Double-width animated flow strips (e.g. 32x256, 32x512, 32x1024) contain a 2x2 tile
    // of target_res x target_res per frame. Crop the top-left tile directly instead of downscaling so
    // pixel art stays 1:1 and downward scrolling motion is preserved, striding evenly across the cycle
    // when capped at 8 GPU array layers.
    let is_double_flow_strip =
        path.contains("_flow") && width == target_res * 2 && height % width == 0;
    if is_double_flow_strip {
        let raw_frame_count = (height / width) as usize;
        let frame_count = raw_frame_count.min(8);
        let mut frames = Vec::with_capacity(frame_count);
        let frame_pixel_count = (target_res * target_res) as usize;
        let raw = rgba.into_raw();
        let row_stride = (width as usize) * 4;
        let tile_row_bytes = (target_res as usize) * 4;

        for f in 0..frame_count {
            let src_f = (f * raw_frame_count) / frame_count;
            let start_y = src_f * (width as usize);
            let mut frame_data = Vec::with_capacity(frame_pixel_count * 4);
            for y in 0..target_res as usize {
                let row_start = (start_y + y) * row_stride;
                let row_end = row_start + tile_row_bytes;
                frame_data.extend_from_slice(&raw[row_start..row_end]);
            }
            frames.push(frame_data);
        }

        return Some(LoadedTexture { frames });
    }

    // Crop Frame 0 open crown (top-left 16x16) from 32x32 Fan Worm plume sheets
    // so 1-pixel feathery filaments stay razor-sharp without downscaling loss.
    if path.contains("_fan_worm_") && path.contains("_plumes") && width == 32 && height == 32 {
        let mut sub = image::imageops::crop_imm(&rgba, 0, 0, 16, 16).to_image();
        if target_res != 16 {
            sub = image::imageops::resize(
                &sub,
                target_res,
                target_res,
                image::imageops::FilterType::Nearest,
            );
        }
        return Some(LoadedTexture {
            frames: vec![sub.into_raw()],
        });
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

    // Cap animation frames to max 8 to respect GPU texture array layer limits, striding evenly
    // across longer strips so looping remains seamless.
    let raw_frame_count = (final_height / target_res) as usize;
    let frame_count = raw_frame_count.min(8);

    let mut frames = Vec::with_capacity(frame_count);

    let frame_pixel_count = (target_res * target_res) as usize;

    let raw = rgba.into_raw();

    for f in 0..frame_count {
        let mut frame_data = Vec::with_capacity(frame_pixel_count * 4);

        let src_f = (f * raw_frame_count) / frame_count;
        let start_y = src_f * target_res as usize;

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
pub const MASK_CATEGORIES: [&str; 7] = [
    "mask_grass",
    "mask_generic_soil",
    "mask_generic_rock",
    "mask_snow",
    "mask_moss",
    "mask_arctic_moss",
    "mask_tundra_grass",
];
pub const TOTAL_MASK_COUNT: usize = MASK_CATEGORIES.len() * MASK_VARIANTS_PER_CATEGORY; // 119

pub fn build_mask_texture_array() -> Image {
    let mut raw_data = Vec::with_capacity(
        TOTAL_MASK_COUNT * (TEXTURE_RESOLUTION * TEXTURE_RESOLUTION * 4) as usize,
    );

    for cat in MASK_CATEGORIES {
        for i in 0..MASK_VARIANTS_PER_CATEGORY {
            let path = format!("assets/textures/masks/{}{}.png", cat, i);
            if let Some(loaded) = try_load_image(&path, TEXTURE_RESOLUTION)
                && let Some(frame) = loaded.frames.first()
            {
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
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}
