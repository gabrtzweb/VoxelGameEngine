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
            Self::Copper => [0.76, 0.43, 0.25, 1.0],
            Self::Zinc => [0.68, 0.72, 0.74, 1.0],
            Self::Iron => [0.58, 0.60, 0.64, 1.0],
            Self::Silver => [0.80, 0.85, 0.92, 1.0],
            Self::Gold | Self::Ruby | Self::Emerald | Self::Topaz => [0.90, 0.72, 0.24, 1.0],
            Self::Tungsten => [0.34, 0.36, 0.40, 1.0],
            Self::Sapphire | Self::Diamond => [0.84, 0.88, 0.95, 1.0],
            Self::Jade => [0.78, 0.64, 0.30, 1.0],
        }
    }

    pub const fn gem_color(self) -> [f32; 4] {
        match self {
            Self::Copper => [0.88, 0.54, 0.32, 1.0],
            Self::Zinc => [0.78, 0.82, 0.84, 1.0],
            Self::Iron => [0.68, 0.71, 0.75, 1.0],
            Self::Silver => [0.88, 0.93, 0.99, 1.0],
            Self::Gold => [0.98, 0.82, 0.28, 1.0],
            Self::Tungsten => [0.46, 0.48, 0.54, 1.0],
            Self::Ruby => [0.88, 0.14, 0.22, 1.0],
            Self::Sapphire => [0.16, 0.40, 0.92, 1.0],
            Self::Emerald => [0.16, 0.80, 0.38, 1.0],
            Self::Topaz => [0.96, 0.66, 0.16, 1.0],
            Self::Jade => [0.24, 0.72, 0.50, 1.0],
            Self::Diamond => [0.74, 0.94, 0.99, 1.0],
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
pub struct EquipNecklacePendantMesh;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipRingRoot;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipRingBandMesh;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipRingGemMesh;

pub struct EquipmentRigEntities {
    pub head: Entity,
    pub torso: Entity,
    pub left_arm: Entity,
    pub right_arm: Entity,
    pub left_leg: Option<Entity>,
    pub right_leg: Option<Entity>,
}

#[derive(Resource)]
pub struct EquipmentRenderAssets {
    // Meshes
    pub helmet_mesh: Handle<Mesh>,
    pub chest_torso_mesh: Handle<Mesh>,
    pub chest_arm_l_mesh: Handle<Mesh>,
    pub chest_arm_r_mesh: Handle<Mesh>,
    pub gauntlet_l_mesh: Handle<Mesh>,
    pub gauntlet_r_mesh: Handle<Mesh>,
    pub leggings_waist_mesh: Handle<Mesh>,
    pub leggings_leg_l_mesh: Handle<Mesh>,
    pub leggings_leg_r_mesh: Handle<Mesh>,
    pub boot_l_mesh: Handle<Mesh>,
    pub boot_r_mesh: Handle<Mesh>,
    pub cloak_collar_mesh: Handle<Mesh>,
    pub cloak_drape_mesh: Handle<Mesh>,
    pub quiver_full_mesh: Handle<Mesh>,
    pub quiver_empty_mesh: Handle<Mesh>,
    pub necklace_band_mesh: Handle<Mesh>,
    pub necklace_pendant_mesh: Handle<Mesh>,
    pub ring_band_mesh: Handle<Mesh>,
    pub ring_gem_mesh: Handle<Mesh>,

    // Materials
    pub armor_mats: [Handle<StandardMaterial>; 4],
    pub cloak_mats: [Handle<StandardMaterial>; 11],
    pub quiver_mat: Handle<StandardMaterial>,
    pub jewelry_band_mats: [Handle<StandardMaterial>; 12],
    pub jewelry_gem_mats: [Handle<StandardMaterial>; 12],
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
    b.add_box_per_face(
        Vec3::new(8.95 * s, 8.95 * s, 8.95 * s),
        Vec3::new(0.0, 4.0 * s, 0.0),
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

fn build_chest_arm_mesh(mirror_x: bool) -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let (px, nx) = if mirror_x {
        ([40.0, 20.0, 4.0, 6.0], [48.0, 20.0, 4.0, 6.0])
    } else {
        ([48.0, 20.0, 4.0, 6.0], [40.0, 20.0, 4.0, 6.0])
    };
    // Upper sleeve
    b.add_box_per_face(
        Vec3::new(4.75 * s, 6.6 * s, 4.75 * s),
        Vec3::new(0.0, -3.2 * s, 0.0),
        [
            [44.0, 20.0, 4.0, 6.0], // front
            [52.0, 20.0, 4.0, 6.0], // back
            px,                     // pos_x
            nx,                     // neg_x
            [44.0, 16.0, 4.0, 4.0], // top
            [48.0, 16.0, 4.0, 4.0], // bottom
        ],
        64.0,
    );
    // Subtle shoulder pauldron ridge for silhouette depth
    b.add_box_per_face(
        Vec3::new(5.15 * s, 2.2 * s, 5.15 * s),
        Vec3::new(0.0, -0.95 * s, 0.0),
        [
            [44.0, 20.0, 4.0, 2.0],
            [52.0, 20.0, 4.0, 2.0],
            [px[0], px[1], 4.0, 2.0],
            [nx[0], nx[1], 4.0, 2.0],
            [44.0, 16.0, 4.0, 4.0],
            [48.0, 16.0, 4.0, 4.0],
        ],
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_gauntlet_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Dedicated Gauntlet UV region painted at x=40..56, y=48..64 inside our 64x64 atlas
    // Slightly wider (4.95px) than upper sleeve (4.75px) so gauntlets layer cleanly outside sleeves!
    b.add_box_per_face(
        Vec3::new(4.95 * s, 5.8 * s, 4.95 * s),
        Vec3::new(0.0, -9.2 * s, 0.0),
        [
            [44.0, 54.0, 4.0, 6.0], // front
            [52.0, 54.0, 4.0, 6.0], // back
            [48.0, 54.0, 4.0, 6.0], // pos_x
            [40.0, 54.0, 4.0, 6.0], // neg_x
            [44.0, 50.0, 4.0, 4.0], // top
            [48.0, 50.0, 4.0, 4.0], // bottom
        ],
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_leggings_waist_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Lower torso waistband mapped to humanoid_leggings bottom (y=59..64 in 64x64 atlas)
    b.add_box_per_face(
        Vec3::new(8.55 * s, 4.4 * s, 4.55 * s),
        Vec3::new(0.0, 2.2 * s, 0.0),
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

fn build_leggings_leg_mesh(mirror_x: bool) -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let (px, nx) = if mirror_x {
        ([0.0, 52.0, 4.0, 12.0], [8.0, 52.0, 4.0, 12.0])
    } else {
        ([8.0, 52.0, 4.0, 12.0], [0.0, 52.0, 4.0, 12.0])
    };
    b.add_box_per_face(
        Vec3::new(4.55 * s, 10.6 * s, 4.55 * s),
        Vec3::new(0.0, -5.3 * s, 0.0),
        [
            [4.0, 52.0, 4.0, 12.0],
            [12.0, 52.0, 4.0, 12.0],
            px,
            nx,
            [4.0, 48.0, 4.0, 4.0],
            [8.0, 48.0, 4.0, 4.0],
        ],
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_boot_mesh(mirror_x: bool) -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let (px, nx) = if mirror_x {
        ([0.0, 26.0, 4.0, 6.0], [8.0, 26.0, 4.0, 6.0])
    } else {
        ([8.0, 26.0, 4.0, 6.0], [0.0, 26.0, 4.0, 6.0])
    };
    // Outer boot wrap (4.9px > 4.55px leggings)
    b.add_box_per_face(
        Vec3::new(4.9 * s, 5.6 * s, 4.9 * s),
        Vec3::new(0.0, -9.25 * s, 0.0),
        [
            [4.0, 26.0, 4.0, 6.0],
            [12.0, 26.0, 4.0, 6.0],
            px,
            nx,
            [4.0, 16.0, 4.0, 4.0],
            [8.0, 16.0, 4.0, 4.0],
        ],
        64.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_cloak_collar_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let collar_uv = [0.0, 20.0, 24.0, 12.0];
    let trim_uv = [0.0, 22.0, 8.0, 8.0];
    let clasp_uv = [10.0, 24.0, 4.0, 4.0];

    // Back neck mantle bar
    b.add_box(
        Vec3::new(9.2 * s, 2.1 * s, 1.5 * s),
        Vec3::new(0.0, 11.45 * s, -2.0 * s),
        collar_uv,
        collar_uv,
        32.0,
    );
    // Left & right shoulder drapes (leaves center chest open so Chestplate & Necklace remain visible!)
    for sign in [-1.0f32, 1.0f32] {
        b.add_box(
            Vec3::new(2.5 * s, 2.2 * s, 5.2 * s),
            Vec3::new(sign * 3.55 * s, 11.35 * s, -0.1 * s),
            trim_uv,
            collar_uv,
            32.0,
        );
        // Front clasp tab over collarbone
        b.add_box(
            Vec3::new(1.8 * s, 1.6 * s, 0.9 * s),
            Vec3::new(sign * 2.55 * s, 10.95 * s, 2.4 * s),
            clasp_uv,
            trim_uv,
            32.0,
        );
    }
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_cloak_drape_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    // Hangs down from local pivot y=0 to y=-14.8*s.
    // Player faces +Z, so BACK (-Z) shows the outer cape texture [0, 0, 12, 20],
    // and FRONT (+Z) shows the darker inner lining [12, 0, 12, 20].
    b.add_box_per_face(
        Vec3::new(9.2 * s, 14.8 * s, 0.65 * s),
        Vec3::new(0.0, -7.4 * s, -0.35 * s),
        [
            [12.0, 0.0, 12.0, 20.0], // front (+Z, inner lining)
            [0.0, 0.0, 12.0, 20.0],  // back (-Z, outer cape)
            [24.0, 0.0, 2.0, 20.0],  // pos_x edge
            [24.0, 0.0, 2.0, 20.0],  // neg_x edge
            [26.0, 0.0, 6.0, 6.0],   // top cap
            [26.0, 6.0, 6.0, 6.0],   // bottom hem
        ],
        32.0,
    );
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

#[derive(Default)]
struct ColorBoxBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl ColorBoxBuilder {
    fn add_box(&mut self, size: Vec3, center: Vec3, color: [f32; 4]) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let (x0, x1) = (center.x - hx, center.x + hx);
        let (y0, y1) = (center.y - hy, center.y + hy);
        let (z0, z1) = (center.z - hz, center.z + hz);
        let faces: [([f32; 3], [[f32; 3]; 4], f32); 6] = [
            (
                [0.0, 0.0, 1.0],
                [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
                0.96,
            ),
            (
                [0.0, 0.0, -1.0],
                [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
                0.92,
            ),
            (
                [1.0, 0.0, 0.0],
                [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
                0.86,
            ),
            (
                [-1.0, 0.0, 0.0],
                [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
                0.86,
            ),
            (
                [0.0, 1.0, 0.0],
                [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
                1.0,
            ),
            (
                [0.0, -1.0, 0.0],
                [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
                0.72,
            ),
        ];
        for (normal, verts, shade) in faces {
            let base = self.positions.len() as u32;
            let c = [color[0] * shade, color[1] * shade, color[2] * shade, color[3]];
            self.positions.extend_from_slice(&verts);
            self.normals.extend_from_slice(&[normal; 4]);
            self.uvs.extend_from_slice(&[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
            self.colors.extend_from_slice(&[c; 4]);
            self.indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

fn build_quiver_mesh(with_arrows: bool) -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = ColorBoxBuilder::default();
    let leather = [0.46, 0.28, 0.16, 1.0];
    let leather_dark = [0.30, 0.17, 0.09, 1.0];
    let brass = [0.80, 0.64, 0.26, 1.0];

    // Main leather pouch
    b.add_box(Vec3::new(2.8 * s, 9.0 * s, 2.3 * s), Vec3::ZERO, leather);
    // Top rim & bottom cap
    b.add_box(
        Vec3::new(3.15 * s, 1.1 * s, 2.65 * s),
        Vec3::new(0.0, 4.15 * s, 0.0),
        leather_dark,
    );
    b.add_box(
        Vec3::new(3.0 * s, 1.0 * s, 2.5 * s),
        Vec3::new(0.0, -4.1 * s, 0.0),
        leather_dark,
    );
    // Mid strap & brass buckle
    b.add_box(
        Vec3::new(3.0 * s, 0.85 * s, 2.5 * s),
        Vec3::new(0.0, 0.8 * s, 0.0),
        leather_dark,
    );
    b.add_box(
        Vec3::new(0.95 * s, 0.95 * s, 0.45 * s),
        Vec3::new(0.0, 0.8 * s, -1.25 * s),
        brass,
    );

    if with_arrows {
        let shaft = [0.68, 0.54, 0.34, 1.0];
        let feather_white = [0.92, 0.90, 0.84, 1.0];
        let feather_red = [0.76, 0.22, 0.20, 1.0];
        for (ox, oz, fcol) in [
            (-0.75 * s, -0.35 * s, feather_white),
            (0.05 * s, 0.40 * s, feather_red),
            (0.75 * s, -0.20 * s, feather_white),
        ] {
            b.add_box(
                Vec3::new(0.42 * s, 3.4 * s, 0.42 * s),
                Vec3::new(ox, 6.0 * s, oz),
                shaft,
            );
            b.add_box(
                Vec3::new(0.95 * s, 1.45 * s, 0.28 * s),
                Vec3::new(ox, 7.2 * s, oz),
                fcol,
            );
            b.add_box(
                Vec3::new(0.28 * s, 1.45 * s, 0.95 * s),
                Vec3::new(ox, 7.2 * s, oz),
                fcol,
            );
        }
    }

    b.build()
}

fn build_necklace_band_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let r = [0.0, 0.0, 1.0, 1.0];
    // Thin collar loop around neck base (y=11.7*s)
    b.add_box(Vec3::new(5.2 * s, 0.65 * s, 0.65 * s), Vec3::new(0.0, 11.7 * s, 2.32 * s), r, r, 1.0);
    b.add_box(Vec3::new(5.2 * s, 0.65 * s, 0.65 * s), Vec3::new(0.0, 11.7 * s, -2.25 * s), r, r, 1.0);
    b.add_box(Vec3::new(0.65 * s, 0.65 * s, 5.1 * s), Vec3::new(2.3 * s, 11.7 * s, 0.05 * s), r, r, 1.0);
    b.add_box(Vec3::new(0.65 * s, 0.65 * s, 5.1 * s), Vec3::new(-2.3 * s, 11.7 * s, 0.05 * s), r, r, 1.0);
    // Front hanging V-chain down to chest pendant
    b.add_box(Vec3::new(0.45 * s, 1.7 * s, 0.45 * s), Vec3::new(1.0 * s, 10.65 * s, 2.35 * s), r, r, 1.0);
    b.add_box(Vec3::new(0.45 * s, 1.7 * s, 0.45 * s), Vec3::new(-1.0 * s, 10.65 * s, 2.35 * s), r, r, 1.0);
    b.add_box(Vec3::new(2.1 * s, 0.45 * s, 0.45 * s), Vec3::new(0.0, 9.9 * s, 2.35 * s), r, r, 1.0);
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_necklace_pendant_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let r = [0.0, 0.0, 1.0, 1.0];
    b.add_box(Vec3::new(1.35 * s, 1.55 * s, 0.65 * s), Vec3::ZERO, r, r, 1.0);
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_ring_band_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let r = [0.0, 0.0, 1.0, 1.0];
    // Metallic wristband / bracer around lower right wrist (y=-10.1*s)
    b.add_box(Vec3::new(4.65 * s, 1.1 * s, 4.65 * s), Vec3::ZERO, r, r, 1.0);
    b.build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
}

fn build_ring_gem_mesh() -> Mesh {
    let s = PIXEL_SCALE;
    let mut b = UvBoxBuilder::default();
    let r = [0.0, 0.0, 1.0, 1.0];
    // Raised gem bezel on outer face (-X) of right wrist
    b.add_box(
        Vec3::new(0.85 * s, 1.25 * s, 1.25 * s),
        Vec3::new(-2.35 * s, 0.0, 0.0),
        r,
        r,
        1.0,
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
        ("textures/entity/armor/leather.png", 0.90, 0.0),
        ("textures/entity/armor/copper.png", 0.36, 0.78),
        ("textures/entity/armor/iron.png", 0.30, 0.86),
        ("textures/entity/armor/silver.png", 0.22, 0.92),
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
        "textures/entity/cloaks/woven.png",
        "textures/entity/cloaks/woven_black.png",
        "textures/entity/cloaks/woven_blue.png",
        "textures/entity/cloaks/woven_green.png",
        "textures/entity/cloaks/woven_orange.png",
        "textures/entity/cloaks/woven_pink.png",
        "textures/entity/cloaks/woven_purple.png",
        "textures/entity/cloaks/woven_red.png",
        "textures/entity/cloaks/woven_yellow.png",
        "textures/entity/cloaks/fur.png",
        "textures/entity/cloaks/leaf.png",
    ];
    let cloak_mats = cloak_paths.map(|path| {
        let tex = load_nearest_tex(&mut images, path);
        materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tex),
            alpha_mode: AlphaMode::Mask(0.5),
            perceptual_roughness: 0.94,
            reflectance: 0.08,
            cull_mode: None,
            ..default()
        })
    });

    let quiver_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.86,
        reflectance: 0.16,
        ..default()
    });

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
    let jewelry_band_mats = all_jewelry.map(|j| {
        let c = j.band_color();
        materials.add(StandardMaterial {
            base_color: Color::linear_rgba(c[0], c[1], c[2], c[3]),
            metallic: 0.88,
            perceptual_roughness: 0.28,
            ..default()
        })
    });
    let jewelry_gem_mats = all_jewelry.map(|j| {
        let c = j.gem_color();
        materials.add(StandardMaterial {
            base_color: Color::linear_rgba(c[0], c[1], c[2], c[3]),
            metallic: if j.is_gem() { 0.15 } else { 0.88 },
            perceptual_roughness: if j.is_gem() { 0.12 } else { 0.24 },
            reflectance: if j.is_gem() { 0.85 } else { 0.45 },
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
        leggings_waist_mesh: meshes.add(build_leggings_waist_mesh()),
        leggings_leg_l_mesh: meshes.add(build_leggings_leg_mesh(true)),
        leggings_leg_r_mesh: meshes.add(build_leggings_leg_mesh(false)),
        boot_l_mesh: meshes.add(build_boot_mesh(true)),
        boot_r_mesh: meshes.add(build_boot_mesh(false)),
        cloak_collar_mesh: meshes.add(build_cloak_collar_mesh()),
        cloak_drape_mesh: meshes.add(build_cloak_drape_mesh()),
        quiver_full_mesh: meshes.add(build_quiver_mesh(true)),
        quiver_empty_mesh: meshes.add(build_quiver_mesh(false)),
        necklace_band_mesh: meshes.add(build_necklace_band_mesh()),
        necklace_pendant_mesh: meshes.add(build_necklace_pendant_mesh()),
        ring_band_mesh: meshes.add(build_ring_band_mesh()),
        ring_gem_mesh: meshes.add(build_ring_gem_mesh()),
        armor_mats,
        cloak_mats,
        quiver_mat,
        jewelry_band_mats,
        jewelry_gem_mats,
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

/// Attaches all 3D equipment child meshes to a humanoid rig (World Player, Inventory Showcase,
/// or HUD Portrait). Every mesh starts `Visibility::Hidden` and switches to
/// `Visibility::Inherited` when equipped so first-person head hiding and spectator mode work
/// automatically.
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
    let default_band = assets.jewelry_band_mats[0].clone();
    let default_gem = assets.jewelry_gem_mats[0].clone();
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
    spawn_child_mesh(
        commands,
        rig.left_arm,
        assets.gauntlet_l_mesh.clone(),
        default_armor.clone(),
        Transform::IDENTITY,
        lref,
        EquipMeshSlot::GauntletL,
    );
    spawn_child_mesh(
        commands,
        rig.right_arm,
        assets.gauntlet_r_mesh.clone(),
        default_armor.clone(),
        Transform::IDENTITY,
        lref,
        EquipMeshSlot::GauntletR,
    );

    // Leggings + Boots on Legs (skipped on bust-only HUD portrait)
    if let Some(left_leg) = rig.left_leg {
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
    if let Some(right_leg) = rig.right_leg {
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

    // Cloak collar (open-front shoulder mantle) + animated back drape pivot on Torso
    spawn_child_mesh(
        commands,
        rig.torso,
        assets.cloak_collar_mesh.clone(),
        default_cloak.clone(),
        Transform::IDENTITY,
        lref,
        EquipCloakCollar,
    );
    let mut pivot_ec = commands.spawn((
        EquipCloakDrapePivot {
            is_world: is_world_rig,
            current_pitch: 0.08,
        },
        Transform::from_translation(Vec3::new(0.0, 11.6 * s, -2.25 * s))
            .with_rotation(Quat::from_rotation_x(-0.08)),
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
        assets.cloak_drape_mesh.clone(),
        default_cloak,
        Transform::IDENTITY,
        lref,
        EquipCloakDrapeMesh,
    );

    // Quiver on back of Torso
    spawn_child_mesh(
        commands,
        rig.torso,
        assets.quiver_full_mesh.clone(),
        assets.quiver_mat.clone(),
        Transform::from_translation(Vec3::new(0.6 * s, 6.8 * s, -3.1 * s))
            .with_rotation(Quat::from_rotation_z(-0.42)),
        lref,
        EquipQuiverMesh,
    );

    // Necklace (collar band + chest pendant) on Torso
    spawn_child_mesh(
        commands,
        rig.torso,
        assets.necklace_band_mesh.clone(),
        default_band.clone(),
        Transform::IDENTITY,
        lref,
        EquipNecklaceBandMesh,
    );
    spawn_child_mesh(
        commands,
        rig.torso,
        assets.necklace_pendant_mesh.clone(),
        default_gem.clone(),
        Transform::from_translation(Vec3::new(0.0, 9.55 * s, 2.35 * s)),
        lref,
        EquipNecklacePendantMesh,
    );

    // Ring as gemmed wristband/bracer on RightArm
    let mut ring_root_ec = commands.spawn((
        EquipRingRoot,
        Transform::from_translation(Vec3::new(0.0, -10.1 * s, 0.0)),
        Visibility::Hidden,
    ));
    if let Some(l) = lref {
        ring_root_ec.insert(l.clone());
    }
    let ring_root_id = ring_root_ec.id();
    commands.entity(rig.right_arm).add_child(ring_root_id);
    let mut r_band_ec = commands.spawn((
        EquipRingBandMesh,
        Mesh3d(assets.ring_band_mesh.clone()),
        MeshMaterial3d(default_band),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Inherited,
    ));
    if let Some(l) = lref {
        r_band_ec.insert(l.clone());
    }
    let rb = r_band_ec.id();

    let mut r_gem_ec = commands.spawn((
        EquipRingGemMesh,
        Mesh3d(assets.ring_gem_mesh.clone()),
        MeshMaterial3d(default_gem),
        NotShadowCaster,
        Transform::IDENTITY,
        Visibility::Inherited,
    ));
    if let Some(l) = lref {
        r_gem_ec.insert(l.clone());
    }
    let rg = r_gem_ec.id();
    commands.entity(ring_root_id).add_children(&[rb, rg]);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_equipped_3d_visuals(
    player_inv: Option<Res<PlayerInventory>>,
    assets: Option<Res<EquipmentRenderAssets>>,
    mut initialized: Local<bool>,
    mut armor_q: Query<
        (&EquipMeshSlot, &mut MeshMaterial3d<StandardMaterial>, &mut Visibility),
        (
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantMesh>,
            Without<EquipRingRoot>,
            Without<EquipRingBandMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut cloak_collar_q: Query<
        (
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
            Without<EquipNecklacePendantMesh>,
            Without<EquipRingRoot>,
        ),
    >,
    mut cloak_drape_pivot_q: Query<
        &mut Transform,
        (
            With<EquipCloakDrapePivot>,
            Without<EquipCloakCollar>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklacePendantMesh>,
            Without<EquipRingRoot>,
        ),
    >,
    mut cloak_drape_q: Query<
        (&mut MeshMaterial3d<StandardMaterial>, &mut Visibility),
        (
            With<EquipCloakDrapeMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantMesh>,
            Without<EquipRingRoot>,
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
            Without<EquipNecklacePendantMesh>,
            Without<EquipRingRoot>,
        ),
    >,
    mut necklace_band_q: Query<
        (&mut MeshMaterial3d<StandardMaterial>, &mut Visibility),
        (
            With<EquipNecklaceBandMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklacePendantMesh>,
            Without<EquipRingRoot>,
            Without<EquipRingBandMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut necklace_pendant_q: Query<
        (
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Transform,
            &mut Visibility,
        ),
        (
            With<EquipNecklacePendantMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapePivot>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipQuiverMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipRingRoot>,
            Without<EquipRingBandMesh>,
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
            Without<EquipNecklacePendantMesh>,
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
            Without<EquipNecklacePendantMesh>,
            Without<EquipRingGemMesh>,
        ),
    >,
    mut ring_gem_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<EquipRingGemMesh>,
            Without<EquipMeshSlot>,
            Without<EquipCloakCollar>,
            Without<EquipCloakDrapeMesh>,
            Without<EquipNecklaceBandMesh>,
            Without<EquipNecklacePendantMesh>,
            Without<EquipRingBandMesh>,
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

    // Cloak collar & drape (scaled slightly outward over Chestplate so armor never hides cloak!)
    for (mut mat3d, mut vis, mut tf) in &mut cloak_collar_q {
        if let Some(cv) = cloak_var {
            let next_mat = assets.cloak_mats[cv as usize].clone();
            if mat3d.0 != next_mat {
                mat3d.0 = next_mat;
            }
            tf.scale = if has_chest {
                Vec3::new(1.08, 1.03, 1.12)
            } else {
                Vec3::ONE
            };
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for mut tf in &mut cloak_drape_pivot_q {
        tf.translation.z = if has_chest { -2.75 * s } else { -2.25 * s };
    }
    for (mut mat3d, mut vis) in &mut cloak_drape_q {
        if let Some(cv) = cloak_var {
            let next_mat = assets.cloak_mats[cv as usize].clone();
            if mat3d.0 != next_mat {
                mat3d.0 = next_mat;
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Quiver (auto-offset behind chestplate and/or cloak)
    let quiver_kind = match inv.utility_slot {
        Some(Voxel::EquipQuiver) => Some(true),
        Some(Voxel::EquipQuiverEmpty) => Some(false),
        _ => None,
    };
    let quiver_z = match (has_chest, has_cloak) {
        (false, false) => -3.05 * s,
        (true, false) => -3.55 * s,
        (false, true) => -3.85 * s,
        (true, true) => -4.35 * s,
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

    // Necklace (collar band + chest gem/medallion shifted outside chestplate)
    let neck_vis = inv.necklace_slot.and_then(JewelryVisual::from_voxel);
    for (mut mat3d, mut vis) in &mut necklace_band_q {
        if let Some(jv) = neck_vis {
            let next_mat = assets.jewelry_band_mats[jv as usize].clone();
            if mat3d.0 != next_mat {
                mat3d.0 = next_mat;
            }
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (mut mat3d, mut tf, mut vis) in &mut necklace_pendant_q {
        if let Some(jv) = neck_vis {
            let next_mat = assets.jewelry_gem_mats[jv as usize].clone();
            if mat3d.0 != next_mat {
                mat3d.0 = next_mat;
            }
            tf.translation.z = if has_chest { 2.82 * s } else { 2.35 * s };
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Ring (wristband/bracer on right wrist, inflated cleanly over gauntlets)
    let ring_vis = inv.ring_slot.and_then(JewelryVisual::from_voxel);
    for (mut tf, mut vis) in &mut ring_root_q {
        if ring_vis.is_some() {
            tf.scale = if has_gauntlets {
                Vec3::new(1.13, 1.0, 1.13)
            } else {
                Vec3::ONE
            };
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    if let Some(jv) = ring_vis {
        let next_band = assets.jewelry_band_mats[jv as usize].clone();
        let next_gem = assets.jewelry_gem_mats[jv as usize].clone();
        for mut m in &mut ring_band_q {
            if m.0 != next_band {
                m.0 = next_band.clone();
            }
        }
        for mut m in &mut ring_gem_q {
            if m.0 != next_gem {
                m.0 = next_gem.clone();
            }
        }
    }
}

pub fn animate_equipped_cloaks(
    time: Res<Time>,
    pose: Option<Res<PlayerPoseSnapshot>>,
    mut pivots: Query<(&mut EquipCloakDrapePivot, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.05);
    let speed = pose.as_ref().map_or(0.0, |p| p.walk_speed_norm);
    let blend = 1.0 - (-8.5 * dt).exp();

    for (mut pivot, mut tf) in &mut pivots {
        let (target_pitch, roll) = if pivot.is_world {
            let breeze = (t * 2.1).sin() * 0.032 + (t * 3.7).sin() * 0.016;
            let motion_lift = (speed * 0.56).clamp(0.0, 0.78);
            let p = (0.09 + motion_lift + breeze).clamp(0.05, 0.96);
            let r = (t * 1.6).sin() * (0.018 + speed * 0.02);
            (p, r)
        } else {
            let breeze = (t * 1.8).sin() * 0.042 + (t * 3.1).sin() * 0.015;
            ((0.12 + breeze).clamp(0.06, 0.25), (t * 1.3).sin() * 0.02)
        };
        pivot.current_pitch += (target_pitch - pivot.current_pitch) * blend;
        // Player faces +Z, cape hangs along -Y behind back (-Z); negative X rotation lifts bottom backward toward -Z!
        tf.rotation = Quat::from_euler(EulerRot::XYZ, -pivot.current_pitch, 0.0, roll);
    }
}
