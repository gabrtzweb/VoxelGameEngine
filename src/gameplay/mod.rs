pub mod bone_meal;
pub mod consumables;
pub mod crops;
pub mod debug;
pub mod drops;
pub mod feedback;
pub mod icon;
pub mod interaction;
pub mod item_drops;
pub mod radial_menu;
pub mod shaping;
pub mod target_hud;
pub mod targeting;

pub use consumables::{
    ActiveConsumableBuffs, ActiveFoodBuff, ConsumableBuff, ConsumableCategory, ConsumableSpec,
    ConsumingState, consumable_spec, format_consumable_journal_details,
};
pub use icon::{AnimatedBlockIcons, BlockIcons, setup_block_icons, voxel_item_texture_path};
pub use interaction::{BlockBreakingState, SelectedVoxel};
pub use item_drops::{
    ItemDrop, ItemDropPlugin, SpawnItemDropEvent, VoxelItemMeshCache, create_voxel_item_mesh,
    is_voxel_buoyant,
};
pub use radial_menu::RadialMenuState;
pub use targeting::{CurrentTarget, TargetingSet, VoxelTarget};

use bevy::prelude::*;
use consumables::ConsumablesPlugin;
use crops::CropPlugin;
use debug::VoxelDebugPlugin;
use feedback::InteractionFeedbackPlugin;
use icon::BlockIconPlugin;
use interaction::VoxelInteractionPlugin;
use shaping::ShapingPlugin;
use target_hud::TargetHudPlugin;
use targeting::TargetingPlugin;

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            TargetingPlugin,
            VoxelInteractionPlugin,
            InteractionFeedbackPlugin,
            ItemDropPlugin,
            ShapingPlugin,
            BlockIconPlugin,
            VoxelDebugPlugin,
            TargetHudPlugin,
            CropPlugin,
            ConsumablesPlugin,
        ));
    }
}
