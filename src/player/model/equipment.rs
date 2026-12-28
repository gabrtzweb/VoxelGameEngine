use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::RenderLayers,
    image::ImageSampler,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{meshing::UvBoxBuilder, player::inventory::PlayerInventory, world::Voxel};

use super::{PIXEL_SCALE, PlayerPoseSnapshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArmorMaterialTier {
    Leather,
    Copper,
    Iron,
    Silver,
}

impl ArmorMaterialTier {
    pub const fn from_voxel(v: Voxel) -> Option<Self> {
        match v {
            Voxel::EquipLeatherHelmet
            | Voxel::EquipLeatherChestplate
            | Voxel::EquipLeatherLeggings
            | Voxel::EquipLeatherBoots
            | Voxel::EquipLeatherGloves => Some(Self::Leather),
            Voxel::EquipCopperHelmet
            | Voxel::EquipCopperChestplate
            | Voxel::EquipCopperLeggings
            | Voxel::EquipCopperBoots
            | Voxel::EquipCopperGloves => Some(Self::Copper),
            Voxel::EquipIronHelmet
            | Voxel::EquipIronChestplate
            | Voxel::EquipIronLeggings
            | Voxel::EquipIronBoots
            | Voxel::EquipIronGloves => Some(Self::Iron),
            Voxel::EquipSilverHelmet
            | Voxel::EquipSilverChestplate
            | Voxel::EquipSilverLeggings
            | Voxel::EquipSilverBoots
            | Voxel::EquipSilverGloves => Some(Self::Silver),
            _ => None,
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Leather => 0,
            Self::Copper => 1,
            Self::Iron => 2,
            Self::Silver => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CloakVariant {
    Woven = 0,
    WovenBlack = 1,
    WovenBlue = 2,
    WovenGreen = 3,
    WovenOrange = 4,
    WovenPink = 5,
    WovenPurple = 6,
    WovenRed = 7,
    WovenYellow = 8,
    Fur = 9,
    Leaf = 10,
}

impl CloakVariant {
    pub const fn from_voxel(v: Voxel) -> Option<Self> {
        match v {
            Voxel::EquipCloakWoven => Some(Self::Woven),
            Voxel::EquipCloakWovenBlack => Some(Self::WovenBlack),
            Voxel::EquipCloakWovenBlue => Some(Self::WovenBlue),
            Voxel::EquipCloakWovenGreen => Some(Self::WovenGreen),
            Voxel::EquipCloakWovenOrange => Some(Self::WovenOrange),
            Voxel::EquipCloakWovenPink => Some(Self::WovenPink),
            Voxel::EquipCloakWovenPurple => Some(Self::WovenPurple),
            Voxel::EquipCloakWovenRed => Some(Self::WovenRed),
            Voxel::EquipCloakWovenYellow => Some(Self::WovenYellow),
            Voxel::EquipCloakFur => Some(Self::Fur),
            Voxel::EquipCloakLeaf => Some(Self::Leaf),
            _ => None,
        }
    }

    pub const fn is_bulky(self) -> bool {
        matches!(self, Self::Fur | Self::Leaf)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JewelryVisual {
    Copper = 0,
    Zinc = 1,
    Iron = 2,
    Silver = 3,
    Gold = 4,
    Tungsten = 5,
    Ruby = 6,
    Sapphire = 7,
    Emerald = 8,
    Topaz = 9,
    Jade = 10,
    Diamond = 11,
}

impl JewelryVisual {
    pub const fn from_voxel(v: Voxel) -> Option<Self> {
        match v {
            Voxel::EquipNecklaceCopper | Voxel::EquipRingCopper => Some(Self::Copper),
            Voxel::EquipNecklaceZinc | Voxel::EquipRingZinc => Some(Self::Zinc),
            Voxel::EquipNecklaceIron | Voxel::EquipRingIron => Some(Self::Iron),
            Voxel::EquipNecklaceSilver | Voxel::EquipRingSilver => Some(Self::Silver),
            Voxel::EquipNecklaceGold | Voxel::EquipRingGold => Some(Self::Gold),
            Voxel::EquipNecklaceTungsten | Voxel::EquipRingTungsten => Some(Self::Tungsten),
            Voxel::EquipNecklaceRuby | Voxel::EquipRingRuby => Some(Self::Ruby),
            Voxel::EquipNecklaceSapphire | Voxel::EquipRingSapphire => Some(Self::Sapphire),
            Voxel::EquipNecklaceEmerald | Voxel::EquipRingEmerald => Some(Self::Emerald),
            Voxel::EquipNecklaceTopaz | Voxel::EquipRingTopaz => Some(Self::Topaz),
            Voxel::EquipNecklaceJade | Voxel::EquipRingJade => Some(Self::Jade),
            Voxel::EquipNecklaceDiamond | Voxel::EquipRingDiamond => Some(Self::Diamond),
            _ => None,
        }
    }

    pub const fn band_color(self) -> [f32; 4] {
        match self {
            Self::Copper | Self::Emerald => [0.82, 0.48, 0.28, 1.0],
            Self::Gold | Self::Ruby => [0.96, 0.78, 0.28, 1.0],
            Self::Iron | Self::Topaz => [0.68, 0.70, 0.74, 1.0],
            Self::Silver | Self::Diamond => [0.88, 0.92, 0.98, 1.0],
            Self::Tungsten | Self::Sapphire => [0.44, 0.46, 0.52, 1.0],
            Self::Zinc | Self::Jade => [0.76, 0.80, 0.82, 1.0],
        }
    }

    pub const fn gem_color(self) -> [f32; 4] {
        match self {
            Self::Copper => [0.94, 0.58, 0.34, 1.0],
            Self::Zinc => [0.86, 0.90, 0.92, 1.0],
            Self::Iron => [0.78, 0.82, 0.86, 1.0],
            Self::Silver => [0.94, 0.97, 1.0, 1.0],
            Self::Gold => [1.0, 0.88, 0.34, 1.0],
            Self::Tungsten => [0.56, 0.58, 0.66, 1.0],
            Self::Ruby => [0.96, 0.16, 0.24, 1.0],
            Self::Sapphire => [0.18, 0.44, 1.0, 1.0],
            Self::Emerald => [0.18, 0.88, 0.42, 1.0],
            Self::Topaz => [1.0, 0.72, 0.18, 1.0],
            Self::Jade => [0.24, 0.80, 0.54, 1.0],
            Self::Diamond => [0.78, 0.97, 1.0, 1.0],
        }
    }

    pub const fn is_gem(self) -> bool {
        matches!(
            self,
            Self::Ruby | Self::Sapphire | Self::Emerald | Self::Topaz | Self::Jade | Self::Diamond
        )
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipMeshSlot {
    Helmet,
    ChestTorso,
    ChestArmL,
    ChestArmR,
    GauntletL,
    GauntletR,
    LeggingsWaist,
    LeggingsLegL,
    LeggingsLegR,
    BootL,
    BootR,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipCloakCollar;

#[derive(Component, Clone, Copy, Debug)]
pub struct EquipCloakDrapePivot {
    pub is_world: bool,
    pub current_pitch: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipCloakDrapeMesh;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipQuiverMesh;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipNecklaceBandMesh;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipNecklacePendantRoot;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipNecklaceBezelMesh;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipNecklaceGemMesh;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipRingRoot;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipRingBandMesh;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipRingBezelMesh;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipRingGemMesh;

pub struct EquipmentRigEntities {
    pub head: Entity,
    pub torso: Entity,
    pub left_arm: Entity,
    pub right_arm: Entity,
    pub left_forearm: Option<Entity>,
    pub right_forearm: Option<Entity>,
    pub left_leg: Option<Entity>,
    pub right_leg: Option<Entity>,
    pub left_shin: Option<Entity>,
    pub right_shin: Option<Entity>,
}

#[derive(Resource)]
pub struct EquipmentRenderAssets {
    // Armor meshes
    pub helmet_mesh: Handle<Mesh>,
    pub chest_torso_mesh: Handle<Mesh>,
    pub chest_arm_l_mesh: Handle<Mesh>,
    pub chest_arm_r_mesh: Handle<Mesh>,
    pub gauntlet_l_mesh: Handle<Mesh>,
    pub gauntlet_r_mesh: Handle<Mesh>,
    pub gauntlet_lower_mesh: Handle<Mesh>,
    pub leggings_waist_mesh: Handle<Mesh>,
    pub leggings_leg_l_mesh: Handle<Mesh>,
    pub leggings_leg_r_mesh: Handle<Mesh>,
    pub leggings_thigh_l_mesh: Handle<Mesh>,
    pub leggings_thigh_r_mesh: Handle<Mesh>,
    pub leggings_shin_l_mesh: Handle<Mesh>,
    pub leggings_shin_r_mesh: Handle<Mesh>,
    pub boot_l_mesh: Handle<Mesh>,
    pub boot_r_mesh: Handle<Mesh>,
    pub boot_shin_l_mesh: Handle<Mesh>,
    pub boot_shin_r_mesh: Handle<Mesh>,

    // Distinct cloak meshes (Woven, Fur, Leaf)
    pub cloak_woven_collar_mesh: Handle<Mesh>,
    pub cloak_woven_drape_mesh: Handle<Mesh>,
    pub cloak_fur_collar_mesh: Handle<Mesh>,
    pub cloak_fur_drape_mesh: Handle<Mesh>,
    pub cloak_leaf_collar_mesh: Handle<Mesh>,
    pub cloak_leaf_drape_mesh: Handle<Mesh>,

    // Quiver meshes (equip_quiver_model.png)
    pub quiver_full_mesh: Handle<Mesh>,
    pub quiver_empty_mesh: Handle<Mesh>,

    // Sculpted textured jewelry meshes
    pub necklace_band_mesh: Handle<Mesh>,
    pub necklace_bezel_mesh: Handle<Mesh>,
    pub necklace_gem_mesh: Handle<Mesh>,
    pub ring_band_mesh: Handle<Mesh>,
    pub ring_bezel_mesh: Handle<Mesh>,
    pub ring_gem_mesh: Handle<Mesh>,

    // Materials
    pub armor_mats: [Handle<StandardMaterial>; 4],
    pub cloak_mats: [Handle<StandardMaterial>; 11],
    pub quiver_mat: Handle<StandardMaterial>,
    pub necklace_band_mats: [Handle<StandardMaterial>; 12],
    pub necklace_gem_mats: [Handle<StandardMaterial>; 12],
    pub ring_band_mats: [Handle<StandardMaterial>; 12],
    pub ring_gem_mats: [Handle<StandardMaterial>; 12],
}

fn load_nearest_tex(images: &mut Assets<Image>, rel_path: &'static str) -> Handle<Image> {
    let full_path = format!("assets/{rel_path}");
    let mut img = if let Ok(dyn_img) = image::open(&full_path) {
        let rgba = dyn_img.to_rgba8();
        let (width, height) = rgba.dimensions();
        Image::new(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            rgba.into_raw(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        )
    } else {
        warn!("Failed to load equipment texture at {full_path}, using magenta fallback");
        Image::new(
            Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            vec![255, 0, 255, 255],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        )
    };
    img.sampler = ImageSampler::nearest();
    images.add(img)
}

fn build_helmet_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Inflated slightly to sit crisply around the head & racial features without Z-fighting
    b.add_box_per_face(
        Vec3::new(9.15 * s, 9.15 * s, 9.15 * s),
        Vec3::new(0.0, 4.1 * s, 0.0),
        [
            [8.0, 8.0, 8.0, 8.0],  // front (+Z)
            [24.0, 8.0, 8.0, 8.0], // back (-Z)
            [16.0, 8.0, 8.0, 8.0], // pos_x (+X = left)
            [0.0, 8.0, 8.0, 8.0],  // neg_x (-X = right)
            [8.0, 0.0, 8.0, 8.0],  // top (+Y)
            [16.0, 0.0, 8.0, 8.0], // bottom (-Y)
        ],
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_chest_torso_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Depth 4.95px -> z = +-2.475px (strictly outside waistband +-2.36px & base torso +-2.0px)
    b.add_box_per_face(
        Vec3::new(8.85 * s, 12.4 * s, 4.95 * s),
        Vec3::new(0.0, 6.0 * s, 0.0),
        [
            [20.0, 20.0, 8.0, 12.0], // front (+Z)
            [32.0, 20.0, 8.0, 12.0], // back (-Z)
            [28.0, 20.0, 4.0, 12.0], // pos_x (+X = left)
            [16.0, 20.0, 4.0, 12.0], // neg_x (-X = right)
            [20.0, 16.0, 8.0, 4.0],  // top (+Y)
            [28.0, 16.0, 8.0, 4.0],  // bottom (-Y)
        ],
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_chest_arm_mesh(is_left: bool) -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // LeftArm horizontally mirrors U across all 6 faces (negative width flips U cleanly without
    // altering winding) so the outer shoulder pauldron texture faces outward on BOTH arms!
    let (front, back, pos_x, neg_x, top, bottom, p_front, p_back, p_pos_x, p_neg_x) = if is_left {
        (
            [48.0, 20.0, -4.0, 6.0],
            [56.0, 20.0, -4.0, 6.0],
            [44.0, 20.0, -4.0, 6.0],
            [52.0, 20.0, -4.0, 6.0],
            [48.0, 16.0, -4.0, 4.0],
            [52.0, 16.0, -4.0, 4.0],
            [48.0, 20.0, -4.0, 2.0],
            [56.0, 20.0, -4.0, 2.0],
            [44.0, 20.0, -4.0, 2.0],
            [52.0, 20.0, -4.0, 2.0],
        )
    } else {
        (
            [44.0, 20.0, 4.0, 6.0],
            [52.0, 20.0, 4.0, 6.0],
            [48.0, 20.0, 4.0, 6.0],
            [40.0, 20.0, 4.0, 6.0],
            [44.0, 16.0, 4.0, 4.0],
            [48.0, 16.0, 4.0, 4.0],
            [44.0, 20.0, 4.0, 2.0],
            [52.0, 20.0, 4.0, 2.0],
            [48.0, 20.0, 4.0, 2.0],
            [40.0, 20.0, 4.0, 2.0],
        )
    };
    b.add_box_per_face(
        Vec3::new(4.75 * s, 6.6 * s, 4.75 * s),
        Vec3::new(0.0, -3.2 * s, 0.0),
        [front, back, pos_x, neg_x, top, bottom],
        64.0,
    );
    b.add_box_per_face(
        Vec3::new(5.15 * s, 2.2 * s, 5.15 * s),
        Vec3::new(0.0, -0.95 * s, 0.0),
        [p_front, p_back, p_pos_x, p_neg_x, top, bottom],
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

#[allow(clippy::too_many_arguments)]
fn add_proportional_uv_box(
    b: &mut UvBoxBuilder,
    size_px: Vec3,
    center_px: Vec3,
    tex_x: f32,
    tex_y: f32,
    max_w: f32,
    max_h: f32,
    texels_per_px: f32,
    atlas_size: f32,
) {
    let s = PIXEL_SCALE;
    let uw = (size_px.x * texels_per_px).clamp(1.0, max_w);
    let uh = (size_px.y * texels_per_px).clamp(1.0, max_h);
    let ud_w = (size_px.z * texels_per_px).clamp(1.0, max_w);
    let ud_h = (size_px.z * texels_per_px).clamp(1.0, max_h);

    let cx = |w: f32| tex_x + (max_w - w) * 0.5;
    let cy = |h: f32| tex_y + (max_h - h) * 0.5;

    let front_back = [cx(uw), cy(uh), uw, uh];
    let sides = [cx(ud_w), cy(uh), ud_w, uh];
    let caps = [cx(uw), cy(ud_h), uw, ud_h];

    b.add_box_per_face(
        size_px * s,
        center_px * s,
        [front_back, front_back, sides, sides, caps, caps],
        atlas_size,
    );
}

fn build_gauntlet_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Extended 8.6px full forearm+gauntlet spanning y=-3.5..-12.1 (overlaps chest sleeve end at -6.5)
    b.add_box_per_face(
        Vec3::new(4.95 * s, 8.6 * s, 4.95 * s),
        Vec3::new(0.0, -7.8 * s, 0.0),
        [
            [44.0, 52.0, 4.0, 8.0], // front
            [52.0, 52.0, 4.0, 8.0], // back
            [48.0, 52.0, 4.0, 8.0], // pos_x
            [40.0, 52.0, 4.0, 8.0], // neg_x
            [44.0, 48.0, 4.0, 4.0], // top
            [48.0, 48.0, 4.0, 4.0], // bottom
        ],
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_leggings_waist_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Depth 4.72px -> z = +-2.36px: strictly outside leggings legs (+-2.23px) & inside chestplate (+-2.475px)
    b.add_box_per_face(
        Vec3::new(8.60 * s, 4.3 * s, 4.72 * s),
        Vec3::new(0.0, 2.15 * s, 0.0),
        [
            [20.0, 59.0, 8.0, 5.0],
            [32.0, 59.0, 8.0, 5.0],
            [28.0, 59.0, 4.0, 5.0],
            [16.0, 59.0, 4.0, 5.0],
            [20.0, 48.0, 8.0, 4.0],
            [28.0, 48.0, 8.0, 4.0],
        ],
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_leggings_leg_mesh(is_left: bool) -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Asymmetric non-coplanar clearances strictly OUTSIDE base leg (+-2.00*s) on BOTH inner faces
    // so brown trousers never clip through inner legs when standing or running, with zero Z-fighting!
    // RightLeg (is_left=false): x in [-2.30, +2.07], z in [-2.23, +2.23]
    // LeftLeg  (is_left=true):  x in [-2.12, +2.30], z in [-2.25, +2.25]
    let (width, cx, depth) = if is_left {
        (4.42 * s, 0.090 * s, 4.50 * s)
    } else {
        (4.37 * s, -0.115 * s, 4.46 * s)
    };
    let rects = if is_left {
        [
            [8.0, 52.0, -4.0, 12.0],
            [16.0, 52.0, -4.0, 12.0],
            [4.0, 52.0, -4.0, 12.0],
            [12.0, 52.0, -4.0, 12.0],
            [8.0, 48.0, -4.0, 4.0],
            [12.0, 48.0, -4.0, 4.0],
        ]
    } else {
        [
            [4.0, 52.0, 4.0, 12.0],
            [12.0, 52.0, 4.0, 12.0],
            [8.0, 52.0, 4.0, 12.0],
            [0.0, 52.0, 4.0, 12.0],
            [4.0, 48.0, 4.0, 4.0],
            [8.0, 48.0, 4.0, 4.0],
        ]
    };
    b.add_box_per_face(
        Vec3::new(width, 12.0 * s, depth),
        Vec3::new(cx, -6.0 * s, 0.0),
        rects,
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_gauntlet_lower_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Articulated forearm gauntlet spanning y=+1.1..-6.1 in forearm space (overlaps elbow cleanly)
    b.add_box_per_face(
        Vec3::new(4.95 * s, 7.2 * s, 4.95 * s),
        Vec3::new(0.0, -2.5 * s, 0.0),
        [
            [44.0, 52.0, 4.0, 8.0],
            [52.0, 52.0, 4.0, 8.0],
            [48.0, 52.0, 4.0, 8.0],
            [40.0, 52.0, 4.0, 8.0],
            [44.0, 48.0, 4.0, 4.0],
            [48.0, 48.0, 4.0, 4.0],
        ],
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_leggings_segment_mesh(is_left: bool, is_shin: bool) -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let (width, cx, depth) = if is_left {
        (4.42 * s, 0.090 * s, 4.50 * s)
    } else {
        (4.37 * s, -0.115 * s, 4.46 * s)
    };
    let (h_px, cy_px, uv_y, uv_h) = if is_shin {
        (7.2, -2.4, 56.8, 7.2) // overlaps knee upward (+1.2..-6.0)
    } else {
        (6.4, -3.2, 52.0, 6.4) // upper thigh (0..-6.4)
    };
    let rects = if is_left {
        [
            [8.0, uv_y, -4.0, uv_h],
            [16.0, uv_y, -4.0, uv_h],
            [4.0, uv_y, -4.0, uv_h],
            [12.0, uv_y, -4.0, uv_h],
            [8.0, 48.0, -4.0, 4.0],
            [12.0, 48.0, -4.0, 4.0],
        ]
    } else {
        [
            [4.0, uv_y, 4.0, uv_h],
            [12.0, uv_y, 4.0, uv_h],
            [8.0, uv_y, 4.0, uv_h],
            [0.0, uv_y, 4.0, uv_h],
            [4.0, 48.0, 4.0, 4.0],
            [8.0, 48.0, 4.0, 4.0],
        ]
    };
    b.add_box_per_face(
        Vec3::new(width, h_px * s, depth),
        Vec3::new(cx, cy_px * s, 0.0),
        rects,
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_boot_shin_mesh(is_left: bool) -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let (width, cx, depth) = if is_left {
        (4.62 * s, 0.150 * s, 4.88 * s)
    } else {
        (4.56 * s, -0.180 * s, 4.84 * s)
    };
    let rects = if is_left {
        [
            [8.0, 25.2, -4.0, 6.8],
            [16.0, 25.2, -4.0, 6.8],
            [4.0, 25.2, -4.0, 6.8],
            [12.0, 25.2, -4.0, 6.8],
            [8.0, 16.0, -4.0, 4.0],
            [12.0, 16.0, -4.0, 4.0],
        ]
    } else {
        [
            [4.0, 25.2, 4.0, 6.8],
            [12.0, 25.2, 4.0, 6.8],
            [8.0, 25.2, 4.0, 6.8],
            [0.0, 25.2, 4.0, 6.8],
            [4.0, 16.0, 4.0, 4.0],
            [8.0, 16.0, 4.0, 4.0],
        ]
    };
    b.add_box_per_face(
        Vec3::new(width, 6.8 * s, depth),
        Vec3::new(cx, -2.6 * s, 0.0),
        rects,
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_boot_mesh(is_left: bool) -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Asymmetric clearances strictly OUTSIDE both leggings and base leg (+-2.00*s) on inner faces.
    // RightLeg (is_left=false): x in [-2.46, +2.10], z in [-2.42, +2.42]
    // LeftLeg  (is_left=true):  x in [-2.16, +2.46], z in [-2.44, +2.44]
    let (width, cx, depth) = if is_left {
        (4.62 * s, 0.150 * s, 4.88 * s)
    } else {
        (4.56 * s, -0.180 * s, 4.84 * s)
    };
    let rects = if is_left {
        [
            [8.0, 20.0, -4.0, 12.0],
            [16.0, 20.0, -4.0, 12.0],
            [4.0, 20.0, -4.0, 12.0],
            [12.0, 20.0, -4.0, 12.0],
            [8.0, 16.0, -4.0, 4.0],
            [12.0, 16.0, -4.0, 4.0],
        ]
    } else {
        [
            [4.0, 20.0, 4.0, 12.0],
            [12.0, 20.0, 4.0, 12.0],
            [8.0, 20.0, 4.0, 12.0],
            [0.0, 20.0, 4.0, 12.0],
            [4.0, 16.0, 4.0, 4.0],
            [8.0, 16.0, 4.0, 4.0],
        ]
    };
    b.add_box_per_face(
        Vec3::new(width, 12.0 * s, depth),
        Vec3::new(cx, -6.0 * s, 0.0),
        rects,
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

// ---------------------------------------------------------------------------
// Distinct 3D Cloak Meshes: Woven (tailored cloth), Fur (Nordic berserker pelt), Leaf (druid shingles)
// ---------------------------------------------------------------------------

fn build_cloak_woven_collar_mesh() -> Mesh {
    let mut b = UvBoxBuilder::default();
    add_proportional_uv_box(
        &mut b,
        Vec3::new(9.2, 2.1, 1.5),
        Vec3::new(0.0, 11.45, -2.05),
        0.0,
        20.0,
        24.0,
        12.0,
        1.25,
        32.0,
    );
    for sign in [-1.0f32, 1.0f32] {
        add_proportional_uv_box(
            &mut b,
            Vec3::new(2.5, 2.2, 5.2),
            Vec3::new(sign * 3.55, 11.35, -0.1),
            0.0,
            20.0,
            24.0,
            12.0,
            1.25,
            32.0,
        );
        add_proportional_uv_box(
            &mut b,
            Vec3::new(1.8, 1.6, 0.9),
            Vec3::new(sign * 2.55, 10.95, 2.4),
            10.0,
            24.0,
            4.0,
            4.0,
            1.25,
            32.0,
        );
    }
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_cloak_woven_drape_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    b.add_box_per_face(
        Vec3::new(9.2 * s, 14.8 * s, 0.65 * s),
        Vec3::new(0.0, -7.4 * s, -0.35 * s),
        [
            [12.0, 0.0, 12.0, 20.0], // front (+Z, inner lining)
            [0.0, 0.0, 12.0, 20.0],  // back (-Z, outer cape)
            [24.0, 0.0, 1.0, 20.0],  // pos_x edge
            [24.0, 0.0, 1.0, 20.0],  // neg_x edge
            [26.0, 0.0, 6.0, 1.0],   // top cap
            [26.0, 6.0, 6.0, 1.0],   // bottom hem
        ],
        32.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_cloak_fur_collar_mesh() -> Mesh {
    let mut b = UvBoxBuilder::default();
    // Heavy Nordic berserker shoulder ruff wrapping back & broad shoulders
    add_proportional_uv_box(
        &mut b,
        Vec3::new(11.4, 3.1, 2.6),
        Vec3::new(0.0, 11.45, -1.9),
        0.0,
        20.0,
        24.0,
        12.0,
        1.25,
        32.0,
    );
    // Upper raised shaggy ridge behind neck
    add_proportional_uv_box(
        &mut b,
        Vec3::new(9.6, 2.0, 2.0),
        Vec3::new(0.0, 12.6, -2.1),
        0.0,
        20.0,
        24.0,
        12.0,
        1.25,
        32.0,
    );
    for sign in [-1.0f32, 1.0f32] {
        // Broad plush shoulder bolsters
        add_proportional_uv_box(
            &mut b,
            Vec3::new(3.6, 3.2, 6.2),
            Vec3::new(sign * 4.35, 11.1, -0.05),
            0.0,
            20.0,
            24.0,
            12.0,
            1.25,
            32.0,
        );
        // Hanging shaggy front-chest pelt lapels (open center keeps armor/necklace visible!)
        add_proportional_uv_box(
            &mut b,
            Vec3::new(2.7, 4.2, 1.5),
            Vec3::new(sign * 3.15, 9.7, 2.35),
            0.0,
            20.0,
            24.0,
            12.0,
            1.25,
            32.0,
        );
        // Outer shoulder fur fringe tuft
        add_proportional_uv_box(
            &mut b,
            Vec3::new(1.5, 2.8, 4.8),
            Vec3::new(sign * 6.0, 9.9, -0.3),
            0.0,
            20.0,
            24.0,
            12.0,
            1.25,
            32.0,
        );
    }
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_cloak_fur_drape_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let full_faces = [
        [12.0, 0.0, 12.0, 20.0],
        [0.0, 0.0, 12.0, 20.0],
        [24.0, 0.0, 1.0, 20.0],
        [24.0, 0.0, 1.0, 20.0],
        [26.0, 0.0, 6.0, 1.0],
        [26.0, 6.0, 6.0, 1.0],
    ];
    // Main thick pelt drape
    b.add_box_per_face(
        Vec3::new(10.0 * s, 14.2 * s, 1.0 * s),
        Vec3::new(0.0, -7.1 * s, -0.5 * s),
        full_faces,
        32.0,
    );
    // Thick upper pelt overhang cascading across upper back
    b.add_box_per_face(
        Vec3::new(10.8 * s, 5.4 * s, 0.9 * s),
        Vec3::new(0.0, -2.5 * s, -1.05 * s),
        [
            [12.0, 0.0, 12.0, 8.0],
            [0.0, 0.0, 12.0, 8.0],
            [24.0, 0.0, 1.0, 8.0],
            [24.0, 0.0, 1.0, 8.0],
            [26.0, 0.0, 6.0, 1.0],
            [26.0, 6.0, 6.0, 1.0],
        ],
        32.0,
    );
    // Mid-back shaggy pelage step
    b.add_box_per_face(
        Vec3::new(9.2 * s, 5.0 * s, 0.65 * s),
        Vec3::new(0.0, -7.6 * s, -1.1 * s),
        [
            [12.0, 8.0, 12.0, 8.0],
            [0.0, 8.0, 12.0, 8.0],
            [24.0, 8.0, 1.0, 8.0],
            [24.0, 8.0, 1.0, 8.0],
            [26.0, 0.0, 6.0, 1.0],
            [26.0, 6.0, 6.0, 1.0],
        ],
        32.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_cloak_leaf_collar_mesh() -> Mesh {
    let mut b = UvBoxBuilder::default();
    // Shingled druid leaf mantle wrapping back & shoulders
    add_proportional_uv_box(
        &mut b,
        Vec3::new(10.6, 2.3, 1.8),
        Vec3::new(0.0, 11.45, -2.0),
        0.0,
        20.0,
        24.0,
        12.0,
        1.25,
        32.0,
    );
    // Lower back leaf shingle row stepping outward
    add_proportional_uv_box(
        &mut b,
        Vec3::new(11.0, 2.2, 1.1),
        Vec3::new(0.0, 9.7, -2.55),
        0.0,
        20.0,
        24.0,
        12.0,
        1.25,
        32.0,
    );
    for sign in [-1.0f32, 1.0f32] {
        // Overlapping fanned shoulder leaf plates
        add_proportional_uv_box(
            &mut b,
            Vec3::new(3.2, 2.0, 5.6),
            Vec3::new(sign * 3.9, 11.4, -0.1),
            0.0,
            20.0,
            24.0,
            12.0,
            1.25,
            32.0,
        );
        // Outer cascading shoulder leaf shingle
        add_proportional_uv_box(
            &mut b,
            Vec3::new(2.0, 2.6, 4.6),
            Vec3::new(sign * 5.2, 10.1, -0.25),
            0.0,
            20.0,
            24.0,
            12.0,
            1.25,
            32.0,
        );
        // Front collarbone leaf clasps (leaves chest center open)
        add_proportional_uv_box(
            &mut b,
            Vec3::new(2.1, 2.4, 1.0),
            Vec3::new(sign * 2.85, 10.5, 2.35),
            0.0,
            20.0,
            24.0,
            12.0,
            1.25,
            32.0,
        );
    }
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_cloak_leaf_drape_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // 3 tiered overlapping 3D leaf-frond panels stepping slightly outward in -Z for crisp silhouette depth!
    // Top wide tier
    b.add_box_per_face(
        Vec3::new(10.6 * s, 6.2 * s, 0.72 * s),
        Vec3::new(0.0, -3.0 * s, -0.65 * s),
        [
            [12.0, 0.0, 12.0, 10.0],
            [0.0, 0.0, 12.0, 10.0],
            [24.0, 0.0, 1.0, 10.0],
            [24.0, 0.0, 1.0, 10.0],
            [26.0, 0.0, 6.0, 1.0],
            [26.0, 6.0, 6.0, 1.0],
        ],
        32.0,
    );
    // Mid shingled tier
    b.add_box_per_face(
        Vec3::new(9.6 * s, 6.6 * s, 0.68 * s),
        Vec3::new(0.0, -7.8 * s, -0.45 * s),
        [
            [12.0, 5.0, 12.0, 11.0],
            [0.0, 5.0, 12.0, 11.0],
            [24.0, 5.0, 1.0, 11.0],
            [24.0, 5.0, 1.0, 11.0],
            [26.0, 0.0, 6.0, 1.0],
            [26.0, 6.0, 6.0, 1.0],
        ],
        32.0,
    );
    // Lower tapering druid V-point tier
    b.add_box_per_face(
        Vec3::new(7.4 * s, 6.8 * s, 0.62 * s),
        Vec3::new(0.0, -12.6 * s, -0.25 * s),
        [
            [12.0, 10.0, 12.0, 10.0],
            [0.0, 10.0, 12.0, 10.0],
            [24.0, 10.0, 1.0, 10.0],
            [24.0, 10.0, 1.0, 10.0],
            [26.0, 0.0, 6.0, 1.0],
            [26.0, 6.0, 6.0, 1.0],
        ],
        32.0,
    );
    // Subtle raised diagonal wing fronds on upper back
    for sign in [-1.0f32, 1.0f32] {
        b.add_box_per_face(
            Vec3::new(4.2 * s, 5.0 * s, 0.55 * s),
            Vec3::new(sign * 3.1 * s, -5.2 * s, -1.05 * s),
            [
                [12.0, 2.0, 6.0, 8.0],
                [0.0, 2.0, 6.0, 8.0],
                [24.0, 2.0, 1.0, 8.0],
                [24.0, 2.0, 1.0, 8.0],
                [26.0, 0.0, 6.0, 1.0],
                [26.0, 6.0, 6.0, 1.0],
            ],
            32.0,
        );
    }
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

// ---------------------------------------------------------------------------
// Excalibur Supplementaries 3D Quiver (exact 16x16 equip_quiver_model.png UVs)
// ---------------------------------------------------------------------------

fn build_quiver_mesh(with_arrows: bool) -> Mesh {
    let s = PIXEL_SCALE;
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let push_box = |positions: &mut Vec<[f32; 3]>,
                    normals: &mut Vec<[f32; 3]>,
                    uvs: &mut Vec<[f32; 2]>,
                    indices: &mut Vec<u32>,
                    size: Vec3,
                    center: Vec3,
                    rects: [[f32; 4]; 6]| {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let (x0, x1) = (center.x - hx, center.x + hx);
        let (y0, y1) = (center.y - hy, center.y + hy);
        let (z0, z1) = (center.z - hz, center.z + hz);
        let faces: [([f32; 3], [[f32; 3]; 4], [f32; 4]); 6] = [
            (
                [0.0, 0.0, 1.0],
                [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
                rects[0],
            ),
            (
                [0.0, 0.0, -1.0],
                [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
                rects[1],
            ),
            (
                [1.0, 0.0, 0.0],
                [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
                rects[2],
            ),
            (
                [-1.0, 0.0, 0.0],
                [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
                rects[3],
            ),
            (
                [0.0, 1.0, 0.0],
                [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
                rects[4],
            ),
            (
                [0.0, -1.0, 0.0],
                [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
                rects[5],
            ),
        ];
        for (normal, verts, rect) in faces {
            let base = positions.len() as u32;
            let u0 = rect[0] / 16.0;
            let v0 = rect[1] / 16.0;
            let u1 = (rect[0] + rect[2]) / 16.0;
            let v1 = (rect[1] + rect[3]) / 16.0;
            positions.extend_from_slice(&verts);
            normals.extend_from_slice(&[normal; 4]);
            uvs.extend_from_slice(&[[u0, v1], [u1, v1], [u1, v0], [u0, v0]]);
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    };

    // Main leather quiver body mapped to exact Supplementaries 16x16 UVs
    push_box(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        Vec3::new(3.1 * s, 10.6 * s, 4.0 * s),
        Vec3::ZERO,
        [
            [3.0, 7.0, 2.0, 9.0], // front (+Z)
            [8.0, 7.0, 2.0, 9.0], // back (-Z)
            [5.0, 7.0, 3.0, 9.0], // pos_x (+X)
            [0.0, 7.0, 3.0, 9.0], // neg_x (-X)
            [3.0, 4.0, 2.0, 3.0], // top (+Y)
            [5.0, 4.0, 2.0, 3.0], // bottom (-Y)
        ],
    );

    if with_arrows {
        // Two crossed diagonal arrow fletching quads (+-45 deg around Y) mapped to [11, 0, 5, 4]
        let hw = 3.0 * s;
        let hh = 2.35 * s;
        let cy = 7.45 * s;
        let u0 = 11.0 / 16.0;
        let v0 = 0.0 / 16.0;
        let u1 = 1.0;
        let v1 = 4.0 / 16.0;
        for angle in [std::f32::consts::FRAC_PI_4, -std::f32::consts::FRAC_PI_4] {
            let (sa, ca) = angle.sin_cos();
            let base = positions.len() as u32;
            let p0 = [-hw * ca, cy - hh, -hw * sa];
            let p1 = [hw * ca, cy - hh, hw * sa];
            let p2 = [hw * ca, cy + hh, hw * sa];
            let p3 = [-hw * ca, cy + hh, -hw * sa];
            let n = [-sa, 0.0, ca];
            positions.extend_from_slice(&[p0, p1, p2, p3]);
            normals.extend_from_slice(&[n; 4]);
            uvs.extend_from_slice(&[[u0, v1], [u1, v1], [u1, v0], [u0, v0]]);
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

// ---------------------------------------------------------------------------
// Sculpted Textured 3D Necklaces & Rings (equip_necklace_model.png / equip_ring_model.png 32x32)
// ---------------------------------------------------------------------------

fn build_necklace_band_mesh() -> Mesh {
    let mut b = UvBoxBuilder::default();
    // Sleek contoured metallic chain collar wrapping neck base (y=11.78*s) with proportional UVs
    add_proportional_uv_box(
        &mut b,
        Vec3::new(4.8, 0.42, 0.42),
        Vec3::new(0.0, 11.78, 2.24),
        0.0,
        0.0,
        16.0,
        16.0,
        2.0,
        32.0,
    );
    add_proportional_uv_box(
        &mut b,
        Vec3::new(4.8, 0.42, 0.42),
        Vec3::new(0.0, 11.78, -2.24),
        0.0,
        0.0,
        16.0,
        16.0,
        2.0,
        32.0,
    );
    add_proportional_uv_box(
        &mut b,
        Vec3::new(0.42, 0.42, 4.8),
        Vec3::new(2.24, 11.78, 0.0),
        0.0,
        0.0,
        16.0,
        16.0,
        2.0,
        32.0,
    );
    add_proportional_uv_box(
        &mut b,
        Vec3::new(0.42, 0.42, 4.8),
        Vec3::new(-2.24, 11.78, 0.0),
        0.0,
        0.0,
        16.0,
        16.0,
        2.0,
        32.0,
    );
    // Slim front V-drop chain
    add_proportional_uv_box(
        &mut b,
        Vec3::new(0.36, 1.50, 0.36),
        Vec3::new(0.90, 10.85, 2.28),
        0.0,
        0.0,
        16.0,
        16.0,
        2.0,
        32.0,
    );
    add_proportional_uv_box(
        &mut b,
        Vec3::new(0.36, 1.50, 0.36),
        Vec3::new(-0.90, 10.85, 2.28),
        0.0,
        0.0,
        16.0,
        16.0,
        2.0,
        32.0,
    );
    add_proportional_uv_box(
        &mut b,
        Vec3::new(1.80, 0.36, 0.36),
        Vec3::new(0.0, 10.15, 2.28),
        0.0,
        0.0,
        16.0,
        16.0,
        2.0,
        32.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_necklace_bezel_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Delicate engraved amulet bezel frame (front/back full bezel, thin edge strips on sides)
    let front_back = [16.0, 0.0, 16.0, 16.0];
    let edge_v = [16.0, 0.0, 2.0, 16.0];
    let edge_h = [16.0, 0.0, 16.0, 2.0];
    b.add_box_per_face(
        Vec3::new(1.32 * s, 1.52 * s, 0.36 * s),
        Vec3::ZERO,
        [front_back, front_back, edge_v, edge_v, edge_h, edge_h],
        32.0,
    );
    // Tiny bail loop connecting to the V-drop
    add_proportional_uv_box(
        &mut b,
        Vec3::new(0.48, 0.48, 0.38),
        Vec3::new(0.0, 0.88, 0.0),
        0.0,
        0.0,
        16.0,
        16.0,
        2.0,
        32.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_necklace_gem_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Protruding faceted gemstone seated inside the amulet bezel
    let front_back = [0.0, 16.0, 16.0, 16.0];
    let edge_v = [0.0, 16.0, 2.0, 16.0];
    let edge_h = [0.0, 16.0, 16.0, 2.0];
    b.add_box_per_face(
        Vec3::new(0.86 * s, 1.06 * s, 0.38 * s),
        Vec3::new(0.0, 0.0, 0.16 * s),
        [front_back, front_back, edge_v, edge_v, edge_h, edge_h],
        32.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_ring_band_mesh() -> Mesh {
    let mut b = UvBoxBuilder::default();
    // Sleek single slim wrist-band with proportional UVs (no chunky stacked rims!)
    add_proportional_uv_box(
        &mut b,
        Vec3::new(4.32, 0.62, 4.32),
        Vec3::ZERO,
        0.0,
        0.0,
        16.0,
        16.0,
        2.0,
        32.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_ring_bezel_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Delicate metallic bezel mount on outer face (-X) of right wrist (shown ONLY on gem rings)
    let outer_face = [16.0, 0.0, 16.0, 16.0];
    let edge_v = [16.0, 0.0, 2.0, 16.0];
    let edge_h = [16.0, 0.0, 16.0, 2.0];
    b.add_box_per_face(
        Vec3::new(0.38 * s, 0.92 * s, 0.92 * s),
        Vec3::new(-2.22 * s, 0.0, 0.0),
        [edge_v, edge_v, outer_face, outer_face, edge_h, edge_h],
        32.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_ring_gem_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Protruding faceted gemstone seated in the bezel (shown ONLY on gem rings)
    let outer_face = [0.0, 16.0, 16.0, 16.0];
    let edge_v = [0.0, 16.0, 2.0, 16.0];
    let edge_h = [0.0, 16.0, 16.0, 2.0];
    b.add_box_per_face(
        Vec3::new(0.34 * s, 0.64 * s, 0.64 * s),
        Vec3::new(-2.34 * s, 0.0, 0.0),
        [edge_v, edge_v, outer_face, outer_face, edge_h, edge_h],
        32.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

pub fn init_equipment_render_assets(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let armor_specs: [(&'static str, f32, f32); 4] = [
        ("textures/entity/armor/equip_armor_leather.png", 0.90, 0.0),
        ("textures/entity/armor/equip_armor_copper.png", 0.36, 0.78),
        ("textures/entity/armor/equip_armor_iron.png", 0.30, 0.86),
        ("textures/entity/armor/equip_armor_silver.png", 0.22, 0.92),
    ];
    let armor_mats = armor_specs.map(|(path, rough, metal)| {
        let tex = load_nearest_tex(&mut images, path);
        materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tex),
            alpha_mode: AlphaMode::Mask(0.5),
            perceptual_roughness: rough,
            metallic: metal,
            reflectance: 0.35,
            cull_mode: None,
            ..default()
        })
    });

    let cloak_paths: [&'static str; 11] = [
        "textures/entity/cloaks/equip_cloak_woven.png",
        "textures/entity/cloaks/equip_cloak_woven_black.png",
        "textures/entity/cloaks/equip_cloak_woven_blue.png",
        "textures/entity/cloaks/equip_cloak_woven_green.png",
        "textures/entity/cloaks/equip_cloak_woven_orange.png",
        "textures/entity/cloaks/equip_cloak_woven_pink.png",
        "textures/entity/cloaks/equip_cloak_woven_purple.png",
        "textures/entity/cloaks/equip_cloak_woven_red.png",
        "textures/entity/cloaks/equip_cloak_woven_yellow.png",
        "textures/entity/cloaks/equip_cloak_fur.png",
        "textures/entity/cloaks/equip_cloak_leaf.png",
    ];
    let cloak_mats = cloak_paths.map(|path| {
        let tex = load_nearest_tex(&mut images, path);
        materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tex),
            alpha_mode: AlphaMode::Mask(0.5),
            perceptual_roughness: 0.94,
            reflectance: 0.06,
            cull_mode: None,
            ..default()
        })
    });

    let quiver_tex = load_nearest_tex(&mut images, "textures/entity/equip_quiver_model.png");
    let quiver_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(quiver_tex),
        alpha_mode: AlphaMode::Mask(0.5),
        perceptual_roughness: 0.88,
        reflectance: 0.14,
        cull_mode: None,
        ..default()
    });

    let necklace_tex = load_nearest_tex(&mut images, "textures/entity/equip_necklace_model.png");
    let ring_tex = load_nearest_tex(&mut images, "textures/entity/equip_ring_model.png");

    let all_jewelry = [
        JewelryVisual::Copper,
        JewelryVisual::Zinc,
        JewelryVisual::Iron,
        JewelryVisual::Silver,
        JewelryVisual::Gold,
        JewelryVisual::Tungsten,
        JewelryVisual::Ruby,
        JewelryVisual::Sapphire,
        JewelryVisual::Emerald,
        JewelryVisual::Topaz,
        JewelryVisual::Jade,
        JewelryVisual::Diamond,
    ];
    let necklace_band_mats = all_jewelry.map(|j| {
        let c = j.band_color();
        materials.add(StandardMaterial {
            base_color: Color::linear_rgba(c[0], c[1], c[2], c[3]),
            base_color_texture: Some(necklace_tex.clone()),
            metallic: 0.82,
            perceptual_roughness: 0.30,
            cull_mode: None,
            ..default()
        })
    });
    let necklace_gem_mats = all_jewelry.map(|j| {
        let c = j.gem_color();
        materials.add(StandardMaterial {
            base_color: Color::linear_rgba(c[0], c[1], c[2], c[3]),
            base_color_texture: Some(necklace_tex.clone()),
            metallic: if j.is_gem() { 0.18 } else { 0.86 },
            perceptual_roughness: if j.is_gem() { 0.14 } else { 0.24 },
            reflectance: if j.is_gem() { 0.88 } else { 0.48 },
            cull_mode: None,
            ..default()
        })
    });
    let ring_band_mats = all_jewelry.map(|j| {
        let c = j.band_color();
        materials.add(StandardMaterial {
            base_color: Color::linear_rgba(c[0], c[1], c[2], c[3]),
            base_color_texture: Some(ring_tex.clone()),
            metallic: 0.82,
            perceptual_roughness: 0.30,
            cull_mode: None,
            ..default()
        })
    });
    let ring_gem_mats = all_jewelry.map(|j| {
        let c = j.gem_color();
        materials.add(StandardMaterial {
            base_color: Color::linear_rgba(c[0], c[1], c[2], c[3]),
            base_color_texture: Some(ring_tex.clone()),
            metallic: if j.is_gem() { 0.18 } else { 0.86 },
            perceptual_roughness: if j.is_gem() { 0.14 } else { 0.24 },
            reflectance: if j.is_gem() { 0.88 } else { 0.48 },
            cull_mode: None,
            ..default()
        })
    });

    commands.insert_resource(EquipmentRenderAssets {
        helmet_mesh: meshes.add(build_helmet_mesh()),
        chest_torso_mesh: meshes.add(build_chest_torso_mesh()),
        chest_arm_l_mesh: meshes.add(build_chest_arm_mesh(true)),
        chest_arm_r_mesh: meshes.add(build_chest_arm_mesh(false)),
        gauntlet_l_mesh: meshes.add(build_gauntlet_mesh()),
        gauntlet_r_mesh: meshes.add(build_gauntlet_mesh()),
        gauntlet_lower_mesh: meshes.add(build_gauntlet_lower_mesh()),
        leggings_waist_mesh: meshes.add(build_leggings_waist_mesh()),
        leggings_leg_l_mesh: meshes.add(build_leggings_leg_mesh(true)),
        leggings_leg_r_mesh: meshes.add(build_leggings_leg_mesh(false)),
        leggings_thigh_l_mesh: meshes.add(build_leggings_segment_mesh(true, false)),
        leggings_thigh_r_mesh: meshes.add(build_leggings_segment_mesh(false, false)),
        leggings_shin_l_mesh: meshes.add(build_leggings_segment_mesh(true, true)),
        leggings_shin_r_mesh: meshes.add(build_leggings_segment_mesh(false, true)),
        boot_l_mesh: meshes.add(build_boot_mesh(true)),
        boot_r_mesh: meshes.add(build_boot_mesh(false)),
        boot_shin_l_mesh: meshes.add(build_boot_shin_mesh(true)),
        boot_shin_r_mesh: meshes.add(build_boot_shin_mesh(false)),
        cloak_woven_collar_mesh: meshes.add(build_cloak_woven_collar_mesh()),
        cloak_woven_drape_mesh: meshes.add(build_cloak_woven_drape_mesh()),
        cloak_fur_collar_mesh: meshes.add(build_cloak_fur_collar_mesh()),
        cloak_fur_drape_mesh: meshes.add(build_cloak_fur_drape_mesh()),
        cloak_leaf_collar_mesh: meshes.add(build_cloak_leaf_collar_mesh()),
        cloak_leaf_drape_mesh: meshes.add(build_cloak_leaf_drape_mesh()),
        quiver_full_mesh: meshes.add(build_quiver_mesh(true)),
        quiver_empty_mesh: meshes.add(build_quiver_mesh(false)),
        necklace_band_mesh: meshes.add(build_necklace_band_mesh()),
        necklace_bezel_mesh: meshes.add(build_necklace_bezel_mesh()),
        necklace_gem_mesh: meshes.add(build_necklace_gem_mesh()),
        ring_band_mesh: meshes.add(build_ring_band_mesh()),
        ring_bezel_mesh: meshes.add(build_ring_bezel_mesh()),
        ring_gem_mesh: meshes.add(build_ring_gem_mesh()),
        armor_mats,
        cloak_mats,
        quiver_mat,
        necklace_band_mats,
        necklace_gem_mats,
        ring_band_mats,
        ring_gem_mats,
    });
}

fn spawn_child_mesh(
    commands: &mut Commands,
    parent: Entity,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    transform: Transform,
    layer: Option<&RenderLayers>,
    extra: impl Bundle,
) -> Entity {
    let mut ec = commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        NotShadowCaster,
        transform,
        Visibility::Hidden,
        extra,
    ));
    if let Some(l) = layer {
        ec.insert(l.clone());
    }
    let id = ec.id();
    commands.entity(parent).add_child(id);
    id
}

pub fn spawn_rig_equipment_children(
    commands: &mut Commands,
    assets: &EquipmentRenderAssets,
    rig: EquipmentRigEntities,
    layer: Option<RenderLayers>,
    is_world_rig: bool,
) {
    let s = PIXEL_SCALE;
    let default_armor = assets.armor_mats[0].clone();
    let default_cloak = assets.cloak_mats[0].clone();
    let default_nband = assets.necklace_band_mats[0].clone();
    let default_ngem = assets.necklace_gem_mats[0].clone();
    let default_rband = assets.ring_band_mats[0].clone();
    let default_rgem = assets.ring_gem_mats[0].clone();
    let lref = layer.as_ref();

    // Helmet on Head
    spawn_child_mesh(
        commands,
        rig.head,
        assets.helmet_mesh.clone(),
        default_armor.clone(),
        Transform::IDENTITY,
        lref,
        EquipMeshSlot::Helmet,
    );

    // Chestplate torso + Leggings waist on Torso
    spawn_child_mesh(
        commands,
        rig.torso,
        assets.chest_torso_mesh.clone(),
        default_armor.clone(),
        Transform::IDENTITY,
        lref,
        EquipMeshSlot::ChestTorso,
    );
    spawn_child_mesh(
        commands,
        rig.torso,
        assets.leggings_waist_mesh.clone(),
        default_armor.clone(),
        Transform::IDENTITY,
        lref,
        EquipMeshSlot::LeggingsWaist,
    );

    // Chest sleeves + Gauntlets on Arms
    spawn_child_mesh(
        commands,
        rig.left_arm,
        assets.chest_arm_l_mesh.clone(),
        default_armor.clone(),
        Transform::IDENTITY,
        lref,
        EquipMeshSlot::ChestArmL,
    );
    spawn_child_mesh(
        commands,
        rig.right_arm,
        assets.chest_arm_r_mesh.clone(),
        default_armor.clone(),
        Transform::IDENTITY,
        lref,
        EquipMeshSlot::ChestArmR,
    );
    if let Some(left_fa) = rig.left_forearm {
        spawn_child_mesh(
            commands,
            left_fa,
            assets.gauntlet_lower_mesh.clone(),
            default_armor.clone(),
            Transform::IDENTITY,
            lref,
            EquipMeshSlot::GauntletL,
        );
    } else {
        spawn_child_mesh(
            commands,
            rig.left_arm,
            assets.gauntlet_l_mesh.clone(),
            default_armor.clone(),
            Transform::IDENTITY,
            lref,
            EquipMeshSlot::GauntletL,
        );
    }
    if let Some(right_fa) = rig.right_forearm {
        spawn_child_mesh(
            commands,
            right_fa,
            assets.gauntlet_lower_mesh.clone(),
            default_armor.clone(),
            Transform::IDENTITY,
            lref,
            EquipMeshSlot::GauntletR,
        );
    } else {
        spawn_child_mesh(
            commands,
            rig.right_arm,
            assets.gauntlet_r_mesh.clone(),
            default_armor.clone(),
            Transform::IDENTITY,
            lref,
            EquipMeshSlot::GauntletR,
        );
    }

    // Leggings + Boots on Legs (articulated thigh/shin on 2-segment world rig, single-piece on preview)
    if let Some(left_leg) = rig.left_leg {
        if let Some(left_shin) = rig.left_shin {
            spawn_child_mesh(
                commands,
                left_leg,
                assets.leggings_thigh_l_mesh.clone(),
                default_armor.clone(),
                Transform::IDENTITY,
                lref,
                EquipMeshSlot::LeggingsLegL,
            );
            spawn_child_mesh(
                commands,
                left_shin,
                assets.leggings_shin_l_mesh.clone(),
                default_armor.clone(),
                Transform::IDENTITY,
                lref,
                EquipMeshSlot::LeggingsLegL,
            );
            spawn_child_mesh(
                commands,
                left_shin,
                assets.boot_shin_l_mesh.clone(),
                default_armor.clone(),
                Transform::IDENTITY,
                lref,
                EquipMeshSlot::BootL,
            );
        } else {
            spawn_child_mesh(
                commands,
                left_leg,
                assets.leggings_leg_l_mesh.clone(),
                default_armor.clone(),
                Transform::IDENTITY,
                lref,
                EquipMeshSlot::LeggingsLegL,
            );
            spawn_child_mesh(
                commands,
                left_leg,
                assets.boot_l_mesh.clone(),
                default_armor.clone(),
                Transform::IDENTITY,
                lref,
                EquipMeshSlot::BootL,
            );
        }
    }
    if let Some(right_leg) = rig.right_leg {
        if let Some(right_shin) = rig.right_shin {
            spawn_child_mesh(
                commands,
                right_leg,
                assets.leggings_thigh_r_mesh.clone(),
                default_armor.clone(),
                Transform::IDENTITY,
                lref,
                EquipMeshSlot::LeggingsLegR,
            );
            spawn_child_mesh(
                commands,
                right_shin,
                assets.leggings_shin_r_mesh.clone(),
                default_armor.clone(),
                Transform::IDENTITY,
                lref,
                EquipMeshSlot::LeggingsLegR,
            );
            spawn_child_mesh(
                commands,
                right_shin,
                assets.boot_shin_r_mesh.clone(),
                default_armor,
                Transform::IDENTITY,
                lref,
                EquipMeshSlot::BootR,
            );
        } else {
            spawn_child_mesh(
                commands,
                right_leg,
                assets.leggings_leg_r_mesh.clone(),
                default_armor.clone(),
                Transform::IDENTITY,
                lref,
                EquipMeshSlot::LeggingsLegR,
            );
            spawn_child_mesh(
                commands,
                right_leg,
                assets.boot_r_mesh.clone(),
                default_armor,
                Transform::IDENTITY,
                lref,
                EquipMeshSlot::BootR,
            );
        }
    }

    // Cloak collar + animated back drape pivot on Torso (positive X rotation lifts -Y backward toward -Z!)
    spawn_child_mesh(
        commands,
        rig.torso,
        assets.cloak_woven_collar_mesh.clone(),
        default_cloak.clone(),
        Transform::IDENTITY,
        lref,
        EquipCloakCollar,
    );
    let mut pivot_ec = commands.spawn((
        EquipCloakDrapePivot {
            is_world: is_world_rig,
            current_pitch: 0.10,
        },
        Transform::from_translation(Vec3::new(0.0, 11.6 * s, -2.55 * s))
            .with_rotation(Quat::from_rotation_x(0.10)),
        Visibility::Inherited,
    ));
    if let Some(l) = lref {
        pivot_ec.insert(l.clone());
    }
    let pivot_id = pivot_ec.id();
    commands.entity(rig.torso).add_child(pivot_id);
    spawn_child_mesh(
        commands,
        pivot_id,
        assets.cloak_woven_drape_mesh.clone(),
        default_cloak,
        Transform::IDENTITY,
        lref,
        EquipCloakDrapeMesh,
    );

    // Supplementaries Quiver on back of Torso — angled & lowered outward so fletchings clear the head/hair
    spawn_child_mesh(
        commands,
        rig.torso,
        assets.quiver_full_mesh.clone(),
        assets.quiver_mat.clone(),
        Transform::from_translation(Vec3::new(1.50 * s, 5.3 * s, -4.15 * s))
            .with_rotation(Quat::from_rotation_x(-0.06) * Quat::from_rotation_z(-0.56)),
        lref,
        EquipQuiverMesh,
    );

    // Necklace (chain collar band + pendant root carrying ornate bezel + faceted gem together)
    spawn_child_mesh(
        commands,
        rig.torso,
        assets.necklace_band_mesh.clone(),
        default_nband.clone(),
        Transform::IDENTITY,
        lref,
        EquipNecklaceBandMesh,
    );
    let mut pend_root_ec = commands.spawn((
        EquipNecklacePendantRoot,
        Transform::from_translation(Vec3::new(0.0, 9.40 * s, 2.34 * s)),
        Visibility::Hidden,
    ));
    if let Some(l) = lref {
        pend_root_ec.insert(l.clone());
    }
    let pend_root_id = pend_root_ec.id();
    commands.entity(rig.torso).add_child(pend_root_id);

    let mut n_bezel_ec = commands.spawn((
        EquipNecklaceBezelMesh,
        Mesh3d(assets.necklace_bezel_mesh.clone()),
        MeshMaterial3d(default_nband),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Inherited,
    ));
    if let Some(l) = lref {
        n_bezel_ec.insert(l.clone());
    }
    let nb = n_bezel_ec.id();

    let mut n_gem_ec = commands.spawn((
        EquipNecklaceGemMesh,
        Mesh3d(assets.necklace_gem_mesh.clone()),
        MeshMaterial3d(default_ngem),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Inherited,
    ));
    if let Some(l) = lref {
        n_gem_ec.insert(l.clone());
    }
    let ng = n_gem_ec.id();
    commands.entity(pend_root_id).add_children(&[nb, ng]);

    // Ring as sleek wrist-band + optional delicate bezel + faceted gem on RightForearm (or RightArm on preview)
    let (ring_parent, ring_y) = if let Some(rf) = rig.right_forearm {
        (rf, -4.55 * s)
    } else {
        (rig.right_arm, -10.55 * s)
    };
    let mut ring_root_ec = commands.spawn((
        EquipRingRoot,
        Transform::from_translation(Vec3::new(0.0, ring_y, 0.0)),
        Visibility::Hidden,
    ));
    if let Some(l) = lref {
        ring_root_ec.insert(l.clone());
    }
    let ring_root_id = ring_root_ec.id();
    commands.entity(ring_parent).add_child(ring_root_id);

    let mut r_band_ec = commands.spawn((
        EquipRingBandMesh,
        Mesh3d(assets.ring_band_mesh.clone()),
        MeshMaterial3d(default_rband.clone()),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Inherited,
    ));
    if let Some(l) = lref {
        r_band_ec.insert(l.clone());
    }
    let rb = r_band_ec.id();

    let mut r_bezel_ec = commands.spawn((
        EquipRingBezelMesh,
        Mesh3d(assets.ring_bezel_mesh.clone()),
        MeshMaterial3d(default_rband),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Inherited,
    ));
    if let Some(l) = lref {
        r_bezel_ec.insert(l.clone());
    }
    let rbz = r_bezel_ec.id();

    let mut r_gem_ec = commands.spawn((
        EquipRingGemMesh,
        Mesh3d(assets.ring_gem_mesh.clone()),
        MeshMaterial3d(default_rgem),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Inherited,
    ));
    if let Some(l) = lref {
        r_gem_ec.insert(l.clone());
    }
    let rg = r_gem_ec.id();
    commands.entity(ring_root_id).add_children(&[rb, rbz, rg]);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_equipped_3d_visuals(
    player_inv: Option<Res<PlayerInventory>>,
    assets: Option<Res<EquipmentRenderAssets>>,
    mut initialized: Local<bool>,
    mut armor_q: Query<
        (
            &EquipMeshSlot,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
        ),
        (
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantRoot>,
            Without<EquipRingRoot>,
            Without<EquipRingBezelMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut cloak_collar_q: Query<
        (
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
            &mut Transform,
        ),
        (
            With<EquipCloakCollar>,
            Without<EquipMeshSlot>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipCloakDrapePivot>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantRoot>,
            Without<EquipRingRoot>,
            Without<EquipRingBezelMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut cloak_drape_pivot_q: Query<
        &mut Transform,
        (
            With<EquipCloakDrapePivot>,
            Without<EquipCloakCollar>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantRoot>,
            Without<EquipRingRoot>,
        ),
    >,
    mut cloak_drape_q: Query<
        (
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Visibility,
        ),
        (
            With<EquipCloakDrapeMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantRoot>,
            Without<EquipRingRoot>,
            Without<EquipRingBezelMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut quiver_q: Query<
        (&mut Mesh3d, &mut Transform, &mut Visibility),
        (
            With<EquipQuiverMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapePivot>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantRoot>,
            Without<EquipRingRoot>,
            Without<EquipRingBezelMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut necklace_band_q: Query<
        (
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Transform,
            &mut Visibility,
        ),
        (
            With<EquipNecklaceBandMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapePivot>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklacePendantRoot>,
            Without<EquipNecklaceBezelMesh>,
            Without<EquipNecklaceGemMesh>,
            Without<EquipRingRoot>,
            Without<EquipRingBandMesh>,
            Without<EquipRingBezelMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut necklace_pend_root_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<EquipNecklacePendantRoot>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapePivot>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipRingRoot>,
            Without<EquipRingBezelMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut necklace_bezel_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<EquipNecklaceBezelMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklaceGemMesh>,
            Without<EquipRingBandMesh>,
            Without<EquipRingBezelMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut necklace_gem_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<EquipNecklaceGemMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklaceBezelMesh>,
            Without<EquipRingBandMesh>,
            Without<EquipRingBezelMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut ring_root_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<EquipRingRoot>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapePivot>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantRoot>,
            Without<EquipRingBezelMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut ring_band_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<EquipRingBandMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklaceBezelMesh>,
            Without<EquipNecklaceGemMesh>,
            Without<EquipRingBezelMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut ring_bezel_q: Query<
        (&mut MeshMaterial3d<StandardMaterial>, &mut Visibility),
        (
            With<EquipRingBezelMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantRoot>,
            Without<EquipNecklaceBezelMesh>,
            Without<EquipNecklaceGemMesh>,
            Without<EquipRingRoot>,
            Without<EquipRingBandMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut ring_gem_q: Query<
        (&mut MeshMaterial3d<StandardMaterial>, &mut Visibility),
        (
            With<EquipRingGemMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantRoot>,
            Without<EquipNecklaceBezelMesh>,
            Without<EquipNecklaceGemMesh>,
            Without<EquipRingRoot>,
            Without<EquipRingBandMesh>,
            Without<EquipRingBezelMesh>,
        ),
    >,
) {
    let (Some(inv), Some(assets)) = (player_inv, assets) else {
        return;
    };
    if *initialized && !inv.is_changed() {
        return;
    }
    *initialized = true;

    let s = PIXEL_SCALE;
    let helmet_tier = inv.helmet_slot.and_then(ArmorMaterialTier::from_voxel);
    let chest_tier = inv.chestplate_slot.and_then(ArmorMaterialTier::from_voxel);
    let leg_tier = inv.leggings_slot.and_then(ArmorMaterialTier::from_voxel);
    let boot_tier = inv.boots_slot.and_then(ArmorMaterialTier::from_voxel);
    let glove_tier = inv.gloves_slot.and_then(ArmorMaterialTier::from_voxel);
    let cloak_var = inv.cloak_slot.and_then(CloakVariant::from_voxel);
    let has_chest = chest_tier.is_some();
    let has_cloak = cloak_var.is_some();
    let bulky_cloak = cloak_var.is_some_and(CloakVariant::is_bulky);
    let has_gauntlets = glove_tier.is_some();

    for (slot, mut mat3d, mut vis) in &mut armor_q {
        let tier = match slot {
            EquipMeshSlot::Helmet => helmet_tier,
            EquipMeshSlot::ChestTorso | EquipMeshSlot::ChestArmL | EquipMeshSlot::ChestArmR => {
                chest_tier
            }
            EquipMeshSlot::GauntletL | EquipMeshSlot::GauntletR => glove_tier,
            EquipMeshSlot::LeggingsWaist
            | EquipMeshSlot::LeggingsLegL
            | EquipMeshSlot::LeggingsLegR => leg_tier,
            EquipMeshSlot::BootL | EquipMeshSlot::BootR => boot_tier,
        };
        if let Some(t) = tier {
            let next_mat = assets.armor_mats[t.index()].clone();
            if mat3d.0 != next_mat {
                mat3d.0 = next_mat;
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Cloak collar & drape — swap distinct 3D mesh for Woven, Fur, and Leaf!
    let (collar_mesh, drape_mesh) = match cloak_var {
        Some(CloakVariant::Fur) => (&assets.cloak_fur_collar_mesh, &assets.cloak_fur_drape_mesh),
        Some(CloakVariant::Leaf) => (
            &assets.cloak_leaf_collar_mesh,
            &assets.cloak_leaf_drape_mesh,
        ),
        _ => (
            &assets.cloak_woven_collar_mesh,
            &assets.cloak_woven_drape_mesh,
        ),
    };
    for (mut mesh3d, mut mat3d, mut vis, mut tf) in &mut cloak_collar_q {
        if let Some(cv) = cloak_var {
            if mesh3d.0 != *collar_mesh {
                mesh3d.0 = collar_mesh.clone();
            }
            let next_mat = assets.cloak_mats[cv as usize].clone();
            if mat3d.0 != next_mat {
                mat3d.0 = next_mat;
            }
            tf.scale = if has_chest {
                Vec3::new(1.09, 1.04, 1.15)
            } else {
                Vec3::ONE
            };
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for mut tf in &mut cloak_drape_pivot_q {
        tf.translation.z = if has_chest { -3.15 * s } else { -2.55 * s };
    }
    for (mut mesh3d, mut mat3d, mut vis) in &mut cloak_drape_q {
        if let Some(cv) = cloak_var {
            if mesh3d.0 != *drape_mesh {
                mesh3d.0 = drape_mesh.clone();
            }
            let next_mat = assets.cloak_mats[cv as usize].clone();
            if mat3d.0 != next_mat {
                mat3d.0 = next_mat;
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Supplementaries Quiver (auto-offset behind chestplate and/or pinned cloak)
    let quiver_kind = match inv.utility_slot {
        Some(Voxel::EquipQuiver) => Some(true),
        Some(Voxel::EquipQuiverEmpty) => Some(false),
        _ => None,
    };
    let base_quiver_z = match (has_chest, has_cloak) {
        (false, false) => -4.15 * s,
        (true, false) => -4.65 * s,
        (false, true) => -5.85 * s,
        (true, true) => -6.45 * s,
    };
    let quiver_z = if bulky_cloak {
        base_quiver_z - 0.65 * s
    } else {
        base_quiver_z
    };
    for (mut mesh3d, mut tf, mut vis) in &mut quiver_q {
        if let Some(is_full) = quiver_kind {
            let next_mesh = if is_full {
                assets.quiver_full_mesh.clone()
            } else {
                assets.quiver_empty_mesh.clone()
            };
            if mesh3d.0 != next_mesh {
                mesh3d.0 = next_mesh;
            }
            tf.translation.z = quiver_z;
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Textured Necklace (collar band + pendant root shown ONLY for gemstone necklaces!)
    let neck_vis = inv.necklace_slot.and_then(JewelryVisual::from_voxel);
    for (mut mat3d, mut tf, mut vis) in &mut necklace_band_q {
        if let Some(jv) = neck_vis {
            let next_mat = assets.necklace_band_mats[jv as usize].clone();
            if mat3d.0 != next_mat {
                mat3d.0 = next_mat;
            }
            tf.scale = if has_chest {
                Vec3::new(1.06, 1.0, 1.15)
            } else {
                Vec3::ONE
            };
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (mut tf, mut vis) in &mut necklace_pend_root_q {
        if neck_vis.is_some_and(JewelryVisual::is_gem) {
            tf.translation.z = if has_chest { 2.74 * s } else { 2.34 * s };
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    if let Some(jv) = neck_vis {
        let nb = assets.necklace_band_mats[jv as usize].clone();
        let ng = assets.necklace_gem_mats[jv as usize].clone();
        for mut m in &mut necklace_bezel_q {
            if m.0 != nb {
                m.0 = nb.clone();
            }
        }
        for mut m in &mut necklace_gem_q {
            if m.0 != ng {
                m.0 = ng.clone();
            }
        }
    }

    // Textured Ring (sleek wrist-band + bezel/gem shown ONLY for gemstone rings!)
    let ring_vis = inv.ring_slot.and_then(JewelryVisual::from_voxel);
    for (mut tf, mut vis) in &mut ring_root_q {
        if ring_vis.is_some() {
            tf.scale = if has_gauntlets {
                Vec3::new(1.17, 1.0, 1.17)
            } else {
                Vec3::ONE
            };
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    if let Some(jv) = ring_vis {
        let rb = assets.ring_band_mats[jv as usize].clone();
        let rg = assets.ring_gem_mats[jv as usize].clone();
        let gem_vis = if jv.is_gem() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for mut m in &mut ring_band_q {
            if m.0 != rb {
                m.0 = rb.clone();
            }
        }
        for (mut m, mut vis) in &mut ring_bezel_q {
            if m.0 != rb {
                m.0 = rb.clone();
            }
            *vis = gem_vis;
        }
        for (mut m, mut vis) in &mut ring_gem_q {
            if m.0 != rg {
                m.0 = rg.clone();
            }
            *vis = gem_vis;
        }
    } else {
        for (_, mut vis) in &mut ring_bezel_q {
            *vis = Visibility::Hidden;
        }
        for (_, mut vis) in &mut ring_gem_q {
            *vis = Visibility::Hidden;
        }
    }
}

pub fn animate_equipped_cloaks(
    time: Res<Time>,
    pose: Option<Res<PlayerPoseSnapshot>>,
    player_inv: Option<Res<PlayerInventory>>,
    mut pivots: Query<(&mut EquipCloakDrapePivot, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.05);
    let speed = pose.as_ref().map_or(0.0, |p| p.walk_speed_norm);
    let blend = 1.0 - (-8.5 * dt).exp();
    let pinned_by_quiver = player_inv.as_ref().is_some_and(|inv| {
        matches!(
            inv.utility_slot,
            Some(Voxel::EquipQuiver | Voxel::EquipQuiverEmpty)
        )
    });

    for (mut pivot, mut tf) in &mut pivots {
        let (target_pitch, roll) = if pinned_by_quiver {
            let breeze = (t * 2.1).sin() * 0.032 + (t * 3.7).sin() * 0.016;
            let p = (0.04 + speed * 0.05 + breeze * 0.25).clamp(0.03, 0.11);
            let r = (t * 1.6).sin() * 0.006;
            (p, r)
        } else if pivot.is_world {
            let breeze = (t * 2.1).sin() * 0.032 + (t * 3.7).sin() * 0.016;
            let motion_lift = (speed * 0.56).clamp(0.0, 0.78);
            let p = (0.10 + motion_lift + breeze).clamp(0.06, 0.96);
            let r = (t * 1.6).sin() * (0.018 + speed * 0.02);
            (p, r)
        } else {
            let breeze = (t * 1.8).sin() * 0.042 + (t * 3.1).sin() * 0.015;
            ((0.12 + breeze).clamp(0.06, 0.25), (t * 1.3).sin() * 0.02)
        };
        pivot.current_pitch += (target_pitch - pivot.current_pitch) * blend;
        // Right-hand rule around +X: rotating hanging (0, -y, 0) by +pitch moves z' = -y*sin(pitch) < 0 (backward behind player!).
        tf.rotation = Quat::from_euler(EulerRot::XYZ, pivot.current_pitch, 0.0, roll);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jewelry_metal_pairings_and_gem_flags() {
        let solid = [
            (JewelryVisual::Copper, [0.82, 0.48, 0.28, 1.0]),
            (JewelryVisual::Gold, [0.96, 0.78, 0.28, 1.0]),
            (JewelryVisual::Iron, [0.68, 0.70, 0.74, 1.0]),
            (JewelryVisual::Silver, [0.88, 0.92, 0.98, 1.0]),
            (JewelryVisual::Tungsten, [0.44, 0.46, 0.52, 1.0]),
            (JewelryVisual::Zinc, [0.76, 0.80, 0.82, 1.0]),
        ];
        for (jv, expected) in solid {
            assert!(!jv.is_gem(), "{jv:?} must be solid metal");
            assert_eq!(jv.band_color(), expected);
        }

        let gems = [
            (JewelryVisual::Emerald, JewelryVisual::Copper),
            (JewelryVisual::Ruby, JewelryVisual::Gold),
            (JewelryVisual::Topaz, JewelryVisual::Iron),
            (JewelryVisual::Diamond, JewelryVisual::Silver),
            (JewelryVisual::Sapphire, JewelryVisual::Tungsten),
            (JewelryVisual::Jade, JewelryVisual::Zinc),
        ];
        for (gem, metal) in gems {
            assert!(gem.is_gem(), "{gem:?} must be a gemstone");
            assert_eq!(gem.band_color(), metal.band_color());
        }
    }

    #[test]
    fn equipment_systems_have_no_ecs_query_conflicts() {
        let mut app = App::new();
        app.init_resource::<Time>();
        app.add_systems(
            Update,
            (sync_equipped_3d_visuals, animate_equipped_cloaks).chain(),
        );
        app.update();
    }
}
