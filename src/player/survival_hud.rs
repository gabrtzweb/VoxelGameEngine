use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::{
    asset::RenderAssetUsages,
    camera::{ClearColorConfig, RenderTarget, visibility::RenderLayers},
    picking::Pickable,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
};

use crate::{
    core::{AppFont, Localization, text_shadow_default},
    menu::{MenuState, theme::palette},
    world::WorldSession,
};

use super::{
    GameMode, InspectorInteraction, PLAYER_EYE_HEIGHT, Player, PlayerEnvironmentStatus,
    PlayerInventory, PlayerMotion, SelectedSubrace, WorldSpawnPoint, controller::PlayerCamera,
};

const RING_TEX_SIZE: u32 = 64;
const BASE_RING_DISPLAY_SIZE: f32 = 62.0;
const BASE_RING_ICON_SIZE: f32 = 28.0;
const BASE_PORTRAIT_SIZE: f32 = 148.0;
const BASE_PORTRAIT_INNER: f32 = 120.0;
const BASE_STATUS_SQ_SIZE: f32 = 34.0;
const BASE_HEALTH_WIDTH: f32 = 340.0;
const BASE_HEALTH_HEIGHT: f32 = 24.0;
const BASE_MANA_WIDTH: f32 = 280.0;
const BASE_MANA_HEIGHT: f32 = 20.0;
const BASE_STAMINA_WIDTH: f32 = 360.0;
const BASE_STAMINA_HEIGHT: f32 = 20.0;
const BASE_CLIMATE_BADGE_SIZE: f32 = 44.0;
const BASE_CLIMATE_ICON_SIZE: f32 = 25.0;
const BASE_HUD_LEFT: f32 = 24.0;
const BASE_HUD_RIGHT: f32 = 24.0;
const BASE_HUD_BOTTOM: f32 = 18.0;

#[derive(Resource, Debug, Clone)]
pub struct PlayerExperience {
    pub level: u32,
    pub xp: u32,
    pub xp_to_next: u32,
}

impl Default for PlayerExperience {
    fn default() -> Self {
        Self {
            level: 1,
            xp: 0,
            xp_to_next: 100,
        }
    }
}

#[derive(Resource)]
struct PortraitPreviewState {
    skin_tex: Handle<Image>,
    frames_remaining: u8,
}

#[derive(Component)]
struct PortraitCamera;

#[derive(Component)]
struct PortraitHeadMesh;

#[derive(Component)]
struct PortraitTorsoMesh;

#[derive(Resource, Debug, Clone)]
pub struct PlayerVitals {
    pub health: f32,
    pub max_health: f32,
    pub mana: f32,
    pub max_mana: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub stamina_regen_delay: f32,
    pub stamina_exhausted: bool,
    pub is_sprinting: bool,
    pub hunger: f32,
    pub thirst: f32,
    pub temperature: f32,
    pub oxygen: f32,
    pub max_oxygen: f32,
    pub rested_timer: f32,
    pub near_campfire: bool,
    drown_tick_timer: f32,
    fall_peak_y: Option<f32>,
    was_grounded: bool,
    initialized: bool,
    last_subrace: Option<super::CharacterSubrace>,
}

impl Default for PlayerVitals {
    fn default() -> Self {
        Self {
            health: 100.0,
            max_health: 100.0,
            mana: 100.0,
            max_mana: 100.0,
            stamina: 100.0,
            max_stamina: 100.0,
            stamina_regen_delay: 0.0,
            stamina_exhausted: false,
            is_sprinting: false,
            hunger: 100.0,
            thirst: 100.0,
            temperature: 50.0,
            oxygen: 100.0,
            max_oxygen: 100.0,
            rested_timer: 0.0,
            near_campfire: false,
            drown_tick_timer: 0.0,
            fall_peak_y: None,
            was_grounded: true,
            initialized: false,
            last_subrace: None,
        }
    }
}

#[derive(Resource)]
struct VitalRingTextures {
    hunger: Handle<Image>,
    thirst: Handle<Image>,
    oxygen: Handle<Image>,
    last_hunger_pct: i32,
    last_thirst_pct: i32,
    last_oxy_pct: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ClimateBadgeKind {
    Cold,
    Neutral,
    Heat,
}

#[derive(Resource, Default)]
pub struct GameModeToastState {
    timer: f32,
    last_mode: Option<GameMode>,
    pending_custom_message: Option<String>,
}

impl GameModeToastState {
    pub fn show_message(&mut self, msg: impl Into<String>) {
        self.pending_custom_message = Some(msg.into());
    }
}

const TOAST_HOLD_SECS: f32 = 1.6;
const TOAST_FADE_SECS: f32 = 0.6;
const TOAST_TOTAL_SECS: f32 = TOAST_HOLD_SECS + TOAST_FADE_SECS;

#[derive(Component)]
struct SurvivalHudRoot;

#[derive(Component)]
struct SurvivalStatusRightRoot;

#[derive(Component)]
struct HudPortraitBox;

#[derive(Component)]
struct HudPortraitViewport;

#[derive(Component)]
struct HudStatusSquare;

#[derive(Component)]
struct HudRingColumn;

#[derive(Component)]
struct HudRingBox;

#[derive(Component)]
struct HudRingIcon;

#[derive(Component)]
struct HudHealthTrack;

#[derive(Component)]
struct HudManaTrack;

#[derive(Component)]
struct HudStaminaTrack;

#[derive(Component)]
struct HealthBarFill;

#[derive(Component)]
struct HealthBarText;

#[derive(Component)]
struct ManaBarFill;

#[derive(Component)]
struct ManaBarText;

#[derive(Component)]
struct StaminaBarFill;

#[derive(Component)]
struct StaminaBarText;

#[derive(Component)]
struct OxygenRingContainer;

#[derive(Component)]
struct HudClimateRow;

#[derive(Component)]
struct HudClimateBadge(ClimateBadgeKind);

#[derive(Component)]
struct HudClimateIcon(ClimateBadgeKind);

#[derive(Component)]
struct HudRestedBadge;

#[derive(Component)]
struct HudRestedText;

#[derive(Component)]
struct HudFoodBuffSlot(usize);

#[derive(Component)]
struct HudFoodBuffIcon(usize);

#[derive(Component)]
struct HudFoodBuffTimer(usize);

#[derive(Component)]
struct GameModeToastRoot;

#[derive(Component)]
struct GameModeToastPill;

#[derive(Component)]
struct GameModeToastText;

#[derive(Component)]
struct MiningProgressRoot;

#[derive(Component)]
struct MiningProgressFill;

pub struct SurvivalHudPlugin;

impl Plugin for SurvivalHudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerVitals>()
            .init_resource::<PlayerExperience>()
            .init_resource::<GameModeToastState>()
            .add_systems(Startup, spawn_survival_hud_and_toast)
            .add_systems(
                Update,
                (
                    sync_hud_portrait_3d,
                    sync_vitals_with_subrace_and_movement,
                    update_player_temperature,
                    sync_survival_hud_scale,
                    update_survival_hud_ui,
                    sync_survival_buffs_hud,
                    update_mining_progress_bar,
                    update_game_mode_toast,
                ),
            );
    }
}

fn create_ring_image(fraction: f32, arc_rgb: [u8; 3]) -> Image {
    let mut data = vec![0u8; (RING_TEX_SIZE * RING_TEX_SIZE * 4) as usize];
    write_ring_pixels(&mut data, fraction, arc_rgb);
    Image::new(
        Extent3d {
            width: RING_TEX_SIZE,
            height: RING_TEX_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

fn write_ring_pixels(data: &mut [u8], fraction: f32, arc_rgb: [u8; 3]) {
    let size = RING_TEX_SIZE as f32;
    let center = (size - 1.0) * 0.5;
    let inner_r = 21.5;
    let outer_r = 29.0;
    let border_r = 30.8;
    let clamped = fraction.clamp(0.0, 1.0);
    let target_angle = clamped * TAU;

    for y in 0..RING_TEX_SIZE {
        for x in 0..RING_TEX_SIZE {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = ((y * RING_TEX_SIZE + x) * 4) as usize;

            if dist > border_r + 1.0 {
                data[idx] = 0;
                data[idx + 1] = 0;
                data[idx + 2] = 0;
                data[idx + 3] = 0;
                continue;
            }

            // Clockwise angle starting from 12 o'clock (top: dx=0, dy<0)
            let mut angle = dy.atan2(dx) + FRAC_PI_2;
            if angle < 0.0 {
                angle += TAU;
            }

            let (r, g, b, a) = if dist < inner_r {
                (12u8, 15u8, 22u8, 185u8)
            } else if dist <= outer_r {
                let in_arc = clamped >= 0.999 || (clamped > 0.001 && angle <= target_angle);
                if in_arc {
                    (arc_rgb[0], arc_rgb[1], arc_rgb[2], 245u8)
                } else {
                    (32u8, 36u8, 48u8, 210u8)
                }
            } else {
                let edge = (1.0 - (dist - outer_r) / (border_r - outer_r)).clamp(0.0, 1.0);
                (8u8, 10u8, 14u8, (edge * 210.0) as u8)
            };

            data[idx] = r;
            data[idx + 1] = g;
            data[idx + 2] = b;
            data[idx + 3] = a;
        }
    }
}

fn spawn_ring_node(
    parent: &mut ChildSpawnerCommands,
    ring_handle: Handle<Image>,
    icon_handle: Handle<Image>,
) {
    parent
        .spawn((
            HudRingBox,
            Pickable::IGNORE,
            Node {
                width: px(BASE_RING_DISPLAY_SIZE),
                height: px(BASE_RING_DISPLAY_SIZE),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|slot| {
            slot.spawn((
                HudRingBox,
                Pickable::IGNORE,
                ImageNode {
                    image: ring_handle,
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    width: px(BASE_RING_DISPLAY_SIZE),
                    height: px(BASE_RING_DISPLAY_SIZE),
                    ..default()
                },
            ));
            slot.spawn((
                HudRingIcon,
                Pickable::IGNORE,
                ImageNode {
                    image: icon_handle,
                    ..default()
                },
                Node {
                    width: px(BASE_RING_ICON_SIZE),
                    height: px(BASE_RING_ICON_SIZE),
                    ..default()
                },
                ZIndex(2),
            ));
        });
}

#[allow(clippy::too_many_arguments)]
fn spawn_survival_hud_and_toast(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    app_font: Option<Res<AppFont>>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<super::CharacterAppearance>>,
) {
    let subrace = selected_subrace.map_or(super::CharacterSubrace::default(), |s| s.0);
    let app = appearance.map_or_else(super::CharacterAppearance::default, |a| a.clone());

    // Isolated 3D Head Portrait Camera + RenderTarget on RenderLayers::layer(8)
    let port_size = Extent3d {
        width: 128,
        height: 128,
        depth_or_array_layers: 1,
    };
    let mut portrait_img = Image {
        data: Some(vec![0u8; (port_size.width * port_size.height * 4) as usize]),
        ..default()
    };
    portrait_img.texture_descriptor.size = port_size;
    portrait_img.texture_descriptor.dimension = TextureDimension::D2;
    portrait_img.texture_descriptor.format = TextureFormat::Bgra8UnormSrgb;
    portrait_img.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    let portrait_handle = images.add(portrait_img);

    let portrait_skin_handle =
        images.add(super::appearance::compose_character_skin_image(&app, subrace));
    let portrait_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(portrait_skin_handle.clone()),
        perceptual_roughness: 0.85,
        reflectance: 0.15,
        cull_mode: None,
        ..default()
    });
    let px_scale = super::model::PIXEL_SCALE;
    let portrait_layer = RenderLayers::layer(8);

    commands.spawn((
        PortraitCamera,
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 36.0f32.to_radians(),
            ..default()
        }),
        Camera {
            order: -3,
            is_active: true,
            clear_color: ClearColorConfig::Custom(Color::srgba(0.05, 0.04, 0.07, 1.0)),
            ..default()
        },
        RenderTarget::Image(portrait_handle.clone().into()),
        Transform::from_xyz(0.0, 16.0 * px_scale, 27.5 * px_scale)
            .looking_at(Vec3::new(0.0, 14.8 * px_scale, 0.0), Vec3::Y),
        portrait_layer.clone(),
    ));
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.88),
            illuminance: 14_500.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(3.0, 5.0, 3.5).looking_at(Vec3::ZERO, Vec3::Y),
        portrait_layer.clone(),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.60, 0.75, 1.0),
            intensity: 34_000.0,
            range: 10.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-3.0, 2.5, -2.0),
        portrait_layer.clone(),
    ));
    commands
        .spawn((
            Transform::from_rotation(Quat::from_rotation_y(0.45)),
            Visibility::Visible,
            portrait_layer.clone(),
        ))
        .with_children(|rig| {
            rig.spawn((
                PortraitHeadMesh,
                Mesh3d(meshes.add(super::model::build_head_mesh(
                    subrace.rig_race(),
                    app.hair_style,
                    app.beard_style,
                ))),
                MeshMaterial3d(portrait_mat.clone()),
                Transform::from_translation(Vec3::new(0.0, 12.0 * px_scale, 0.0)),
                portrait_layer.clone(),
            ));
            rig.spawn((
                PortraitTorsoMesh,
                Mesh3d(meshes.add(super::model::build_torso_mesh(
                    subrace.rig_race(),
                    app.gender,
                ))),
                MeshMaterial3d(portrait_mat.clone()),
                Transform::from_translation(Vec3::ZERO),
                portrait_layer.clone(),
            ));
            rig.spawn((
                Mesh3d(meshes.add(super::model::build_left_arm_mesh())),
                MeshMaterial3d(portrait_mat.clone()),
                Transform::from_translation(Vec3::new(6.0 * px_scale, 12.0 * px_scale, 0.0))
                    .with_rotation(Quat::from_rotation_z(0.06)),
                portrait_layer.clone(),
            ));
            rig.spawn((
                Mesh3d(meshes.add(super::model::build_right_arm_mesh())),
                MeshMaterial3d(portrait_mat),
                Transform::from_translation(Vec3::new(-6.0 * px_scale, 12.0 * px_scale, 0.0))
                    .with_rotation(Quat::from_rotation_z(-0.06)),
                portrait_layer,
            ));
        });

    commands.insert_resource(PortraitPreviewState {
        skin_tex: portrait_skin_handle,
        frames_remaining: 4,
    });

    let font_handle = app_font.as_ref().map(|f| f.source());
    let make_font = |size: f32| {
        let mut tf = TextFont {
            font_size: FontSize::Px(size),
            ..default()
        };
        if let Some(ref font) = font_handle {
            tf.font = font.clone();
        }
        tf
    };

    let hunger_ring = images.add(create_ring_image(1.0, [232, 168, 52]));
    let thirst_ring = images.add(create_ring_image(1.0, [64, 182, 242]));
    let oxy_ring = images.add(create_ring_image(1.0, [82, 214, 250]));

    commands.insert_resource(VitalRingTextures {
        hunger: hunger_ring.clone(),
        thirst: thirst_ring.clone(),
        oxygen: oxy_ring.clone(),
        last_hunger_pct: 100,
        last_thirst_pct: 100,
        last_oxy_pct: 100,
    });

    let hunger_icon: Handle<Image> =
        asset_server.load("textures/interfaces/icons/hud/hud_hunger.png");
    let thirst_icon: Handle<Image> =
        asset_server.load("textures/interfaces/icons/hud/hud_thirst.png");
    let oxy_icon: Handle<Image> = asset_server.load("textures/interfaces/icons/hud/hud_oxygen.png");
    let cold_icon: Handle<Image> =
        asset_server.load("textures/interfaces/icons/hud/hud_temp_cold.png");
    let neutral_icon: Handle<Image> =
        asset_server.load("textures/interfaces/icons/hud/hud_temp_neutral.png");
    let heat_icon: Handle<Image> =
        asset_server.load("textures/interfaces/icons/hud/hud_temp_heat.png");
    let bar_frame_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/bar_frame_attached_9slice.png");
    let portrait_frame_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/portrait_frame.png");
    let status_sq_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/status_square_slot.png");

    // 1. Bottom-Left Dark Fantasy Unit Frame: [3 Small Squares] + [Taller 3D Bust Portrait] + [3 Flat-Left Attached Bars]
    commands
        .spawn((
            SurvivalHudRoot,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(BASE_HUD_LEFT),
                bottom: px(BASE_HUD_BOTTOM),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                ..default()
            },
            Visibility::Hidden,
            ZIndex(90),
        ))
        .with_children(|root| {
            // 3 Small Stacked Status Squares on the far left
            root.spawn((
                Pickable::IGNORE,
                Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(4.0),
                    margin: UiRect {
                        right: px(4.0),
                        bottom: px(4.0),
                        ..default()
                    },
                    ..default()
                },
            ))
            .with_children(|sq_col| {
                for _ in 0..3 {
                    sq_col.spawn((
                        HudStatusSquare,
                        Pickable::IGNORE,
                        ImageNode::new(status_sq_tex.clone()),
                        Node {
                            width: px(BASE_STATUS_SQ_SIZE),
                            height: px(BASE_STATUS_SQ_SIZE),
                            ..default()
                        },
                    ));
                }
            });

            // Tall Ornate Gothic Portrait Frame + Live 3D Player Bust Viewport (draws in front of bars' left edge)
            root.spawn((
                HudPortraitBox,
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Relative,
                    width: px(BASE_PORTRAIT_SIZE),
                    height: px(BASE_PORTRAIT_SIZE),
                    flex_shrink: 0.0,
                    display: Display::Flex,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                ZIndex(6),
            ))
            .with_children(|portrait| {
                portrait.spawn((
                    HudPortraitViewport,
                    Pickable::IGNORE,
                    ImageNode::new(portrait_handle),
                    Node {
                        width: px(BASE_PORTRAIT_INNER),
                        height: px(BASE_PORTRAIT_INNER),
                        ..default()
                    },
                    ZIndex(1),
                ));
                portrait.spawn((
                    Pickable::IGNORE,
                    ImageNode::new(portrait_frame_tex),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(0.0),
                        width: percent(100.0),
                        height: percent(100.0),
                        ..default()
                    },
                    ZIndex(5),
                ));
            });

            // Tightly-Stacked Attached Bars emerging from the Portrait's lower right side
            root.spawn((
                Pickable::IGNORE,
                Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexStart,
                    row_gap: px(3.0),
                    margin: UiRect {
                        left: px(-8.0),
                        bottom: px(8.0),
                        ..default()
                    },
                    ..default()
                },
                ZIndex(2),
            ))
            .with_children(|bars_col| {
                // Helper closure for Dark Fantasy flat-left attached resource bars
                let spawn_gothic_bar = |parent: &mut ChildSpawnerCommands,
                                        width: f32,
                                        height: f32,
                                        fill_color: Color,
                                        text_size: f32,
                                        text_color: Color,
                                        spawn_track: &mut dyn FnMut(&mut EntityCommands),
                                        spawn_fill: &mut dyn FnMut(&mut EntityCommands),
                                        spawn_text: &mut dyn FnMut(&mut EntityCommands)| {
                    parent
                        .spawn((
                            Pickable::IGNORE,
                            Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: px(8.0),
                                ..default()
                            },
                        ))
                        .with_children(|row| {
                            let mut track = row.spawn((
                                Pickable::IGNORE,
                                Node {
                                    position_type: PositionType::Relative,
                                    width: px(width),
                                    height: px(height),
                                    ..default()
                                },
                            ));
                            spawn_track(&mut track);
                            track.with_children(|bar| {
                                bar.spawn((
                                    Pickable::IGNORE,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(2.0),
                                        right: px(10.0),
                                        top: px(3.0),
                                        bottom: px(3.0),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.05, 0.04, 0.06, 0.92)),
                                    ZIndex(1),
                                ))
                                .with_children(|slot| {
                                    let mut fill = slot.spawn((
                                        Pickable::IGNORE,
                                        Node {
                                            position_type: PositionType::Relative,
                                            width: percent(100.0),
                                            height: percent(100.0),
                                            ..default()
                                        },
                                        BackgroundColor(fill_color),
                                    ));
                                    spawn_fill(&mut fill);
                                    fill.with_children(|f| {
                                        f.spawn((
                                            Pickable::IGNORE,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                right: px(0.0),
                                                top: px(0.0),
                                                height: px(2.0),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.22)),
                                        ));
                                    });
                                });

                                bar.spawn((
                                    Pickable::IGNORE,
                                    ImageNode {
                                        image: bar_frame_tex.clone(),
                                        image_mode: NodeImageMode::Sliced(TextureSlicer {
                                            border: BorderRect {
                                                min_inset: Vec2::new(4.0, 4.0),
                                                max_inset: Vec2::new(16.0, 4.0),
                                            },
                                            center_scale_mode: SliceScaleMode::Stretch,
                                            sides_scale_mode: SliceScaleMode::Stretch,
                                            max_corner_scale: 1.0,
                                        }),
                                        ..default()
                                    },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(0.0),
                                        right: px(0.0),
                                        top: px(0.0),
                                        bottom: px(0.0),
                                        ..default()
                                    },
                                    ZIndex(5),
                                ));
                            });

                            let mut label = row.spawn((
                                Pickable::IGNORE,
                                Text::new("100 / 100"),
                                make_font(text_size),
                                TextColor(text_color),
                                text_shadow_default(),
                            ));
                            spawn_text(&mut label);
                        });
                };

                // 1. Health Bar Row (Deep Blood Crimson)
                spawn_gothic_bar(
                    bars_col,
                    BASE_HEALTH_WIDTH,
                    BASE_HEALTH_HEIGHT,
                    Color::srgb(0.76, 0.14, 0.20),
                    14.0,
                    palette::TEXT_PRIMARY,
                    &mut |e| {
                        e.insert(HudHealthTrack);
                    },
                    &mut |e| {
                        e.insert(HealthBarFill);
                    },
                    &mut |e| {
                        e.insert(HealthBarText);
                    },
                );

                // 2. Mana Bar Row (Arcane Sapphire)
                spawn_gothic_bar(
                    bars_col,
                    BASE_MANA_WIDTH,
                    BASE_MANA_HEIGHT,
                    Color::srgb(0.18, 0.44, 0.86),
                    12.5,
                    palette::TEXT_MUTED,
                    &mut |e| {
                        e.insert(HudManaTrack);
                    },
                    &mut |e| {
                        e.insert(ManaBarFill);
                    },
                    &mut |e| {
                        e.insert(ManaBarText);
                    },
                );

                // 3. Stamina Bar Row (Burnished Amber Gold)
                spawn_gothic_bar(
                    bars_col,
                    BASE_STAMINA_WIDTH,
                    BASE_STAMINA_HEIGHT,
                    Color::srgb(0.84, 0.66, 0.20),
                    12.5,
                    palette::TEXT_MUTED,
                    &mut |e| {
                        e.insert(HudStaminaTrack);
                    },
                    &mut |e| {
                        e.insert(StaminaBarFill);
                    },
                    &mut |e| {
                        e.insert(StaminaBarText);
                    },
                );
            });
        });

    // 1B. Bottom-Right Climate, Comfort & Survival Status Cluster (aligned flush with hotbar at right edge)
    commands
        .spawn((
            SurvivalStatusRightRoot,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                right: px(BASE_HUD_RIGHT),
                bottom: px(BASE_HUD_BOTTOM),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: px(8.0),
                ..default()
            },
            Visibility::Hidden,
            ZIndex(90),
        ))
        .with_children(|right_root| {
            // Top Row: Oxygen (dynamic) + Hunger + Thirst rings side by side
            right_root
                .spawn((
                    HudRingColumn,
                    Pickable::IGNORE,
                    Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(8.0),
                        ..default()
                    },
                ))
                .with_children(|col| {
                    col.spawn((
                        OxygenRingContainer,
                        Pickable::IGNORE,
                        Node {
                            display: Display::None,
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ))
                    .with_children(|row| {
                        spawn_ring_node(row, oxy_ring, oxy_icon);
                    });

                    spawn_ring_node(col, hunger_ring, hunger_icon);
                    spawn_ring_node(col, thirst_ring, thirst_icon);
                });

            // Bottom Row: Active Food Buffs + Rested Comfort + Cold/Neutral/Heat Climate badges
            right_root
                .spawn((
                    HudClimateRow,
                    Pickable::IGNORE,
                    Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(8.0),
                        ..default()
                    },
                ))
                .with_children(|row| {
                    // Active Food/Drink Buff Pills
                    for idx in 0..crate::gameplay::consumables::MAX_ACTIVE_FOOD_BUFFS {
                        row.spawn((
                            HudFoodBuffSlot(idx),
                            Pickable::IGNORE,
                            Node {
                                display: Display::None,
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: px(5.0),
                                padding: UiRect::axes(px(6.0), px(3.0)),
                                border: UiRect::all(px(1.5)),
                                border_radius: BorderRadius::all(px(4.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.08, 0.09, 0.13, 0.88)),
                            BorderColor::all(Color::srgba(0.76, 0.62, 0.28, 0.90)),
                        ))
                        .with_children(|pill| {
                            pill.spawn((
                                HudFoodBuffIcon(idx),
                                Pickable::IGNORE,
                                ImageNode::default(),
                                Node {
                                    width: px(18.0),
                                    height: px(18.0),
                                    ..default()
                                },
                            ));
                            pill.spawn((
                                HudFoodBuffTimer(idx),
                                Pickable::IGNORE,
                                Text::new("0:00"),
                                make_font(11.0),
                                TextColor(palette::TEXT_PRIMARY),
                                text_shadow_default(),
                            ));
                        });
                    }

                    // Warmth / Rested comfort badge
                    row.spawn((
                        HudRestedBadge,
                        Pickable::IGNORE,
                        Node {
                            display: Display::None,
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(px(8.0), px(4.0)),
                            border: UiRect::all(px(1.5)),
                            border_radius: BorderRadius::all(px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.08, 0.22, 0.14, 0.88)),
                        BorderColor::all(Color::srgba(0.38, 0.84, 0.52, 0.90)),
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            HudRestedText,
                            Pickable::IGNORE,
                            Text::new("Rested 3:00"),
                            make_font(11.5),
                            TextColor(Color::srgb(0.68, 0.98, 0.76)),
                            text_shadow_default(),
                        ));
                    });

                    for (kind, icon_handle) in [
                        (ClimateBadgeKind::Cold, cold_icon),
                        (ClimateBadgeKind::Neutral, neutral_icon),
                        (ClimateBadgeKind::Heat, heat_icon),
                    ] {
                        row.spawn((
                            HudClimateBadge(kind),
                            Pickable::IGNORE,
                            Node {
                                width: px(BASE_CLIMATE_BADGE_SIZE),
                                height: px(BASE_CLIMATE_BADGE_SIZE),
                                border: UiRect::all(px(2.0)),
                                border_radius: BorderRadius::all(px(BASE_CLIMATE_BADGE_SIZE * 0.5)),
                                display: Display::Flex,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.58)),
                            BorderColor::all(Color::srgba(0.22, 0.25, 0.32, 0.55)),
                        ))
                        .with_children(|badge| {
                            badge.spawn((
                                HudClimateIcon(kind),
                                Pickable::IGNORE,
                                ImageNode {
                                    image: icon_handle,
                                    color: Color::srgba(1.0, 1.0, 1.0, 0.30),
                                    ..default()
                                },
                                Node {
                                    width: px(BASE_CLIMATE_ICON_SIZE),
                                    height: px(BASE_CLIMATE_ICON_SIZE),
                                    ..default()
                                },
                            ));
                        });
                    }
                });
        });

    // 2. Screen-Center Game Mode Switch Toast Pill (Dark Fantasy Obsidian/Silver/Crimson style)
    commands
        .spawn((
            GameModeToastRoot,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                right: px(0.0),
                top: px(0.0),
                bottom: px(0.0),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            ZIndex(220),
        ))
        .with_children(|center| {
            center
                .spawn((
                    GameModeToastPill,
                    Pickable::IGNORE,
                    Node {
                        padding: UiRect::axes(px(28.0), px(12.0)),
                        border: UiRect {
                            left: px(2.0),
                            right: px(2.0),
                            top: px(1.0),
                            bottom: px(1.0),
                        },
                        display: Display::Flex,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.045, 0.04, 0.065, 0.0)),
                    BorderColor::all(Color::srgba(0.54, 0.56, 0.64, 0.0)),
                ))
                .with_children(|toast| {
                    toast.spawn((
                        GameModeToastText,
                        Pickable::IGNORE,
                        Text::new(""),
                        make_font(18.0),
                        TextColor(Color::srgba(0.95, 0.96, 0.98, 0.0)),
                        text_shadow_default(),
                    ));
                });
        });

    // 3. Under-Crosshair Mining Progress Bar (Survival block breaking indicator)
    commands
        .spawn((
            MiningProgressRoot,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: percent(50.0),
                top: percent(50.0),
                margin: UiRect {
                    left: px(-32.0),
                    top: px(18.0),
                    ..default()
                },
                width: px(64.0),
                height: px(6.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.84)),
            BorderColor::all(Color::srgba(0.32, 0.35, 0.44, 0.88)),
            Visibility::Hidden,
            ZIndex(210),
        ))
        .with_children(|bar| {
            bar.spawn((
                MiningProgressFill,
                Pickable::IGNORE,
                Node {
                    width: percent(0.0),
                    height: percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.95, 0.80, 0.34)),
            ));
        });
}

#[allow(clippy::too_many_arguments)]
fn sync_vitals_with_subrace_and_movement(
    time: Res<Time>,
    game_mode: Res<GameMode>,
    world_session: Option<Res<WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    env_status: Option<Res<PlayerEnvironmentStatus>>,
    world_spawn: Option<Res<WorldSpawnPoint>>,
    loc: Option<Res<Localization>>,
    mut player_q: Query<(&mut Transform, &mut PlayerMotion), With<Player>>,
    mut camera_q: Query<&mut Transform, (With<PlayerCamera>, Without<Player>)>,
    mut vitals: ResMut<PlayerVitals>,
    mut toast_state: ResMut<GameModeToastState>,
    mut player_inv: Option<ResMut<PlayerInventory>>,
    mut journal: Option<ResMut<crate::menu::journal::JournalProgress>>,
    mut food_buffs: Option<ResMut<crate::gameplay::ActiveConsumableBuffs>>,
) {
    let subrace = selected_subrace.map_or(super::CharacterSubrace::default(), |s| s.0);
    let attrs = subrace.attributes();
    let bonus_hp = food_buffs.as_ref().map_or(0.0, |b| b.bonus_max_health());
    let bonus_stam = food_buffs.as_ref().map_or(0.0, |b| b.bonus_max_stamina())
        + if vitals.rested_timer > 0.0 { 15.0 } else { 0.0 };
    let target_max_hp = attrs.max_health as f32 + bonus_hp;
    let target_max_stam = attrs.max_stamina as f32 + bonus_stam;
    let target_max_oxy = if subrace == super::CharacterSubrace::CoastalHuman {
        150.0
    } else {
        100.0
    };

    if !vitals.initialized || vitals.last_subrace != Some(subrace) {
        vitals.last_subrace = Some(subrace);
        if let Some(ref mut inv) = player_inv {
            inv.unlocked_slots = (attrs.carry_slots as usize).clamp(
                super::inventory::BASE_UNLOCKED_INVENTORY_SLOTS,
                super::inventory::PLAYER_INVENTORY_SLOTS,
            );
        }
    }

    if !vitals.initialized {
        vitals.max_health = target_max_hp;
        vitals.health = target_max_hp;
        vitals.max_mana = 100.0;
        vitals.mana = 100.0;
        vitals.max_stamina = target_max_stam;
        vitals.stamina = target_max_stam;
        vitals.max_oxygen = target_max_oxy;
        vitals.oxygen = target_max_oxy;
    } else {
        if (vitals.max_health - target_max_hp).abs() > 0.1 {
            let delta = target_max_hp - vitals.max_health;
            vitals.max_health = target_max_hp;
            if delta > 0.0 {
                vitals.health = (vitals.health + delta).min(vitals.max_health);
            } else {
                vitals.health = vitals.health.min(vitals.max_health);
            }
        }
        if (vitals.max_stamina - target_max_stam).abs() > 0.1 {
            let delta = target_max_stam - vitals.max_stamina;
            vitals.max_stamina = target_max_stam;
            if delta > 0.0 {
                vitals.stamina = (vitals.stamina + delta).min(vitals.max_stamina);
            } else {
                vitals.stamina = vitals.stamina.min(vitals.max_stamina);
            }
        }
        if (vitals.max_oxygen - target_max_oxy).abs() > 0.1 {
            vitals.max_oxygen = target_max_oxy;
            vitals.oxygen = vitals.oxygen.min(target_max_oxy);
        }
    }
    vitals.initialized = true;

    let is_paused = menu_state.as_ref().is_some_and(|s| {
        matches!(
            *s.get(),
            MenuState::Pause
                | MenuState::Settings
                | MenuState::Controls
                | MenuState::MainMenu
                | MenuState::RaceSelection
                | MenuState::Loading
        )
    });

    if *game_mode != GameMode::Survival
        || !world_session.as_ref().is_some_and(|s| s.is_active)
        || is_paused
    {
        vitals.fall_peak_y = None;
        vitals.drown_tick_timer = 0.0;
        return;
    }

    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    let mut damage_this_frame = 0.0f32;

    // 0. Non-lethal Hunger, Thirst & Rested Comfort simulation
    if !vitals.near_campfire && vitals.rested_timer > 0.0 {
        vitals.rested_timer = (vitals.rested_timer - dt).max(0.0);
    }
    let sprint_hunger_mul = if vitals.is_sprinting { 2.2 } else { 1.0 };
    let sprint_thirst_mul = if vitals.is_sprinting { 2.5 } else { 1.0 };
    let cold_hunger_mul = if vitals.temperature < 28.0 { 1.5 } else { 1.0 };
    let heat_thirst_mul = if vitals.temperature > 72.0 { 1.8 } else { 1.0 };
    vitals.hunger = (vitals.hunger - 0.13 * sprint_hunger_mul * cold_hunger_mul * dt).max(0.0);
    vitals.thirst = (vitals.thirst - 0.19 * sprint_thirst_mul * heat_thirst_mul * dt).max(0.0);

    // 1. Stamina drain (sprinting on ground or mid-air) & regeneration (scaled by food, rested, hunger/thirst, climate)
    if vitals.stamina_regen_delay > 0.0 {
        vitals.stamina_regen_delay = (vitals.stamina_regen_delay - dt).max(0.0);
    }
    if vitals.is_sprinting {
        vitals.stamina = (vitals.stamina - 16.0 * dt).max(0.0);
        vitals.stamina_regen_delay = 0.55;
        if vitals.stamina <= 0.0 {
            vitals.stamina_exhausted = true;
        }
    } else if vitals.stamina_regen_delay <= 0.0 {
        let mut regen_mul = food_buffs
            .as_ref()
            .map_or(1.0, |b| b.stamina_regen_multiplier());
        if vitals.rested_timer > 0.0 {
            regen_mul *= 1.25;
        }
        if vitals.hunger < 25.0 {
            regen_mul *= 0.70;
        }
        if vitals.thirst < 25.0 {
            regen_mul *= 0.60;
        }
        if vitals.temperature < 20.0 || vitals.temperature > 80.0 {
            regen_mul *= 0.75;
        }
        vitals.stamina = (vitals.stamina + 22.0 * regen_mul * dt).min(vitals.max_stamina);
        if vitals.stamina_exhausted && vitals.stamina >= 15.0 {
            vitals.stamina_exhausted = false;
        }
    }

    // 2. Oxygen drain & drowning damage when empty
    let in_water = env_status.as_ref().is_some_and(|e| e.submersion > 0.25);
    let submerged = env_status
        .as_ref()
        .is_some_and(|e| e.is_camera_in_water || e.submersion > 0.85);
    if submerged {
        vitals.oxygen = (vitals.oxygen - 12.0 * dt).max(0.0);
        if vitals.oxygen <= 0.0 {
            vitals.drown_tick_timer += dt;
            if vitals.drown_tick_timer >= 1.0 {
                vitals.drown_tick_timer -= 1.0;
                damage_this_frame += 12.0;
            }
        } else {
            vitals.drown_tick_timer = 0.0;
        }
    } else {
        vitals.oxygen = (vitals.oxygen + 35.0 * dt).min(vitals.max_oxygen);
        vitals.drown_tick_timer = 0.0;
    }

    // 3. Fall damage (uses racial fall_damage_reduction & safe margin above racial jump height)
    if let Ok((mut player_tf, mut motion)) = player_q.single_mut() {
        let player_y = player_tf.translation.y;
        if motion.flying || in_water {
            vitals.fall_peak_y = None;
        } else if !motion.grounded {
            vitals.fall_peak_y = Some(vitals.fall_peak_y.map_or(player_y, |p| p.max(player_y)));
        } else if !vitals.was_grounded
            && let Some(peak_y) = vitals.fall_peak_y.take()
        {
            let fall_dist = peak_y - player_y;
            let safe_height = 3.5 + attrs.jump_height_blocks;
            if fall_dist > safe_height {
                let raw_dmg = (fall_dist - safe_height) * 10.0;
                let mitigated = raw_dmg * (1.0 - attrs.fall_damage_reduction.clamp(0.0, 0.9));
                damage_this_frame += mitigated;
            }
        }
        vitals.was_grounded = motion.grounded;

        if damage_this_frame > 0.0 {
            vitals.health = (vitals.health - damage_this_frame).max(0.0);
            if let Some(ref mut j) = journal {
                j.damage_taken += damage_this_frame;
            }
        } else if vitals.health > 0.0
            && vitals.hunger >= 70.0
            && vitals.thirst >= 45.0
            && !food_buffs.as_ref().is_some_and(|b| b.is_poisoned())
            && vitals.health < vitals.max_health
        {
            // Passive health regeneration when well-fed & hydrated (boosted by Rested comfort)
            let hp_regen = if vitals.rested_timer > 0.0 { 1.8 } else { 0.8 };
            vitals.health = (vitals.health + hp_regen * dt).min(vitals.max_health);
        }

        if vitals.health > 0.0 && vitals.mana < vitals.max_mana {
            let mana_regen = if vitals.rested_timer > 0.0 { 6.0 } else { 4.0 };
            vitals.mana = (vitals.mana + mana_regen * dt).min(vitals.max_mana);
        }

        // 4. Death & Respawn at world spawn
        if vitals.health <= 0.0 {
            if let Some(ref mut j) = journal {
                j.deaths += 1;
            }
            let spawn_pos = world_spawn.map_or(Vec3::new(-10.0, 20.0, 14.0), |s| s.0);
            player_tf.translation = spawn_pos;
            motion.velocity = Vec3::ZERO;
            motion.flying = false;
            motion.grounded = false;
            if let Ok(mut cam_tf) = camera_q.single_mut() {
                cam_tf.translation = spawn_pos + Vec3::Y * PLAYER_EYE_HEIGHT;
            }
            if let Some(ref mut fb) = food_buffs {
                fb.clear();
            }
            vitals.rested_timer = 0.0;
            vitals.near_campfire = false;
            vitals.hunger = 100.0;
            vitals.thirst = 100.0;
            vitals.temperature = 50.0;
            vitals.max_health = attrs.max_health as f32;
            vitals.max_stamina = attrs.max_stamina as f32;
            vitals.health = vitals.max_health;
            vitals.mana = vitals.max_mana;
            vitals.stamina = vitals.max_stamina;
            vitals.oxygen = vitals.max_oxygen;
            vitals.stamina_exhausted = false;
            vitals.stamina_regen_delay = 0.0;
            vitals.drown_tick_timer = 0.0;
            vitals.fall_peak_y = None;
            vitals.was_grounded = false;

            let msg = loc
                .as_ref()
                .map_or("You died! Respawning at world spawn...", |l| {
                    l.t("hud.survival.respawn")
                });
            toast_state.pending_custom_message = Some(msg.to_string());
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn update_player_temperature(
    time: Res<Time>,
    game_mode: Res<GameMode>,
    world_session: Option<Res<WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    (selected_subrace, food_buffs): (
        Option<Res<SelectedSubrace>>,
        Option<Res<crate::gameplay::ActiveConsumableBuffs>>,
    ),
    env_state: Option<Res<crate::environment::EnvironmentState>>,
    weather: Option<Res<crate::environment::WeatherManager>>,
    env_status: Option<Res<PlayerEnvironmentStatus>>,
    terrain_gen: Option<Res<crate::generation::TerrainGenerator>>,
    world: Option<Res<crate::world::VoxelWorld>>,
    player_q: Query<&Transform, With<Player>>,
    mut vitals: ResMut<PlayerVitals>,
    mut sample_timer: Local<f32>,
    mut cached_target_temp: Local<Option<f32>>,
) {
    let is_paused = menu_state.as_ref().is_some_and(|s| {
        matches!(
            *s.get(),
            MenuState::Pause
                | MenuState::Settings
                | MenuState::Controls
                | MenuState::MainMenu
                | MenuState::RaceSelection
                | MenuState::Loading
        )
    });
    if *game_mode != GameMode::Survival
        || !world_session.as_ref().is_some_and(|s| s.is_active)
        || is_paused
    {
        return;
    }

    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    *sample_timer -= dt;
    if *sample_timer <= 0.0 || cached_target_temp.is_none() {
        *sample_timer = 0.45;

        let Ok(player_tf) = player_q.single() else {
            return;
        };
        let pos = player_tf.translation;
        let ix = pos.x.floor() as i32;
        let iy = pos.y.floor() as i32;
        let iz = pos.z.floor() as i32;

        // 1. Biome climate baseline (-1..+1 mapped around comfortable 50)
        let biome_temp = terrain_gen
            .as_ref()
            .map_or(0.0, |g| g.sample_column(ix, iz).climate.temperature);
        let mut target = 50.0 + biome_temp * 34.0;

        // 2. Season & Day/Night cycle
        if let Some(ref env) = env_state {
            target += match env.season() {
                crate::environment::time::Season::Winter => -12.0,
                crate::environment::time::Season::Summer => 10.0,
                crate::environment::time::Season::Autumn => -3.0,
                crate::environment::time::Season::Spring => 0.0,
            };
            target += (env.time_of_day * TAU).sin() * 8.0 - 1.0;
        }

        // 3. Altitude cooling & subterranean moderation
        if pos.y > 40.0 {
            target -= ((pos.y - 40.0) * 0.22).min(22.0);
        }
        let underground = env_status.as_ref().map_or(0.0, |e| e.underground_factor);
        if underground > 0.1 {
            target = target * (1.0 - underground * 0.65) + 40.0 * (underground * 0.65);
        }

        // 4. Weather & water immersion
        if let Some(ref w) = weather {
            target -= w.rain_intensity * 5.0 + w.snow_intensity * 10.0;
        }
        if env_status.as_ref().is_some_and(|e| e.submersion > 0.25) {
            target -= 14.0;
        }

        // 5. Nearby heat sources (lit campfires, candles, fire, lava, magma within 4 blocks)
        let mut found_campfire = false;
        if let Some(ref w) = world {
            let mut near_heat = 0.0f32;
            'heat_scan: for dy in -1..=2 {
                for dz in -4..=4 {
                    for dx in -4..=4 {
                        if let Some(v) = w.get_voxel(IVec3::new(ix + dx, iy + dy, iz + dz)) {
                            if v == crate::world::Voxel::Campfire {
                                found_campfire = true;
                            }
                            let heat = match v {
                                crate::world::Voxel::CandleLit => 8.0,
                                crate::world::Voxel::Campfire
                                | crate::world::Voxel::ElementFire => 26.0,
                                crate::world::Voxel::Magma
                                | crate::world::Voxel::LiquidCoreMagma
                                | crate::world::Voxel::LiquidMolten => 34.0,
                                _ if v.id().contains("lava") => 34.0,
                                _ => 0.0,
                            };
                            if heat > near_heat {
                                near_heat = heat;
                                if near_heat >= 34.0 && found_campfire {
                                    break 'heat_scan;
                                }
                            }
                        }
                    }
                }
            }
            target += near_heat;
        }
        vitals.near_campfire = found_campfire;
        if found_campfire {
            vitals.rested_timer = vitals.rested_timer.max(180.0);
        }

        // 6. Apply racial + food buff Cold / Heat Resistance toward comfortable 50.0
        let attrs = selected_subrace
            .map_or(super::CharacterSubrace::default(), |s| s.0)
            .attributes();
        let cold_resist = (attrs.cold_resistance
            + food_buffs.as_ref().map_or(0.0, |b| b.cold_resist_bonus()))
            .clamp(0.0, 0.90);
        let heat_resist = (attrs.heat_resistance
            + food_buffs.as_ref().map_or(0.0, |b| b.heat_resist_bonus()))
            .clamp(0.0, 0.90);
        if target < 50.0 {
            let cold_delta = 50.0 - target;
            target = 50.0 - cold_delta * (1.0 - cold_resist);
        } else if target > 50.0 {
            let heat_delta = target - 50.0;
            target = 50.0 + heat_delta * (1.0 - heat_resist);
        }

        *cached_target_temp = Some(target.clamp(0.0, 100.0));
    }

    if let Some(target) = *cached_target_temp {
        let blend = 1.0 - (-0.30 * dt).exp();
        vitals.temperature =
            (vitals.temperature + (target - vitals.temperature) * blend).clamp(0.0, 100.0);
    }
}

fn sync_hud_portrait_3d(
    mut portrait: ResMut<PortraitPreviewState>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<super::CharacterAppearance>>,
    menu_state: Option<Res<State<MenuState>>>,
    mut last_menu: Local<Option<MenuState>>,
    mut initialized: Local<bool>,
    mut cached_head: Local<Option<(super::CharacterRace, super::HairStyle, super::BeardStyle)>>,
    mut cached_torso: Local<Option<(super::CharacterRace, super::CharacterGender)>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut head_q: Query<&mut Mesh3d, (With<PortraitHeadMesh>, Without<PortraitTorsoMesh>)>,
    mut torso_q: Query<&mut Mesh3d, (With<PortraitTorsoMesh>, Without<PortraitHeadMesh>)>,
    mut cam_q: Query<&mut Camera, With<PortraitCamera>>,
) {
    let cur_menu = menu_state.as_ref().map(|s| *s.get());
    let menu_returned = cur_menu == Some(MenuState::None) && *last_menu != Some(MenuState::None);
    *last_menu = cur_menu;

    let sub_changed = selected_subrace.as_ref().is_some_and(|s| s.is_changed());
    let app_changed = appearance.as_ref().is_some_and(|a| a.is_changed());

    if !*initialized || sub_changed || app_changed {
        *initialized = true;
        let subrace = selected_subrace.map_or(super::CharacterSubrace::default(), |s| s.0);
        let app = appearance.map_or_else(super::CharacterAppearance::default, |a| a.clone());
        let rig_race = subrace.rig_race();

        if let Some(mut img) = images.get_mut(&portrait.skin_tex) {
            img.data = Some(super::appearance::compose_character_skin_bytes(&app, subrace));
        }

        let head_key = (rig_race, app.hair_style, app.beard_style);
        if *cached_head != Some(head_key) {
            *cached_head = Some(head_key);
            let next_head =
                meshes.add(super::model::build_head_mesh(rig_race, app.hair_style, app.beard_style));
            let mut old_handles = Vec::new();
            for mut mesh3d in &mut head_q {
                old_handles.push(mesh3d.0.id());
                mesh3d.0 = next_head.clone();
            }
            for old_id in old_handles {
                if old_id != next_head.id() {
                    meshes.remove(old_id);
                }
            }
        }

        let torso_key = (rig_race, app.gender);
        if *cached_torso != Some(torso_key) {
            *cached_torso = Some(torso_key);
            let next_torso = meshes.add(super::model::build_torso_mesh(rig_race, app.gender));
            let mut old_handles = Vec::new();
            for mut mesh3d in &mut torso_q {
                old_handles.push(mesh3d.0.id());
                mesh3d.0 = next_torso.clone();
            }
            for old_id in old_handles {
                if old_id != next_torso.id() {
                    meshes.remove(old_id);
                }
            }
        }
        portrait.frames_remaining = 3;
    } else if menu_returned {
        portrait.frames_remaining = portrait.frames_remaining.max(1);
    }

    let active = portrait.frames_remaining > 0;
    if active {
        portrait.frames_remaining -= 1;
    }
    for mut cam in &mut cam_q {
        if cam.is_active != active {
            cam.is_active = active;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_survival_hud_ui(
    time: Res<Time>,
    (game_mode, free_cam): (Res<GameMode>, Option<Res<super::FreeCamState>>),
    vitals: Res<PlayerVitals>,
    menu_state: Option<Res<State<MenuState>>>,
    inspector: Option<Res<InspectorInteraction>>,
    mut rings: ResMut<VitalRingTextures>,
    mut images: ResMut<Assets<Image>>,
    mut root_q: Query<
        &mut Visibility,
        Or<(With<SurvivalHudRoot>, With<SurvivalStatusRightRoot>)>,
    >,
    (mut hp_fill_q, mut mana_fill_q, mut stam_fill_q, mut oxy_cont_q): (
        Query<
            &mut Node,
            (
                With<HealthBarFill>,
                Without<ManaBarFill>,
                Without<StaminaBarFill>,
                Without<OxygenRingContainer>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<ManaBarFill>,
                Without<HealthBarFill>,
                Without<StaminaBarFill>,
                Without<OxygenRingContainer>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<StaminaBarFill>,
                Without<HealthBarFill>,
                Without<ManaBarFill>,
                Without<OxygenRingContainer>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<OxygenRingContainer>,
                Without<HealthBarFill>,
                Without<ManaBarFill>,
                Without<StaminaBarFill>,
            ),
        >,
    ),
    (mut hp_text_q, mut mana_text_q, mut stam_text_q): (
        Query<
            &mut Text,
            (
                With<HealthBarText>,
                Without<ManaBarText>,
                Without<StaminaBarText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<ManaBarText>,
                Without<HealthBarText>,
                Without<StaminaBarText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<StaminaBarText>,
                Without<HealthBarText>,
                Without<ManaBarText>,
            ),
        >,
    ),
    mut climate_badge_q: Query<(&HudClimateBadge, &mut BackgroundColor, &mut BorderColor)>,
    mut climate_icon_q: Query<(&HudClimateIcon, &mut ImageNode)>,
    mut last_hud: Local<(
        Option<(u32, u32)>,
        Option<(u32, u32)>,
        Option<(u32, u32)>,
        Option<ClimateBadgeKind>,
        u16,
        u16,
        u16,
    )>,
) {
    let show = matches!(*game_mode, GameMode::Survival | GameMode::Creative)
        && !free_cam.is_some_and(|fc| fc.0)
        && menu_state.is_none_or(|s| *s.get() == MenuState::None)
        && !inspector.is_some_and(|i| i.active);

    for mut vis in &mut root_q {
        let next = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != next {
            *vis = next;
        }
    }

    if !show {
        return;
    }

    let hp_pct = ((vitals.health / vitals.max_health.max(1.0)) * 100.0).clamp(0.0, 100.0);
    let mana_pct = ((vitals.mana / vitals.max_mana.max(1.0)) * 100.0).clamp(0.0, 100.0);
    let stam_pct = ((vitals.stamina / vitals.max_stamina.max(1.0)) * 100.0).clamp(0.0, 100.0);
    let oxy_pct = ((vitals.oxygen / vitals.max_oxygen.max(1.0)) * 100.0).clamp(0.0, 100.0);

    let hp_q = (hp_pct * 10.0).round() as u16;
    if last_hud.4 != hp_q {
        last_hud.4 = hp_q;
        let next = percent(hp_pct);
        for mut n in &mut hp_fill_q {
            if n.width != next {
                n.width = next;
            }
        }
    }
    let mana_q = (mana_pct * 10.0).round() as u16;
    if last_hud.5 != mana_q {
        last_hud.5 = mana_q;
        let next = percent(mana_pct);
        for mut n in &mut mana_fill_q {
            if n.width != next {
                n.width = next;
            }
        }
    }
    let stam_q = (stam_pct * 10.0).round() as u16;
    if last_hud.6 != stam_q {
        last_hud.6 = stam_q;
        let next = percent(stam_pct);
        for mut n in &mut stam_fill_q {
            if n.width != next {
                n.width = next;
            }
        }
    }
    let oxy_display = if oxy_pct < 99.5 {
        Display::Flex
    } else {
        Display::None
    };
    for mut n in &mut oxy_cont_q {
        if n.display != oxy_display {
            n.display = oxy_display;
        }
    }

    // Update circular progress ring textures only when integer percentage changes
    let hunger_i = vitals.hunger.round().clamp(0.0, 100.0) as i32;
    if hunger_i != rings.last_hunger_pct {
        rings.last_hunger_pct = hunger_i;
        let rgb = if hunger_i < 25 {
            [224, 82, 54]
        } else {
            [232, 168, 52]
        };
        if let Some(mut img) = images.get_mut(&rings.hunger)
            && let Some(ref mut data) = img.data
        {
            write_ring_pixels(data, hunger_i as f32 / 100.0, rgb);
        }
    }

    let thirst_i = vitals.thirst.round().clamp(0.0, 100.0) as i32;
    if thirst_i != rings.last_thirst_pct {
        rings.last_thirst_pct = thirst_i;
        let rgb = if thirst_i < 25 {
            [214, 92, 68]
        } else {
            [64, 182, 242]
        };
        if let Some(mut img) = images.get_mut(&rings.thirst)
            && let Some(ref mut data) = img.data
        {
            write_ring_pixels(data, thirst_i as f32 / 100.0, rgb);
        }
    }

    // Update 3 circular Climate State badges below Stamina (active highlight + pulse on Cold/Heat)
    let active_climate = if vitals.temperature < 30.0 {
        ClimateBadgeKind::Cold
    } else if vitals.temperature > 70.0 {
        ClimateBadgeKind::Heat
    } else {
        ClimateBadgeKind::Neutral
    };
    if last_hud.3 != Some(active_climate) || active_climate != ClimateBadgeKind::Neutral {
        last_hud.3 = Some(active_climate);
        let elapsed = time.elapsed_secs();
        let cold_sev = ((30.0 - vitals.temperature) / 30.0).clamp(0.0, 1.0);
        let heat_sev = ((vitals.temperature - 70.0) / 30.0).clamp(0.0, 1.0);
        let cold_pulse = 0.5 + 0.5 * (elapsed * (3.2 + cold_sev * 3.8)).sin();
        let heat_pulse = 0.5 + 0.5 * (elapsed * (3.2 + heat_sev * 3.8)).sin();

        let inactive_bg = Color::srgba(0.05, 0.06, 0.09, 0.55);
        let inactive_border = BorderColor::all(Color::srgba(0.22, 0.25, 0.32, 0.50));
        for (badge, mut bg, mut border) in &mut climate_badge_q {
            if badge.0 != active_climate {
                if bg.0 != inactive_bg {
                    bg.0 = inactive_bg;
                }
                if *border != inactive_border {
                    *border = inactive_border;
                }
                continue;
            }
            match badge.0 {
                ClimateBadgeKind::Cold => {
                    bg.0 = Color::srgba(
                        0.07 + 0.10 * cold_pulse,
                        0.18 + 0.18 * cold_pulse,
                        0.28 + 0.22 * cold_pulse,
                        0.86 + 0.12 * cold_pulse,
                    );
                    *border = BorderColor::all(Color::srgba(
                        0.34 + 0.38 * cold_pulse,
                        0.78 + 0.20 * cold_pulse,
                        0.99,
                        0.76 + 0.24 * cold_pulse,
                    ));
                }
                ClimateBadgeKind::Neutral => {
                    bg.0 = Color::srgba(0.09, 0.22, 0.16, 0.90);
                    *border = BorderColor::all(Color::srgba(0.36, 0.84, 0.54, 0.95));
                }
                ClimateBadgeKind::Heat => {
                    bg.0 = Color::srgba(
                        0.28 + 0.24 * heat_pulse,
                        0.10 + 0.10 * heat_pulse,
                        0.05 + 0.04 * heat_pulse,
                        0.86 + 0.12 * heat_pulse,
                    );
                    *border = BorderColor::all(Color::srgba(
                        0.99,
                        0.42 + 0.34 * heat_pulse,
                        0.16 + 0.14 * heat_pulse,
                        0.76 + 0.24 * heat_pulse,
                    ));
                }
            }
        }

        let inactive_icon = Color::srgba(1.0, 1.0, 1.0, 0.28);
        for (icon, mut img) in &mut climate_icon_q {
            let next_col = if icon.0 != active_climate {
                inactive_icon
            } else {
                match icon.0 {
                    ClimateBadgeKind::Cold => {
                        Color::srgba(0.92, 0.98, 1.0, 0.82 + 0.18 * cold_pulse)
                    }
                    ClimateBadgeKind::Neutral => Color::WHITE,
                    ClimateBadgeKind::Heat => {
                        Color::srgba(1.0, 0.95, 0.90, 0.82 + 0.18 * heat_pulse)
                    }
                }
            };
            if img.color != next_col {
                img.color = next_col;
            }
        }
    }

    let oxy_i = oxy_pct.round().clamp(0.0, 100.0) as i32;
    if oxy_i != rings.last_oxy_pct {
        rings.last_oxy_pct = oxy_i;
        let rgb = if oxy_i < 25 {
            [238, 86, 66]
        } else {
            [82, 214, 250]
        };
        if let Some(mut img) = images.get_mut(&rings.oxygen)
            && let Some(ref mut data) = img.data
        {
            write_ring_pixels(data, oxy_i as f32 / 100.0, rgb);
        }
    }

    let hp_pair = (vitals.health.round() as u32, vitals.max_health.round() as u32);
    if last_hud.0 != Some(hp_pair) {
        last_hud.0 = Some(hp_pair);
        let hp_str = format!("{} / {}", hp_pair.0, hp_pair.1);
        for mut t in &mut hp_text_q {
            if t.0 != hp_str {
                t.0 = hp_str.clone();
            }
        }
    }

    let mana_pair = (vitals.mana.round() as u32, vitals.max_mana.round() as u32);
    if last_hud.1 != Some(mana_pair) {
        last_hud.1 = Some(mana_pair);
        let mana_str = format!("{} / {}", mana_pair.0, mana_pair.1);
        for mut t in &mut mana_text_q {
            if t.0 != mana_str {
                t.0 = mana_str.clone();
            }
        }
    }

    let stam_pair = (vitals.stamina.round() as u32, vitals.max_stamina.round() as u32);
    if last_hud.2 != Some(stam_pair) {
        last_hud.2 = Some(stam_pair);
        let stam_str = format!("{} / {}", stam_pair.0, stam_pair.1);
        for mut t in &mut stam_text_q {
            if t.0 != stam_str {
                t.0 = stam_str.clone();
            }
        }
    }
}

fn format_buff_timer(secs: f32) -> String {
    let total = secs.max(0.0).ceil() as u32;
    let mins = total / 60;
    let rem = total % 60;
    format!("{mins}:{rem:02}")
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_survival_buffs_hud(
    vitals: Res<PlayerVitals>,
    food_buffs: Option<Res<crate::gameplay::ActiveConsumableBuffs>>,
    icons: Option<Res<crate::gameplay::BlockIcons>>,
    loc: Option<Res<Localization>>,
    mut rested_badge_q: Query<&mut Node, With<HudRestedBadge>>,
    mut rested_text_q: Query<&mut Text, (With<HudRestedText>, Without<HudFoodBuffTimer>)>,
    mut slot_q: Query<
        (&HudFoodBuffSlot, &mut Node, &mut BorderColor),
        Without<HudRestedBadge>,
    >,
    mut icon_q: Query<(&HudFoodBuffIcon, &mut ImageNode)>,
    mut timer_q: Query<(&HudFoodBuffTimer, &mut Text), Without<HudRestedText>>,
    mut last_rested: Local<Option<(u32, crate::core::Locale)>>,
    mut last_slot_secs: Local<[Option<u32>; 8]>,
) {
    let rested_active = vitals.rested_timer > 0.5;
    for mut node in &mut rested_badge_q {
        let next = if rested_active {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != next {
            node.display = next;
        }
    }
    if rested_active {
        let locale_key = loc.as_ref().map_or(crate::core::Locale::EnUs, |l| l.active_locale);
        let rested_secs = vitals.rested_timer.max(0.0).ceil() as u32;
        if *last_rested != Some((rested_secs, locale_key)) {
            *last_rested = Some((rested_secs, locale_key));
            let label = loc.as_deref().map_or("Rested", |l| l.t("hud.buff.rested"));
            let rested_str = format!("{label} {}", format_buff_timer(vitals.rested_timer));
            for mut text in &mut rested_text_q {
                if text.0 != rested_str {
                    text.0 = rested_str.clone();
                }
            }
        }
    } else {
        *last_rested = None;
    }

    let active_slots = food_buffs.as_ref().map(|b| b.slots.as_slice()).unwrap_or(&[]);

    for (slot_tag, mut node, mut border) in &mut slot_q {
        if let Some(active) = active_slots.get(slot_tag.0) {
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            let border_color = match active.buff {
                crate::gameplay::ConsumableBuff::Poisoned => {
                    Color::srgba(0.90, 0.30, 0.28, 0.85)
                }
                _ => Color::srgba(0.90, 0.74, 0.36, 0.72),
            };
            let next_border = BorderColor::all(border_color);
            if *border != next_border {
                *border = next_border;
            }
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }

    if let Some(ref icons) = icons {
        for (icon_tag, mut img) in &mut icon_q {
            if let Some(active) = active_slots.get(icon_tag.0) {
                let handle = icons.get(active.voxel);
                if img.image != handle {
                    img.image = handle;
                }
            }
        }
    }

    for (timer_tag, mut text) in &mut timer_q {
        if let Some(active) = active_slots.get(timer_tag.0) {
            let secs = active.remaining_secs.max(0.0).ceil() as u32;
            let cached = last_slot_secs.get_mut(timer_tag.0);
            if cached.as_ref().is_none_or(|c| **c != Some(secs)) {
                if let Some(c) = cached {
                    *c = Some(secs);
                }
                let s = format_buff_timer(active.remaining_secs);
                if text.0 != s {
                    text.0 = s;
                }
            }
        } else if let Some(c) = last_slot_secs.get_mut(timer_tag.0) {
            *c = None;
        }
    }
}

fn update_mining_progress_bar(
    breaking: Option<Res<crate::gameplay::BlockBreakingState>>,
    mut root_q: Query<&mut Visibility, With<MiningProgressRoot>>,
    mut fill_q: Query<&mut Node, With<MiningProgressFill>>,
) {
    let progress = breaking
        .as_ref()
        .filter(|b| b.target.is_some())
        .map_or(0.0, |b| b.progress.clamp(0.0, 1.0));
    let show = progress > 0.01;

    for mut vis in &mut root_q {
        let next = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != next {
            *vis = next;
        }
    }

    if show {
        for mut n in &mut fill_q {
            n.width = percent(progress * 100.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn update_game_mode_toast(
    time: Res<Time>,
    game_mode: Res<GameMode>,
    loc: Option<Res<Localization>>,
    menu_state: Option<Res<State<MenuState>>>,
    world_session: Option<Res<crate::world::WorldSession>>,
    mut state: ResMut<GameModeToastState>,
    mut root_q: Query<&mut Visibility, With<GameModeToastRoot>>,
    mut pill_q: Query<(&mut BackgroundColor, &mut BorderColor), With<GameModeToastPill>>,
    mut text_q: Query<(&mut Text, &mut TextColor), With<GameModeToastText>>,
) {
    let is_playing = world_session.as_ref().is_some_and(|s| s.is_active)
        && menu_state.as_ref().is_some_and(|s| *s.get() == MenuState::None);

    if let Some(custom) = state.pending_custom_message.take() {
        state.timer = TOAST_TOTAL_SECS;
        for (mut txt, _) in &mut text_q {
            txt.0 = custom.clone();
        }
    } else if !is_playing {
        // Silently track initial/menu game-mode transitions so entering a world never triggers a toast
        state.last_mode = Some(*game_mode);
        state.timer = 0.0;
        for mut vis in &mut root_q {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
        return;
    } else if state.last_mode.is_none() {
        state.last_mode = Some(*game_mode);
        return;
    } else if state.last_mode != Some(*game_mode) {
        state.last_mode = Some(*game_mode);
        state.timer = TOAST_TOTAL_SECS;

        let prefix = loc
            .as_ref()
            .map_or("Game Mode", |l| l.t("hud.gamemode.prefix"));
        let mode_name = loc
            .as_ref()
            .map_or(game_mode.label(), |l| l.t(game_mode.loc_key()));
        let msg = format!("{prefix}: {mode_name}");
        for (mut txt, _) in &mut text_q {
            txt.0 = msg.clone();
        }
    }

    if state.timer <= 0.0 {
        for mut vis in &mut root_q {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
        return;
    }

    state.timer = (state.timer - time.delta_secs()).max(0.0);
    let alpha = if state.timer > TOAST_FADE_SECS {
        1.0
    } else {
        (state.timer / TOAST_FADE_SECS).clamp(0.0, 1.0)
    };

    for mut vis in &mut root_q {
        *vis = Visibility::Visible;
    }
    for (mut bg, mut border) in &mut pill_q {
        bg.0 = Color::srgba(0.045, 0.04, 0.065, 0.90 * alpha);
        *border = BorderColor {
            left: Color::srgba(0.78, 0.18, 0.24, 0.95 * alpha),
            right: Color::srgba(0.78, 0.18, 0.24, 0.95 * alpha),
            top: Color::srgba(0.54, 0.56, 0.64, 0.80 * alpha),
            bottom: Color::srgba(0.54, 0.56, 0.64, 0.80 * alpha),
        };
    }
    for (_, mut col) in &mut text_q {
        col.0 = Color::srgba(0.95, 0.96, 0.98, alpha);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
#[allow(clippy::type_complexity)]
fn sync_survival_hud_scale(
    mut applied: Local<bool>,
    (mut root_q, mut right_root_q, mut portrait_q, mut portrait_inner_q, mut status_sq_q): (
        Query<
            &mut Node,
            (
                With<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<SurvivalStatusRightRoot>,
                Without<SurvivalHudRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudPortraitBox>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudPortraitViewport>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudStatusSquare>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
    ),
    (mut ring_col_q, mut ring_box_q, mut ring_icon_q): (
        Query<
            &mut Node,
            (
                With<HudRingColumn>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudRingBox>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudRingIcon>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
    ),
    (mut hp_track_q, mut mana_track_q, mut stam_track_q): (
        Query<
            &mut Node,
            (
                With<HudHealthTrack>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudManaTrack>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudStaminaTrack>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
    ),
    (mut climate_row_q, mut climate_badge_q, mut climate_icon_q): (
        Query<
            &mut Node,
            (
                With<HudClimateRow>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudClimateBadge>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudClimateIcon>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
            ),
        >,
    ),
    (mut hp_font_q, mut mana_font_q, mut stam_font_q): (
        Query<
            &mut TextFont,
            (
                With<HealthBarText>,
                Without<ManaBarText>,
                Without<StaminaBarText>,
            ),
        >,
        Query<
            &mut TextFont,
            (
                With<ManaBarText>,
                Without<HealthBarText>,
                Without<StaminaBarText>,
            ),
        >,
        Query<
            &mut TextFont,
            (
                With<StaminaBarText>,
                Without<HealthBarText>,
                Without<ManaBarText>,
            ),
        >,
    ),
) {
    if *applied || root_q.is_empty() {
        return;
    }
    *applied = true;

    let factor = 0.75;

    for mut n in &mut root_q {
        n.left = px(BASE_HUD_LEFT * factor);
        n.bottom = px(BASE_HUD_BOTTOM * factor);
    }
    for mut n in &mut right_root_q {
        n.right = px(BASE_HUD_RIGHT * factor);
        n.bottom = px(BASE_HUD_BOTTOM * factor);
        n.row_gap = px(8.0 * factor);
    }
    for mut n in &mut portrait_q {
        n.width = px(BASE_PORTRAIT_SIZE * factor);
        n.height = px(BASE_PORTRAIT_SIZE * factor);
    }
    for mut n in &mut portrait_inner_q {
        n.width = px(BASE_PORTRAIT_INNER * factor);
        n.height = px(BASE_PORTRAIT_INNER * factor);
    }
    for mut n in &mut status_sq_q {
        n.width = px(BASE_STATUS_SQ_SIZE * factor);
        n.height = px(BASE_STATUS_SQ_SIZE * factor);
    }
    for mut n in &mut ring_col_q {
        n.column_gap = px(8.0 * factor);
    }
    for mut n in &mut ring_box_q {
        n.width = px(BASE_RING_DISPLAY_SIZE * factor);
        n.height = px(BASE_RING_DISPLAY_SIZE * factor);
    }
    for mut n in &mut ring_icon_q {
        n.width = px(BASE_RING_ICON_SIZE * factor);
        n.height = px(BASE_RING_ICON_SIZE * factor);
    }
    for mut n in &mut hp_track_q {
        n.width = px(BASE_HEALTH_WIDTH * factor);
        n.height = px(BASE_HEALTH_HEIGHT * factor);
    }
    for mut n in &mut mana_track_q {
        n.width = px(BASE_MANA_WIDTH * factor);
        n.height = px(BASE_MANA_HEIGHT * factor);
    }
    for mut n in &mut stam_track_q {
        n.width = px(BASE_STAMINA_WIDTH * factor);
        n.height = px(BASE_STAMINA_HEIGHT * factor);
    }
    for mut n in &mut climate_row_q {
        n.column_gap = px(8.0 * factor);
    }
    let badge_size = BASE_CLIMATE_BADGE_SIZE * factor;
    for mut n in &mut climate_badge_q {
        n.width = px(badge_size);
        n.height = px(badge_size);
        n.border_radius = BorderRadius::all(px(badge_size * 0.5));
    }
    for mut n in &mut climate_icon_q {
        n.width = px(BASE_CLIMATE_ICON_SIZE * factor);
        n.height = px(BASE_CLIMATE_ICON_SIZE * factor);
    }
    for mut tf in &mut hp_font_q {
        tf.font_size = FontSize::Px((18.0 * factor).max(12.0));
    }
    for mut tf in &mut mana_font_q {
        tf.font_size = FontSize::Px((15.5 * factor).max(11.0));
    }
    for mut tf in &mut stam_font_q {
        tf.font_size = FontSize::Px((15.5 * factor).max(11.0));
    }
}
