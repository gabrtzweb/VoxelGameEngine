use crate::world::Voxel;
use bevy::prelude::*;

/// Categorized material acoustic identity (stubbed until upcoming audio refactor).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect)]
pub enum SoundMaterial {
    Grass,
    Dirt,
    Stone,
    Wood,
    Sand,
    Gravel,
    Snow,
    Leaves,
    Mud,
    Slate,
    Glass,
    Water,
}

impl SoundMaterial {
    /// Maps any voxel type to a temporary fallback material while block audio is refactored.
    pub fn from_voxel(voxel: Voxel) -> Self {
        if voxel.is_water() || voxel.is_fluid() {
            Self::Water
        } else {
            Self::Stone
        }
    }

    pub fn break_sounds(&self) -> &'static [&'static str] {
        &[]
    }

    pub fn place_sounds(&self) -> &'static [&'static str] {
        &[]
    }

    pub fn hit_sounds(&self) -> &'static [&'static str] {
        &[]
    }

    pub fn walk_sounds(&self) -> &'static [&'static str] {
        &[]
    }

    pub fn run_sounds(&self) -> &'static [&'static str] {
        &[]
    }

    pub fn land_sounds(&self) -> &'static [&'static str] {
        &[]
    }
}
