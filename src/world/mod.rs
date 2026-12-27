pub mod block;
pub mod cache;
pub mod chunk;
pub mod fluid_geom;
pub mod modifications;
pub mod saves;
pub mod storage;
pub mod streaming;

#[allow(unused_imports)]
pub use block::{
    ArmorAudioMaterial, ArmorSlotKind, BlockShape, EquipmentStats, NaturalRotationMode, PillarAxis,
    Voxel,
};

impl crate::core::LocalizedVoxel for Voxel {
    #[inline]
    fn block_id(self) -> &'static str {
        self.id()
    }

    #[inline]
    fn fallback_label(self) -> &'static str {
        self.label()
    }

    #[inline]
    fn is_item(self) -> bool {
        self.is_inventory_only_item()
    }
}
pub use cache::ChunkCache;
pub use chunk::{CHUNK_SIZE, CHUNK_VOLUME, Chunk, ChunkHomogeneity, VOXEL_SIZE};
pub use fluid_geom::{
    compute_fluid_corner_offsets, is_same_fluid_type, water_surface_height_offset,
};
pub use modifications::WorldModificationStore;
pub use saves::{
    ActiveCampaignSave, CampaignSaveMeta, MAX_AUTO_SAVES, MAX_MANUAL_SAVES, SaveWorldRequest,
    delete_campaign_save, is_adventure_world, list_campaign_saves, manual_save_count,
};
pub use storage::{CHUNK_WORLD_SIZE, ChunkNeighborhood, VoxelAccess, VoxelWorld, affected_chunks};
pub use streaming::{
    ChunkStreamingPlugin, ChunkStreamingQueues, ChunkStreamingSettings, NEIGHBOR_DIRECTIONS,
    WORLD_MAX_CHUNK_Y, WORLD_MIN_CHUNK_Y,
};

use bevy::prelude::*;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WorldSession {
    pub is_active: bool,
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldSession>()
            .init_resource::<ChunkCache>()
            .init_resource::<ActiveCampaignSave>()
            .add_plugins(ChunkStreamingPlugin)
            .add_systems(
                Update,
                (
                    saves::tick_campaign_autosave,
                    saves::process_campaign_save_request,
                    saves::process_campaign_load_request,
                )
                    .chain(),
            );
    }
}
