use std::collections::HashSet;

use bevy::{picking::Pickable, prelude::*};

use super::format::PrefabBlock;
use super::registry::{
    LibraryPlot, LibraryPlotsManifest, get_prefab_registry, load_library_plots_manifest,
    save_library_plots_manifest,
};
use super::transform::{
    mirror_offset_x, mirror_offset_z, mirror_shape_orient_x, mirror_shape_orient_z,
    rotate_offset_cw, rotate_shape_orient_cw,
};
use crate::core::{AppFont, text_shadow_default};
use crate::generation::TerrainGenerator;
use crate::generation::generator::chunk_fill::{
    display_world_base_voxel, sample_display_world_cached,
};
use crate::map::MapCache;
use crate::player::Player;
use crate::world::{BlockShape, CHUNK_SIZE, ChunkStreamingQueues, Voxel, VoxelWorld};

#[derive(Clone, Debug)]
pub struct CreatePlotRequest {
    pub id: String,
    pub category: String,
    pub family: String,
    pub half_xz: i32,
    pub height: i32,
    pub air_mode: String,
    pub foundation: String,
    pub center_xz: IVec2,
}

#[derive(Clone, Debug)]
pub struct SpawnPrefabPlotRequest {
    pub prefab_id: String,
    pub center_xz: IVec2,
    pub rot_steps: u8,
}

#[derive(Clone, Debug)]
pub struct PlotClipboard {
    pub source_id: String,
    pub blocks: Vec<PrefabBlock>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlotEditAction {
    CopyActive,
    PasteActive { rot_steps: u8 },
    MirrorActiveX,
    MirrorActiveZ,
    ClearActive,
    DeleteActive,
}

#[derive(Component)]
pub struct DisplayWorldPlotBanner;

#[derive(Component)]
pub struct DisplayWorldPlotBannerText;

#[derive(Resource)]
pub struct ActiveLibraryPlots {
    pub manifest: LibraryPlotsManifest,
    pub loaded: bool,
    pub show_wireframes: bool,
    pub current_plot_idx: Option<usize>,
    pub new_id: String,
    pub new_category: String,
    pub new_family: String,
    pub new_size_preset: u8,
    pub new_air_mode: String,
    pub new_foundation: String,
    pub pending_create: Option<CreatePlotRequest>,
    pub clipboard: Option<PlotClipboard>,
    pub paste_rot_steps: u8,
    pub pending_edit: Option<PlotEditAction>,
    pub spawn_filter: String,
    pub selected_spawn_prefab_id: String,
    pub spawn_rot_steps: u8,
    pub pending_spawn: Option<SpawnPrefabPlotRequest>,
    pub confirm_delete_plot_id: Option<String>,
}

impl Default for ActiveLibraryPlots {
    fn default() -> Self {
        Self {
            manifest: LibraryPlotsManifest::default(),
            loaded: false,
            show_wireframes: true,
            current_plot_idx: None,
            new_id: "custom_01".to_string(),
            new_category: "structure".to_string(),
            new_family: "ruins".to_string(),
            new_size_preset: 3,
            new_air_mode: "carve".to_string(),
            new_foundation: "stone_skirt".to_string(),
            pending_create: None,
            clipboard: None,
            paste_rot_steps: 0,
            pending_edit: None,
            spawn_filter: String::new(),
            selected_spawn_prefab_id: String::new(),
            spawn_rot_steps: 0,
            pending_spawn: None,
            confirm_delete_plot_id: None,
        }
    }
}

pub struct PrefabLibraryToolsPlugin;

impl Plugin for PrefabLibraryToolsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveLibraryPlots>().add_systems(
            Update,
            (
                process_create_plot_request,
                process_spawn_prefab_plot_request,
                process_plot_edit_action,
                draw_display_world_plot_gizmos,
                update_display_world_plot_banner,
            ),
        );
    }
}

fn border_voxel_for_category(cat: &str) -> Voxel {
    match cat {
        "tree" | "bush" => Voxel::NullBlockPrototypeGreen,
        "boulder" => Voxel::NullBlockPrototypeYellow,
        "fallen_log" => Voxel::NullBlockPrototypeOrange,
        "mushroom" => Voxel::NullBlockPrototypeRed,
        "marine" => Voxel::NullBlockPrototypeBlue,
        "structure" => Voxel::NullBlockPrototypePurple,
        _ => Voxel::NullBlockPrototypeWhite,
    }
}

fn process_create_plot_request(
    mut active_plots: ResMut<ActiveLibraryPlots>,
    world: Option<ResMut<VoxelWorld>>,
    queues: Option<ResMut<ChunkStreamingQueues>>,
) {
    let Some(req) = active_plots.pending_create.take() else {
        return;
    };
    let clean_id = req.id.trim().replace(' ', "_");
    let clean_fam = req.family.trim().replace(' ', "_");
    if clean_id.is_empty() || clean_fam.is_empty() {
        return;
    }
    let ax = req.center_xz.x;
    let az = req.center_xz.y;
    let min_x = ax - req.half_xz;
    let max_x = ax + req.half_xz;
    let min_z = az - req.half_xz;
    let max_z = az + req.half_xz;
    let min_y = 14;
    let max_y = (14 + req.height - 1).min(78);

    let folder = match req.category.as_str() {
        "tree" => format!("trees/{clean_fam}"),
        "bush" => "bushes".to_string(),
        "boulder" => "boulders".to_string(),
        "fallen_log" => "fallen_logs".to_string(),
        "mushroom" => format!("mushrooms/{clean_fam}"),
        "marine" => format!("marine/{clean_fam}"),
        "structure" => format!("structures/{clean_fam}"),
        other => format!("{other}/{clean_fam}"),
    };
    let plot = LibraryPlot {
        id: clean_id.clone(),
        category: req.category.clone(),
        family: clean_fam,
        variant: "custom".to_string(),
        prefab_path: format!("{folder}/{clean_id}.dprefab"),
        min: [min_x, min_y, min_z],
        max: [max_x, max_y, max_z],
        anchor: [ax, 14, az],
        weight: 1.0,
        rotation: "any90".to_string(),
        air_mode: req.air_mode,
        foundation: req.foundation,
        palette_binding: None,
    };

    if let Some(mut w) = world {
        let border_v = border_voxel_for_category(&req.category);
        let mut dirty_chunks = std::collections::HashSet::new();
        for wx in (min_x - 1)..=(max_x + 1) {
            for wz in (min_z - 1)..=(max_z + 1) {
                let on_edge =
                    wx == min_x - 1 || wx == max_x + 1 || wz == min_z - 1 || wz == max_z + 1;
                if on_edge {
                    let is_corner = (wx == min_x - 1 || wx == max_x + 1)
                        && (wz == min_z - 1 || wz == max_z + 1);
                    let pos = IVec3::new(wx, 13, wz);
                    w.set_voxel(
                        pos,
                        if is_corner {
                            Voxel::NullBlockPrototypeWhite
                        } else {
                            border_v
                        },
                    );
                    w.set_shape(pos, BlockShape::Full, 0);
                    let (cc, _) = VoxelWorld::world_voxel_to_chunk(pos);
                    dirty_chunks.insert(cc);
                }
            }
        }
        let anchor_pos = IVec3::new(ax, 13, az);
        w.set_voxel(anchor_pos, Voxel::PrefabAnchor);
        w.set_shape(anchor_pos, BlockShape::Full, 0);
        let (acc, _) = VoxelWorld::world_voxel_to_chunk(anchor_pos);
        dirty_chunks.insert(acc);
        if let Some(mut q) = queues {
            for cc in dirty_chunks {
                q.enqueue_priority_remesh(cc);
            }
        }
    }

    active_plots.manifest.plots.push(plot);
    if let Err(e) = save_library_plots_manifest(&active_plots.manifest) {
        error!("Failed to save library_plots.json: {e}");
    } else {
        info!("Created new prefab plot '{clean_id}' at ({ax}, 14, {az})");
    }
}

fn process_spawn_prefab_plot_request(
    mut active_plots: ResMut<ActiveLibraryPlots>,
    world: Option<ResMut<VoxelWorld>>,
    mut queues: Option<ResMut<ChunkStreamingQueues>>,
    mut map_cache: Option<ResMut<MapCache>>,
) {
    let Some(req) = active_plots.pending_spawn.take() else {
        return;
    };
    let Some(prefab) = get_prefab_registry().find_by_id(&req.prefab_id) else {
        warn!("Spawn plot failed: prefab '{}' not found", req.prefab_id);
        return;
    };
    let Some(mut w) = world else {
        return;
    };

    let half_x = (prefab.size[0] as i32 / 2).max(4);
    let half_z = (prefab.size[2] as i32 / 2).max(4);
    let height = (prefab.size[1] as i32).max(10);
    let (rot_hx, rot_hz) = if (req.rot_steps & 1) == 1 {
        (half_z, half_x)
    } else {
        (half_x, half_z)
    };
    let ax = req.center_xz.x;
    let az = req.center_xz.y;
    let min_x = ax - rot_hx;
    let max_x = ax + rot_hx;
    let min_z = az - rot_hz;
    let max_z = az + rot_hz;
    let min_y = 14;
    let max_y = (14 + height - 1).min(78);

    // Reuse prefab id if unused, otherwise suffix _2, _3, ...
    let mut plot_id = prefab.id.clone();
    if active_plots.manifest.plots.iter().any(|p| p.id == plot_id) {
        let mut n = 2usize;
        while active_plots
            .manifest
            .plots
            .iter()
            .any(|p| p.id == format!("{}_{n}", prefab.id))
        {
            n += 1;
        }
        plot_id = format!("{}_{n}", prefab.id);
    }

    let folder = match prefab.category.as_str() {
        "tree" => format!("trees/{}", prefab.family),
        "bush" => "bushes".to_string(),
        "boulder" => "boulders".to_string(),
        "fallen_log" => "fallen_logs".to_string(),
        "mushroom" => format!("mushrooms/{}", prefab.family),
        "marine" => format!("marine/{}", prefab.family),
        "structure" => format!("structures/{}", prefab.family),
        other => format!("{other}/{}", prefab.family),
    };
    let plot = LibraryPlot {
        id: plot_id.clone(),
        category: prefab.category.clone(),
        family: prefab.family.clone(),
        variant: "spawned".to_string(),
        prefab_path: format!("{folder}/{plot_id}.dprefab"),
        min: [min_x, min_y, min_z],
        max: [max_x, max_y, max_z],
        anchor: [ax, 14, az],
        weight: prefab.weight,
        rotation: "any90".to_string(),
        air_mode: match prefab.air_mode {
            super::format::AirMode::Carve => "carve".to_string(),
            super::format::AirMode::Ignore => "ignore".to_string(),
        },
        foundation: match prefab.foundation {
            super::format::FoundationMode::None => "none".to_string(),
            super::format::FoundationMode::RootsDown => "roots_down".to_string(),
            super::format::FoundationMode::StoneSkirt => "stone_skirt".to_string(),
        },
        palette_binding: None,
    };

    let border_v = border_voxel_for_category(&prefab.category);
    let mut dirty_chunks = HashSet::new();
    clear_plot_blocks(&mut w, &plot, &mut dirty_chunks);
    for wx in (min_x - 1)..=(max_x + 1) {
        for wz in (min_z - 1)..=(max_z + 1) {
            let on_edge = wx == min_x - 1 || wx == max_x + 1 || wz == min_z - 1 || wz == max_z + 1;
            if on_edge {
                let is_corner =
                    (wx == min_x - 1 || wx == max_x + 1) && (wz == min_z - 1 || wz == max_z + 1);
                let pos = IVec3::new(wx, 13, wz);
                w.set_voxel(
                    pos,
                    if is_corner {
                        Voxel::NullBlockPrototypeWhite
                    } else {
                        border_v
                    },
                );
                w.set_shape(pos, BlockShape::Full, 0);
                let (cc, _) = VoxelWorld::world_voxel_to_chunk(pos);
                dirty_chunks.insert(cc);
            }
        }
    }
    let anchor_pos = IVec3::new(ax, 13, az);
    w.set_voxel(anchor_pos, Voxel::PrefabAnchor);
    w.set_shape(anchor_pos, BlockShape::Full, 0);
    let (acc, _) = VoxelWorld::world_voxel_to_chunk(anchor_pos);
    dirty_chunks.insert(acc);

    write_transformed_plot_blocks(
        &mut w,
        &plot,
        &prefab.blocks,
        &mut dirty_chunks,
        |dx, dz| rotate_offset_cw(dx, dz, req.rot_steps),
        |v, sh, o| rotate_shape_orient_cw(v, sh, o, req.rot_steps),
    );
    mark_plot_chunks_dirty(&dirty_chunks, &mut queues, &mut map_cache);

    active_plots.manifest.plots.push(plot);
    if let Err(e) = save_library_plots_manifest(&active_plots.manifest) {
        error!("Failed to save library_plots.json: {e}");
    } else {
        info!(
            "Spawned prefab '{}' as plot '{plot_id}' at ({ax}, 14, {az}) ({}°)",
            prefab.id,
            (req.rot_steps & 3) * 90
        );
    }
}

fn category_gizmo_color(cat: &str, active: bool) -> Color {
    if active {
        return Color::srgb(1.0, 0.85, 0.25);
    }
    match cat {
        "tree" => Color::srgba(0.35, 0.85, 0.45, 0.55),
        "bush" => Color::srgba(0.45, 0.95, 0.35, 0.55),
        "boulder" => Color::srgba(0.68, 0.72, 0.78, 0.55),
        "mushroom" => Color::srgba(0.95, 0.38, 0.38, 0.55),
        "fallen_log" => Color::srgba(0.76, 0.55, 0.32, 0.55),
        "marine" => Color::srgba(0.28, 0.78, 0.98, 0.55),
        "structure" => Color::srgba(0.88, 0.45, 0.98, 0.65),
        _ => Color::srgba(0.85, 0.85, 0.85, 0.45),
    }
}

fn draw_display_world_plot_gizmos(
    terrain_gen: Option<Res<TerrainGenerator>>,
    player_q: Query<&Transform, With<Player>>,
    mut active_plots: ResMut<ActiveLibraryPlots>,
    mut gizmos: Gizmos,
) {
    let Some(terrain_gen) = terrain_gen else {
        return;
    };
    if !terrain_gen.block_lab_mode {
        active_plots.current_plot_idx = None;
        return;
    }

    if !active_plots.loaded {
        active_plots.manifest = load_library_plots_manifest();
        active_plots.loaded = true;
    }

    let Some(player_tf) = player_q.iter().next() else {
        return;
    };
    let ppos = player_tf.translation;

    let mut current_idx = None;
    for (idx, plot) in active_plots.manifest.plots.iter().enumerate() {
        let min_v = Vec3::new(plot.min[0] as f32, plot.min[1] as f32, plot.min[2] as f32);
        let max_v = Vec3::new(
            (plot.max[0] + 1) as f32,
            (plot.max[1] + 1) as f32,
            (plot.max[2] + 1) as f32,
        );
        let inside = ppos.x >= min_v.x - 1.0
            && ppos.x <= max_v.x + 1.0
            && ppos.z >= min_v.z - 1.0
            && ppos.z <= max_v.z + 1.0
            && ppos.y >= min_v.y - 2.0
            && ppos.y <= max_v.y + 4.0;
        if inside {
            current_idx = Some(idx);
        }

        if !active_plots.show_wireframes {
            continue;
        }
        let center = (min_v + max_v) * 0.5;
        if center.distance_squared(ppos) > 54.0 * 54.0 && !inside {
            continue;
        }

        let size = max_v - min_v;
        let color = category_gizmo_color(&plot.category, inside);
        gizmos.cube(Transform::from_translation(center).with_scale(size), color);

        // Anchor crosshair marker
        let anc = Vec3::new(
            plot.anchor[0] as f32 + 0.5,
            plot.anchor[1] as f32 + 1.02,
            plot.anchor[2] as f32 + 0.5,
        );
        let arm = 0.65;
        gizmos.line(
            anc - Vec3::X * arm,
            anc + Vec3::X * arm,
            Color::srgb(0.25, 0.98, 0.55),
        );
        gizmos.line(
            anc - Vec3::Z * arm,
            anc + Vec3::Z * arm,
            Color::srgb(0.25, 0.98, 0.55),
        );
        gizmos.line(anc, anc + Vec3::Y * 0.9, Color::srgb(1.0, 0.85, 0.25));
    }
    active_plots.current_plot_idx = current_idx;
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

fn snapshot_plot_blocks(world: &VoxelWorld, plot: &LibraryPlot) -> Vec<PrefabBlock> {
    let anchor = IVec3::from_array(plot.anchor);
    let mut blocks = Vec::new();
    let y_start = plot.min[1].max(14);
    for wy in y_start..=plot.max[1] {
        for wz in plot.min[2]..=plot.max[2] {
            for wx in plot.min[0]..=plot.max[0] {
                let (v, sh, orient) = sample_world_or_cache(world, wx, wy, wz);
                if v == Voxel::Air || v == Voxel::PrefabAnchor {
                    continue;
                }
                let base = display_world_base_voxel(wx, wy, wz);
                if v == base && sh == BlockShape::Full && orient == 0 {
                    continue;
                }
                blocks.push(PrefabBlock {
                    dx: (wx - anchor.x) as i16,
                    dy: (wy - anchor.y) as i16,
                    dz: (wz - anchor.z) as i16,
                    voxel: v,
                    shape: sh,
                    orient,
                });
            }
        }
    }
    blocks
}

fn clear_plot_blocks(
    world: &mut VoxelWorld,
    plot: &LibraryPlot,
    dirty_chunks: &mut HashSet<IVec3>,
) {
    let y_start = plot.min[1].max(14);
    for wy in y_start..=plot.max[1] {
        for wz in plot.min[2]..=plot.max[2] {
            for wx in plot.min[0]..=plot.max[0] {
                let pos = IVec3::new(wx, wy, wz);
                if world.get_voxel(pos).is_some_and(|v| v != Voxel::Air) {
                    world.set_voxel(pos, Voxel::Air);
                    world.set_shape(pos, BlockShape::Full, 0);
                    let (cc, _) = VoxelWorld::world_voxel_to_chunk(pos);
                    dirty_chunks.insert(cc);
                }
            }
        }
    }
}

fn write_transformed_plot_blocks<FOffset, FOrient>(
    world: &mut VoxelWorld,
    plot: &LibraryPlot,
    blocks: &[PrefabBlock],
    dirty_chunks: &mut HashSet<IVec3>,
    map_offset: FOffset,
    map_orient: FOrient,
) where
    FOffset: Fn(i16, i16) -> (i16, i16),
    FOrient: Fn(Voxel, BlockShape, u8) -> u8,
{
    let anchor = IVec3::from_array(plot.anchor);
    let y_start = plot.min[1].max(14);
    for b in blocks {
        let (ndx, ndz) = map_offset(b.dx, b.dz);
        let wx = anchor.x + ndx as i32;
        let wy = anchor.y + b.dy as i32;
        let wz = anchor.z + ndz as i32;
        if wx < plot.min[0]
            || wx > plot.max[0]
            || wz < plot.min[2]
            || wz > plot.max[2]
            || wy < y_start
            || wy > plot.max[1]
        {
            continue;
        }
        let pos = IVec3::new(wx, wy, wz);
        let new_orient = map_orient(b.voxel, b.shape, b.orient);
        world.set_voxel(pos, b.voxel);
        world.set_shape(pos, b.shape, new_orient);
        let (cc, _) = VoxelWorld::world_voxel_to_chunk(pos);
        dirty_chunks.insert(cc);
    }
}

fn mark_plot_chunks_dirty(
    dirty_chunks: &HashSet<IVec3>,
    queues: &mut Option<ResMut<ChunkStreamingQueues>>,
    map_cache: &mut Option<ResMut<MapCache>>,
) {
    if let Some(q) = queues.as_mut() {
        for &cc in dirty_chunks {
            q.enqueue_priority_remesh(cc);
        }
    }
    if let Some(mc) = map_cache.as_mut() {
        let mut cols = HashSet::new();
        for &cc in dirty_chunks {
            cols.insert(IVec2::new(cc.x, cc.z));
        }
        for col in cols {
            mc.mark_dirty(col);
        }
    }
}

fn process_plot_edit_action(
    mut active_plots: ResMut<ActiveLibraryPlots>,
    world: Option<ResMut<VoxelWorld>>,
    mut queues: Option<ResMut<ChunkStreamingQueues>>,
    mut map_cache: Option<ResMut<MapCache>>,
) {
    let Some(action) = active_plots.pending_edit.take() else {
        return;
    };
    let Some(idx) = active_plots.current_plot_idx else {
        return;
    };
    let Some(plot) = active_plots.manifest.plots.get(idx).cloned() else {
        return;
    };
    let Some(mut w) = world else {
        return;
    };

    let mut dirty_chunks = HashSet::new();
    match action {
        PlotEditAction::CopyActive => {
            let blocks = snapshot_plot_blocks(&w, &plot);
            info!("Copied plot '{}' ({} blocks)", plot.id, blocks.len());
            active_plots.clipboard = Some(PlotClipboard {
                source_id: plot.id,
                blocks,
            });
            return;
        }
        PlotEditAction::ClearActive => {
            clear_plot_blocks(&mut w, &plot, &mut dirty_chunks);
            info!("Cleared plot '{}' (kept floor & anchor)", plot.id);
        }
        PlotEditAction::PasteActive { rot_steps } => {
            let Some(cb) = active_plots.clipboard.clone() else {
                return;
            };
            clear_plot_blocks(&mut w, &plot, &mut dirty_chunks);
            write_transformed_plot_blocks(
                &mut w,
                &plot,
                &cb.blocks,
                &mut dirty_chunks,
                |dx, dz| rotate_offset_cw(dx, dz, rot_steps),
                |v, sh, o| rotate_shape_orient_cw(v, sh, o, rot_steps),
            );
            info!(
                "Pasted '{}' ({} blocks, {}°) into plot '{}'",
                cb.source_id,
                cb.blocks.len(),
                (rot_steps & 3) * 90,
                plot.id
            );
        }
        PlotEditAction::MirrorActiveX => {
            let blocks = snapshot_plot_blocks(&w, &plot);
            clear_plot_blocks(&mut w, &plot, &mut dirty_chunks);
            write_transformed_plot_blocks(
                &mut w,
                &plot,
                &blocks,
                &mut dirty_chunks,
                mirror_offset_x,
                mirror_shape_orient_x,
            );
            info!("Mirrored plot '{}' along X axis", plot.id);
        }
        PlotEditAction::MirrorActiveZ => {
            let blocks = snapshot_plot_blocks(&w, &plot);
            clear_plot_blocks(&mut w, &plot, &mut dirty_chunks);
            write_transformed_plot_blocks(
                &mut w,
                &plot,
                &blocks,
                &mut dirty_chunks,
                mirror_offset_z,
                mirror_shape_orient_z,
            );
            info!("Mirrored plot '{}' along Z axis", plot.id);
        }
        PlotEditAction::DeleteActive => {
            clear_plot_blocks(&mut w, &plot, &mut dirty_chunks);
            for wx in (plot.min[0] - 1)..=(plot.max[0] + 1) {
                for wz in (plot.min[2] - 1)..=(plot.max[2] + 1) {
                    let pos = IVec3::new(wx, 13, wz);
                    let base = display_world_base_voxel(wx, 13, wz);
                    w.set_voxel(pos, base);
                    w.set_shape(pos, BlockShape::Full, 0);
                    let (cc, _) = VoxelWorld::world_voxel_to_chunk(pos);
                    dirty_chunks.insert(cc);
                }
            }
            active_plots.manifest.plots.remove(idx);
            active_plots.current_plot_idx = None;
            active_plots.confirm_delete_plot_id = None;
            if let Err(e) = save_library_plots_manifest(&active_plots.manifest) {
                error!("Failed to save library_plots.json after delete: {e}");
            } else {
                info!("Deleted plot '{}' and restored base floor", plot.id);
            }
        }
    }

    if !dirty_chunks.is_empty() {
        mark_plot_chunks_dirty(&dirty_chunks, &mut queues, &mut map_cache);
    }
}

fn update_display_world_plot_banner(
    mut commands: Commands,
    terrain_gen: Option<Res<TerrainGenerator>>,
    active_plots: Res<ActiveLibraryPlots>,
    app_font: Option<Res<AppFont>>,
    mut banner_q: Query<(&mut Visibility, &mut BorderColor), With<DisplayWorldPlotBanner>>,
    mut text_q: Query<&mut Text, With<DisplayWorldPlotBannerText>>,
) {
    let in_display_world = terrain_gen.as_ref().is_some_and(|g| g.block_lab_mode);

    if banner_q.is_empty() {
        if !in_display_world {
            return;
        }
        let text_font = match app_font {
            Some(ref af) => TextFont {
                font: af.body(),
                font_size: FontSize::Px(14.0),
                ..default()
            },
            None => TextFont::from_font_size(14.0),
        };
        commands
            .spawn((
                DisplayWorldPlotBanner,
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(16.0),
                    top: px(46.0),
                    padding: UiRect::axes(px(14.0), px(7.0)),
                    border: UiRect::all(px(1.5)),
                    display: Display::Flex,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.045, 0.04, 0.068, 0.88)),
                BorderColor::all(Color::srgba(0.54, 0.56, 0.64, 0.9)),
                Visibility::Hidden,
                ZIndex(180),
            ))
            .with_children(|pill| {
                pill.spawn((
                    DisplayWorldPlotBannerText,
                    Pickable::IGNORE,
                    Text::new(""),
                    text_font,
                    TextColor(Color::srgba(0.95, 0.96, 0.98, 1.0)),
                    text_shadow_default(),
                ));
            });
        return;
    }

    let Some((mut vis, mut border)) = banner_q.iter_mut().next() else {
        return;
    };
    if !in_display_world {
        *vis = Visibility::Hidden;
        return;
    }
    let Some(idx) = active_plots.current_plot_idx else {
        *vis = Visibility::Hidden;
        return;
    };
    let Some(plot) = active_plots.manifest.plots.get(idx) else {
        *vis = Visibility::Hidden;
        return;
    };

    *vis = Visibility::Inherited;
    let base_col = category_gizmo_color(&plot.category, false).to_srgba();
    *border = BorderColor::all(Color::srgba(
        base_col.red,
        base_col.green,
        base_col.blue,
        0.9,
    ));

    if let Some(mut text) = text_q.iter_mut().next() {
        let sx = plot.max[0] - plot.min[0] + 1;
        let sy = plot.max[1] - plot.min[1] + 1;
        let sz = plot.max[2] - plot.min[2] + 1;
        let mut label = format!(
            "PLOT  {}  •  {} / {}  •  {}×{}×{}",
            plot.id, plot.category, plot.family, sx, sy, sz
        );
        if let Some(ref cb) = active_plots.clipboard {
            label.push_str(&format!("  [Clip: {}]", cb.source_id));
        }
        if text.0 != label {
            text.0 = label;
        }
    }
}
