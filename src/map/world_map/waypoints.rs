use bevy::prelude::*;

use crate::core::Localization;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub enum WaypointKind {
    #[default]
    Target,
    Home,
    Mark,
    Camp,
    Mine,
    Danger,
    Star,
}

impl WaypointKind {
    pub const ALL: [Self; 7] = [
        Self::Target,
        Self::Home,
        Self::Mark,
        Self::Camp,
        Self::Mine,
        Self::Danger,
        Self::Star,
    ];

    pub fn icon_path(self) -> &'static str {
        match self {
            Self::Target => "textures/interfaces/icons/decorations/wp_target.png",
            Self::Home => "textures/interfaces/icons/decorations/wp_home.png",
            Self::Mark => "textures/interfaces/icons/decorations/x_mark.png",
            Self::Camp => "textures/interfaces/icons/decorations/wp_camp.png",
            Self::Mine => "textures/interfaces/icons/decorations/wp_mine.png",
            Self::Danger => "textures/interfaces/icons/decorations/wp_skull.png",
            Self::Star => "textures/interfaces/icons/decorations/wp_star.png",
        }
    }

    pub fn name_loc_key(self) -> &'static str {
        match self {
            Self::Target => "map.wp_kind.target",
            Self::Home => "map.wp_kind.home",
            Self::Mark => "map.wp_kind.mark",
            Self::Camp => "map.wp_kind.camp",
            Self::Mine => "map.wp_kind.mine",
            Self::Danger => "map.wp_kind.danger",
            Self::Star => "map.wp_kind.star",
        }
    }

    pub fn default_name(self) -> &'static str {
        match self {
            Self::Target => "Target",
            Self::Home => "Home",
            Self::Mark => "Mark",
            Self::Camp => "Camp",
            Self::Mine => "Mine",
            Self::Danger => "Danger",
            Self::Star => "Star",
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MapWaypoint {
    pub id: u32,
    pub name: String,
    pub x: i32,
    pub z: i32,
    pub kind: WaypointKind,
}

#[derive(Resource)]
pub struct WorldWaypoints {
    pub waypoints: Vec<MapWaypoint>,
    pub next_id: u32,
    pub selected_kind: WaypointKind,
    pub editing_id: Option<u32>,
    pub edit_cursor: usize,
    pub placing_mode: bool,
    pub ui_dirty: bool,
}

impl Default for WorldWaypoints {
    fn default() -> Self {
        Self {
            waypoints: Vec::new(),
            next_id: 1,
            selected_kind: WaypointKind::Target,
            editing_id: None,
            edit_cursor: 0,
            placing_mode: false,
            ui_dirty: true,
        }
    }
}

impl WorldWaypoints {
    pub fn add(&mut self, loc: Option<&Localization>, x: i32, z: i32) {
        let id = self.next_id;
        self.next_id += 1;
        let kind = self.selected_kind;
        let kind_count = self.waypoints.iter().filter(|w| w.kind == kind).count() + 1;
        let base_name = loc.map_or(kind.default_name(), |l| l.t(kind.name_loc_key()));
        self.waypoints.push(MapWaypoint {
            id,
            name: format!("{base_name} {kind_count}"),
            x,
            z,
            kind,
        });
        self.ui_dirty = true;
    }

    pub fn remove(&mut self, id: u32) {
        let prev_len = self.waypoints.len();
        self.waypoints.retain(|w| w.id != id);
        if self.editing_id == Some(id) {
            self.editing_id = None;
        }
        if self.waypoints.len() != prev_len {
            self.ui_dirty = true;
        }
    }
}
