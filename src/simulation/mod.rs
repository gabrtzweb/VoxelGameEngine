pub mod fluid;
pub mod lighting;

use bevy::prelude::*;

pub use fluid::FluidSimulationPlugin;
pub use lighting::{VoxelLightRegistry, sync_chunk_lights};

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VoxelLightRegistry>()
            .insert_resource(bevy::light::PointLightShadowMap { size: 512 })
            .add_plugins(FluidSimulationPlugin)
            .add_systems(Update, lighting::update_point_light_shadows);
    }
}
