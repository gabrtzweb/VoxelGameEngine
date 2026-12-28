use super::*;

use bevy::{
    camera::{ClearColorConfig, RenderTarget, visibility::RenderLayers},
    picking::Pickable,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
};

use crate::{
    core::{AppFont, text_shadow_default},
    menu::theme::palette,
};

use super::super::SelectedSubrace;

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_survival_hud_and_toast(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    app_font: Option<Res<AppFont>>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<super::super::CharacterAppearance>>,
    eq_assets: Option<Res<super::super::model::equipment::EquipmentRenderAssets>>,
) {
    let subrace = selected_subrace.map_or(super::super::CharacterSubrace::default(), |s| s.0);
    let app = appearance.map_or_else(super::super::CharacterAppearance::default, |a| a.clone());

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

    let portrait_skin_handle = images.add(super::super::appearance::compose_character_skin_image(
        &app, subrace,
    ));
    let portrait_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(portrait_skin_handle.clone()),
        perceptual_roughness: 0.85,
        reflectance: 0.15,
        cull_mode: None,
        ..default()
    });
    let px_scale = super::super::model::PIXEL_SCALE;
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
        PortraitKeyLight,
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
        PortraitRimLight,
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
    let rig_root = commands
        .spawn((
            PortraitRigRoot,
            Transform::from_rotation(Quat::from_rotation_y(0.45)),
            Visibility::Visible,
            portrait_layer.clone(),
        ))
        .id();
    let p_torso = commands
        .spawn((
            PortraitTorsoMesh,
            Mesh3d(meshes.add(super::super::model::build_torso_mesh(
                subrace.rig_race(),
                app.gender,
            ))),
            MeshMaterial3d(portrait_mat.clone()),
            Transform::from_translation(Vec3::ZERO),
            portrait_layer.clone(),
        ))
        .id();
    let p_head = commands
        .spawn((
            PortraitHeadMesh,
            Mesh3d(meshes.add(super::super::model::build_head_mesh(
                subrace.rig_race(),
                app.hair_style,
                app.beard_style,
            ))),
            MeshMaterial3d(portrait_mat.clone()),
            Transform::from_translation(Vec3::new(0.0, 12.0 * px_scale, 0.0)),
            portrait_layer.clone(),
        ))
        .id();
    let p_left_arm = commands
        .spawn((
            PortraitLeftArmMesh,
            Mesh3d(meshes.add(super::super::model::build_left_arm_mesh())),
            MeshMaterial3d(portrait_mat.clone()),
            Transform::from_translation(Vec3::new(6.0 * px_scale, 12.0 * px_scale, 0.0))
                .with_rotation(Quat::from_rotation_z(0.06)),
            portrait_layer.clone(),
        ))
        .id();
    let p_right_arm = commands
        .spawn((
            PortraitRightArmMesh,
            Mesh3d(meshes.add(super::super::model::build_right_arm_mesh())),
            MeshMaterial3d(portrait_mat),
            Transform::from_translation(Vec3::new(-6.0 * px_scale, 12.0 * px_scale, 0.0))
                .with_rotation(Quat::from_rotation_z(-0.06)),
            portrait_layer.clone(),
        ))
        .id();
    commands
        .entity(p_torso)
        .add_children(&[p_head, p_left_arm, p_right_arm]);
    commands.entity(rig_root).add_child(p_torso);

    if let Some(ref eq) = eq_assets {
        super::super::model::equipment::spawn_rig_equipment_children(
            &mut commands,
            eq,
            super::super::model::equipment::EquipmentRigEntities {
                head: p_head,
                torso: p_torso,
                left_arm: p_left_arm,
                right_arm: p_right_arm,
                left_forearm: None,
                right_forearm: None,
                left_leg: None,
                right_leg: None,
                left_shin: None,
                right_shin: None,
            },
            Some(portrait_layer),
            false,
        );
    }

    commands.insert_resource(PortraitPreviewState {
        skin_tex: portrait_skin_handle,
        frames_remaining: 4,
        render_timer: 0.0,
        glance_timer: 2.2,
        glance_target_yaw: 0.0,
        glance_yaw: 0.0,
        rng_state: 0xA24B_AED4_963E_E407,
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
                // Clipped mini pixel-art overlay pool rendered inside the portrait glass, behind the Gothic frame
                portrait
                    .spawn((
                        Pickable::IGNORE,
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(9.46),
                            top: percent(9.46),
                            width: percent(81.08),
                            height: percent(81.08),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        ZIndex(3),
                    ))
                    .with_children(|overlay| {
                        for _ in 0..14 {
                            overlay.spawn((
                                PortraitOverlayParticle::default(),
                                Pickable::IGNORE,
                                ImageNode {
                                    color: Color::srgba(1.0, 1.0, 1.0, 0.0),
                                    ..default()
                                },
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: percent(0.0),
                                    top: percent(0.0),
                                    width: px(16.0),
                                    height: px(16.0),
                                    ..default()
                                },
                                Visibility::Hidden,
                            ));
                        }
                    });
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
                let spawn_gothic_bar =
                    |parent: &mut ChildSpawnerCommands,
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
