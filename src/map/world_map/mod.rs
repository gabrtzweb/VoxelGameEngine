pub mod input;
pub mod preload;
pub mod render;
pub mod ui;
pub mod waypoints;

use input::*;
pub use preload::PreloadedWorldMap;
use preload::*;
use render::*;
use ui::*;
pub use waypoints::{MapWaypoint, WaypointKind, WorldWaypoints};

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::menu::MenuState;

pub const WORLD_MAP_WIDTH: u32 = 900;
pub const WORLD_MAP_HEIGHT: u32 = 440;
pub(super) const WORLD_MAP_VIEWPORT_WIDTH: f32 = 1800.0;
pub(super) const WORLD_MAP_VIEWPORT_HEIGHT: f32 = 880.0;
pub const WORLD_MARKER_SIZE: f32 = 28.0;
pub(super) const WAYPOINT_PIN_SIZE: f32 = 22.0;

/// Overlay modes selectable on the `[M]` World Map.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum MapOverlayMode {
    #[default]
    Terrain,
    Biomes,
}

impl MapOverlayMode {
    #[inline]
    pub fn next(self) -> Self {
        match self {
            Self::Terrain => Self::Biomes,
            Self::Biomes => Self::Terrain,
        }
    }

    #[inline]
    pub fn loc_key(self) -> &'static str {
        match self {
            Self::Terrain => "map.overlay.terrain",
            Self::Biomes => "map.overlay.micro_biomes",
        }
    }

    #[inline]
    pub fn fallback_label(self) -> &'static str {
        match self {
            Self::Terrain => "Terrain",
            Self::Biomes => "Biomes",
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldMapLayers {
    pub show_player_marker: bool,
    pub show_waypoints: bool,
    pub show_chunk_grid: bool,
    pub follow_day_night: bool,
    pub show_elevation: bool,
    pub overlay_mode: MapOverlayMode,
}

impl Default for WorldMapLayers {
    fn default() -> Self {
        Self {
            show_player_marker: true,
            show_waypoints: true,
            show_chunk_grid: false,
            follow_day_night: true,
            show_elevation: true,
            overlay_mode: MapOverlayMode::Terrain,
        }
    }
}

#[derive(Resource, Default)]
pub(super) struct WorldMapContextMenu {
    pub(super) open: bool,
    pub(super) viewport_pos: Vec2,
    pub(super) world_x: i32,
    pub(super) world_z: i32,
}

pub(super) const MAP_SIDEBAR_COLLAPSED_WIDTH: f32 = 56.0;
pub(super) const MAP_SIDEBAR_EXPANDED_WIDTH: f32 =
    crate::menu::theme::palette::DRAWER_COL1_WIDTH;
pub(super) const MAP_SIDEBAR_HIDDEN_OFFSET: f32 = MAP_SIDEBAR_EXPANDED_WIDTH + 14.0;

#[derive(Resource, Debug)]
pub(super) struct WorldMapSidebarState {
    pub(super) pinned_open: bool,
    pub(super) hover_expanded: bool,
    pub(super) suppress_hover_until_leave: bool,
    pub(super) collapse_grace: f32,
    pub(super) anim_t: f32,
}

impl Default for WorldMapSidebarState {
    fn default() -> Self {
        Self {
            pinned_open: false,
            hover_expanded: false,
            suppress_hover_until_leave: false,
            collapse_grace: 0.0,
            anim_t: 0.0,
        }
    }
}

#[derive(Component)]
pub(super) struct WorldMapSidebarCollapsedStrip;

#[derive(Component)]
pub(super) struct WorldMapSidebarDrawer;

#[derive(Component)]
pub(super) struct WorldMapSidebarStripArrow;

#[derive(Component)]
pub(super) struct WorldMapSidebarToggleBtn;

#[derive(Component)]
pub(super) struct WorldMapSidebarToggleIcon;

#[derive(Component)]
pub struct WorldMapRoot;

#[derive(Component)]
pub struct WorldMapFrame;

#[derive(Component)]
pub struct WorldMapViewport;

#[derive(Component)]
pub struct WorldMapPlayerMarker;

#[derive(Component)]
pub struct WorldMapInfoText;

#[derive(Component)]
pub struct WorldMapCursorText;

#[derive(Component)]
pub(super) struct WorldMapWaypointPinsContainer;

#[derive(Component)]
pub(super) struct WorldMapWaypointPin {
    pub(super) world_x: i32,
    pub(super) world_z: i32,
}

#[derive(Component)]
pub(super) struct WorldMapPlacementGhost;

#[derive(Component)]
pub(super) struct WorldMapWaypointListContainer;

#[derive(Component, Clone, Copy)]
pub(super) struct WaypointIconPickerButton(WaypointKind);

#[derive(Component, Clone, Copy)]
pub(super) struct WaypointFocusButton {
    pub(super) x: i32,
    pub(super) z: i32,
}

#[derive(Component, Clone, Copy)]
pub(super) struct WaypointRenameButton(u32);

#[derive(Component, Clone, Copy)]
pub(super) struct WaypointDeleteButton(u32);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum WorldMapLayerKind {
    OverlayMode,
    PlayerMarker,
    Waypoints,
    ChunkGrid,
    DayNight,
    Elevation,
}

#[derive(Component)]
pub(super) struct LayerStateText(WorldMapLayerKind);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum WorldMapAction {
    CenterPlayer,
    CreateWaypoint,
}

#[derive(Component)]
pub(super) struct MapContextMenuRoot;

#[derive(Component)]
pub(super) struct MapContextMenuCoordsText;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum MapContextAction {
    AddWaypoint,
    Teleport,
    Cancel,
}

#[derive(Resource)]
pub struct WorldMapState {
    pub center: Vec2,
    pub zoom: f32,
    pub is_dragging: bool,
    pub last_cursor_screen_pos: Option<Vec2>,
    pub terrain_image: Handle<Image>,
    pub marker_image: Handle<Image>,
    pub last_drawn_center: Vec2,
    pub last_drawn_zoom: f32,
    pub last_drawn_aspect: f32,
    pub last_cache_version: u64,
    pub last_preloaded_version: u64,
    pub last_preload_enabled: bool,
    pub last_drawn_layers: WorldMapLayers,
    pub last_drawn_time_bucket: i32,
}

pub struct WorldMapPlugin;

impl Plugin for WorldMapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldWaypoints>()
            .init_resource::<WorldMapLayers>()
            .init_resource::<WorldMapContextMenu>()
            .init_resource::<WorldMapSidebarState>()
            .init_resource::<PreloadedWorldMap>()
            .add_systems(Startup, setup_world_map_resources)
            .add_systems(Update, sync_preloaded_world_map)
            .add_systems(OnEnter(MenuState::WorldMap), spawn_world_map_ui)
            .add_systems(OnExit(MenuState::WorldMap), despawn_world_map_ui)
            .add_systems(
                Update,
                (
                    handle_waypoint_rename_typing,
                    update_world_map_sidebar_collapse,
                    handle_world_map_input,
                    handle_world_map_sidebar_buttons,
                    handle_context_menu_buttons,
                    rebuild_waypoint_ui_if_dirty,
                    sync_world_map_terrain,
                    update_world_map_ui,
                )
                    .chain()
                    .run_if(in_state(MenuState::WorldMap)),
            );
    }
}

pub(super) fn setup_world_map_resources(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
) {
    let terrain_pixels =
        [18u8, 19u8, 24u8, 255u8].repeat((WORLD_MAP_WIDTH * WORLD_MAP_HEIGHT) as usize);

    let mut terrain_img = Image::new_fill(
        Extent3d {
            width: WORLD_MAP_WIDTH,
            height: WORLD_MAP_HEIGHT,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &terrain_pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    terrain_img.sampler = ImageSampler::nearest();
    let terrain_handle = images.add(terrain_img);

    let marker_handle: Handle<Image> =
        asset_server.load("textures/interfaces/icons/decorations/marker_red.png");

    commands.insert_resource(WorldMapState {
        center: Vec2::ZERO,
        zoom: 1.0,
        is_dragging: false,
        last_cursor_screen_pos: None,
        terrain_image: terrain_handle,
        marker_image: marker_handle,
        last_drawn_center: Vec2::splat(999_999.0),
        last_drawn_zoom: -1.0,
        last_drawn_aspect: -1.0,
        last_cache_version: u64::MAX,
        last_preloaded_version: u64::MAX,
        last_preload_enabled: false,
        last_drawn_layers: WorldMapLayers::default(),
        last_drawn_time_bucket: -1,
    });
}

pub(super) fn despawn_world_map_ui(
    mut commands: Commands,
    query: Query<Entity, With<WorldMapRoot>>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
