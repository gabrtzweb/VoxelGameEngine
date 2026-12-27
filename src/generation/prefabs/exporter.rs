use std::path::Path;

use bevy::prelude::IVec3;

use super::format::{
    AirMode, FoundationMode, PrefabBlock, PrefabData, PrefabRotation, PrefabSocketEntry,
    compute_lod_metrics, serialize_prefab,
};
use super::registry::{
    LibraryPlot, PREFABS_DIR, load_library_plots_manifest, reload_prefab_registry,
};
use crate::generation::TerrainGenerator;
use crate::generation::generator::chunk_fill::{
    display_world_base_voxel, sample_display_world_cached,
};
use crate::world::{BlockShape, CHUNK_SIZE, Voxel, VoxelWorld};

/// Exports a single Display World plot into its `.dprefab` file.
/// Only writes to disk when the serialized prefab bytes actually changed!
/// Returns `(block_count, was_modified)`.
pub fn export_plot_from_world(
    world: &VoxelWorld,
    _generator: &TerrainGenerator,
    plot: &LibraryPlot,
) -> Result<(usize, bool), String> {
    let mut blocks_raw: Vec<(i32, i32, i32, Voxel, BlockShape, u8)> = Vec::new();
    let mut found_anchor: Option<IVec3> = None;

    for wy in plot.min[1]..=plot.max[1] {
        for wz in plot.min[2]..=plot.max[2] {
            for wx in plot.min[0]..=plot.max[0] {
                let (v, sh, orient) = sample_world_or_cache(world, wx, wy, wz);
                let base = display_world_base_voxel(wx, wy, wz);
                if v == Voxel::PrefabAnchor {
                    found_anchor = Some(IVec3::new(wx, wy, wz));
                }
                if v == base && sh == BlockShape::Full && orient == 0 {
                    continue;
                }
                if v == Voxel::Air {
                    continue;
                }
                blocks_raw.push((wx, wy, wz, v, sh, orient));
            }
        }
    }

    let anchor = found_anchor.unwrap_or(IVec3::new(plot.anchor[0], plot.anchor[1], plot.anchor[2]));
    let mut sockets = Vec::new();
    let mut blocks = Vec::with_capacity(blocks_raw.len());

    for (wx, wy, wz, v, sh, orient) in blocks_raw {
        let dx = (wx - anchor.x) as i16;
        let dy = (wy - anchor.y) as i16;
        let dz = (wz - anchor.z) as i16;
        if v == Voxel::PrefabSocket {
            sockets.push(PrefabSocketEntry {
                x: dx,
                y: dy,
                z: dz,
                dir: orient % 6,
                tag: "socket".to_string(),
            });
            continue;
        }
        if v == Voxel::PrefabAnchor {
            continue;
        }
        blocks.push(PrefabBlock {
            dx,
            dy,
            dz,
            voxel: v,
            shape: sh,
            orient,
        });
    }

    if blocks.is_empty() {
        return Ok((0, false));
    }

    blocks.sort_by_key(|b| (b.dy, b.dz, b.dx));
    let lod = compute_lod_metrics(&blocks, &plot.family);
    let mut data = PrefabData {
        id: plot.id.clone(),
        category: plot.category.clone(),
        family: plot.family.clone(),
        size: [
            (plot.max[0] - plot.min[0] + 1).max(1) as u16,
            (plot.max[1] - plot.min[1] + 1).max(1) as u16,
            (plot.max[2] - plot.min[2] + 1).max(1) as u16,
        ],
        origin: [
            (anchor.x - plot.min[0]) as i16,
            (anchor.y - plot.min[1]) as i16,
            (anchor.z - plot.min[2]) as i16,
        ],
        weight: plot.weight.max(0.001),
        rotation: PrefabRotation::parse(&plot.rotation),
        air_mode: AirMode::parse(&plot.air_mode),
        foundation: FoundationMode::parse(&plot.foundation),
        palette_binding: plot.palette_binding.clone(),
        lod,
        sockets,
        markers: Vec::new(),
        blocks,
        min_offset: IVec3::ZERO,
        max_offset: IVec3::ZERO,
    };
    data.recompute_bounds();

    let new_text = serialize_prefab(&data);
    let out_path = Path::new(PREFABS_DIR).join(&plot.prefab_path);
    if let Ok(existing) = std::fs::read_to_string(&out_path) {
        if existing.replace("\r\n", "\n") == new_text {
            return Ok((data.blocks.len(), false));
        }
        if let Some(mut parsed) = super::format::parse_prefab(&existing) {
            parsed.blocks.sort_by_key(|b| (b.dy, b.dz, b.dx));
            let semantically_equal = parsed.id == data.id
                && parsed.category == data.category
                && parsed.family == data.family
                && parsed.size == data.size
                && parsed.origin == data.origin
                && (parsed.weight - data.weight).abs() < 1e-3
                && parsed.rotation == data.rotation
                && parsed.air_mode == data.air_mode
                && parsed.foundation == data.foundation
                && parsed.sockets == data.sockets
                && parsed.blocks == data.blocks;
            if semantically_equal {
                return Ok((data.blocks.len(), false));
            }
        }
    }
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&out_path, new_text).map_err(|e| e.to_string())?;
    Ok((data.blocks.len(), true))
}

/// Incrementally exports only modified plots listed in `assets/prefabs/library_plots.json`
/// and hot-reloads the global `PrefabRegistry` only if at least one file changed.
/// Returns `(modified_plots, modified_blocks)`.
pub fn export_all_library_plots(
    world: &VoxelWorld,
    generator: &TerrainGenerator,
) -> Result<(usize, usize), String> {
    let manifest = load_library_plots_manifest();
    let mut modified = 0usize;
    let mut modified_blocks = 0usize;
    for plot in &manifest.plots {
        let (count, changed) = export_plot_from_world(world, generator, plot)?;
        if changed {
            modified += 1;
            modified_blocks += count;
        }
    }
    if modified > 0 {
        reload_prefab_registry();
    }
    Ok((modified, modified_blocks))
}

#[inline]
fn sample_world_or_cache(world: &VoxelWorld, wx: i32, wy: i32, wz: i32) -> (Voxel, BlockShape, u8) {
    let cc = IVec3::new(
        wx.div_euclid(CHUNK_SIZE as i32),
        wy.div_euclid(CHUNK_SIZE as i32),
        wz.div_euclid(CHUNK_SIZE as i32),
    );
    if let Some(chunk) = world.get_chunk(cc) {
        let lx = wx.rem_euclid(CHUNK_SIZE as i32) as usize;
        let ly = wy.rem_euclid(CHUNK_SIZE as i32) as usize;
        let lz = wz.rem_euclid(CHUNK_SIZE as i32) as usize;
        let v = chunk.get(lx, ly, lz);
        let (sh, o) = chunk.get_shape(lx, ly, lz);
        (v, sh, o)
    } else {
        sample_display_world_cached(wx, wy, wz)
    }
}
