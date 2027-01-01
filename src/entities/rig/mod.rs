pub mod animation;
pub mod builders;
pub mod model;

pub use animation::animate_mob_rigs;
pub use builders::spawn_mob_entity;
pub use model::{BoneRole, CompiledEntityModel, EntityModelDef};

use bevy::{asset::RenderAssetUsages, prelude::*};

/// Pixel unit scale (16 pixels = 1.0 meter, matching player character scale).
pub(super) const PX: f32 = 1.0 / 16.0;

#[derive(Component)]
pub struct MobRigRefs {
    pub head: Entity,
    pub body: Entity,
    pub limbs: Vec<(Entity, LimbRole)>,
    /// All mesh entities whose material swaps during damage hit-flash.
    pub mesh_entities: Vec<Entity>,
    /// Articulated model bones animated relative to their rest `Transform`.
    pub animated_bones: Vec<(Entity, BoneRole, Transform)>,
    pub uses_model_rig: bool,
    pub base_head_y: f32,
    pub base_body_y: f32,
    pub base_material: Handle<StandardMaterial>,
    pub hit_material: Handle<StandardMaterial>,
    pub was_flashing: bool,
    pub hp_bar_root: Entity,
    pub hp_bar_fill: Entity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimbRole {
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
    FrontLeftLeg,
    FrontRightLeg,
    BackLeftLeg,
    BackRightLeg,
    Tail,
    LeftWing,
    RightWing,
}

#[derive(Default)]
pub(super) struct UvBoxBuilder(crate::meshing::UvBoxBuilder);

impl UvBoxBuilder {
    pub(super) fn add_box(
        &mut self,
        size: Vec3,
        center: Vec3,
        uv_front: [f32; 4],
        uv_other: [f32; 4],
        atlas_size: f32,
    ) {
        self.0.add_box(size, center, uv_front, uv_other, atlas_size);
    }

    pub(super) fn build(self) -> Mesh {
        self.0.build(RenderAssetUsages::RENDER_WORLD)
    }
}

pub(super) fn single_box_mesh(
    size: Vec3,
    center: Vec3,
    uv_front: [f32; 4],
    uv_other: [f32; 4],
    atlas: f32,
) -> Mesh {
    let mut b = UvBoxBuilder::default();
    b.add_box(size, center, uv_front, uv_other, atlas);
    b.build()
}
