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

    if generator.block_lab_mode
        && let Some(ref mut plots_res) = active_plots
    {
        egui::Window::new("Prefab Library Editor")
            .id(egui::Id::new("prefab_library_editor_window"))
            .default_pos(egui::pos2(30.0, 90.0))
            .default_width(370.0)
            .resizable(true)
            .collapsible(true)
            .show(ctx, |ui| {
                ui.checkbox(&mut plots_res.show_wireframes, "Show Plot Wireframes");
                ui.label(
                    egui::RichText::new(
                        "Colors: Green=Tree/Bush  Yellow=Boulder  Orange=Log  Red=Mushroom  Blue=Marine  Purple=Structure",
                    )
                    .small()
                    .color(egui::Color32::from_rgb(175, 180, 195)),
                );
                let reg = super::prefabs::get_prefab_registry();
                ui.label(format!(
                    "Plots: {} | Loaded Prefabs: {}",
                    plots_res.manifest.plots.len(),
                    reg.total_count()
                ));
                let mut pending_export_plot = None;
                let mut pending_plot_edit = None;
                if let Some(idx) = plots_res.current_plot_idx
                    && let Some(plot) = plots_res.manifest.plots.get_mut(idx)
                {
                    let plot_id_snap = plot.id.clone();
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("ID:");
                        let resp = ui.text_edit_singleline(&mut plot.id);
                        if resp.changed() {
                            let safe_id = plot.id.trim().replace(' ', "_");
                            let safe_fam = plot.family.trim().replace(' ', "_");
                            let folder = match plot.category.as_str() {
                                "tree" => format!("trees/{safe_fam}"),
                                "bush" => "bushes".to_string(),
                                "boulder" => "boulders".to_string(),
                                "fallen_log" => "fallen_logs".to_string(),
                                "mushroom" => format!("mushrooms/{safe_fam}"),
                                "marine" => format!("marine/{safe_fam}"),
                                "structure" => format!("structures/{safe_fam}"),
                                other => format!("{other}/{safe_fam}"),
                            };
                            plot.prefab_path = format!("{folder}/{safe_id}.dprefab");
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(format!("Cat: {} | Fam:", plot.category));
                        let resp = ui.text_edit_singleline(&mut plot.family);
                        if resp.changed() {
                            let safe_id = plot.id.trim().replace(' ', "_");
                            let safe_fam = plot.family.trim().replace(' ', "_");
                            let folder = match plot.category.as_str() {
                                "tree" => format!("trees/{safe_fam}"),
                                "bush" => "bushes".to_string(),
                                "boulder" => "boulders".to_string(),
                                "fallen_log" => "fallen_logs".to_string(),
                                "mushroom" => format!("mushrooms/{safe_fam}"),
                                "marine" => format!("marine/{safe_fam}"),
                                "structure" => format!("structures/{safe_fam}"),
                                other => format!("{other}/{safe_fam}"),
                            };
                            plot.prefab_path = format!("{folder}/{safe_id}.dprefab");
                        }
                    });
                    ui.label(format!(
                        "Size: {}x{}x{} -> {}",
                        plot.max[0] - plot.min[0] + 1,
                        plot.max[1] - plot.min[1] + 1,
                        plot.max[2] - plot.min[2] + 1,
                        plot.prefab_path
                    ));
                    ui.add(egui::Slider::new(&mut plot.weight, 0.1..=5.0).text("Weight"));
                    ui.horizontal(|ui| {
                        ui.label("Air:");
                        ui.selectable_value(&mut plot.air_mode, "ignore".to_string(), "Ignore");
                        ui.selectable_value(&mut plot.air_mode, "carve".to_string(), "Carve");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Found.:");
                        ui.selectable_value(&mut plot.foundation, "none".to_string(), "None");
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
                    let plot_snap = plot.clone();
                    if world.is_some() {
                        ui.horizontal(|ui| {
                            if ui.button("Copy").clicked() {
                                pending_plot_edit =
                                    Some(super::prefabs::PlotEditAction::CopyActive);
                            }
                            if ui.button("Mirror X").clicked() {
                                pending_plot_edit =
                                    Some(super::prefabs::PlotEditAction::MirrorActiveX);
                            }
                            if ui.button("Mirror Z").clicked() {
                                pending_plot_edit =
                                    Some(super::prefabs::PlotEditAction::MirrorActiveZ);
                            }
                            if ui.button("Clear").clicked() {
                                pending_plot_edit =
                                    Some(super::prefabs::PlotEditAction::ClearActive);
                            }
                        });
                        let confirming_this =
                            plots_res.confirm_delete_plot_id.as_deref() == Some(&plot_id_snap);
                        ui.horizontal(|ui| {
                            if ui.button("Export Active Plot").clicked() {
                                pending_export_plot = Some(plot_snap);
                            }
                            if confirming_this {
                                if ui
                                    .button(
                                        egui::RichText::new("Confirm Delete")
                                            .color(egui::Color32::from_rgb(245, 95, 95)),
                                    )
                                    .clicked()
                                {
                                    pending_plot_edit =
                                        Some(super::prefabs::PlotEditAction::DeleteActive);
                                }
                                if ui.button("Cancel").clicked() {
                                    plots_res.confirm_delete_plot_id = None;
                                }
                            } else if ui.button("Delete Plot").clicked() {
                                plots_res.confirm_delete_plot_id = Some(plot_id_snap);
                            }
                        });
                    }
                } else {
                    plots_res.confirm_delete_plot_id = None;
                    ui.label("Walk into a plot to inspect/rename/edit/delete it.");
                }
                if plots_res.current_plot_idx.is_some()
                    && world.is_some()
                    && let Some(ref cb) = plots_res.clipboard
                {
                    ui.label(
                        egui::RichText::new(format!(
                            "Clipboard: {} ({} blocks)",
                            cb.source_id,
                            cb.blocks.len()
                        ))
                        .small(),
                    );
                    ui.horizontal(|ui| {
                        for (step, label) in [(0u8, "0°"), (1, "90°"), (2, "180°"), (3, "270°")] {
                            ui.selectable_value(&mut plots_res.paste_rot_steps, step, label);
                        }
                        if ui.button("Paste").clicked() {
                            pending_plot_edit = Some(super::prefabs::PlotEditAction::PasteActive {
                                rot_steps: plots_res.paste_rot_steps,
                            });
                        }
                    });
                }
                if let Some(action) = pending_plot_edit {
                    plots_res.pending_edit = Some(action);
                }
                if let (Some(w), Some(plot)) = (world.as_ref(), pending_export_plot) {
                    let _ = super::prefabs::save_library_plots_manifest(&plots_res.manifest);
                    match super::prefabs::export_plot_from_world(w, &generator, &plot) {
                        Ok((n, changed)) => {
                            if changed {
                                let total = super::prefabs::reload_prefab_registry();
                                info!(
                                    "Exported plot {} ({n} blocks; {total} loaded)",
                                    plot.id
                                );
                            } else {
                                info!("Plot {} unchanged ({n} blocks)", plot.id);
                            }
                        }
                        Err(e) => error!("Export failed for {}: {e}", plot.id),
                    }
                }

                ui.separator();
                egui::CollapsingHeader::new("+ Spawn Prefab Plot Here")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Search:");
                            ui.text_edit_singleline(&mut plots_res.spawn_filter);
                        });
                        let filter_lower = plots_res.spawn_filter.trim().to_ascii_lowercase();
                        let all_prefabs = reg.all_prefabs_sorted();
                        let filtered: Vec<_> = all_prefabs
                            .into_iter()
                            .filter(|p| {
                                filter_lower.is_empty()
                                    || p.id.to_ascii_lowercase().contains(&filter_lower)
                                    || p.family.to_ascii_lowercase().contains(&filter_lower)
                                    || p.category.to_ascii_lowercase().contains(&filter_lower)
                            })
                            .collect();
                        if !filtered
                            .iter()
                            .any(|p| p.id == plots_res.selected_spawn_prefab_id)
                            && let Some(first) = filtered.first()
                        {
                            plots_res.selected_spawn_prefab_id = first.id.clone();
                        }
                        let selected_label = filtered
                            .iter()
                            .find(|p| p.id == plots_res.selected_spawn_prefab_id)
                            .map(|p| format!("{}/{}/{}", p.category, p.family, p.id))
                            .unwrap_or_else(|| "(no match)".to_string());
                        egui::ComboBox::from_id_salt("spawn_prefab_picker")
                            .width(260.0)
                            .selected_text(selected_label)
                            .show_ui(ui, |ui| {
                                for p in &filtered {
                                    let lbl = format!("{}/{}/{}", p.category, p.family, p.id);
                                    ui.selectable_value(
                                        &mut plots_res.selected_spawn_prefab_id,
                                        p.id.clone(),
                                        lbl,
                                    );
                                }
                            });
                        ui.horizontal(|ui| {
                            ui.label("Rotation:");
                            for (step, label) in
                                [(0u8, "0°"), (1, "90°"), (2, "180°"), (3, "270°")]
                            {
                                ui.selectable_value(&mut plots_res.spawn_rot_steps, step, label);
                            }
                        });
                        if let Some(tf) = player_query.iter().next()
                            && !plots_res.selected_spawn_prefab_id.is_empty()
                            && ui.button("Spawn Plot at Player").clicked()
                        {
                            plots_res.pending_spawn =
                                Some(super::prefabs::tools::SpawnPrefabPlotRequest {
                                    prefab_id: plots_res.selected_spawn_prefab_id.clone(),
                                    center_xz: IVec2::new(
                                        tf.translation.x.floor() as i32,
                                        tf.translation.z.floor() as i32,
                                    ),
                                    rot_steps: plots_res.spawn_rot_steps,
                                });
                        }
                    });

                egui::CollapsingHeader::new("+ Create New Plot Here")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("ID:");
                            ui.text_edit_singleline(&mut plots_res.new_id);
                        });
                        ui.horizontal(|ui| {
                            ui.label("Cat:");
                            for cat in [
                                "tree",
                                "bush",
                                "boulder",
                                "mushroom",
                                "marine",
                                "structure",
                            ] {
                                ui.selectable_value(
                                    &mut plots_res.new_category,
                                    cat.to_string(),
                                    cat,
                                );
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Family:");
                            ui.text_edit_singleline(&mut plots_res.new_family);
                        });
                        ui.horizontal(|ui| {
                            ui.label("Size:");
                            ui.selectable_value(&mut plots_res.new_size_preset, 0, "9x10");
                            ui.selectable_value(&mut plots_res.new_size_preset, 1, "15x24");
                            ui.selectable_value(&mut plots_res.new_size_preset, 2, "19x32");
                            ui.selectable_value(&mut plots_res.new_size_preset, 3, "21x22");
                        });
                        if let Some(tf) = player_query.iter().next()
                            && ui.button("Place New Plot at Player").clicked()
                        {
                            let (half_xz, height) = match plots_res.new_size_preset {
                                0 => (4, 10),
                                1 => (7, 24),
                                2 => (9, 32),
                                _ => (10, 22),
                            };
                            plots_res.pending_create =
                                Some(super::prefabs::tools::CreatePlotRequest {
                                    id: plots_res.new_id.clone(),
                                    category: plots_res.new_category.clone(),
                                    family: plots_res.new_family.clone(),
                                    half_xz,
                                    height,
                                    air_mode: plots_res.new_air_mode.clone(),
                                    foundation: plots_res.new_foundation.clone(),
                                    center_xz: IVec2::new(
                                        tf.translation.x.floor() as i32,
                                        tf.translation.z.floor() as i32,
                                    ),
                                });
                        }
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    if let Some(ref w) = world
                        && ui.button("Export Modified Plots").clicked()
                    {
                        let _ = super::prefabs::save_library_plots_manifest(&plots_res.manifest);
                        match super::prefabs::export_all_library_plots(w, &generator) {
                            Ok((cnt, blks)) => {
                                info!("Exported {cnt} modified prefab(s) ({blks} blocks)");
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
}
