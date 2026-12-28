use super::*;
use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

use crate::{
    core::{FontSource, text_shadow_default},
    gameplay::BlockIcons,
    player::hotbar::{HOTBAR_SLOT_COUNT, Hotbar},
    player::inventory::{PLAYER_INVENTORY_COLS, PLAYER_INVENTORY_ROWS, PlayerInventory},
    world::Voxel,
};

pub(super) const INVENTORY_SCALE_FACTOR: f32 = 0.9375;

#[allow(clippy::too_many_arguments)]
pub(super) fn build_inventory_ui(
    commands: &mut Commands,
    asset_server: &AssetServer,
    kit: &crate::menu::theme::DarkFantasyUiKit,
    hotbar: &Hotbar,
    player_inv: &PlayerInventory,
    icons: &BlockIcons,
    current_tab: InventoryTab,
    is_creative: bool,
    active_cat: CreativeCategory,
    scroll_state: &InventoryScrollState,
    search_query: &CreativeSearchQuery,
    font_source: Option<FontSource>,
    loc: Option<&crate::core::Localization>,
    dimming_alpha: f32,
    appearance: Option<&crate::player::CharacterAppearance>,
    selected_subrace: Option<&crate::player::SelectedSubrace>,
) {
    let scale_factor = INVENTORY_SCALE_FACTOR;
    let make_font = |size: f32| -> TextFont {
        let mut tf = TextFont {
            font_size: FontSize::Px(size),
            ..default()
        };
        if let Some(ref fs) = font_source {
            tf.font = fs.clone();
        }
        tf
    };

    use crate::menu::theme::{palette, spawn_nine_slice_panel};

    let title_font = make_font(4.0 * GUI_SCALE);
    let num_font = make_font(3.0 * GUI_SCALE);

    commands
        .spawn((
            InventoryMenuEntity,
            InventoryMenuRoot,
            crate::menu::MenuBackdrop,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, dimming_alpha)),
            ZIndex(300),
        ))
        .with_children(|backdrop| {
            // Main Central Coordinate Frame (480 x 270 px scaled to 1920 x 1080 px, modulated by gui_scale)
            backdrop
                .spawn((
                    InventoryMenuEntity,
                    InventoryCard,
                    UiTransform {
                        scale: Vec2::splat(scale_factor),
                        ..UiTransform::IDENTITY
                    },
                    Node {
                        width: px(WINDOW_WIDTH),
                        height: px(WINDOW_HEIGHT),
                        ..default()
                    },
                ))
                .with_children(|card| {
                    match current_tab {
                        InventoryTab::Player => {
                            // ============================================================
                            // 1. HYTALE-INSPIRED PLAYER INVENTORY & POCKET CRAFTING
                            //    Center (148..332): Top = Pocket Crafting | Bottom = 9x4 Bag + Hotbar
                            //    Left   (24..142):  Live 3D Character Render, 4+4 Silhouette Slots,
                            //                       2 Bottom Slots (Off-Hand + Utility), Upgraded Stats
                            // ============================================================
                            const RIGHT_SHIFT_X: f32 = 0.0;
                            let player_name = appearance
                                .map(|a| a.name.trim())
                                .filter(|n| !n.is_empty())
                                .map(str::to_uppercase)
                                .unwrap_or_else(|| "ADVENTURER".to_string());
                            let subrace = selected_subrace
                                .map_or(crate::player::CharacterSubrace::default(), |s| s.0);
                            let subrace_str = format!(" - {}", subrace.display_name(loc));

                            // ---- LEFT PANEL: Character Sheet, Live 3D Render, 4+4+2 Equipment & Stats (24..142, 28..252) ----
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(24.0 * GUI_SCALE),
                                    top: px(28.0 * GUI_SCALE),
                                    width: px(118.0 * GUI_SCALE),
                                    height: px(224.0 * GUI_SCALE),
                                    ..default()
                                },
                            ))
                            .with_children(|panel| {
                                spawn_nine_slice_panel(panel, kit);
                            });

                            // Character Header Bar (Player Name - Subrace on a single aligned row, matching Pocket Crafting header height)
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(26.0 * GUI_SCALE),
                                    top: px(30.0 * GUI_SCALE),
                                    width: px(114.0 * GUI_SCALE),
                                    height: px(12.0 * GUI_SCALE),
                                    padding: UiRect::horizontal(px(4.0 * GUI_SCALE)),
                                    border: UiRect::bottom(px(1.5)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.03, 0.04, 0.06, 0.65)),
                                BorderColor::all(palette::DRAWER_DIVIDER),
                            ))
                            .with_children(|hdr| {
                                hdr.spawn((
                                    InventoryMenuEntity,
                                    InvCharNameLabel,
                                    Text::new(player_name),
                                    make_font(3.0 * GUI_SCALE),
                                    TextColor(palette::TEXT_ACCENT),
                                    text_shadow_default(),
                                ));
                                hdr.spawn((
                                    InventoryMenuEntity,
                                    InvCharSubraceLabel,
                                    Text::new(subrace_str),
                                    make_font(2.5 * GUI_SCALE),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });

                            // Taller Live 3D Character Render Showcase (50..116, 46..152) — comfortably fits tall Elves & short Dwarves!
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(50.0 * GUI_SCALE),
                                    top: px(46.0 * GUI_SCALE),
                                    width: px(66.0 * GUI_SCALE),
                                    height: px(106.0 * GUI_SCALE),
                                    border: UiRect::all(px(1.5)),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.035, 0.042, 0.060, 0.92)),
                                BorderColor::all(palette::SLOT_BORDER),
                            ))
                            .with_children(|showcase| {
                                showcase.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InvCharPreviewBox,
                                    ImageNode::default(),
                                    Node {
                                        width: percent(100.0),
                                        height: percent(100.0),
                                        ..default()
                                    },
                                ));
                            });

                            // Left 4 Armor Slots (x = 30) + Right 4 Accessory Slots (x = 120) — symmetric 4+4!
                            let side_equip_slots = [
                                (
                                    30.0,
                                    50.0,
                                    "textures/interfaces/slots/slot_helmet.png",
                                    "inventory.slot.helmet",
                                    "Helmet",
                                ),
                                (
                                    30.0,
                                    74.0,
                                    "textures/interfaces/slots/slot_chestplate.png",
                                    "inventory.slot.chestplate",
                                    "Chestplate",
                                ),
                                (
                                    30.0,
                                    98.0,
                                    "textures/interfaces/slots/slot_leggings.png",
                                    "inventory.slot.leggings",
                                    "Leggings",
                                ),
                                (
                                    30.0,
                                    122.0,
                                    "textures/interfaces/slots/slot_boots.png",
                                    "inventory.slot.boots",
                                    "Boots",
                                ),
                                (
                                    120.0,
                                    50.0,
                                    "textures/interfaces/slots/slot_cloak.png",
                                    "inventory.slot.cloak",
                                    "Cloak",
                                ),
                                (
                                    120.0,
                                    74.0,
                                    "textures/interfaces/slots/slot_necklace.png",
                                    "inventory.slot.necklace",
                                    "Necklace",
                                ),
                                (
                                    120.0,
                                    98.0,
                                    "textures/interfaces/slots/slot_ring.png",
                                    "inventory.slot.ring",
                                    "Ring",
                                ),
                                (
                                    120.0,
                                    122.0,
                                    "textures/interfaces/slots/slot_gloves.png",
                                    "inventory.slot.gloves",
                                    "Gloves",
                                ),
                            ];

                            for (ax, ay, icon_path, loc_key, fallback) in side_equip_slots {
                                let acc_kind = match loc_key {
                                    "inventory.slot.cloak" => Some(AccessorySlotKind::Cloak),
                                    "inventory.slot.necklace" => Some(AccessorySlotKind::Necklace),
                                    "inventory.slot.ring" => Some(AccessorySlotKind::Ring),
                                    "inventory.slot.gloves" => Some(AccessorySlotKind::Gloves),
                                    _ => None,
                                };
                                let armor_kind = match loc_key {
                                    "inventory.slot.helmet" => {
                                        Some(crate::world::ArmorSlotKind::Helmet)
                                    }
                                    "inventory.slot.chestplate" => {
                                        Some(crate::world::ArmorSlotKind::Chestplate)
                                    }
                                    "inventory.slot.leggings" => {
                                        Some(crate::world::ArmorSlotKind::Leggings)
                                    }
                                    "inventory.slot.boots" => {
                                        Some(crate::world::ArmorSlotKind::Boots)
                                    }
                                    _ => None,
                                };
                                let equipped_voxel = match (acc_kind, armor_kind) {
                                    (Some(AccessorySlotKind::Cloak), _) => player_inv.cloak_slot,
                                    (Some(AccessorySlotKind::Necklace), _) => {
                                        player_inv.necklace_slot
                                    }
                                    (Some(AccessorySlotKind::Ring), _) => player_inv.ring_slot,
                                    (Some(AccessorySlotKind::Gloves), _) => player_inv.gloves_slot,
                                    (_, Some(ak)) => player_inv.armor_slot_ref(ak),
                                    (None, None) => None,
                                };
                                let mut slot_cmd = card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InventoryEquipSlotTooltip { loc_key, fallback },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(ax * GUI_SCALE),
                                        top: px(ay * GUI_SCALE),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_EMPTY_BG),
                                    BorderColor::all(palette::SLOT_BORDER),
                                ));
                                if let Some(kind) = acc_kind {
                                    slot_cmd.insert(InventoryAccessorySlot(kind));
                                } else if let Some(ak) = armor_kind {
                                    slot_cmd.insert(ArmorSlotButton(ak));
                                }
                                slot_cmd.with_children(|slot| {
                                    let mut ph = slot.spawn((
                                        InventoryMenuEntity,
                                        ImageNode {
                                            image: asset_server.load(icon_path),
                                            ..default()
                                        },
                                        Node {
                                            width: px(12.0 * GUI_SCALE),
                                            height: px(12.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(2),
                                        if equipped_voxel.is_some() {
                                            Visibility::Hidden
                                        } else {
                                            Visibility::Visible
                                        },
                                    ));
                                    if let Some(kind) = acc_kind {
                                        ph.insert(InventoryAccessoryPlaceholder(kind));
                                        let acc_img = equipped_voxel
                                            .map(|v| icons.get(v))
                                            .unwrap_or_else(|| icons.get(Voxel::Limestone));
                                        let acc_vis = if equipped_voxel.is_some() {
                                            Visibility::Visible
                                        } else {
                                            Visibility::Hidden
                                        };
                                        slot.spawn((
                                            InventoryMenuEntity,
                                            InventoryAccessoryIcon(kind),
                                            ImageNode {
                                                image: acc_img,
                                                ..default()
                                            },
                                            Node {
                                                position_type: PositionType::Absolute,
                                                width: px(14.0 * GUI_SCALE),
                                                height: px(14.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            ZIndex(2),
                                            acc_vis,
                                        ));
                                        let acc_dur = match kind {
                                            AccessorySlotKind::Cloak => player_inv.cloak_durability,
                                            AccessorySlotKind::Necklace => {
                                                player_inv.necklace_durability
                                            }
                                            AccessorySlotKind::Ring => player_inv.ring_durability,
                                            AccessorySlotKind::Gloves => {
                                                player_inv.gloves_durability
                                            }
                                        };
                                        spawn_inv_durability_bar(
                                            slot,
                                            InvDurabilityKind::Accessory(kind),
                                            equipped_voxel,
                                            acc_dur,
                                        );
                                        slot.spawn((
                                            InventoryMenuEntity,
                                            SlotHoverHighlight,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                border: UiRect::all(px(2.0)),
                                                ..default()
                                            },
                                            BackgroundColor(palette::SLOT_HOVER_BG),
                                            BorderColor::all(palette::SLOT_HOVER_BORDER),
                                            ZIndex(1),
                                            Visibility::Hidden,
                                        ));
                                    } else if let Some(ak) = armor_kind {
                                        ph.insert(InventoryArmorPlaceholder(ak));
                                        let arm_img = equipped_voxel
                                            .map(|v| icons.get(v))
                                            .unwrap_or_else(|| icons.get(Voxel::Limestone));
                                        let arm_vis = if equipped_voxel.is_some() {
                                            Visibility::Visible
                                        } else {
                                            Visibility::Hidden
                                        };
                                        slot.spawn((
                                            InventoryMenuEntity,
                                            InventoryArmorIcon(ak),
                                            ImageNode {
                                                image: arm_img,
                                                ..default()
                                            },
                                            Node {
                                                position_type: PositionType::Absolute,
                                                width: px(14.0 * GUI_SCALE),
                                                height: px(14.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            ZIndex(2),
                                            arm_vis,
                                        ));
                                        spawn_inv_durability_bar(
                                            slot,
                                            InvDurabilityKind::Armor(ak),
                                            equipped_voxel,
                                            player_inv.armor_durability_ref(ak),
                                        );
                                        slot.spawn((
                                            InventoryMenuEntity,
                                            SlotHoverHighlight,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                border: UiRect::all(px(2.0)),
                                                ..default()
                                            },
                                            BackgroundColor(palette::SLOT_HOVER_BG),
                                            BorderColor::all(palette::SLOT_HOVER_BORDER),
                                            ZIndex(1),
                                            Visibility::Hidden,
                                        ));
                                    }
                                });
                            }

                            // Bottom 2 Equipment Slots centered under the taller 3D Hero: Off-Hand (64, 156) & Utility (86, 156)
                            let offhand_voxel = player_inv.offhand_slot;
                            let offhand_img = offhand_voxel
                                .map(|v| icons.get(v))
                                .unwrap_or_else(|| icons.get(Voxel::Limestone));
                            let offhand_vis = if offhand_voxel.is_some() {
                                Visibility::Visible
                            } else {
                                Visibility::Hidden
                            };
                            let offhand_placeholder_vis = if offhand_voxel.is_some() {
                                Visibility::Hidden
                            } else {
                                Visibility::Visible
                            };

                            card.spawn((
                                InventoryMenuEntity,
                                Button,
                                Hovered::default(),
                                InventoryOffhandSlot,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(64.0 * GUI_SCALE),
                                    top: px(156.0 * GUI_SCALE),
                                    width: px(16.0 * GUI_SCALE),
                                    height: px(16.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(palette::SLOT_BG),
                                BorderColor::all(palette::SLOT_BORDER),
                            ))
                            .with_children(|slot| {
                                slot.spawn((
                                    InventoryMenuEntity,
                                    InventoryOffhandPlaceholder,
                                    ImageNode {
                                        image: asset_server
                                            .load("textures/interfaces/slots/slot_offhand.png"),
                                        ..default()
                                    },
                                    Node {
                                        width: px(12.0 * GUI_SCALE),
                                        height: px(12.0 * GUI_SCALE),
                                        ..default()
                                    },
                                    ZIndex(2),
                                    offhand_placeholder_vis,
                                ));
                                slot.spawn((
                                    InventoryMenuEntity,
                                    InventoryOffhandIcon,
                                    ImageNode {
                                        image: offhand_img,
                                        ..default()
                                    },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        ..default()
                                    },
                                    ZIndex(5),
                                    offhand_vis,
                                ));
                                spawn_inv_durability_bar(
                                    slot,
                                    InvDurabilityKind::Offhand,
                                    offhand_voxel,
                                    player_inv.offhand_durability,
                                );

                                let off_cnt = if offhand_voxel.is_some() {
                                    player_inv.offhand_count
                                } else {
                                    0
                                };
                                slot.spawn((
                                    InventoryMenuEntity,
                                    InventoryOffhandCount,
                                    Text::new(if off_cnt > 1 {
                                        format!("{}", off_cnt)
                                    } else {
                                        String::new()
                                    }),
                                    num_font.clone(),
                                    TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                    text_shadow_default(),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        bottom: px(1.0 * GUI_SCALE),
                                        right: px(2.0 * GUI_SCALE),
                                        ..default()
                                    },
                                    ZIndex(15),
                                ));

                                slot.spawn((
                                    InventoryMenuEntity,
                                    SlotHoverHighlight,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(0.0),
                                        top: px(0.0),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        border: UiRect::all(px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_HOVER_BG),
                                    BorderColor::all(palette::SLOT_HOVER_BORDER),
                                    ZIndex(1),
                                    Visibility::Hidden,
                                ));
                            });

                            let util_voxel = player_inv.utility_slot;
                            let util_img = util_voxel
                                .map(|v| icons.get(v))
                                .unwrap_or_else(|| icons.get(Voxel::Limestone));
                            let util_vis = if util_voxel.is_some() {
                                Visibility::Visible
                            } else {
                                Visibility::Hidden
                            };
                            let util_placeholder_vis = if util_voxel.is_some() {
                                Visibility::Hidden
                            } else {
                                Visibility::Visible
                            };

                            card.spawn((
                                InventoryMenuEntity,
                                Button,
                                Hovered::default(),
                                InventoryUtilitySlot,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(86.0 * GUI_SCALE),
                                    top: px(156.0 * GUI_SCALE),
                                    width: px(16.0 * GUI_SCALE),
                                    height: px(16.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(palette::SLOT_BG),
                                BorderColor::all(palette::SLOT_BORDER),
                            ))
                            .with_children(|slot| {
                                slot.spawn((
                                    InventoryMenuEntity,
                                    InventoryUtilityPlaceholder,
                                    ImageNode {
                                        image: asset_server
                                            .load("textures/interfaces/slots/slot_utility.png"),
                                        ..default()
                                    },
                                    Node {
                                        width: px(12.0 * GUI_SCALE),
                                        height: px(12.0 * GUI_SCALE),
                                        ..default()
                                    },
                                    ZIndex(2),
                                    util_placeholder_vis,
                                ));
                                slot.spawn((
                                    InventoryMenuEntity,
                                    InventoryUtilityIcon,
                                    ImageNode {
                                        image: util_img,
                                        ..default()
                                    },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        ..default()
                                    },
                                    ZIndex(5),
                                    util_vis,
                                ));

                                slot.spawn((
                                    InventoryMenuEntity,
                                    SlotHoverHighlight,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(0.0),
                                        top: px(0.0),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        border: UiRect::all(px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_HOVER_BG),
                                    BorderColor::all(palette::SLOT_HOVER_BORDER),
                                    ZIndex(1),
                                    Visibility::Hidden,
                                ));
                            });

                            // ---- Compact Localized STATS Card with Pixel-Art Icons (29..137, 176..246) ----
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(29.0 * GUI_SCALE),
                                    top: px(176.0 * GUI_SCALE),
                                    width: px(108.0 * GUI_SCALE),
                                    height: px(70.0 * GUI_SCALE),
                                    padding: UiRect::all(px(3.5 * GUI_SCALE)),
                                    border: UiRect::all(px(1.5)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    row_gap: px(2.5 * GUI_SCALE),
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_INNER_BG),
                                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                            ))
                            .with_children(|stats| {
                                stats.spawn((
                                    InventoryMenuEntity,
                                    Text::new(
                                        loc.map_or("STATS", |l| l.t("inventory.stats.title"))
                                            .to_uppercase(),
                                    ),
                                    make_font(2.7 * GUI_SCALE),
                                    TextColor(palette::TEXT_ACCENT),
                                    text_shadow_default(),
                                ));

                                // Helper closure for a crisp recessed stat pill with pixel-art icon
                                let spawn_stat_pill =
                                    |row: &mut ChildSpawnerCommands,
                                     icon_path: &'static str,
                                     label: &str,
                                     label_color: Color,
                                     initial_val: &'static str,
                                     marker_kind: u8| {
                                        row.spawn((
                                            InventoryMenuEntity,
                                            Node {
                                                flex_grow: 1.0,
                                                flex_basis: px(0.0),
                                                padding: UiRect::axes(
                                                    px(3.0 * GUI_SCALE),
                                                    px(2.5 * GUI_SCALE),
                                                ),
                                                border: UiRect::all(px(1.0)),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                column_gap: px(3.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.04, 0.05, 0.075, 0.85)),
                                            BorderColor::all(palette::SLOT_BORDER),
                                        ))
                                        .with_children(
                                            |pill| {
                                                pill.spawn((
                                                    InventoryMenuEntity,
                                                    ImageNode {
                                                        image: asset_server.load(icon_path),
                                                        ..default()
                                                    },
                                                    Node {
                                                        width: px(9.0 * GUI_SCALE),
                                                        height: px(9.0 * GUI_SCALE),
                                                        flex_shrink: 0.0,
                                                        ..default()
                                                    },
                                                ));
                                                pill.spawn(Node {
                                                    display: Display::Flex,
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: px(0.5 * GUI_SCALE),
                                                    ..default()
                                                })
                                                .with_children(|col| {
                                                    col.spawn((
                                                        InventoryMenuEntity,
                                                        Text::new(label),
                                                        make_font(2.3 * GUI_SCALE),
                                                        TextColor(label_color),
                                                    ));
                                                    let val_font = make_font(3.1 * GUI_SCALE);
                                                    match marker_kind {
                                                        0 => {
                                                            col.spawn((
                                                                InventoryMenuEntity,
                                                                InvStatHealthText,
                                                                Text::new(initial_val),
                                                                val_font,
                                                                TextColor(palette::TEXT_PRIMARY),
                                                                text_shadow_default(),
                                                            ));
                                                        }
                                                        1 => {
                                                            col.spawn((
                                                                InventoryMenuEntity,
                                                                InvStatStaminaText,
                                                                Text::new(initial_val),
                                                                val_font,
                                                                TextColor(palette::TEXT_PRIMARY),
                                                                text_shadow_default(),
                                                            ));
                                                        }
                                                        2 => {
                                                            col.spawn((
                                                                InventoryMenuEntity,
                                                                InvStatDefenseText,
                                                                Text::new(initial_val),
                                                                val_font,
                                                                TextColor(palette::TEXT_PRIMARY),
                                                                text_shadow_default(),
                                                            ));
                                                        }
                                                        _ => {
                                                            col.spawn((
                                                                InventoryMenuEntity,
                                                                InvStatSpeedText,
                                                                Text::new(initial_val),
                                                                val_font,
                                                                TextColor(palette::TEXT_PRIMARY),
                                                                text_shadow_default(),
                                                            ));
                                                        }
                                                    }
                                                });
                                            },
                                        );
                                    };

                                // Row 1: Health & Stamina
                                stats
                                    .spawn(Node {
                                        width: percent(100.0),
                                        flex_grow: 1.0,
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(3.5 * GUI_SCALE),
                                        ..default()
                                    })
                                    .with_children(|r1| {
                                        spawn_stat_pill(
                                            r1,
                                            "textures/interfaces/icons/inventory/inv_stat_health.png",
                                            loc.map_or("Health", |l| l.t("inventory.stats.health")),
                                            Color::srgb(0.95, 0.42, 0.52),
                                            "100/100",
                                            0,
                                        );
                                        spawn_stat_pill(
                                            r1,
                                            "textures/interfaces/icons/inventory/inv_stat_stamina.png",
                                            loc.map_or("Stamina", |l| {
                                                l.t("inventory.stats.stamina")
                                            }),
                                            Color::srgb(0.98, 0.80, 0.30),
                                            "100/100",
                                            1,
                                        );
                                    });

                                // Row 2: Defense & Speed
                                stats
                                    .spawn(Node {
                                        width: percent(100.0),
                                        flex_grow: 1.0,
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(3.0 * GUI_SCALE),
                                        ..default()
                                    })
                                    .with_children(|r2| {
                                        spawn_stat_pill(
                                            r2,
                                            "textures/interfaces/icons/inventory/inv_stat_defense.png",
                                            loc.map_or("Defense", |l| {
                                                l.t("inventory.stats.defense")
                                            }),
                                            Color::srgb(0.55, 0.78, 0.98),
                                            "5",
                                            2,
                                        );
                                        spawn_stat_pill(
                                            r2,
                                            "textures/interfaces/icons/inventory/inv_stat_speed.png",
                                            loc.map_or("Speed", |l| l.t("inventory.stats.speed")),
                                            Color::srgb(0.45, 0.92, 0.62),
                                            "100%",
                                            3,
                                        );
                                    });
                            });

                            // ---- TOP-RIGHT PANEL: POCKET CRAFTING (Hytale-style, 208..392, 28..124) ----
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((148.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                    top: px(28.0 * GUI_SCALE),
                                    width: px(184.0 * GUI_SCALE),
                                    height: px(96.0 * GUI_SCALE),
                                    ..default()
                                },
                            ))
                            .with_children(|panel| {
                                spawn_nine_slice_panel(panel, kit);
                            });

                            // Pocket Crafting Header
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((150.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                    top: px(30.0 * GUI_SCALE),
                                    width: px(180.0 * GUI_SCALE),
                                    height: px(12.0 * GUI_SCALE),
                                    padding: UiRect::horizontal(px(6.0 * GUI_SCALE)),
                                    border: UiRect::bottom(px(1.5)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.03, 0.04, 0.06, 0.65)),
                                BorderColor::all(palette::DRAWER_DIVIDER),
                            ))
                            .with_children(|hdr| {
                                hdr.spawn((
                                    InventoryMenuEntity,
                                    Text::new(
                                        loc.map_or("POCKET CRAFTING", |l| {
                                            l.t("inventory.pocket.title")
                                        })
                                        .to_uppercase(),
                                    ),
                                    make_font(3.2 * GUI_SCALE),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));
                                hdr.spawn((
                                    InventoryMenuEntity,
                                    Text::new(
                                        loc.map_or("PREVIEW", |l| l.t("inventory.pocket.preview"))
                                            .to_uppercase(),
                                    ),
                                    make_font(2.4 * GUI_SCALE),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });

                            // Left 3x3 Pocket Recipe Grid (x = 215..269, y = 48..102)
                            for (idx, recipe) in POCKET_RECIPES.iter().enumerate() {
                                let r = idx / 3;
                                let c = idx % 3;
                                let rx = (155.0 + RIGHT_SHIFT_X) + (c as f32) * 19.0;
                                let ry = 48.0 + (r as f32) * 19.0;
                                let is_sel = idx == 0;
                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    PocketRecipeButton(idx),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(rx * GUI_SCALE),
                                        top: px(ry * GUI_SCALE),
                                        width: px(17.0 * GUI_SCALE),
                                        height: px(17.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(if is_sel {
                                        palette::BTN_HOVER_BG
                                    } else {
                                        palette::SLOT_BG
                                    }),
                                    BorderColor::all(if is_sel {
                                        palette::ACCENT_LINE
                                    } else {
                                        palette::SLOT_BORDER
                                    }),
                                ))
                                .with_children(|slot| {
                                    slot.spawn((
                                        InventoryMenuEntity,
                                        ImageNode {
                                            image: icons.get(recipe.voxel),
                                            ..default()
                                        },
                                        Node {
                                            width: px(14.0 * GUI_SCALE),
                                            height: px(14.0 * GUI_SCALE),
                                            ..default()
                                        },
                                    ));
                                });
                            }

                            // Right Selected Recipe Preview Pane (x = 276..386, y = 46..118)
                            let first_recipe = &POCKET_RECIPES[0];
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((216.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                    top: px(46.0 * GUI_SCALE),
                                    width: px(110.0 * GUI_SCALE),
                                    height: px(72.0 * GUI_SCALE),
                                    padding: UiRect::all(px(5.0 * GUI_SCALE)),
                                    border: UiRect::all(px(1.5)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_INNER_BG),
                                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                            ))
                            .with_children(|prev| {
                                prev.spawn((
                                    InventoryMenuEntity,
                                    PocketPreviewNameText,
                                    Text::new(first_recipe.localized_name(loc)),
                                    make_font(3.0 * GUI_SCALE),
                                    TextColor(palette::TEXT_ACCENT),
                                    text_shadow_default(),
                                ));

                                prev.spawn((
                                    InventoryMenuEntity,
                                    PocketPreviewIcon,
                                    ImageNode {
                                        image: icons.get(first_recipe.voxel),
                                        ..default()
                                    },
                                    Node {
                                        width: px(22.0 * GUI_SCALE),
                                        height: px(22.0 * GUI_SCALE),
                                        ..default()
                                    },
                                ));

                                prev.spawn((
                                    InventoryMenuEntity,
                                    PocketPreviewIngredientsText,
                                    Text::new(first_recipe.localized_ingredients(loc)),
                                    make_font(2.1 * GUI_SCALE),
                                    TextColor(palette::TEXT_MUTED),
                                ));

                                // Craft / X10 / ALL Placeholder Buttons (Hytale layout)
                                let craft_lbl = loc
                                    .map_or("CRAFT", |l| l.t("inventory.pocket.craft"))
                                    .to_uppercase();
                                let all_lbl = loc
                                    .map_or("ALL", |l| l.t("inventory.pocket.all"))
                                    .to_uppercase();
                                prev.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    column_gap: px(3.0 * GUI_SCALE),
                                    ..default()
                                })
                                .with_children(|btns| {
                                    for (label, grow) in [
                                        (craft_lbl.as_str(), 2.2),
                                        ("X10", 1.0),
                                        (all_lbl.as_str(), 1.0),
                                    ] {
                                        btns.spawn((
                                            InventoryMenuEntity,
                                            Node {
                                                flex_grow: grow,
                                                height: px(11.0 * GUI_SCALE),
                                                border: UiRect::all(px(1.0)),
                                                display: Display::Flex,
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.14, 0.16, 0.21, 0.72)),
                                            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                        ))
                                        .with_children(
                                            |b| {
                                                b.spawn((
                                                    InventoryMenuEntity,
                                                    Text::new(label),
                                                    make_font(2.3 * GUI_SCALE),
                                                    TextColor(Color::srgba(0.68, 0.72, 0.80, 0.75)),
                                                ));
                                            },
                                        );
                                    }
                                });
                            });

                            // ---- BOTTOM-RIGHT PANEL: INVENTORY STORAGE & HOTBAR (208..392, 130..252) ----
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((148.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                    top: px(130.0 * GUI_SCALE),
                                    width: px(184.0 * GUI_SCALE),
                                    height: px(122.0 * GUI_SCALE),
                                    ..default()
                                },
                            ))
                            .with_children(|panel| {
                                spawn_nine_slice_panel(panel, kit);
                            });

                            // Creative Catalog Toggle Button (Creative mode only, docked on top-right edge)
                            if is_creative {
                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InventoryToggleTabButton,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px((336.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                        top: px(28.0 * GUI_SCALE),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::TAB_IDLE_BG),
                                    BorderColor::all(palette::TAB_IDLE_BORDER),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        InventoryMenuEntity,
                                        Text::new("+"),
                                        title_font.clone(),
                                        TextColor(palette::TEXT_ACCENT),
                                        text_shadow_default(),
                                    ));
                                });
                            }

                            // Inventory Header Plate
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((156.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                    top: px(136.0 * GUI_SCALE),
                                    width: px(64.0 * GUI_SCALE),
                                    height: px(8.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::FlexStart,
                                    ..default()
                                },
                            ))
                            .with_children(|header| {
                                header.spawn((
                                    InventoryMenuEntity,
                                    Text::new(
                                        loc.map_or("INVENTORY", |l| l.t("inventory.title"))
                                            .to_uppercase(),
                                    ),
                                    make_font(3.3 * GUI_SCALE),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));
                            });

                            // Action Buttons (Sort A-Z, Lock Slots, Deposit to Container [dimmed], Take from Container [dimmed])
                            let actions = [
                                (
                                    280.0 + RIGHT_SHIFT_X,
                                    136.0,
                                    InventoryAction::Sort,
                                    "textures/interfaces/icons/inventory/btn_sort_az.png",
                                    true,
                                ),
                                (
                                    292.0 + RIGHT_SHIFT_X,
                                    136.0,
                                    InventoryAction::Lock,
                                    "textures/interfaces/icons/inventory/btn_lock.png",
                                    true,
                                ),
                                (
                                    304.0 + RIGHT_SHIFT_X,
                                    136.0,
                                    InventoryAction::TransferUp,
                                    "textures/interfaces/icons/inventory/btn_transfer_up.png",
                                    false,
                                ),
                                (
                                    316.0 + RIGHT_SHIFT_X,
                                    136.0,
                                    InventoryAction::TransferDown,
                                    "textures/interfaces/icons/inventory/btn_transfer_down.png",
                                    false,
                                ),
                            ];

                            for (btn_x, btn_y, action, icon_path, enabled) in actions {
                                let bg_color = if enabled {
                                    palette::BTN_NORMAL_BG
                                } else {
                                    Color::srgba(0.06, 0.07, 0.095, 0.42)
                                };
                                let border_color = if enabled {
                                    palette::BTN_NORMAL_BORDER
                                } else {
                                    Color::srgba(0.18, 0.20, 0.26, 0.35)
                                };
                                let icon_tint = if enabled {
                                    Color::WHITE
                                } else {
                                    Color::srgba(0.65, 0.70, 0.78, 0.28)
                                };

                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    action,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(btn_x * GUI_SCALE),
                                        top: px(btn_y * GUI_SCALE),
                                        width: px(9.0 * GUI_SCALE),
                                        height: px(9.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(bg_color),
                                    BorderColor::all(border_color),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        InventoryMenuEntity,
                                        ImageNode {
                                            image: asset_server.load(icon_path),
                                            color: icon_tint,
                                            ..default()
                                        },
                                        Node {
                                            width: px(6.5 * GUI_SCALE),
                                            height: px(6.5 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(2),
                                    ));
                                    if enabled {
                                        btn.spawn((
                                            InventoryMenuEntity,
                                            ActionBtnHover,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(9.0 * GUI_SCALE),
                                                height: px(9.0 * GUI_SCALE),
                                                border: UiRect::all(px(1.5)),
                                                ..default()
                                            },
                                            BackgroundColor(palette::SLOT_HOVER_BG),
                                            BorderColor::all(palette::SLOT_HOVER_BORDER),
                                            ZIndex(1),
                                            Visibility::Hidden,
                                        ));
                                    }
                                });
                            }

                            // 36 Main Storage Slots (4 rows of 9; shifted to Right Column)
                            for (row, &slot_y) in INVENTORY_ROW_Y_COORDS
                                .iter()
                                .enumerate()
                                .take(PLAYER_INVENTORY_ROWS)
                            {
                                for (col, &base_slot_x) in INVENTORY_SLOT_X_COORDS
                                    .iter()
                                    .enumerate()
                                    .take(PLAYER_INVENTORY_COLS)
                                {
                                    let slot_x = base_slot_x + RIGHT_SHIFT_X;
                                    let slot_idx = row * PLAYER_INVENTORY_COLS + col;
                                    let is_unlocked = player_inv.is_slot_unlocked(slot_idx);

                                    let voxel = if is_unlocked {
                                        player_inv.slots.get(slot_idx).copied().flatten()
                                    } else {
                                        None
                                    };
                                    let icon_handle = voxel
                                        .map(|v| icons.get(v))
                                        .unwrap_or_else(|| icons.get(Voxel::Limestone));
                                    let icon_vis = if voxel.is_some() {
                                        Visibility::Visible
                                    } else {
                                        Visibility::Hidden
                                    };

                                    let slot_bg = if is_unlocked {
                                        palette::SLOT_BG
                                    } else {
                                        Color::srgba(0.035, 0.04, 0.055, 0.78)
                                    };
                                    let slot_border = if is_unlocked {
                                        palette::SLOT_BORDER
                                    } else {
                                        Color::srgba(0.16, 0.18, 0.24, 0.55)
                                    };

                                    card.spawn((
                                        InventoryMenuEntity,
                                        Button,
                                        Hovered::default(),
                                        PlayerStorageSlot {
                                            slot_index: slot_idx,
                                        },
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(slot_x * GUI_SCALE),
                                            top: px(slot_y * GUI_SCALE),
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            border: UiRect::all(px(1.5)),
                                            ..default()
                                        },
                                        BackgroundColor(slot_bg),
                                        BorderColor::all(slot_border),
                                    ))
                                    .with_children(|slot| {
                                        if !is_unlocked {
                                            slot.spawn((
                                                InventoryMenuEntity,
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
                                                ZIndex(6),
                                            ))
                                            .with_children(|lock_overlay| {
                                                lock_overlay.spawn((
                                                    InventoryMenuEntity,
                                                    bevy::picking::Pickable::IGNORE,
                                                    ImageNode {
                                                        image: kit.ui_close.clone(),
                                                        color: Color::srgba(0.38, 0.42, 0.52, 0.50),
                                                        ..default()
                                                    },
                                                    Node {
                                                        width: px(12.0),
                                                        height: px(12.0),
                                                        flex_shrink: 0.0,
                                                        ..default()
                                                    },
                                                ));
                                            });
                                        }

                                        slot.spawn((
                                            InventoryMenuEntity,
                                            PlayerStorageSlotIcon {
                                                slot_index: slot_idx,
                                            },
                                            ImageNode {
                                                image: icon_handle,
                                                ..default()
                                            },
                                            Node {
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            ZIndex(5),
                                            icon_vis,
                                        ));
                                        spawn_inv_durability_bar(
                                            slot,
                                            InvDurabilityKind::Storage(slot_idx),
                                            voxel,
                                            player_inv.durabilities[slot_idx],
                                        );

                                        let cnt = if voxel.is_some() {
                                            player_inv.counts[slot_idx]
                                        } else {
                                            0
                                        };
                                        slot.spawn((
                                            InventoryMenuEntity,
                                            PlayerStorageSlotCount {
                                                slot_index: slot_idx,
                                            },
                                            Text::new(if cnt > 1 {
                                                format!("{}", cnt)
                                            } else {
                                                String::new()
                                            }),
                                            num_font.clone(),
                                            TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                            text_shadow_default(),
                                            Node {
                                                position_type: PositionType::Absolute,
                                                bottom: px(1.0 * GUI_SCALE),
                                                right: px(2.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            ZIndex(15),
                                        ));

                                        slot.spawn((
                                            InventoryMenuEntity,
                                            SlotHoverHighlight,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                border: UiRect::all(px(2.0)),
                                                ..default()
                                            },
                                            BackgroundColor(palette::SLOT_HOVER_BG),
                                            BorderColor::all(palette::SLOT_HOVER_BORDER),
                                            ZIndex(1),
                                            Visibility::Hidden,
                                        ));
                                    });
                                }
                            }

                            // Mirrored 9 Hotbar Slots at bottom row (shifted to Right Column)
                            for (c, &base_slot_x) in INVENTORY_SLOT_X_COORDS
                                .iter()
                                .enumerate()
                                .take(HOTBAR_SLOT_COUNT)
                            {
                                let slot_x = base_slot_x + RIGHT_SHIFT_X;
                                let slot_voxel = hotbar.slots[c];
                                let icon_handle = slot_voxel
                                    .map(|v| icons.get(v))
                                    .unwrap_or_else(|| icons.get(Voxel::Limestone));
                                let icon_vis = if slot_voxel.is_some() {
                                    Visibility::Visible
                                } else {
                                    Visibility::Hidden
                                };

                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InventoryHotbarSlot { index: c },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(slot_x * GUI_SCALE),
                                        top: px(HOTBAR_ROW_Y * GUI_SCALE),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_BG),
                                    BorderColor::all(palette::SLOT_BORDER),
                                ))
                                .with_children(|slot| {
                                    slot.spawn((
                                        InventoryMenuEntity,
                                        InventoryHotbarSlotIcon { index: c },
                                        ImageNode {
                                            image: icon_handle,
                                            ..default()
                                        },
                                        Node {
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(5),
                                        icon_vis,
                                    ));
                                    spawn_inv_durability_bar(
                                        slot,
                                        InvDurabilityKind::Hotbar(c),
                                        slot_voxel,
                                        hotbar.durabilities[c],
                                    );

                                    slot.spawn((
                                        InventoryMenuEntity,
                                        SlotHoverHighlight,
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(0.0),
                                            top: px(0.0),
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            border: UiRect::all(px(2.0)),
                                            ..default()
                                        },
                                        BackgroundColor(palette::SLOT_HOVER_BG),
                                        BorderColor::all(palette::SLOT_HOVER_BORDER),
                                        ZIndex(1),
                                        Visibility::Hidden,
                                    ));

                                    slot.spawn((
                                        InventoryMenuEntity,
                                        Text::new(format!("{}", c + 1)),
                                        num_font.clone(),
                                        TextColor(Color::srgba(0.85, 0.88, 0.92, 0.80)),
                                        text_shadow_default(),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            top: px(1.0 * GUI_SCALE),
                                            left: px(2.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(15),
                                    ));

                                    let h_cnt = if slot_voxel.is_some() {
                                        hotbar.counts[c]
                                    } else {
                                        0
                                    };
                                    slot.spawn((
                                        InventoryMenuEntity,
                                        InventoryHotbarSlotCount { index: c },
                                        Text::new(if h_cnt > 1 {
                                            format!("{}", h_cnt)
                                        } else {
                                            String::new()
                                        }),
                                        num_font.clone(),
                                        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                        text_shadow_default(),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            bottom: px(1.0 * GUI_SCALE),
                                            right: px(2.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(16),
                                    ));
                                });
                            }
                        }
                        InventoryTab::Creative => {
                            // ==========================================
                            // 2. INVENTORY_CREATIVE_OPEN
                            // ==========================================

                            // Main Creative Catalog Panel (148..332, symmetric 8px padding around 9-col grid)
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(148.0 * GUI_SCALE),
                                    top: px(36.0 * GUI_SCALE),
                                    width: px(184.0 * GUI_SCALE),
                                    height: px(216.0 * GUI_SCALE),
                                    ..default()
                                },
                            ))
                            .with_children(|panel| {
                                spawn_nine_slice_panel(panel, kit);
                            });

                            // Creative Toggle Button (128, 40), 16x16 px (click to collapse)
                            card.spawn((
                                InventoryMenuEntity,
                                Button,
                                Hovered::default(),
                                InventoryToggleTabButton,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(128.0 * GUI_SCALE),
                                    top: px(40.0 * GUI_SCALE),
                                    width: px(16.0 * GUI_SCALE),
                                    height: px(16.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect::all(px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::TAB_ACTIVE_BG),
                                BorderColor::all(palette::TAB_ACTIVE_BORDER),
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    InventoryMenuEntity,
                                    bevy::picking::Pickable::IGNORE,
                                    ImageNode {
                                        image: kit.ui_close.clone(),
                                        color: palette::TEXT_ACCENT,
                                        ..default()
                                    },
                                    Node {
                                        width: px(14.0),
                                        height: px(14.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                ));
                            });

                            // Active Tab Selection Dock: docked over active category tab
                            let active_idx = CreativeCategory::ALL
                                .iter()
                                .position(|&c| c == active_cat)
                                .unwrap_or(0);
                            let active_tab_y = CREATIVE_TAB_Y_COORDS[active_idx];

                            card.spawn((
                                InventoryMenuEntity,
                                CategoryTabSelectionDock,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((CREATIVE_TAB_X - 2.0) * GUI_SCALE),
                                    top: px((active_tab_y - 2.0) * GUI_SCALE),
                                    width: px(20.0 * GUI_SCALE),
                                    height: px(20.0 * GUI_SCALE),
                                    border: UiRect::all(px(2.5)),
                                    ..default()
                                },
                                BackgroundColor(palette::TAB_ACTIVE_BG),
                                BorderColor::all(palette::TAB_ACTIVE_BORDER),
                                ZIndex(15),
                            ));

                            // 9 Category Tabs: (128, ty), 16x16 px with 12x12 block icons
                            for (idx, &cat) in CreativeCategory::ALL.iter().enumerate() {
                                let tab_y = CREATIVE_TAB_Y_COORDS[idx];
                                let tab_icon = icons.get(cat.icon_voxel());

                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    CategoryTabButton { category: cat },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(CREATIVE_TAB_X * GUI_SCALE),
                                        top: px(tab_y * GUI_SCALE),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::TAB_IDLE_BG),
                                    BorderColor::all(palette::TAB_IDLE_BORDER),
                                    ZIndex(20),
                                ))
                                .with_children(|tab| {
                                    tab.spawn((
                                        InventoryMenuEntity,
                                        ImageNode {
                                            image: tab_icon,
                                            ..default()
                                        },
                                        Node {
                                            width: px(12.0 * GUI_SCALE),
                                            height: px(12.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(21),
                                    ));
                                });
                            }

                            // Category Title Header Plate: (156, 44), 64x8 px
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(156.0 * GUI_SCALE),
                                    top: px(44.0 * GUI_SCALE),
                                    width: px(64.0 * GUI_SCALE),
                                    height: px(8.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    padding: UiRect::left(px(2.0 * GUI_SCALE)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                            ))
                            .with_children(|header| {
                                header.spawn((
                                    InventoryMenuEntity,
                                    Text::new(loc.map_or(active_cat.title(), |l| {
                                        l.t(active_cat.translation_key())
                                    })),
                                    make_font(3.8 * GUI_SCALE),
                                    TextLayout::no_wrap(),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));
                            });

                            // Live Search Box: (260, 44), 64x8 px
                            card.spawn((
                                InventoryMenuEntity,
                                Button,
                                Hovered::default(),
                                CreativeSearchBar,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(260.0 * GUI_SCALE),
                                    top: px(44.0 * GUI_SCALE),
                                    width: px(64.0 * GUI_SCALE),
                                    height: px(8.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    padding: UiRect::left(px(2.0 * GUI_SCALE)),
                                    overflow: Overflow::clip(),
                                    border: UiRect::all(px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(palette::SLOT_EMPTY_BG),
                                BorderColor::all(palette::SLOT_BORDER),
                            ))
                            .with_children(|sb| {
                                let search_font = make_font(3.8 * GUI_SCALE);
                                let is_empty = search_query.query.is_empty();
                                let placeholder =
                                    loc.map_or("Search...", |l| l.t("creative.search_placeholder"));
                                let display_text = if !search_query.is_focused {
                                    if is_empty {
                                        placeholder.to_string()
                                    } else {
                                        search_query.query.clone()
                                    }
                                } else if is_empty {
                                    "|".to_string()
                                } else {
                                    let cur = search_query.cursor.min(search_query.query.len());
                                    format!(
                                        "{}|{}",
                                        &search_query.query[..cur],
                                        &search_query.query[cur..]
                                    )
                                };

                                sb.spawn((
                                    InventoryMenuEntity,
                                    CreativeSearchText,
                                    Text::new(display_text),
                                    search_font,
                                    TextLayout::no_wrap(),
                                    TextColor(if !search_query.is_focused && is_empty {
                                        Color::srgba(0.65, 0.68, 0.75, 0.60)
                                    } else {
                                        palette::TEXT_PRIMARY
                                    }),
                                    text_shadow_default(),
                                ));
                            });

                            // 81 Creative Catalog Slots: 9 rows of 9 (16x16 px)
                            let filtered =
                                filtered_creative_blocks(active_cat, &search_query.query, loc);
                            let start_row = scroll_state.scroll_row;

                            for (row, &slot_y) in CATALOG_ROW_Y_COORDS
                                .iter()
                                .enumerate()
                                .take(CATALOG_VISIBLE_ROWS)
                            {
                                for (col, &slot_x) in INVENTORY_SLOT_X_COORDS
                                    .iter()
                                    .enumerate()
                                    .take(CATALOG_COLS)
                                {
                                    let slot_idx = row * CATALOG_COLS + col;
                                    let block_idx = (start_row + row) * CATALOG_COLS + col;
                                    let voxel = filtered.get(block_idx).copied();

                                    let icon_handle = voxel
                                        .map(|v| icons.get(v))
                                        .unwrap_or_else(|| icons.get(Voxel::Limestone));
                                    let icon_vis = if voxel.is_some() {
                                        Visibility::Visible
                                    } else {
                                        Visibility::Hidden
                                    };

                                    card.spawn((
                                        InventoryMenuEntity,
                                        Button,
                                        Hovered::default(),
                                        InventoryCatalogSlot {
                                            slot_index: slot_idx,
                                            voxel,
                                        },
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(slot_x * GUI_SCALE),
                                            top: px(slot_y * GUI_SCALE),
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            border: UiRect::all(px(1.5)),
                                            ..default()
                                        },
                                        BackgroundColor(palette::SLOT_BG),
                                        BorderColor::all(palette::SLOT_BORDER),
                                    ))
                                    .with_children(|slot| {
                                        slot.spawn((
                                            InventoryMenuEntity,
                                            InventoryCatalogSlotIcon {
                                                slot_index: slot_idx,
                                            },
                                            ImageNode {
                                                image: icon_handle,
                                                ..default()
                                            },
                                            Node {
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            ZIndex(5),
                                            icon_vis,
                                        ));

                                        slot.spawn((
                                            InventoryMenuEntity,
                                            SlotHoverHighlight,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                border: UiRect::all(px(2.0)),
                                                ..default()
                                            },
                                            BackgroundColor(palette::SLOT_HOVER_BG),
                                            BorderColor::all(palette::SLOT_HOVER_BORDER),
                                            ZIndex(1),
                                            Visibility::Hidden,
                                        ));
                                    });
                                }
                            }

                            // Detached Floating Scrollbar Panel on Right Edge (336..352, mirroring detached left category tabs!)
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(336.0 * GUI_SCALE),
                                    top: px(61.0 * GUI_SCALE),
                                    width: px(16.0 * GUI_SCALE),
                                    height: px(176.0 * GUI_SCALE),
                                    border: UiRect::all(px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_BG),
                                BorderColor::all(palette::PANEL_BORDER),
                            ));

                            // Scrollbar Track & Thumb centered inside the detached right panel: (340, 67), 8x164 px
                            let track_height = 164.0 * GUI_SCALE;
                            let thumb_height = 16.0 * GUI_SCALE;
                            let max_travel = track_height - thumb_height;
                            let max_scroll = max_filtered_scroll(filtered.len());
                            let thumb_top = if max_scroll > 0 {
                                (start_row as f32 / max_scroll as f32) * max_travel
                            } else {
                                0.0
                            };

                            card.spawn((
                                InventoryMenuEntity,
                                Button,
                                Hovered::default(),
                                InventoryScrollTrack,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(340.0 * GUI_SCALE),
                                    top: px(67.0 * GUI_SCALE),
                                    width: px(8.0 * GUI_SCALE),
                                    height: px(track_height),
                                    border: UiRect::all(px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(palette::SCROLLER_TRACK_BG),
                                BorderColor::all(palette::SLOT_BORDER),
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InventoryScrollThumb,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(-2.0 * GUI_SCALE),
                                        top: px(thumb_top),
                                        width: px(12.0 * GUI_SCALE),
                                        height: px(thumb_height),
                                        border: UiRect::all(px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SCROLLER_THUMB_BG),
                                    BorderColor::all(palette::SCROLLER_THUMB_BORDER),
                                    ZIndex(10),
                                ));
                            });

                            // Bottom Hotbar Row (mirrored hotbar accessible in creative): 9 slots at (156..308, 228), 16x16 px
                            for (c, &slot_x) in INVENTORY_SLOT_X_COORDS
                                .iter()
                                .enumerate()
                                .take(HOTBAR_SLOT_COUNT)
                            {
                                let slot_voxel = hotbar.slots[c];
                                let icon_handle = slot_voxel
                                    .map(|v| icons.get(v))
                                    .unwrap_or_else(|| icons.get(Voxel::Limestone));
                                let icon_vis = if slot_voxel.is_some() {
                                    Visibility::Visible
                                } else {
                                    Visibility::Hidden
                                };

                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InventoryHotbarSlot { index: c },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(slot_x * GUI_SCALE),
                                        top: px(HOTBAR_ROW_Y * GUI_SCALE),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_BG),
                                    BorderColor::all(palette::SLOT_BORDER),
                                ))
                                .with_children(|slot| {
                                    slot.spawn((
                                        InventoryMenuEntity,
                                        InventoryHotbarSlotIcon { index: c },
                                        ImageNode {
                                            image: icon_handle,
                                            ..default()
                                        },
                                        Node {
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(5),
                                        icon_vis,
                                    ));
                                    spawn_inv_durability_bar(
                                        slot,
                                        InvDurabilityKind::Hotbar(c),
                                        slot_voxel,
                                        hotbar.durabilities[c],
                                    );

                                    slot.spawn((
                                        InventoryMenuEntity,
                                        SlotHoverHighlight,
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(0.0),
                                            top: px(0.0),
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            border: UiRect::all(px(2.0)),
                                            ..default()
                                        },
                                        BackgroundColor(palette::SLOT_HOVER_BG),
                                        BorderColor::all(palette::SLOT_HOVER_BORDER),
                                        ZIndex(1),
                                        Visibility::Hidden,
                                    ));

                                    slot.spawn((
                                        InventoryMenuEntity,
                                        Text::new(format!("{}", c + 1)),
                                        num_font.clone(),
                                        TextColor(Color::srgba(0.85, 0.88, 0.92, 0.80)),
                                        text_shadow_default(),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            top: px(1.0 * GUI_SCALE),
                                            left: px(2.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(15),
                                    ));

                                    let h_cnt = if slot_voxel.is_some() {
                                        hotbar.counts[c]
                                    } else {
                                        0
                                    };
                                    slot.spawn((
                                        InventoryMenuEntity,
                                        InventoryHotbarSlotCount { index: c },
                                        Text::new(if h_cnt > 1 {
                                            format!("{}", h_cnt)
                                        } else {
                                            String::new()
                                        }),
                                        num_font.clone(),
                                        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                        text_shadow_default(),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            bottom: px(1.0 * GUI_SCALE),
                                            right: px(2.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(16),
                                    ));
                                });
                            }
                        }
                    }
                });

            // Floating hover tooltip for items
            let tip_font = make_font(14.0);
            backdrop
                .spawn((
                    InventoryMenuEntity,
                    InventoryTooltipBox,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(0.0),
                        padding: UiRect::axes(px(8.0), px(4.0)),
                        border: UiRect::all(px(1.5)),
                        display: Display::Flex,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.07, 0.12, 0.96)),
                    BorderColor::all(Color::srgba(0.38, 0.42, 0.58, 0.90)),
                    ZIndex(850),
                    Visibility::Hidden,
                ))
                .with_children(|tip| {
                    tip.spawn((
                        InventoryMenuEntity,
                        InventoryTooltipText,
                        Text::new(""),
                        tip_font,
                        TextColor(Color::srgb(1.0, 1.0, 1.0)),
                        text_shadow_default(),
                    ));
                });
        });
}

fn spawn_inv_durability_bar(
    slot: &mut ChildSpawnerCommands,
    kind: InvDurabilityKind,
    voxel: Option<Voxel>,
    stored_dur: Option<u16>,
) {
    let (vis, pct, col) = match voxel.and_then(|v| v.effective_durability(stored_dur)) {
        Some((cur, max)) if cur < max => {
            let r = (cur as f32 / max.max(1) as f32).clamp(0.0, 1.0);
            (
                Visibility::Inherited,
                r * 100.0,
                crate::player::inventory::durability_bar_color(r),
            )
        }
        _ => (
            Visibility::Hidden,
            100.0,
            crate::player::inventory::durability_bar_color(1.0),
        ),
    };
    slot.spawn((
        InventoryMenuEntity,
        InvDurabilityTrack(kind),
        Node {
            position_type: PositionType::Absolute,
            left: px(3.0),
            right: px(3.0),
            bottom: px(2.0),
            height: px(3.0),
            padding: UiRect::all(px(0.5)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.04, 0.04, 0.06, 0.90)),
        vis,
        ZIndex(7),
    ))
    .with_child((
        InventoryMenuEntity,
        InvDurabilityFill(kind),
        Node {
            width: percent(pct),
            height: percent(100.0),
            ..default()
        },
        BackgroundColor(col),
    ));
}
