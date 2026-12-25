pub mod exporter;
pub mod format;
pub mod jigsaw;
pub mod registry;
pub mod stamper;
pub mod tools;
pub mod transform;

pub use exporter::{export_all_library_plots, export_plot_from_world};
pub use format::{
    AirMode, FoundationMode, PrefabBlock, PrefabData, PrefabLodMetrics, PrefabMarkerEntry,
    PrefabRotation, PrefabSocketEntry, compute_lod_metrics, parse_prefab, serialize_prefab,
};
pub use jigsaw::{
    JigsawPiece, assemble_jigsaw_structure, stamp_assembled_structure_into_chunk,
};
pub use registry::{
    LIBRARY_PLOTS_PATH, LibraryPlot, LibraryPlotsManifest, PrefabRegistry, get_prefab_registry,
    load_library_plots_manifest, reload_prefab_registry, save_library_plots_manifest,
};
pub use stamper::stamp_prefab_into_chunk;
pub use tools::{PlotClipboard, PlotEditAction, PrefabLibraryToolsPlugin};
pub use transform::{
    PaletteSwap, mirror_offset_x, mirror_offset_z, mirror_shape_orient_x, mirror_shape_orient_z,
    rotate_offset_cw, rotate_shape_orient_cw,
};
