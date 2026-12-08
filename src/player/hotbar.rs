use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*, ui::widget::TextShadow};

use crate::core::{AppFont, text_shadow_default};
use crate::gameplay::{BlockIcons, SelectedVoxel};
use crate::player::InspectorInteraction;
use crate::player::inventory::PlayerInventory;
use crate::world::Voxel;

pub const HOTBAR_SLOT_COUNT: usize = 9;

pub const HOTBAR_SLOT_SIZE: f32 = 60.0;
pub const HOTBAR_ICON_SIZE: f32 = 52.0;
pub const HOTBAR_SLOT_GAP: f32 = 8.0;
pub const HOTBAR_OFFHAND_GAP: f32 = 26.0;
pub const HOTBAR_BOTTOM_MARGIN: f32 = 24.0;
pub const KEY_BADGE_HEIGHT: f32 = 20.0;
pub const KEY_BADGE_MIN_WIDTH: f32 = 20.0;

const SLOT_BG_NORMAL: Color = Color::srgba(0.08, 0.09, 0.11, 0.56);
const SLOT_BG_SELECTED: Color = Color::srgba(0.16, 0.22, 0.28, 0.68);
const SLOT_BORDER_NORMAL: Color = Color::srgba(0.72, 0.74, 0.76, 0.38);
const SLOT_BORDER_SELECTED: Color = Color::srgba(0.96, 0.95, 0.90, 0.96);
const KEY_BADGE_BG_NORMAL: Color = Color::srgba(0.88, 0.88, 0.86, 0.95);
const KEY_BADGE_BG_SELECTED: Color = Color::srgba(0.98, 0.97, 0.94, 1.0);
const KEY_BADGE_BORDER: Color = Color::srgba(0.10, 0.11, 0.13, 0.85);
const KEY_BADGE_TEXT: Color = Color::srgb(0.10, 0.11, 0.13);

const HOTBAR_INPUT_ACTIONS: [crate::core::InputAction; HOTBAR_SLOT_COUNT] = [
    crate::core::InputAction::Hotbar1,
    crate::core::InputAction::Hotbar2,
    crate::core::InputAction::Hotbar3,
    crate::core::InputAction::Hotbar4,
    crate::core::InputAction::Hotbar5,
    crate::core::InputAction::Hotbar6,
    crate::core::InputAction::Hotbar7,
    crate::core::InputAction::Hotbar8,
    crate::core::InputAction::Hotbar9,
];

#[derive(Resource, Debug, Clone)]
pub struct Hotbar {
    pub slots: [Option<Voxel>; HOTBAR_SLOT_COUNT],
    pub counts: [u16; HOTBAR_SLOT_COUNT],
    pub active_slot: usize,
}

impl Default for Hotbar {
    fn default() -> Self {
        let mut slots = [None; HOTBAR_SLOT_COUNT];
        let mut counts = [0u16; HOTBAR_SLOT_COUNT];
        slots[0] = Some(Voxel::ToolFlintPickaxe);
        counts[0] = 1;
        slots[1] = Some(Voxel::ToolFlintAxe);
        counts[1] = 1;
        slots[2] = Some(Voxel::ToolFlintShovel);
        counts[2] = 1;
        slots[HOTBAR_SLOT_COUNT - 1] = Some(Voxel::EmitTorchFire);
        counts[HOTBAR_SLOT_COUNT - 1] = 8;
        Self {
            slots,
            counts,
            active_slot: 0,
        }
    }
}

impl Hotbar {
    pub fn try_stack_existing(&mut self, voxel: Voxel, mut amount: u16) -> u16 {
        let max_stack = voxel.max_stack_size();
        for i in 0..HOTBAR_SLOT_COUNT {
            if amount == 0 {
                break;
            }
            if self.slots[i] == Some(voxel) && self.counts[i] < max_stack {
                let space = max_stack - self.counts[i];
                let add = amount.min(space);
                self.counts[i] += add;
                amount -= add;
            }
        }
        amount
    }

    pub fn add_to_empty(&mut self, voxel: Voxel, mut amount: u16) -> u16 {
        let max_stack = voxel.max_stack_size();
        for i in 0..HOTBAR_SLOT_COUNT {
            if amount == 0 {
                break;
            }
            if self.slots[i].is_none() {
                let add = amount.min(max_stack);
                self.slots[i] = Some(voxel);
                self.counts[i] = add;
                amount -= add;
            }
        }
        amount
    }

    pub fn consume_active(&mut self, amount: u16) {
        let active = self.active_slot % HOTBAR_SLOT_COUNT;
        if self.slots[active].is_some() {
            if self.counts[active] <= amount {
                self.slots[active] = None;
                self.counts[active] = 0;
            } else {
                self.counts[active] -= amount;
            }
        }
    }
}

pub const TOOLTIP_HOLD_SECS: f32 = 1.4;
pub const TOOLTIP_FADE_SECS: f32 = 0.8;
pub const TOOLTIP_TOTAL_SECS: f32 = TOOLTIP_HOLD_SECS + TOOLTIP_FADE_SECS;

#[derive(Component)]
pub struct HotbarSlotUi {
    #[allow(dead_code)]
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarSlotIcon {
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarSlotCount {
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarSlotKeyBadge {
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarSlotKeyLabel {
    pub index: usize,
}

#[derive(Component)]
pub struct HotbarOffhandIcon;

#[derive(Component)]
pub struct HotbarOffhandCount;

#[derive(Component)]
pub struct HotbarOffhandKeyLabel;

#[derive(Resource, Debug, Clone)]
pub struct HotbarTooltipState {
    pub text: String,
    pub timer: f32,
    pub last_slot: usize,
    pub last_voxel: Option<Voxel>,
    pub initialized: bool,
}

impl Default for HotbarTooltipState {
    fn default() -> Self {
        Self {
            text: String::new(),
            timer: 0.0,
            last_slot: 0,
            last_voxel: None,
            initialized: false,
        }
    }
}

#[derive(Component)]
pub struct HotbarTooltipText;

#[derive(Component)]
pub struct HotbarRoot;

pub struct HotbarPlugin;

impl Plugin for HotbarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hotbar>()
            .init_resource::<HotbarTooltipState>()
            .add_systems(
                Startup,
                setup_hotbar_ui.after(crate::gameplay::setup_block_icons),
            )
            .add_systems(
                Update,
                (
                    handle_hotbar_input,
                    sync_hotbar_ui,
                    update_hotbar_tooltip,
                    manage_hotbar_visibility,
                )
                    .chain(),
            );
    }
}

fn short_binding_label(binding: crate::core::InputBinding) -> String {
    match binding {
        crate::core::InputBinding::Mouse(MouseButton::Left) => "LMB".to_string(),
        crate::core::InputBinding::Mouse(MouseButton::Right) => "RMB".to_string(),
        crate::core::InputBinding::Mouse(MouseButton::Middle) => "MMB".to_string(),
        crate::core::InputBinding::Mouse(MouseButton::Back) => "MB4".to_string(),
        crate::core::InputBinding::Mouse(MouseButton::Forward) => "MB5".to_string(),
        crate::core::InputBinding::Mouse(_) => "M".to_string(),
        crate::core::InputBinding::Key(KeyCode::Space) => "SPC".to_string(),
        crate::core::InputBinding::Key(KeyCode::ShiftLeft | KeyCode::ShiftRight) => {
            "SHF".to_string()
        }
        crate::core::InputBinding::Key(KeyCode::ControlLeft | KeyCode::ControlRight) => {
            "CTL".to_string()
        }
        crate::core::InputBinding::Key(KeyCode::AltLeft | KeyCode::AltRight) => "ALT".to_string(),
        crate::core::InputBinding::Key(KeyCode::Tab) => "TAB".to_string(),
        crate::core::InputBinding::Key(KeyCode::Enter) => "ENT".to_string(),
        crate::core::InputBinding::Key(KeyCode::Backspace) => "BSP".to_string(),
        other => other.display_name(None),
    }
}

fn hotbar_slot_visuals(selected: bool) -> (f32, Color, Color, Color) {
    if selected {
        (
            2.5,
            SLOT_BG_SELECTED,
            SLOT_BORDER_SELECTED,
            KEY_BADGE_BG_SELECTED,
        )
    } else {
        (1.5, SLOT_BG_NORMAL, SLOT_BORDER_NORMAL, KEY_BADGE_BG_NORMAL)
    }
}

fn setup_hotbar_ui(
    mut commands: Commands,
    icons: Res<BlockIcons>,
    app_font: Option<Res<AppFont>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
) {
    let initial_hotbar = Hotbar::default();
    let font_handle = app_font.as_ref().map(|f| f.source());

    let mut tooltip_font = TextFont {
        font_size: FontSize::Px(18.0),
        ..default()
    };
    let mut count_font = TextFont {
        font_size: FontSize::Px(14.0),
        ..default()
    };
    let mut badge_font = TextFont {
        font_size: FontSize::Px(12.0),
        ..default()
    };
    if let Some(ref font) = font_handle {
        tooltip_font.font = font.clone();
        count_font.font = font.clone();
        badge_font.font = font.clone();
    }

    commands
        .spawn((
            HotbarRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                right: px(0.0),
                bottom: px(HOTBAR_BOTTOM_MARGIN),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(10.0),
                ..default()
            },
            ZIndex(150),
        ))
        .with_children(|root| {
            // Held item name tooltip centered above the hotbar
            root.spawn(Node {
                height: px(24.0),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|wrapper| {
                wrapper.spawn((
                    HotbarTooltipText,
                    Text::new(""),
                    TextLayout::justify(Justify::Center),
                    tooltip_font,
                    TextColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                    text_shadow_default(),
                    Visibility::Hidden,
                ));
            });

            // Transparent slots row (detached slots, no bar background)
            root.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                // Invisible left spacer matching the separated Off-Hand slot so slots 1-9 stay dead-center
                row.spawn(Node {
                    width: px(HOTBAR_SLOT_SIZE + HOTBAR_OFFHAND_GAP),
                    height: px(1.0),
                    ..default()
                });

                // 9 Primary Hotbar Slots
                row.spawn(Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    column_gap: px(HOTBAR_SLOT_GAP),
                    ..default()
                })
                .with_children(|primary| {
                    for index in 0..HOTBAR_SLOT_COUNT {
                        let initial_voxel = initial_hotbar.slots[index];
                        let icon_handle = initial_voxel
                            .map(|v| icons.get(v))
                            .unwrap_or_else(|| icons.get(Voxel::Limestone));
                        let icon_visibility = if initial_voxel.is_some() {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        };
                        let init_count = initial_hotbar.counts[index];
                        let count_str = if init_count > 1 {
                            format!("{}", init_count)
                        } else {
                            String::new()
                        };
                        let key_str = control_settings.as_ref().map_or_else(
                            || format!("{}", index + 1),
                            |c| short_binding_label(c.get_binding(HOTBAR_INPUT_ACTIONS[index])),
                        );
                        let (border_w, bg_color, border_color, badge_bg) =
                            hotbar_slot_visuals(index == initial_hotbar.active_slot);

                        primary
                            .spawn((
                                HotbarSlotUi { index },
                                Node {
                                    position_type: PositionType::Relative,
                                    width: px(HOTBAR_SLOT_SIZE),
                                    height: px(HOTBAR_SLOT_SIZE),
                                    display: Display::Flex,
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(px(border_w)),
                                    border_radius: BorderRadius::all(px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(bg_color),
                                BorderColor::all(border_color),
                            ))
                            .with_children(|slot| {
                                slot.spawn((
                                    HotbarSlotIcon { index },
                                    ImageNode {
                                        image: icon_handle,
                                        ..default()
                                    },
                                    Node {
                                        width: px(HOTBAR_ICON_SIZE),
                                        height: px(HOTBAR_ICON_SIZE),
                                        ..default()
                                    },
                                    icon_visibility,
                                ));

                                slot.spawn((
                                    HotbarSlotCount { index },
                                    Text::new(count_str),
                                    count_font.clone(),
                                    TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                    text_shadow_default(),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        bottom: px(5.0),
                                        right: px(5.0),
                                        ..default()
                                    },
                                    ZIndex(11),
                                ));

                                slot.spawn((
                                    HotbarSlotKeyBadge { index },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        bottom: px(-10.0),
                                        min_width: px(KEY_BADGE_MIN_WIDTH),
                                        height: px(KEY_BADGE_HEIGHT),
                                        padding: UiRect::axes(px(4.0), px(0.0)),
                                        border: UiRect::all(px(1.0)),
                                        border_radius: BorderRadius::all(px(2.0)),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(badge_bg),
                                    BorderColor::all(KEY_BADGE_BORDER),
                                    ZIndex(15),
                                ))
                                .with_child((
                                    HotbarSlotKeyLabel { index },
                                    Text::new(key_str),
                                    badge_font.clone(),
                                    TextColor(KEY_BADGE_TEXT),
                                ));
                            });
                    }
                });

                // Separated Off-Hand Slot with dynamic SwapHands keybind badge
                let offhand_key_str = control_settings.as_ref().map_or_else(
                    || "E".to_string(),
                    |c| short_binding_label(c.get_binding(crate::core::InputAction::SwapHands)),
                );
                row.spawn((
                    Node {
                        position_type: PositionType::Relative,
                        margin: UiRect::left(px(HOTBAR_OFFHAND_GAP)),
                        width: px(HOTBAR_SLOT_SIZE),
                        height: px(HOTBAR_SLOT_SIZE),
                        display: Display::Flex,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1.5)),
                        border_radius: BorderRadius::all(px(2.0)),
                        ..default()
                    },
                    BackgroundColor(SLOT_BG_NORMAL),
                    BorderColor::all(SLOT_BORDER_NORMAL),
                ))
                .with_children(|slot| {
                    slot.spawn((
                        HotbarOffhandIcon,
                        ImageNode::default(),
                        Node {
                            width: px(HOTBAR_ICON_SIZE),
                            height: px(HOTBAR_ICON_SIZE),
                            ..default()
                        },
                        Visibility::Hidden,
                    ));
                    slot.spawn((
                        HotbarOffhandCount,
                        Text::new(""),
                        count_font.clone(),
                        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                        text_shadow_default(),
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(5.0),
                            right: px(5.0),
                            ..default()
                        },
                        ZIndex(11),
                    ));
                    slot.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(-10.0),
                            min_width: px(KEY_BADGE_MIN_WIDTH),
                            height: px(KEY_BADGE_HEIGHT),
                            padding: UiRect::axes(px(4.0), px(0.0)),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(2.0)),
                            display: Display::Flex,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(KEY_BADGE_BG_NORMAL),
                        BorderColor::all(KEY_BADGE_BORDER),
                        ZIndex(15),
                    ))
                    .with_child((
                        HotbarOffhandKeyLabel,
                        Text::new(offhand_key_str),
                        badge_font,
                        TextColor(KEY_BADGE_TEXT),
                    ));
                });
            });
        });
}

fn handle_hotbar_input(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    inspector: Option<Res<InspectorInteraction>>,
    player_query: Query<&Transform, With<crate::player::Player>>,
    camera_query: Query<&Transform, With<crate::player::PlayerCamera>>,
    mut hotbar: ResMut<Hotbar>,
    mut player_inv: Option<ResMut<PlayerInventory>>,
    mut selected: ResMut<SelectedVoxel>,
) {
    if menu_state.is_some_and(|s| *s.get() != crate::menu::MenuState::None)
        || inspector.is_some_and(|i| i.active)
    {
        return;
    }

    if let Some(ref c) = control_settings {
        for (idx, action) in HOTBAR_INPUT_ACTIONS.iter().enumerate() {
            if c.is_action_just_pressed(*action, &keyboard, &mouse) {
                hotbar.active_slot = idx;
            }
        }
    } else {
        let digit_keys = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
            KeyCode::Digit8,
            KeyCode::Digit9,
        ];
        for (idx, key) in digit_keys.iter().enumerate() {
            if keyboard.just_pressed(*key) {
                hotbar.active_slot = idx;
            }
        }
    }

    // When holding Zoom, mouse wheel scroll adjusts zoom level instead of cycling hotbar
    let is_zooming = control_settings
        .as_ref()
        .map_or(keyboard.pressed(KeyCode::KeyZ), |c| {
            c.is_action_pressed(crate::core::InputAction::Zoom, &keyboard, &mouse)
        });

    if !is_zooming {
        let scroll = mouse_scroll.delta.y;
        if scroll > 0.05 {
            // Scroll up = previous slot
            hotbar.active_slot = (hotbar.active_slot + HOTBAR_SLOT_COUNT - 1) % HOTBAR_SLOT_COUNT;
        } else if scroll < -0.05 {
            // Scroll down = next slot
            hotbar.active_slot = (hotbar.active_slot + 1) % HOTBAR_SLOT_COUNT;
        }
    }

    // Drop item key clears the active hotbar slot and tosses a 3D item drop into the world
    let is_drop = control_settings
        .as_ref()
        .map_or(keyboard.just_pressed(KeyCode::KeyQ), |c| {
            c.is_action_just_pressed(crate::core::InputAction::DropItem, &keyboard, &mouse)
        });
    if is_drop {
        let active = hotbar.active_slot;
        if let Some(dropped_voxel) = hotbar.slots[active] {
            hotbar.consume_active(1);
            let spawn_pos = player_query
                .iter()
                .next()
                .map_or(Vec3::new(0.0, 20.0, 0.0), |t| {
                    t.translation + Vec3::Y * 1.38
                });
            let forward = camera_query
                .iter()
                .next()
                .map_or(Vec3::NEG_Z, |c| *c.forward());
            let throw_dir =
                Vec3::new(forward.x, forward.y.max(-0.15) + 0.22, forward.z).normalize_or_zero();
            commands.trigger(crate::gameplay::SpawnItemDropEvent {
                position: spawn_pos + throw_dir * 0.45,
                velocity: throw_dir * 5.8 + Vec3::Y * 1.4,
                voxel: dropped_voxel,
                pickup_delay: 1.35,
            });
        }
    }

    // Quick-swap active main-hand slot with off-hand slot (default E in gameplay, disabled in menus)
    let is_swap_hands = control_settings
        .as_ref()
        .map_or(keyboard.just_pressed(KeyCode::KeyE), |c| {
            c.is_action_just_pressed(crate::core::InputAction::SwapHands, &keyboard, &mouse)
        });
    if is_swap_hands && let Some(ref mut inv) = player_inv {
        let active = hotbar.active_slot;
        let hb = &mut *hotbar;
        let inv_ref = &mut **inv;
        std::mem::swap(&mut hb.slots[active], &mut inv_ref.offhand_slot);
        std::mem::swap(&mut hb.counts[active], &mut inv_ref.offhand_count);
    }

    let active = hotbar.active_slot;
    selected.0 = hotbar.slots[active];
}

fn sync_hotbar_ui(
    hotbar: Res<Hotbar>,
    player_inventory: Option<Res<PlayerInventory>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    icons: Res<BlockIcons>,
    mut keybinds_synced: Local<bool>,
    mut slot_style_query: Query<
        (
            &HotbarSlotUi,
            &mut Node,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        Without<HotbarSlotKeyBadge>,
    >,
    mut badge_bg_query: Query<
        (&HotbarSlotKeyBadge, &mut BackgroundColor),
        Without<HotbarSlotUi>,
    >,
    mut icon_query: Query<
        (&HotbarSlotIcon, &mut ImageNode, &mut Visibility),
        Without<HotbarOffhandIcon>,
    >,
    mut count_query: Query<
        (&HotbarSlotCount, &mut Text),
        (
            Without<HotbarOffhandCount>,
            Without<HotbarSlotKeyLabel>,
            Without<HotbarOffhandKeyLabel>,
        ),
    >,
    mut offhand_count_query: Query<
        &mut Text,
        (
            With<HotbarOffhandCount>,
            Without<HotbarSlotCount>,
            Without<HotbarSlotKeyLabel>,
            Without<HotbarOffhandKeyLabel>,
        ),
    >,
    mut slot_key_query: Query<
        (&HotbarSlotKeyLabel, &mut Text),
        (
            Without<HotbarSlotCount>,
            Without<HotbarOffhandCount>,
            Without<HotbarOffhandKeyLabel>,
        ),
    >,
    mut offhand_key_query: Query<
        &mut Text,
        (
            With<HotbarOffhandKeyLabel>,
            Without<HotbarSlotCount>,
            Without<HotbarOffhandCount>,
            Without<HotbarSlotKeyLabel>,
        ),
    >,
    mut offhand_query: Query<
        (&mut ImageNode, &mut Visibility),
        (With<HotbarOffhandIcon>, Without<HotbarSlotIcon>),
    >,
) {
    let active_idx = hotbar.active_slot % HOTBAR_SLOT_COUNT;

    for (slot_ui, mut node, mut bg, mut border_color) in &mut slot_style_query {
        let (border_w, target_bg, target_border, _) =
            hotbar_slot_visuals(slot_ui.index == active_idx);
        let expected_border = UiRect::all(px(border_w));
        if node.border != expected_border {
            node.border = expected_border;
        }
        if bg.0 != target_bg {
            bg.0 = target_bg;
        }
        let target_bc = BorderColor::all(target_border);
        if *border_color != target_bc {
            *border_color = target_bc;
        }
    }

    for (badge, mut bg) in &mut badge_bg_query {
        let (_, _, _, target_bg) = hotbar_slot_visuals(badge.index == active_idx);
        if bg.0 != target_bg {
            bg.0 = target_bg;
        }
    }

    if hotbar.is_changed() {
        for (icon, mut img_node, mut visibility) in &mut icon_query {
            match hotbar.slots[icon.index] {
                Some(voxel) => {
                    img_node.image = icons.get(voxel);
                    *visibility = Visibility::Inherited;
                }
                None => {
                    *visibility = Visibility::Hidden;
                }
            }
        }
        for (cnt_ui, mut txt) in &mut count_query {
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

    // Sync offhand slot from player inventory if changed
    if let Some(ref inv) = player_inventory
        && inv.is_changed()
    {
        if let Ok((mut offhand_img, mut offhand_vis)) = offhand_query.single_mut() {
            if let Some(voxel) = inv.offhand_slot {
                offhand_img.image = icons.get(voxel);
                *offhand_vis = Visibility::Inherited;
            } else {
                *offhand_vis = Visibility::Hidden;
            }
        }
        if let Ok(mut off_txt) = offhand_count_query.single_mut() {
            let cnt = if inv.offhand_slot.is_some() {
                inv.offhand_count
            } else {
                0
            };
            let next = if cnt > 1 {
                format!("{}", cnt)
            } else {
                String::new()
            };
            if off_txt.0 != next {
                off_txt.0 = next;
            }
        }
    }

    // Keep hotbar and off-hand keybind badges synchronized with ControlSettings
    if let Some(ref controls) = control_settings
        && (!*keybinds_synced || controls.is_changed())
    {
        *keybinds_synced = true;
        let offhand_label =
            short_binding_label(controls.get_binding(crate::core::InputAction::SwapHands));
        for mut txt in &mut offhand_key_query {
            if txt.0 != offhand_label {
                txt.0 = offhand_label.clone();
            }
        }
        for (key_ui, mut txt) in &mut slot_key_query {
            let slot_label =
                short_binding_label(controls.get_binding(HOTBAR_INPUT_ACTIONS[key_ui.index]));
            if txt.0 != slot_label {
                txt.0 = slot_label;
            }
        }
    }
}

fn update_hotbar_tooltip(
    time: Res<Time>,
    hotbar: Res<Hotbar>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    mut tooltip_state: ResMut<HotbarTooltipState>,
    mut tooltip_query: Query<
        (
            &mut Text,
            &mut TextColor,
            Option<&mut TextShadow>,
            &mut Visibility,
        ),
        With<HotbarTooltipText>,
    >,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    inspector: Option<Res<InspectorInteraction>>,
    loc: Option<Res<crate::core::Localization>>,
) {
    let Ok((mut text, mut color, mut shadow, mut vis)) = tooltip_query.single_mut() else {
        return;
    };

    let in_menu = menu_state.is_some_and(|s| *s.get() != crate::menu::MenuState::None)
        || inspector.is_some_and(|i| i.active);

    let active_slot = hotbar.active_slot;
    let current_voxel = hotbar.slots[active_slot];

    if !tooltip_state.initialized {
        tooltip_state.initialized = true;
        tooltip_state.last_slot = active_slot;
        tooltip_state.last_voxel = current_voxel;
        *vis = Visibility::Hidden;
        color.0 = Color::srgba(1.0, 1.0, 1.0, 0.0);
        return;
    }

    let digit_keys = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];

    let explicit_key_press = digit_keys
        .get(active_slot)
        .is_some_and(|k| keyboard.just_pressed(*k));
    let explicit_scroll = !keyboard.pressed(KeyCode::KeyZ) && mouse_scroll.delta.y.abs() > 0.05;
    let slot_changed = active_slot != tooltip_state.last_slot;
    let voxel_changed = current_voxel != tooltip_state.last_voxel;

    if (!in_menu && (explicit_key_press || explicit_scroll)) || slot_changed || voxel_changed {
        tooltip_state.last_slot = active_slot;
        tooltip_state.last_voxel = current_voxel;

        if let Some(voxel) = current_voxel {
            let label = if let Some(ref l) = loc {
                l.t_block(voxel)
            } else {
                voxel.label()
            };
            tooltip_state.text = label.to_string();
            tooltip_state.timer = TOOLTIP_TOTAL_SECS;
            text.0 = tooltip_state.text.clone();
        } else {
            tooltip_state.timer = 0.0;
            text.0.clear();
        }
    }

    if tooltip_state.timer > 0.0 {
        tooltip_state.timer = (tooltip_state.timer - time.delta_secs()).max(0.0);
    }

    if in_menu || tooltip_state.timer <= 0.0 {
        *vis = Visibility::Hidden;
        color.0 = Color::srgba(1.0, 1.0, 1.0, 0.0);
        if let Some(ref mut s) = shadow {
            s.color = Color::srgba(0.0, 0.0, 0.0, 0.0);
        }
    } else {
        let alpha = if tooltip_state.timer > TOOLTIP_FADE_SECS {
            1.0
        } else {
            (tooltip_state.timer / TOOLTIP_FADE_SECS).clamp(0.0, 1.0)
        };

        color.0 = Color::srgba(1.0, 1.0, 1.0, alpha);
        if let Some(ref mut s) = shadow {
            s.color = Color::srgba(0.0, 0.0, 0.0, 0.85 * alpha);
        }
        *vis = Visibility::Inherited;
    }
}

fn manage_hotbar_visibility(
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    game_mode: Option<Res<super::GameMode>>,
    free_cam: Option<Res<super::FreeCamState>>,
    mut root_query: Query<(&mut Visibility, &mut Node), With<HotbarRoot>>,
) {
    let Some(menu_state) = menu_state else {
        return;
    };

    let hide = *menu_state.get() != crate::menu::MenuState::None
        || game_mode.is_some_and(|gm| *gm == super::GameMode::Spectator)
        || free_cam.is_some_and(|fc| fc.0);
    let target_vis = if hide {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    let target_display = if hide { Display::None } else { Display::Flex };

    for (mut vis, mut node) in &mut root_query {
        if *vis != target_vis {
            *vis = target_vis;
        }
        if node.display != target_display {
            node.display = target_display;
        }
    }
}
