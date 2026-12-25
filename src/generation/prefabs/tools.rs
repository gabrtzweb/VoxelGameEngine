use bevy::prelude::*;

use super::registry::{LibraryPlotsManifest, load_library_plots_manifest};
use crate::generation::TerrainGenerator;
use crate::player::Player;

#[derive(Resource, Default)]
pub struct ActiveLibraryPlots {
    pub manifest: LibraryPlotsManifest,
    pub loaded: bool,
    pub show_wireframes: bool,
    pub current_plot_idx: Option<usize>,
}

pub struct PrefabLibraryToolsPlugin;

impl Plugin for PrefabLibraryToolsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ActiveLibraryPlots {
            manifest: LibraryPlotsManifest::default(),
            loaded: false,
            show_wireframes: true,
            current_plot_idx: None,
        })
        .add_systems(Update, draw_display_world_plot_gizmos);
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
        gizmos.line(anc - Vec3::X * arm, anc + Vec3::X * arm, Color::srgb(0.25, 0.98, 0.55));
        gizmos.line(anc - Vec3::Z * arm, anc + Vec3::Z * arm, Color::srgb(0.25, 0.98, 0.55));
        gizmos.line(anc, anc + Vec3::Y * 0.9, Color::srgb(1.0, 0.85, 0.25));
    }
    active_plots.current_plot_idx = current_idx;
}
