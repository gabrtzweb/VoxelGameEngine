use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

use super::generator::TerrainGenerator;
use crate::player::InspectorInteraction;

pub struct TerrainInspectorPlugin;

impl Plugin for TerrainInspectorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            EguiPrimaryContextPass,
            terrain_inspector_ui.run_if(|inspector: Res<InspectorInteraction>| inspector.active),
        );
    }
}

pub fn terrain_inspector_ui(
    mut contexts: EguiContexts,
    mut generator: ResMut<TerrainGenerator>,
    player_query: Query<&Transform, With<crate::player::Player>>,
    env_status: Option<Res<crate::player::PlayerEnvironmentStatus>>,
    mut streaming_settings: Option<
        ResMut<crate::world::streaming::manager::ChunkStreamingSettings>,
    >,
    mesh_registry: Option<Res<crate::meshing::ChunkMeshRegistry>>,
    lod_registry: Option<Res<crate::meshing::LodMeshRegistry>>,
    world: Option<Res<crate::world::VoxelWorld>>,
    mut active_plots: Option<ResMut<super::prefabs::tools::ActiveLibraryPlots>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    egui::Window::new("Terrain & World Generation Inspector")
        .id(egui::Id::new("terrain_world_gen_inspector_window"))
        .default_pos(egui::pos2(840.0, 30.0))
        .default_width(380.0)
        .resizable(true)
        .collapsible(true)
        .show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading("World Generation");
                if ui.button("Regenerate World").clicked() {
                    generator.version = generator.version.wrapping_add(1);
                }
            });
            ui.label(
                "Tweak world parameters live and click 'Regenerate World' to reload all chunks.",
            );
            ui.separator();

            let mut world_changed = false;

            egui::CollapsingHeader::new("Live Telemetry & Diagnostics")
                .default_open(true)
                .show(ui, |ui| {
                    if let Some(transform) = player_query.iter().next() {
                        let pos = transform.translation;
                        ui.label(format!(
                            "Player Pos: ({:.1}, {:.1}, {:.1})",
                            pos.x, pos.y, pos.z
                        ));

                        let (_, biome, _, sample) = generator.active_sample_column_data(
                            pos.x.round() as i32,
                            pos.z.round() as i32,
                        );
                        ui.label(format!("Current Biome: {}", biome.name()));
                        ui.label(format!(
                            "Region: C: {:+.3} | E: {:+.3} | R: {:+.3}",
                            sample.continentalness, sample.erosion, sample.ridges
                        ));
                        ui.label(format!(
                            "Climate: T: {:+.3} | H: {:+.3} | D: {:+.3}",
                            sample.temperature, sample.humidity, sample.depth
                        ));
                    }
                    if let Some(ref status) = env_status {
                        ui.label(format!(
                            "Camera Underwater: {} (submersion: {:.2})",
                            status.is_camera_in_water, status.submersion
                        ));
                    }
                });

            egui::CollapsingHeader::new("Geography & Elevation")
                .default_open(true)
                .show(ui, |ui| {
                    if ui
                        .add(
                            egui::Slider::new(&mut generator.sea_level, 0..=24)
                                .text("Sea Level (voxels)"),
                        )
                        .changed()
                    {
                        generator.laboratory_map =
                            std::sync::Arc::new(super::laboratory_map::LaboratoryWorldMap {
                                sea_level: generator.sea_level,
                                world_radius: generator.laboratory_map.world_radius,
                            });
                        world_changed = true;
                    }
                });

            egui::CollapsingHeader::new("Strata & Minerals")
                .default_open(false)
                .show(ui, |ui| {
                    world_changed |= ui
                        .add(
                            egui::Slider::new(&mut generator.strata.mid_crust_y, -200..=0)
                                .text("Blackstone Level Y"),
                        )
                        .changed();
                    world_changed |= ui
                        .add(
                            egui::Slider::new(&mut generator.strata.deep_crust_y, -250..=-50)
                                .text("Deep Crust Y"),
                        )
                        .changed();
                });

            if world_changed {
                generator.version = generator.version.wrapping_add(1);
            }

            egui::CollapsingHeader::new("Render Distance & LOD (Stage 13.1)")
                .default_open(true)
                .show(ui, |ui| {
                    if let Some(ref mut settings) = streaming_settings {
                        ui.add(
                            egui::Slider::new(&mut settings.render_distance, 2..=16)
                                .text("Real Render Distance (LOD 0)"),
                        );
                        ui.add(
                            egui::Slider::new(&mut settings.lod_render_distance, 0..=64)
                                .text("LOD Render Distance (Far Horizon)"),
                        );
                        if settings.lod_render_distance == 0 {
                            ui.label(
                                egui::RichText::new(
                                    "LOD chunks disabled (0 chunks beyond real distance)",
                                )
                                .italics()
                                .color(egui::Color32::from_rgb(200, 160, 80)),
                            );
                        } else {
                            let total_r = settings.render_distance + settings.lod_render_distance;
                            ui.label(format!(
                                "Total Horizon: {} chunks (~{}m radius)",
                                total_r,
                                total_r * 16
                            ));
                        }
                    }
                    if let Some(ref real_reg) = mesh_registry {
                        ui.label(format!(
                            "Real Mesh Chunks (LOD 0): {} | {} verts ({} tris)",
                            real_reg.len(),
                            real_reg.total_vertices(),
                            real_reg.total_triangles()
                        ));
                    }
                    if let Some(ref lod_reg) = lod_registry {
                        let lod1_count = lod_reg.lod_count(crate::meshing::ChunkLod::Lod1);
                        let lod2_count = lod_reg.lod_count(crate::meshing::ChunkLod::Lod2);
                        let lod3_count = lod_reg.lod_count(crate::meshing::ChunkLod::Lod3);
                        ui.label(format!(
                            "LOD Meshes: {} (1x1: {}, 2x2: {}, 4x4: {}) | {} verts ({} tris)",
                            lod_reg.len(),
                            lod1_count,
                            lod2_count,
                            lod3_count,
                            lod_reg.total_vertices(),
                            lod_reg.total_triangles()
                        ));
                    }
                });

            if generator.block_lab_mode
                && let Some(ref mut plots_res) = active_plots
            {
                ui.add_space(6.0);
                egui::CollapsingHeader::new("Display World — Prefab Library")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.checkbox(&mut plots_res.show_wireframes, "Show Plot Wireframes");
                        let reg = super::prefabs::get_prefab_registry();
                        ui.label(format!(
                            "Plots: {} | Loaded Prefabs: {}",
                            plots_res.manifest.plots.len(),
                            reg.total_count()
                        ));
                        let mut pending_export_plot = None;
                        if let Some(idx) = plots_res.current_plot_idx
                            && let Some(plot) = plots_res.manifest.plots.get_mut(idx)
                        {
                            ui.separator();
                            ui.label(format!("Active Plot: {}", plot.id));
                            ui.label(format!(
                                "Category: {} / {}  ({}x{}x{})",
                                plot.category,
                                plot.family,
                                plot.max[0] - plot.min[0] + 1,
                                plot.max[1] - plot.min[1] + 1,
                                plot.max[2] - plot.min[2] + 1,
                            ));
                            ui.add(egui::Slider::new(&mut plot.weight, 0.1..=5.0).text("Weight"));
                            ui.horizontal(|ui| {
                                ui.label("Air:");
                                ui.selectable_value(
                                    &mut plot.air_mode,
                                    "ignore".to_string(),
                                    "Ignore",
                                );
                                ui.selectable_value(
                                    &mut plot.air_mode,
                                    "carve".to_string(),
                                    "Carve",
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label("Found.:");
                                ui.selectable_value(
                                    &mut plot.foundation,
                                    "none".to_string(),
                                    "None",
                                );
                                ui.selectable_value(
                                    &mut plot.foundation,
                                    "roots_down".to_string(),
                                    "Roots",
                                );
                                ui.selectable_value(
                                    &mut plot.foundation,
                                    "stone_skirt".to_string(),
                                    "Stone",
                                );
                            });
                            if world.is_some() && ui.button("Export Active Plot").clicked() {
                                pending_export_plot = Some(plot.clone());
                            }
                        } else {
                            ui.label("Walk into a plot to inspect/edit it.");
                        }
                        if let (Some(w), Some(plot)) = (world.as_ref(), pending_export_plot) {
                            let _ =
                                super::prefabs::save_library_plots_manifest(&plots_res.manifest);
                            match super::prefabs::export_plot_from_world(w, &generator, &plot) {
                                Ok(n) => {
                                    let total = super::prefabs::reload_prefab_registry();
                                    info!(
                                        "Exported plot {} ({n} blocks; {total} loaded)",
                                        plot.id
                                    );
                                }
                                Err(e) => error!("Export failed for {}: {e}", plot.id),
                            }
                        }
                        ui.horizontal(|ui| {
                            if let Some(ref w) = world
                                && ui.button("Export All Plots").clicked()
                            {
                                let _ = super::prefabs::save_library_plots_manifest(
                                    &plots_res.manifest,
                                );
                                match super::prefabs::export_all_library_plots(w, &generator) {
                                    Ok((cnt, blks)) => {
                                        info!("Exported {cnt} prefabs ({blks} blocks)");
                                    }
                                    Err(e) => error!("Bulk export failed: {e}"),
                                }
                            }
                            if ui.button("Reload Prefabs").clicked() {
                                let total = super::prefabs::reload_prefab_registry();
                                plots_res.loaded = false;
                                info!("Reloaded {total} prefabs from assets/prefabs/");
                            }
                        });
                    });
            }

            ui.add_space(8.0);
            if ui.button("Reset Defaults").clicked() {
                let v = generator.version.wrapping_add(1);
                *generator = TerrainGenerator::default();
                generator.version = v;
                if let Some(ref mut settings) = streaming_settings {
                    **settings =
                        crate::world::streaming::manager::ChunkStreamingSettings::default();
                }
            }
        });
}
