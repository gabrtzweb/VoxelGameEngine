mod ambient_fish;
mod dragonflies;
mod fluid_bubbles;
mod fluid_splashes;
mod shooting_stars;
mod water_godrays;
mod wind_streaks;
mod world_particles;

pub use ambient_fish::{
    AmbientFishBatchMesh, AmbientFishPool, setup_ambient_fish, update_ambient_fish,
};
pub use dragonflies::{DragonflyBatchMesh, DragonflyPool, setup_dragonflies, update_dragonflies};
pub use fluid_bubbles::{
    FluidBubbleBatchMesh, FluidBubblePool, setup_fluid_bubbles, update_fluid_bubbles,
};
pub use fluid_splashes::{
    FluidSplashMaterial, WaterSplash3DBatchMesh, WaterSplash3DPool, setup_water_splashes_3d,
    update_water_splashes_3d,
};
pub use shooting_stars::{
    ShootingStarBatchMesh, ShootingStarPool, setup_shooting_stars, update_shooting_stars,
};
pub use water_godrays::{
    WaterGodRay3DBatchMesh, WaterGodRay3DPool, setup_water_godrays_3d, update_water_godrays_3d,
};
pub use wind_streaks::{
    WindStreakBatchMesh, WindStreakPool, setup_wind_streaks, update_wind_streaks,
};
pub use world_particles::{
    BoneMealParticleStyle, WorldParticleBatchMesh, WorldParticleBurst, WorldParticleBurstQueue,
    WorldParticlePool, observe_footstep_vfx, setup_world_particles, update_world_particles,
};

pub(crate) use world_particles::smooth_in_out_alpha;

use bevy::{
    prelude::*,
    render::mesh::{Indices, VertexAttributeValues},
};

pub(crate) struct ParticleMeshBuffers {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

#[inline]
fn take_f32x3_attr(mesh: &mut Mesh, attr: bevy::mesh::MeshVertexAttribute) -> Vec<[f32; 3]> {
    match mesh.remove_attribute(attr) {
        Some(VertexAttributeValues::Float32x3(mut v)) => {
            v.clear();
            v
        }
        _ => Vec::new(),
    }
}

pub(crate) fn take_particle_mesh_buffers(mesh: &mut Mesh) -> ParticleMeshBuffers {
    let positions = take_f32x3_attr(mesh, Mesh::ATTRIBUTE_POSITION);
    let normals = take_f32x3_attr(mesh, Mesh::ATTRIBUTE_NORMAL);
    let uvs = match mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0) {
        Some(VertexAttributeValues::Float32x2(mut v)) => {
            v.clear();
            v
        }
        _ => Vec::new(),
    };
    let colors = match mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(mut v)) => {
            v.clear();
            v
        }
        _ => Vec::new(),
    };
    let indices = match mesh.remove_indices() {
        Some(Indices::U32(mut v)) => {
            v.clear();
            v
        }
        _ => Vec::new(),
    };
    ParticleMeshBuffers {
        positions,
        normals,
        uvs,
        colors,
        indices,
    }
}

pub(crate) fn commit_particle_mesh_buffers(
    mesh: &mut Mesh,
    batch_vis: &mut Visibility,
    mut bufs: ParticleMeshBuffers,
) {
    if bufs.positions.is_empty() {
        if *batch_vis != Visibility::Hidden {
            *batch_vis = Visibility::Hidden;
        }
        bufs.positions.extend_from_slice(&[[0.0, 0.0, 0.0]; 3]);
        bufs.normals.extend_from_slice(&[[0.0, 1.0, 0.0]; 3]);
        bufs.uvs.extend_from_slice(&[[0.0, 0.0]; 3]);
        bufs.colors.extend_from_slice(&[[0.0, 0.0, 0.0, 0.0]; 3]);
        bufs.indices.extend_from_slice(&[0, 0, 0]);
    } else if *batch_vis != Visibility::Visible {
        *batch_vis = Visibility::Visible;
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, bufs.positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, bufs.normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, bufs.uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, bufs.colors);
    mesh.insert_indices(Indices::U32(bufs.indices));
}

/// Immediately clears every ambient, weather, foliage, and gameplay particle pool
/// so particles never leak across world switches or out of the Main Menu diorama.
pub fn clear_all_particle_pools(w: &mut World) {
    if let Some(mut pool) = w.get_resource_mut::<crate::environment::weather::WeatherParticlePool>()
    {
        pool.clear();
    }
    if let Some(mut pool) = w.get_resource_mut::<WorldParticlePool>() {
        pool.clear();
    }
    if let Some(mut q) = w.get_resource_mut::<WorldParticleBurstQueue>() {
        q.bursts.clear();
    }
    if let Some(mut pool) = w.get_resource_mut::<AmbientFishPool>() {
        pool.clear();
    }
    if let Some(mut pool) = w.get_resource_mut::<DragonflyPool>() {
        pool.clear();
    }
    if let Some(mut pool) = w.get_resource_mut::<FluidBubblePool>() {
        pool.clear();
    }
    if let Some(mut pool) = w.get_resource_mut::<WaterSplash3DPool>() {
        pool.clear();
    }
    if let Some(mut pool) = w.get_resource_mut::<ShootingStarPool>() {
        pool.clear();
    }
    if let Some(mut pool) = w.get_resource_mut::<WaterGodRay3DPool>() {
        pool.clear();
    }
    if let Some(mut pool) = w.get_resource_mut::<WindStreakPool>() {
        pool.clear();
    }
    if let Some(mut pool) =
        w.get_resource_mut::<crate::environment::foliage::particles::FallingLeafPool>()
    {
        pool.clear();
    }
}
