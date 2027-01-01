use bevy::prelude::*;

use super::{BlockIcons, CurrentTarget, TargetingSet, VoxelTarget};
use crate::{
    menu::{
        MenuState,
        theme::{DarkFantasyUiKit, palette, spawn_nine_slice_panel},
    },
    world::{BlockShape, Voxel, VoxelAccess, VoxelWorld},
};

#[derive(Component)]
pub struct TargetHudRoot;

#[derive(Component)]
#[allow(dead_code)]
pub struct TargetHudCard;

#[derive(Component)]
pub struct TargetHudIcon;

#[derive(Component)]
pub struct TargetHudTitle;

#[derive(Component)]
#[allow(dead_code)]
pub struct TargetHudSubtitle;

pub struct TargetHudPlugin;

impl Plugin for TargetHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            setup_target_hud.after(crate::gameplay::setup_block_icons),
        )
        .add_systems(Update, update_target_hud.after(TargetingSet::UpdateTarget));
    }
}

pub type TargetBlockInfo = (Voxel, Option<(BlockShape, u8)>, Option<Voxel>);

/// Resolves the canonical voxel and detected shape for a given voxel target.
pub fn resolve_target_block_info(
    world: &impl VoxelAccess,
    target: VoxelTarget,
) -> Option<TargetBlockInfo> {
    let raw_voxel = world.get_voxel(target.hit_voxel)?;
    if raw_voxel.is_empty() {
        return None;
    }

    let extra_voxel = world.get_extra_slab(target.block_origin).map(|(v, _)| v);

    let shape = if raw_voxel.is_fluid() {
        None
    } else {
        let (shape, orientation) = world.get_shape(target.block_origin);
        Some((shape, orientation))
    };

    Some((raw_voxel, shape, extra_voxel))
}

/// Formats the target block title. Only player-shapable block shapes (`Slab`, `Stair`, `Column`)
/// modify the display name (e.g. "Sand Slab" / "Laje de Areia"); all other blocks display only
/// their clean localized name.
pub fn format_target_hud_title(
    voxel: Voxel,
    shape: Option<(BlockShape, u8)>,
    extra_voxel: Option<Voxel>,
    loc: Option<&crate::core::Localization>,
) -> String {
    if let Some((_, orient)) = shape
        && let Some(bucket_item) = voxel.resolve_placed_bucket_item(orient)
    {
        return loc.map_or_else(
            || bucket_item.label().to_string(),
            |l| l.t_block(bucket_item).to_string(),
        );
    }

    if let Some((_, orient)) = shape
        && let Some(plant) = voxel.resolve_potted_plant(orient)
    {
        let plant_name = loc.map_or_else(
            || plant.label().to_string(),
            |l| l.t_block(plant).to_string(),
        );
        return loc
            .map(|l| l.t_fmt("hud.target.potted", &[&plant_name]))
            .unwrap_or_else(|| format!("Potted {plant_name}"));
    }

    let voxel_name = loc.map_or_else(
        || voxel.label().to_string(),
        |l| l.t_block(voxel).to_string(),
    );
    if let Some(extra) = extra_voxel {
        let extra_name = loc.map_or_else(
            || extra.label().to_string(),
            |l| l.t_block(extra).to_string(),
        );
        if let Some(l) = loc {
            return l.t_fmt("hud.double_slab", &[&voxel_name, &extra_name]);
        }
        return format!("{} / {} Slab", voxel_name, extra_name);
    }

    // State-specific Target HUD labels for lit/unlit light sources & open/closed books
    match voxel {
        Voxel::DecoBook => {
            return loc.map_or_else(
                || "Closed Book".to_string(),
                |l| l.t("hud.target.book_closed").to_string(),
            );
        }
        Voxel::DecoBookOpen => {
            return loc.map_or_else(
                || "Open Book".to_string(),
                |l| l.t("hud.target.book_open").to_string(),
            );
        }
        Voxel::Campfire
        | Voxel::CandleLit
        | Voxel::LampWarm
        | Voxel::LampCold
        | Voxel::LampBlue
        | Voxel::LampGreen
        | Voxel::LampRed => {
            return loc
                .map(|l| l.t_fmt("hud.target.lit_f", &[&voxel_name]))
                .unwrap_or_else(|| format!("Lit {}", voxel_name));
        }
        Voxel::CandleHolderLit => {
            return loc
                .map(|l| l.t_fmt("hud.target.lit_m", &[&voxel_name]))
                .unwrap_or_else(|| format!("Lit {}", voxel_name));
        }
        _ => {}
    }

    if voxel.is_fluid() || voxel.default_shape() != BlockShape::Full {
        return voxel_name;
    }

    match shape {
        Some((BlockShape::Slab, _)) => loc
            .map(|l| l.t_fmt("hud.shape.slab", &[&voxel_name]))
            .unwrap_or_else(|| format!("{} Slab", voxel_name)),
        Some((BlockShape::Stair, _)) => loc
            .map(|l| l.t_fmt("hud.shape.stair", &[&voxel_name]))
            .unwrap_or_else(|| format!("{} Stairs", voxel_name)),
        Some((BlockShape::Column, _)) => loc
            .map(|l| l.t_fmt("hud.shape.column", &[&voxel_name]))
            .unwrap_or_else(|| format!("{} Column", voxel_name)),
        _ => voxel_name,
    }
}

fn setup_target_hud(
    mut commands: Commands,
    icons: Res<BlockIcons>,
    ui_kit: Option<Res<crate::menu::theme::DarkFantasyUiKit>>,
    asset_server: Res<AssetServer>,
    app_font: Option<Res<crate::core::AppFont>>,
    loc: Option<Res<crate::core::Localization>>,
) {
    let fallback_kit;
    let kit = match ui_kit.as_deref() {
        Some(k) => k,
        None => {
            fallback_kit = DarkFantasyUiKit::load(&asset_server);
            &fallback_kit
        }
    };
    let font_handle = app_font.as_ref().map(|f| f.source());

    let mut title_font = TextFont {
        font_size: FontSize::Px(17.0),
        ..default()
    };
    let mut subtitle_font = TextFont {
        font_size: FontSize::Px(13.5),
        ..default()
    };
    if let Some(ref font) = font_handle {
        title_font.font = font.clone();
        subtitle_font.font = font.clone();
    }

    commands
        .spawn((
            TargetHudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: px(16.0),
                left: px(0.0),
                right: px(0.0),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            ZIndex(100),
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    TargetHudCard,
                    Node {
                        position_type: PositionType::Relative,
                        padding: UiRect::axes(px(22.0), px(12.0)),
                        display: Display::Flex,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .with_children(|card| {
                    spawn_nine_slice_panel(card, kit);

                    card.spawn((
                        Node {
                            display: Display::Flex,
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(12.0),
                            ..default()
                        },
                        ZIndex(2),
                    ))
                    .with_children(|inner| {
                        // 3D Isometric block icon
                        inner.spawn((
                            TargetHudIcon,
                            ImageNode {
                                image: icons.get(Voxel::Limestone),
                                ..default()
                            },
                            Node {
                                width: px(36.0),
                                height: px(36.0),
                                ..default()
                            },
                        ));

                        // Title & Mod/Engine subtitle
                        inner
                            .spawn(Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::Center,
                                row_gap: px(2.0),
                                ..default()
                            })
                            .with_children(|col| {
                                col.spawn((
                                    TargetHudTitle,
                                    Text::new(""),
                                    title_font,
                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                    crate::core::text_shadow_default(),
                                ));

                                col.spawn((
                                    TargetHudSubtitle,
                                    Text::new(
                                        loc.as_ref()
                                            .map_or("Voxel Engine", |l| l.t("hud.subtitle")),
                                    ),
                                    subtitle_font,
                                    TextColor(palette::TEXT_ACCENT),
                                    crate::core::text_shadow_default(),
                                ));
                            });
                    });
                });
        });
}

#[allow(clippy::too_many_arguments)]
fn update_target_hud(
    current_target: Res<CurrentTarget>,
    targeted_mob: Option<Res<crate::entities::TargetedMob>>,
    mob_cache: Option<Res<crate::entities::MobMaterialCache>>,
    world: Res<VoxelWorld>,
    icons: Res<BlockIcons>,
    loc: Option<Res<crate::core::Localization>>,
    menu_state: Option<Res<State<MenuState>>>,
    mut root_query: Query<&mut Visibility, With<TargetHudRoot>>,
    mut icon_query: Query<&mut ImageNode, With<TargetHudIcon>>,
    mut title_query: Query<&mut Text, (With<TargetHudTitle>, Without<TargetHudSubtitle>)>,
    mut subtitle_query: Query<
        (&mut Text, &mut TextColor),
        (With<TargetHudSubtitle>, Without<TargetHudTitle>),
    >,
    mut last_hud_key: Local<
        Option<(
            bool,
            Option<(crate::entities::MobKind, u8, bool, u32, u32)>,
            Option<(Voxel, Option<(BlockShape, u8)>, Option<Voxel>)>,
            crate::core::Locale,
        )>,
    >,
) {
    let locale_key = loc
        .as_ref()
        .map_or(crate::core::Locale::EnUs, |l| l.active_locale);
    // Hide HUD if a menu is open
    if menu_state.is_some_and(|s| *s.get() != MenuState::None) {
        let key = (true, None, None, locale_key);
        if *last_hud_key != Some(key) {
            *last_hud_key = Some(key);
            for mut vis in &mut root_query {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
        return;
    }

    // Priority 1: Targeted Mob (closer than or without a targeted block)
    let mob_hit = targeted_mob.as_ref().and_then(|m| m.hit);
    if let Some(m) = mob_hit {
        let hp_int = m.health.ceil().max(0.0) as u32;
        let max_hp_int = m.max_health.round().max(0.0) as u32;
        let key = (
            false,
            Some((m.kind, m.skin_variant, m.is_baby, hp_int, max_hp_int)),
            None,
            locale_key,
        );
        if *last_hud_key == Some(key) {
            return;
        }
        *last_hud_key = Some(key);

        for mut vis in &mut root_query {
            if *vis != Visibility::Visible {
                *vis = Visibility::Visible;
            }
        }
        if let Some(mob_icon) = mob_cache
            .as_ref()
            .and_then(|c| c.get_portrait(m.kind, m.skin_variant, m.is_baby))
        {
            for mut icon in &mut icon_query {
                if icon.image != mob_icon {
                    icon.image = mob_icon.clone();
                }
            }
        }
        let title = m.kind.display_name_with_age(m.is_baby, loc.as_deref());
        for mut text in &mut title_query {
            if text.0 != title {
                text.0 = title.clone();
            }
        }
        let loc_ref = loc.as_deref();
        let (cat_lbl, sub_color) = if m.kind.is_npc() {
            (
                loc_ref.map_or("NPC", |l| l.t("hud.target.npc")),
                Color::srgb(0.46, 0.78, 0.98),
            )
        } else {
            match m.kind.spec().disposition {
                crate::entities::MobDisposition::Hostile => (
                    loc_ref.map_or("Hostile", |l| l.t("hud.target.hostile")),
                    Color::srgb(0.94, 0.42, 0.38),
                ),
                crate::entities::MobDisposition::Neutral => (
                    loc_ref.map_or("Neutral", |l| l.t("hud.target.neutral")),
                    Color::srgb(0.95, 0.78, 0.36),
                ),
                _ => (
                    loc_ref.map_or("Wildlife", |l| l.t("hud.target.wildlife")),
                    Color::srgb(0.48, 0.86, 0.56),
                ),
            }
        };
        let subtitle = format!(
            "{cat_lbl}  -  {:.0} / {:.0} HP",
            m.health.ceil().max(0.0),
            m.max_health
        );
        for (mut text, mut col) in &mut subtitle_query {
            if text.0 != subtitle {
                text.0 = subtitle.clone();
            }
            if col.0 != sub_color {
                col.0 = sub_color;
            }
        }
        return;
    }

    // Hide HUD if not targeting anything
    let Some(target) = current_target.hit else {
        let key = (false, None, None, locale_key);
        if *last_hud_key != Some(key) {
            *last_hud_key = Some(key);
            for mut vis in &mut root_query {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
        return;
    };

    // Resolve targeted block info
    let Some((voxel, shape, extra_voxel)) = resolve_target_block_info(&*world, target) else {
        let key = (false, None, None, locale_key);
        if *last_hud_key != Some(key) {
            *last_hud_key = Some(key);
            for mut vis in &mut root_query {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
        return;
    };

    let key = (false, None, Some((voxel, shape, extra_voxel)), locale_key);
    if *last_hud_key == Some(key) {
        return;
    }
    *last_hud_key = Some(key);

    // Show HUD
    for mut vis in &mut root_query {
        if *vis != Visibility::Visible {
            *vis = Visibility::Visible;
        }
    }

    // Update icon image: use flat canonical item icons for placed buckets and hanging fruits/crops,
    // and bottom partner icon for non-crop double-tall top blocks so both halves match.
    let icon_voxel = if let Some((_, orient)) = shape
        && let Some(bucket_item) = voxel.resolve_placed_bucket_item(orient)
    {
        bucket_item
    } else if let Some((_, orient)) = shape
        && let Some(plant) = voxel.resolve_potted_plant(orient)
    {
        plant
    } else {
        match voxel {
            Voxel::CropCoconutStage1 | Voxel::CropCoconutStage2 | Voxel::CropCoconutStage3 => {
                Voxel::DropCoconut
            }
            Voxel::CropHangingAppleStage1
            | Voxel::CropHangingAppleStage2
            | Voxel::CropHangingAppleStage3 => Voxel::FoodApple,
            Voxel::CropHangingLemonStage1
            | Voxel::CropHangingLemonStage2
            | Voxel::CropHangingLemonStage3 => Voxel::FoodLemon,
            Voxel::CropHangingOrangeStage1
            | Voxel::CropHangingOrangeStage2
            | Voxel::CropHangingOrangeStage3 => Voxel::FoodOrange,
            Voxel::CropHangingPearStage1
            | Voxel::CropHangingPearStage2
            | Voxel::CropHangingPearStage3 => Voxel::FoodPear,
            Voxel::CropCocoaStage0 | Voxel::CropCocoaStage1 | Voxel::CropCocoaStage2 => {
                Voxel::CraftCocoaBeans
            }
            _ if voxel.is_double_tall_top() && !voxel.is_crop_stage() => {
                voxel.double_tall_bottom_partner().unwrap_or(voxel)
            }
            _ => voxel,
        }
    };
    for mut icon in &mut icon_query {
        let handle = icons.get(icon_voxel);
        if icon.image != handle {
            icon.image = handle;
        }
    }

    // Restore block subtitle ("Voxel Engine")
    let block_sub = loc.as_ref().map_or("Voxel Engine", |l| l.t("hud.subtitle"));
    let sub_blue = Color::srgb(0.42, 0.65, 0.96);
    for (mut text, mut col) in &mut subtitle_query {
        if text.0 != block_sub {
            text.0 = block_sub.to_string();
        }
        if col.0 != sub_blue {
            col.0 = sub_blue;
        }
    }

    // Update title text
    let new_title = format_target_hud_title(voxel, shape, extra_voxel, loc.as_deref());
    for mut text in &mut title_query {
        if text.0 != new_title {
            text.0 = new_title.clone();
        }
    }
}
