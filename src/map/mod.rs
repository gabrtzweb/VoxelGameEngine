pub mod cache;
pub mod color;
pub mod minimap;
pub mod world_map;

pub use cache::{MapCache, MapChunk};
pub use minimap::MinimapPlugin;
pub use world_map::WorldMapPlugin;

use crate::world::VoxelWorld;
use bevy::prelude::*;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MapCache>()
            .add_plugins((MinimapPlugin, WorldMapPlugin))
            .add_systems(
                Update,
                update_map_cache.run_if(|s: Option<Res<crate::world::WorldSession>>| {
                    s.is_some_and(|s| s.is_active)
                }),
            );
    }
}

fn update_map_cache(
    mut map_cache: ResMut<MapCache>,
    world: Res<VoxelWorld>,
    player_xp: Option<Res<crate::player::PlayerExperience>>,
    terrain_gen: Option<Res<crate::generation::TerrainGenerator>>,
    player_q: Query<&Transform, With<crate::player::Player>>,
) {
    map_cache.update_dirty_columns(&world);

    let bonus_chunks = player_xp
        .as_deref()
        .map_or(0, |x| x.bonuses.map_reveal_bonus_chunks);
    if bonus_chunks <= 0 {
        return;
    }
    let Some(gen_ref) = terrain_gen.as_deref() else {
        return;
    };
    if gen_ref.block_lab_mode {
        return;
    }
    let Ok(ptf) = player_q.single() else {
        return;
    };
    let pcx = (ptf.translation.x / crate::world::CHUNK_WORLD_SIZE).floor() as i32;
    let pcz = (ptf.translation.z / crate::world::CHUNK_WORLD_SIZE).floor() as i32;
    let radius = 6 + bonus_chunks;
    let mut revealed = 0usize;
    'outer: for r in 1..=radius {
        for dz in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dz.abs()) != r {
                    continue;
                }
                let col = IVec2::new(pcx + dx, pcz + dz);
                if map_cache.get_chunk(col).is_none() {
                    let mc = cache::generate_lod_map_chunk(col, gen_ref);
                    map_cache.insert_lod_chunk(col, mc);
                    revealed += 1;
                    if revealed >= 2 {
                        break 'outer;
                    }
                }
            }
        }
    }
}
