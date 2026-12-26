use super::*;
use bevy::{picking::hover::Hovered, prelude::*, window::PrimaryWindow};

use crate::{
    gameplay::BlockIcons, player::hotbar::Hotbar, player::inventory::PlayerInventory, world::Voxel,
};

#[allow(clippy::type_complexity)]
pub(super) fn sync_inventory_hotbar_icons(
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    icons: Res<BlockIcons>,
    mut hotbar_icons: Query<(&InventoryHotbarSlotIcon, &mut ImageNode, &mut Visibility)>,
    mut hotbar_counts: Query<
        (&InventoryHotbarSlotCount, &mut Text),
        (
            Without<PlayerStorageSlotCount>,
            Without<InventoryOffhandCount>,
        ),
    >,
    mut storage_icons: Query<
        (&PlayerStorageSlotIcon, &mut ImageNode, &mut Visibility),
        Without<InventoryHotbarSlotIcon>,
    >,
    mut storage_counts: Query<
        (&PlayerStorageSlotCount, &mut Text),
        (
            Without<InventoryHotbarSlotCount>,
            Without<InventoryOffhandCount>,
        ),
    >,
    mut offhand_counts: Query<
        &mut Text,
        (
            With<InventoryOffhandCount>,
            Without<InventoryHotbarSlotCount>,
            Without<PlayerStorageSlotCount>,
        ),
    >,
    mut offhand_icons: Query<
        (&mut ImageNode, &mut Visibility),
        (
            With<InventoryOffhandIcon>,
            Without<InventoryHotbarSlotIcon>,
            Without<PlayerStorageSlotIcon>,
        ),
    >,
    mut utility_icons: Query<
        (&mut ImageNode, &mut Visibility),
        (
            With<InventoryUtilityIcon>,
            Without<InventoryHotbarSlotIcon>,
            Without<PlayerStorageSlotIcon>,
            Without<InventoryOffhandIcon>,
            Without<InventoryOffhandPlaceholder>,
            Without<InventoryUtilityPlaceholder>,
        ),
    >,
    (
        mut offhand_placeholders,
        mut utility_placeholders,
        mut accessory_icons,
        mut accessory_placeholders,
    ): (
        Query<
            &mut Visibility,
            (
                With<InventoryOffhandPlaceholder>,
                Without<InventoryHotbarSlotIcon>,
                Without<PlayerStorageSlotIcon>,
                Without<InventoryOffhandIcon>,
                Without<InventoryUtilityIcon>,
                Without<InventoryUtilityPlaceholder>,
                Without<InventoryAccessoryIcon>,
                Without<InventoryAccessoryPlaceholder>,
            ),
        >,
        Query<
            &mut Visibility,
            (
                With<InventoryUtilityPlaceholder>,
                Without<InventoryHotbarSlotIcon>,
                Without<PlayerStorageSlotIcon>,
                Without<InventoryOffhandIcon>,
                Without<InventoryUtilityIcon>,
                Without<InventoryOffhandPlaceholder>,
                Without<InventoryAccessoryIcon>,
                Without<InventoryAccessoryPlaceholder>,
            ),
        >,
        Query<
            (&InventoryAccessoryIcon, &mut ImageNode, &mut Visibility),
            (
                Without<InventoryHotbarSlotIcon>,
                Without<PlayerStorageSlotIcon>,
                Without<InventoryOffhandIcon>,
                Without<InventoryUtilityIcon>,
                Without<InventoryOffhandPlaceholder>,
                Without<InventoryUtilityPlaceholder>,
                Without<InventoryAccessoryPlaceholder>,
            ),
        >,
        Query<
            (&InventoryAccessoryPlaceholder, &mut Visibility),
            (
                Without<InventoryHotbarSlotIcon>,
                Without<PlayerStorageSlotIcon>,
                Without<InventoryOffhandIcon>,
                Without<InventoryUtilityIcon>,
                Without<InventoryOffhandPlaceholder>,
                Without<InventoryUtilityPlaceholder>,
                Without<InventoryAccessoryIcon>,
            ),
        >,
    ),
) {
    if hotbar.is_changed() {
        for (icon, mut img, mut vis) in &mut hotbar_icons {
            if let Some(voxel) = hotbar.slots[icon.index] {
                img.image = icons.get(voxel);
                *vis = Visibility::Visible;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for (cnt_ui, mut txt) in &mut hotbar_counts {
            let count = if hotbar.slots[cnt_ui.index].is_some() {
                hotbar.counts[cnt_ui.index]
            } else {
                0
            };
            let next = if count > 1 {
                format!("{}", count)
            } else {
                String::new()
            };
            if txt.0 != next {
                txt.0 = next;
            }
        }
    }

    if player_inv.is_changed() {
        for (icon, mut img, mut vis) in &mut storage_icons {
            if let Some(voxel) = player_inv.slots.get(icon.slot_index).copied().flatten() {
                img.image = icons.get(voxel);
                *vis = Visibility::Visible;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for (cnt_ui, mut txt) in &mut storage_counts {
            let count = if player_inv
                .slots
                .get(cnt_ui.slot_index)
                .copied()
                .flatten()
                .is_some()
            {
                player_inv.counts[cnt_ui.slot_index]
            } else {
                0
            };
            let next = if count > 1 {
                format!("{}", count)
            } else {
                String::new()
            };
            if txt.0 != next {
                txt.0 = next;
            }
        }

        for (mut img, mut vis) in &mut offhand_icons {
            if let Some(voxel) = player_inv.offhand_slot {
                img.image = icons.get(voxel);
                *vis = Visibility::Visible;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for mut ph_vis in &mut offhand_placeholders {
            *ph_vis = if player_inv.offhand_slot.is_some() {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        }
        for mut txt in &mut offhand_counts {
            let cnt = if player_inv.offhand_slot.is_some() {
                player_inv.offhand_count
            } else {
                0
            };
            let next = if cnt > 1 {
                format!("{}", cnt)
            } else {
                String::new()
            };
            if txt.0 != next {
                txt.0 = next;
            }
        }

        for (mut img, mut vis) in &mut utility_icons {
            if let Some(voxel) = player_inv.utility_slot {
                img.image = icons.get(voxel);
                *vis = Visibility::Visible;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for mut ph_vis in &mut utility_placeholders {
            *ph_vis = if player_inv.utility_slot.is_some() {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        }
        for (acc_icon, mut img, mut vis) in &mut accessory_icons {
            let slot_voxel = match acc_icon.0 {
                AccessorySlotKind::Cloak => player_inv.cloak_slot,
                AccessorySlotKind::Necklace => player_inv.necklace_slot,
                AccessorySlotKind::Ring => player_inv.ring_slot,
                AccessorySlotKind::Gloves => player_inv.gloves_slot,
            };
            if let Some(voxel) = slot_voxel {
                img.image = icons.get(voxel);
                *vis = Visibility::Visible;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for (acc_ph, mut vis) in &mut accessory_placeholders {
            let occupied = match acc_ph.0 {
                AccessorySlotKind::Cloak => player_inv.cloak_slot.is_some(),
                AccessorySlotKind::Necklace => player_inv.necklace_slot.is_some(),
                AccessorySlotKind::Ring => player_inv.ring_slot.is_some(),
                AccessorySlotKind::Gloves => player_inv.gloves_slot.is_some(),
            };
            *vis = if occupied {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        }
    }
}

pub(super) fn sync_armor_slot_icons(
    player_inv: Res<PlayerInventory>,
    icons: Res<BlockIcons>,
    mut armor_icons: Query<
        (&InventoryArmorIcon, &mut ImageNode, &mut Visibility),
        Without<InventoryArmorPlaceholder>,
    >,
    mut armor_placeholders: Query<
        (&InventoryArmorPlaceholder, &mut Visibility),
        Without<InventoryArmorIcon>,
    >,
) {
    if !player_inv.is_changed() {
        return;
    }
    for (armor_icon, mut img, mut vis) in &mut armor_icons {
        if let Some(voxel) = player_inv.armor_slot_ref(armor_icon.0) {
            img.image = icons.get(voxel);
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (armor_ph, mut vis) in &mut armor_placeholders {
        *vis = if player_inv.armor_slot_ref(armor_ph.0).is_some() {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
}

pub(super) fn sync_inventory_durability_bars(
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    mut track_q: Query<(&InvDurabilityTrack, &mut Visibility)>,
    mut fill_q: Query<(&InvDurabilityFill, &mut Node, &mut BackgroundColor)>,
) {
    if !hotbar.is_changed() && !player_inv.is_changed() {
        return;
    }
    let lookup = |kind: InvDurabilityKind| -> Option<(u16, u16)> {
        let (v, d) = match kind {
            InvDurabilityKind::Storage(i) => (
                player_inv.slots.get(i).copied().flatten(),
                player_inv.durabilities.get(i).copied().flatten(),
            ),
            InvDurabilityKind::Hotbar(i) => (
                hotbar.slots.get(i).copied().flatten(),
                hotbar.durabilities.get(i).copied().flatten(),
            ),
            InvDurabilityKind::Offhand => (player_inv.offhand_slot, player_inv.offhand_durability),
            InvDurabilityKind::Accessory(AccessorySlotKind::Cloak) => {
                (player_inv.cloak_slot, player_inv.cloak_durability)
            }
            InvDurabilityKind::Accessory(AccessorySlotKind::Necklace) => {
                (player_inv.necklace_slot, player_inv.necklace_durability)
            }
            InvDurabilityKind::Accessory(AccessorySlotKind::Ring) => {
                (player_inv.ring_slot, player_inv.ring_durability)
            }
            InvDurabilityKind::Accessory(AccessorySlotKind::Gloves) => {
                (player_inv.gloves_slot, player_inv.gloves_durability)
            }
            InvDurabilityKind::Armor(ak) => (
                player_inv.armor_slot_ref(ak),
                player_inv.armor_durability_ref(ak),
            ),
        };
        v.and_then(|vox| vox.effective_durability(d))
    };

    for (trk, mut vis) in &mut track_q {
        let show = lookup(trk.0).is_some_and(|(cur, max)| cur < max);
        *vis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (fill, mut node, mut bg) in &mut fill_q {
        if let Some((cur, max)) = lookup(fill.0)
            && cur < max
        {
            let ratio = (cur as f32 / max.max(1) as f32).clamp(0.0, 1.0);
            node.width = percent(ratio * 100.0);
            bg.0 = crate::player::inventory::durability_bar_color(ratio);
        }
    }
}

pub(super) fn update_inventory_tooltip(
    window_query: Query<&Window, With<PrimaryWindow>>,
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    storage_query: Query<(&Hovered, &PlayerStorageSlot)>,
    hotbar_query: Query<(&Hovered, &InventoryHotbarSlot)>,
    catalog_query: Query<(&Hovered, &InventoryCatalogSlot)>,
    (offhand_query, utility_query, equip_slot_query): (
        Query<&Hovered, With<InventoryOffhandSlot>>,
        Query<&Hovered, With<InventoryUtilitySlot>>,
        Query<(&Hovered, &InventoryEquipSlotTooltip)>,
    ),
    action_btn_query: Query<(&Hovered, &InventoryAction)>,
    cat_tab_query: Query<(&Hovered, &CategoryTabButton)>,
    toggle_tab_query: Query<&Hovered, With<InventoryToggleTabButton>>,
    tab_state: Res<InventoryTab>,
    ui_scale: Option<Res<bevy::ui::UiScale>>,
    loc: Option<Res<crate::core::Localization>>,
    mut tooltip_box: Query<(&mut Node, &mut Visibility), With<InventoryTooltipBox>>,
    mut tooltip_text: Query<&mut Text, With<InventoryTooltipText>>,
) {
    let Ok((mut box_node, mut box_vis)) = tooltip_box.single_mut() else {
        return;
    };
    let Ok(mut text) = tooltip_text.single_mut() else {
        return;
    };
    let Ok(window) = window_query.single() else {
        return;
    };

    let mut hovered_text: Option<String> = None;

    let get_label =
        |v: Voxel, dur: Option<u16>| -> String { format_item_tooltip(v, dur, loc.as_deref()) };

    for (hovered, slot) in &storage_query {
        if hovered.get() {
            if let Some(voxel) = player_inv.slots.get(slot.slot_index).copied().flatten() {
                let dur = player_inv
                    .durabilities
                    .get(slot.slot_index)
                    .copied()
                    .flatten();
                hovered_text = Some(get_label(voxel, dur));
            }
            break;
        }
    }

    if hovered_text.is_none() {
        for (hovered, slot) in &hotbar_query {
            if hovered.get() {
                if let Some(voxel) = hotbar.slots.get(slot.index).copied().flatten() {
                    let dur = hotbar.durabilities.get(slot.index).copied().flatten();
                    hovered_text = Some(get_label(voxel, dur));
                }
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for (hovered, slot) in &catalog_query {
            if hovered.get() {
                if let Some(voxel) = slot.voxel {
                    hovered_text = Some(get_label(voxel, None));
                }
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for hovered in &offhand_query {
            if hovered.get() {
                hovered_text = Some(if let Some(voxel) = player_inv.offhand_slot {
                    get_label(voxel, player_inv.offhand_durability)
                } else {
                    loc.as_ref()
                        .map_or("Off-Hand", |l| l.t("inventory.slot.offhand"))
                        .to_string()
                });
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for hovered in &utility_query {
            if hovered.get() {
                hovered_text = Some(if let Some(voxel) = player_inv.utility_slot {
                    get_label(voxel, player_inv.utility_durability)
                } else {
                    loc.as_ref()
                        .map_or("Utility", |l| l.t("inventory.slot.utility"))
                        .to_string()
                });
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for (hovered, slot_tip) in &equip_slot_query {
            if hovered.get() {
                let (equipped, dur) = match slot_tip.loc_key {
                    "inventory.slot.cloak" => (player_inv.cloak_slot, player_inv.cloak_durability),
                    "inventory.slot.necklace" => {
                        (player_inv.necklace_slot, player_inv.necklace_durability)
                    }
                    "inventory.slot.ring" => (player_inv.ring_slot, player_inv.ring_durability),
                    "inventory.slot.gloves" => {
                        (player_inv.gloves_slot, player_inv.gloves_durability)
                    }
                    "inventory.slot.helmet" => {
                        (player_inv.helmet_slot, player_inv.helmet_durability)
                    }
                    "inventory.slot.chestplate" => {
                        (player_inv.chestplate_slot, player_inv.chestplate_durability)
                    }
                    "inventory.slot.leggings" => {
                        (player_inv.leggings_slot, player_inv.leggings_durability)
                    }
                    "inventory.slot.boots" => (player_inv.boots_slot, player_inv.boots_durability),
                    _ => (None, None),
                };
                hovered_text = Some(if let Some(voxel) = equipped {
                    get_label(voxel, dur)
                } else {
                    loc.as_ref()
                        .map_or(slot_tip.fallback, |l| l.t(slot_tip.loc_key))
                        .to_string()
                });
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for (hovered, cat_btn) in &cat_tab_query {
            if hovered.get() {
                hovered_text = Some(if let Some(ref l) = loc {
                    l.t(cat_btn.category.translation_key()).to_string()
                } else {
                    cat_btn.category.title().to_string()
                });
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for hovered in &toggle_tab_query {
            if hovered.get() {
                let key = if *tab_state == InventoryTab::Player {
                    "inventory.tab.creative"
                } else {
                    "inventory.tab.player"
                };
                let fallback = if *tab_state == InventoryTab::Player {
                    "Creative Inventory"
                } else {
                    "Survival Inventory"
                };
                hovered_text = Some(loc.as_ref().map_or(fallback, |l| l.t(key)).to_string());
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for (hovered, action) in &action_btn_query {
            if hovered.get() {
                hovered_text = Some(match action {
                    InventoryAction::Sort => loc
                        .as_ref()
                        .map_or("Sort Alphabetically (A-Z)", |l| {
                            l.t("inventory.action.sort")
                        })
                        .to_string(),
                    InventoryAction::Lock => loc
                        .as_ref()
                        .map_or("Lock Slots", |l| l.t("inventory.action.lock"))
                        .to_string(),
                    InventoryAction::TransferUp => loc
                        .as_ref()
                        .map_or("Deposit All to Container (Unavailable)", |l| {
                            l.t("inventory.action.transfer_up")
                        })
                        .to_string(),
                    InventoryAction::TransferDown => loc
                        .as_ref()
                        .map_or("Take All from Container (Unavailable)", |l| {
                            l.t("inventory.action.transfer_down")
                        })
                        .to_string(),
                });
                break;
            }
        }
    }

    if let (Some(label), Some(cursor_pos)) = (hovered_text, window.cursor_position()) {
        let scale = ui_scale.map_or(1.0, |s| s.0);
        if text.0 != label {
            text.0 = label;
        }
        let next_left = px((cursor_pos.x / scale) + 16.0);
        let next_top = px((cursor_pos.y / scale) - 12.0);
        if box_node.left != next_left {
            box_node.left = next_left;
        }
        if box_node.top != next_top {
            box_node.top = next_top;
        }
        if *box_vis != Visibility::Visible {
            *box_vis = Visibility::Visible;
        }
    } else if *box_vis != Visibility::Hidden {
        *box_vis = Visibility::Hidden;
    }
}

pub(crate) fn format_item_tooltip(
    voxel: Voxel,
    durability: Option<u16>,
    loc: Option<&crate::core::Localization>,
) -> String {
    let name = loc.map_or_else(
        || voxel.label().to_string(),
        |l| l.t_block(voxel).to_string(),
    );
    let mut lines = vec![name];

    let t = |key: &str, fallback: &str| -> String {
        loc.map_or_else(|| fallback.to_string(), |l| l.t(key).to_string())
    };

    if let Some((dmg, reach)) = voxel.melee_stats() {
        if (dmg - dmg.round()).abs() < 0.05 {
            lines.push(format!(
                "{}: +{}",
                t("tooltip.stat.damage", "Damage"),
                dmg.round() as i32
            ));
        } else {
            lines.push(format!("{}: +{dmg:.1}", t("tooltip.stat.damage", "Damage")));
        }
        if reach > 3.55 {
            lines.push(format!("{}: {reach:.1}m", t("tooltip.stat.reach", "Reach")));
        }
    }

    if let Some(speed) = voxel.tool_mining_speed_display() {
        lines.push(format!(
            "{}: {speed:.1}x",
            t("tooltip.stat.mining_speed", "Mining Speed")
        ));
    }

    let stats = voxel.equipment_stats();
    if !stats.is_empty() {
        if stats.defense > 0 {
            lines.push(format!(
                "{}: +{}",
                t("tooltip.stat.defense", "Defense"),
                stats.defense
            ));
        }
        if stats.cold_resist > 0.001 {
            lines.push(format!(
                "{}: +{}%",
                t("tooltip.stat.cold_resist", "Cold Resist"),
                (stats.cold_resist * 100.0).round() as i32
            ));
        }
        if stats.heat_resist > 0.001 {
            lines.push(format!(
                "{}: +{}%",
                t("tooltip.stat.heat_resist", "Heat Resist"),
                (stats.heat_resist * 100.0).round() as i32
            ));
        }
        if stats.max_health > 0.05 {
            lines.push(format!(
                "{}: +{}",
                t("tooltip.stat.max_health", "Max Health"),
                stats.max_health.round() as i32
            ));
        }
        if stats.max_stamina > 0.05 {
            lines.push(format!(
                "{}: +{}",
                t("tooltip.stat.max_stamina", "Max Stamina"),
                stats.max_stamina.round() as i32
            ));
        }
        if stats.max_mana > 0.05 {
            lines.push(format!(
                "{}: +{}",
                t("tooltip.stat.max_mana", "Max Mana"),
                stats.max_mana.round() as i32
            ));
        }
        if stats.mana_regen > 0.01 {
            lines.push(format!(
                "{}: +{:.1}/s",
                t("tooltip.stat.mana_regen", "Mana Regen"),
                stats.mana_regen
            ));
        }
        if stats.melee_damage > 0.05 {
            if (stats.melee_damage - stats.melee_damage.round()).abs() < 0.05 {
                lines.push(format!(
                    "{}: +{}",
                    t("tooltip.stat.melee_bonus", "Melee Bonus"),
                    stats.melee_damage.round() as i32
                ));
            } else {
                lines.push(format!(
                    "{}: +{:.1}",
                    t("tooltip.stat.melee_bonus", "Melee Bonus"),
                    stats.melee_damage
                ));
            }
        }
    }

    if let Some(food_info) =
        crate::gameplay::consumables::format_consumable_journal_details(voxel, loc)
    {
        lines.push(food_info);
    }

    if let Some((cur, max)) = voxel.effective_durability(durability) {
        lines.push(format!(
            "{}: {cur} / {max}",
            t("tooltip.stat.durability", "Durability")
        ));
    }

    lines.join("\n")
}
