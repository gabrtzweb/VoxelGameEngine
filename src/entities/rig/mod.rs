pub mod animation;
pub mod builders;
pub mod model;

pub use animation::animate_mob_rigs;
pub use builders::spawn_mob_entity;
pub use model::{BoneRole, CompiledEntityModel, EntityModelDef};

use bevy::prelude::*;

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
