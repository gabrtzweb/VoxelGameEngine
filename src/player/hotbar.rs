use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*, ui::widget::TextShadow};

use crate::core::{AppFont, text_shadow_default};
use crate::gameplay::{BlockIcons, SelectedVoxel};
use crate::player::InspectorInteraction;
use crate::player::inventory::PlayerInventory;
use crate::world::Voxel;

pub const HOTBAR_SLOT_COUNT: usize = 9;

pub const HOTBAR_SLOT_SIZE: f32 = 74.0;
pub const HOTBAR_ICON_SIZE: f32 = 54.0;
pub const HOTBAR_SLOT_GAP: f32 = 1.0;
pub const HOTBAR_OFFHAND_GAP: f32 = 14.0;
pub const HOTBAR_BOTTOM_MARGIN: f32 = 18.0;
pub const KEY_BADGE_HEIGHT: f32 = 20.0;
pub const KEY_BADGE_MIN_WIDTH: f32 = 20.0;
const HOTBAR_PRIMARY_WIDTH: f32 = HOTBAR_SLOT_COUNT as f32 * HOTBAR_SLOT_SIZE
    + (HOTBAR_SLOT_COUNT - 1) as f32 * HOTBAR_SLOT_GAP;

const KEY_BADGE_BG_NORMAL: Color = Color::srgba(0.07, 0.06, 0.09, 0.94);
const KEY_BADGE_BG_SELECTED: Color = Color::srgba(0.50, 0.09, 0.14, 0.98);
const KEY_BADGE_BORDER_NORMAL: Color = Color::srgba(0.45, 0.47, 0.52, 0.90);
const KEY_BADGE_BORDER_SELECTED: Color = Color::srgba(0.92, 0.93, 0.96, 1.0);
const KEY_BADGE_TEXT: Color = Color::srgb(0.92, 0.93, 0.96);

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
struct HotbarSlotFrame {
    index: usize,
}

#[derive(Resource)]
struct HotbarSlotTextures {
    normal: Handle<Image>,
    selected: Handle<Image>,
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

#[derive(Component)]
struct HotbarLevelText;

#[derive(Component)]
struct HotbarXpText;

#[derive(Component)]
struct HotbarXpFill;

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
                    sync_hotbar_xp_ui,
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

fn setup_hotbar_ui(
    mut commands: Commands,
    icons: Res<BlockIcons>,
    asset_server: Res<AssetServer>,
    app_font: Option<Res<AppFont>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
) {
    let slot_normal_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/slot_frame.png");
    let slot_selected_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/slot_selected.png");
    let level_diamond_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/level_diamond.png");
    let xp_frame_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/xp_bar_frame_9slice.png");
    commands.insert_resource(HotbarSlotTextures {
        normal: slot_normal_tex.clone(),
        selected: slot_selected_tex.clone(),
    });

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
    let mut level_font = TextFont {
        font_size: FontSize::Px(17.0),
        ..default()
    };
    let mut xp_font = TextFont {
        font_size: FontSize::Px(14.0),
        ..default()
    };
    if let Some(ref font) = font_handle {
        tooltip_font.font = font.clone();
        count_font.font = font.clone();
        badge_font.font = font.clone();
        level_font.font = font.clone();
        xp_font.font = font.clone();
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
                row_gap: px(6.0),
                ..default()
            },
            ZIndex(150),
        ))
        .with_children(|root| {
            // Held item name tooltip centered above the XP bar & hotbar
            root.spawn(Node {
                height: px(22.0),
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

            // Bottom Cluster: [Left Spacer] + [Primary 9 Slots with Overlapping Diamond & XP Bar] + [Off-Hand]
            root.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|row| {
                // Invisible left spacer matching the separated Off-Hand slot so slots 1-9 stay dead-center
                row.spawn(Node {
                    width: px(HOTBAR_SLOT_SIZE + HOTBAR_OFFHAND_GAP),
                    height: px(1.0),
                    ..default()
                });

                // Center Primary Column: XP bar tucks cleanly BEHIND the corner Level Diamond straddling Slot 1
                row.spawn(Node {
                    position_type: PositionType::Relative,
                    width: px(HOTBAR_PRIMARY_WIDTH),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(8.0),
                    ..default()
                })
                .with_children(|primary_wrap| {
                    // XP Numeric Counter + Segmented Bar (with left V-notch hugging Level Diamond)
                    primary_wrap
                        .spawn(Node {
                            width: percent(100.0),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::FlexStart,
                            row_gap: px(2.0),
                            ..default()
                        })
                        .with_children(|xp_col| {
                            xp_col.spawn((
                                HotbarXpText,
                                Text::new("0 / 100"),
                                xp_font,
                                TextColor(Color::srgba(0.90, 0.91, 0.94, 0.96)),
                                text_shadow_default(),
                                Node {
                                    margin: UiRect::left(px(20.0)),
                                    ..default()
                                },
                                ZIndex(12),
                            ));

                            xp_col
                                .spawn(Node {
                                    position_type: PositionType::Relative,
                                    width: percent(100.0),
                                    height: px(15.0),
                                    ..default()
                                })
                                .with_children(|xp_row| {
                                    // Overlapping Level Diamond centered on XP bar axis, spaced cleanly away from Slot 1
                                    xp_row
                                        .spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(-30.0),
                                                top: px(-15.0),
                                                width: px(45.0),
                                                height: px(45.0),
                                                display: Display::Flex,
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            ZIndex(20),
                                        ))
                                        .with_children(|diamond| {
                                            diamond.spawn((
                                                ImageNode::new(level_diamond_tex),
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(0.0),
                                                    top: px(0.0),
                                                    width: px(45.0),
                                                    height: px(45.0),
                                                    ..default()
                                                },
                                                ZIndex(20),
                                            ));
                                            diamond.spawn((
                                                HotbarLevelText,
                                                Text::new("1"),
                                                level_font,
                                                TextColor(Color::srgb(0.95, 0.95, 0.97)),
                                                text_shadow_default(),
                                                ZIndex(22),
                                            ));
                                        });

                                    xp_row
                                        .spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(7.0),
                                                right: px(0.0),
                                                top: px(0.0),
                                                height: px(15.0),
                                                ..default()
                                            },
                                            ZIndex(5),
                                        ))
                                        .with_children(|bar| {
                                            // Recessed interior XP bar slot (tucked behind solid left collar & right spearhead wall)
                                            bar.spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(7.0),
                                                    right: px(8.0),
                                                    top: px(3.0),
                                                    bottom: px(3.0),
                                                    overflow: Overflow::clip(),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(
                                                    0.05, 0.04, 0.07, 0.94,
                                                )),
                                                ZIndex(1),
                                            ))
                                            .with_children(|track| {
                                                track
                                                    .spawn((
                                                        HotbarXpFill,
                                                        Node {
                                                            position_type: PositionType::Relative,
                                                            width: percent(0.0),
                                                            height: percent(100.0),
                                                            ..default()
                                                        },
                                                        BackgroundColor(Color::srgb(
                                                            0.86, 0.68, 0.22,
                                                        )),
                                                    ))
                                                    .with_children(|fill| {
                                                        fill.spawn((
                                                            Node {
                                                                position_type:
                                                                    PositionType::Absolute,
                                                                left: px(0.0),
                                                                right: px(0.0),
                                                                top: px(0.0),
                                                                height: px(2.0),
                                                                ..default()
                                                            },
                                                            BackgroundColor(Color::srgba(
                                                                1.0, 1.0, 1.0, 0.24,
                                                            )),
                                                        ));
                                                    });
                                            });

                                            // 9 subtle vertical segment notches across XP bar
                                            bar.spawn(Node {
                                                position_type: PositionType::Absolute,
                                                left: px(10.0),
                                                right: px(10.0),
                                                top: px(3.0),
                                                bottom: px(3.0),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceEvenly,
                                                ..default()
                                            })
                                            .with_children(|ticks| {
                                                for _ in 0..9 {
                                                    ticks.spawn((
                                                        Node {
                                                            width: px(1.0),
                                                            height: percent(100.0),
                                                            ..default()
                                                        },
                                                        BackgroundColor(Color::srgba(
                                                            0.04, 0.03, 0.05, 0.78,
                                                        )),
                                                        ZIndex(3),
                                                    ));
                                                }
                                            });

                                            // Dark Fantasy 9-sliced XP frame overlay with V-notch hugging the diamond
                                            bar.spawn((
                                                ImageNode {
                                                    image: xp_frame_tex,
                                                    image_mode: NodeImageMode::Sliced(
                                                        TextureSlicer {
                                                            border: BorderRect::axes(16.0, 4.0),
                                                            center_scale_mode:
                                                                SliceScaleMode::Stretch,
                                                            sides_scale_mode:
                                                                SliceScaleMode::Stretch,
                                                            max_corner_scale: 1.0,
                                                        },
                                                    ),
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
                                });
                        });

                    // 9 Primary Hotbar Slots
                    primary_wrap
                        .spawn((
                            Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                column_gap: px(HOTBAR_SLOT_GAP),
                                ..default()
                            },
                            ZIndex(10),
                        ))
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
                                    |c| {
                                        short_binding_label(
                                            c.get_binding(HOTBAR_INPUT_ACTIONS[index]),
                                        )
                                    },
                                );
                                let is_selected = index == initial_hotbar.active_slot;
                                let frame_tex = if is_selected {
                                    slot_selected_tex.clone()
                                } else {
                                    slot_normal_tex.clone()
                                };
                                let (badge_bg, badge_border) = if is_selected {
                                    (KEY_BADGE_BG_SELECTED, KEY_BADGE_BORDER_SELECTED)
                                } else {
                                    (KEY_BADGE_BG_NORMAL, KEY_BADGE_BORDER_NORMAL)
                                };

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
                                            ..default()
                                        },
                                    ))
                                    .with_children(|slot| {
                                        slot.spawn((
                                            HotbarSlotFrame { index },
                                            ImageNode::new(frame_tex),
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(HOTBAR_SLOT_SIZE),
                                                height: px(HOTBAR_SLOT_SIZE),
                                                ..default()
                                            },
                                            ZIndex(1),
                                        ));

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
                                            ZIndex(5),
                                        ));

                                        slot.spawn((
                                            HotbarSlotCount { index },
                                            Text::new(count_str),
                                            count_font.clone(),
                                            TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                            text_shadow_default(),
                                            Node {
                                                position_type: PositionType::Absolute,
                                                bottom: px(6.0),
                                                right: px(7.0),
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
                                            BorderColor::all(badge_border),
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
                });

                // Separated Off-Hand Slot with dynamic SwapHands keybind badge
                let offhand_key_str = control_settings.as_ref().map_or_else(
                    || "E".to_string(),
                    |c| short_binding_label(c.get_binding(crate::core::InputAction::SwapHands)),
                );
                row.spawn(Node {
                    position_type: PositionType::Relative,
                    margin: UiRect::left(px(HOTBAR_OFFHAND_GAP)),
                    width: px(HOTBAR_SLOT_SIZE),
                    height: px(HOTBAR_SLOT_SIZE),
                    display: Display::Flex,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|slot| {
                    slot.spawn((
                        ImageNode::new(slot_normal_tex),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            top: px(0.0),
                            width: px(HOTBAR_SLOT_SIZE),
                            height: px(HOTBAR_SLOT_SIZE),
                            ..default()
                        },
                        ZIndex(1),
                    ));
                    slot.spawn((
                        HotbarOffhandIcon,
                        ImageNode::default(),
                        Node {
                            width: px(HOTBAR_ICON_SIZE),
                            height: px(HOTBAR_ICON_SIZE),
                            ..default()
                        },
                        Visibility::Hidden,
                        ZIndex(5),
                    ));
                    slot.spawn((
                        HotbarOffhandCount,
                        Text::new(""),
                        count_font.clone(),
                        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                        text_shadow_default(),
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(6.0),
                            right: px(7.0),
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
                        BorderColor::all(KEY_BADGE_BORDER_NORMAL),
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
    slot_textures: Option<Res<HotbarSlotTextures>>,
    mut keybinds_synced: Local<bool>,
    mut frame_query: Query<
        (&HotbarSlotFrame, &mut ImageNode),
        (Without<HotbarSlotIcon>, Without<HotbarOffhandIcon>),
    >,
    mut badge_bg_query: Query<(&HotbarSlotKeyBadge, &mut BackgroundColor, &mut BorderColor)>,
    mut icon_query: Query<
        (&HotbarSlotIcon, &mut ImageNode, &mut Visibility),
        (Without<HotbarOffhandIcon>, Without<HotbarSlotFrame>),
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
        (
            With<HotbarOffhandIcon>,
            Without<HotbarSlotIcon>,
            Without<HotbarSlotFrame>,
        ),
    >,
) {
    let active_idx = hotbar.active_slot % HOTBAR_SLOT_COUNT;

    if let Some(ref texs) = slot_textures {
        for (frame, mut img_node) in &mut frame_query {
            let target = if frame.index == active_idx {
                &texs.selected
            } else {
                &texs.normal
            };
            if img_node.image != *target {
                img_node.image = target.clone();
            }
        }
    }

    for (badge, mut bg, mut border_color) in &mut badge_bg_query {
        let is_selected = badge.index == active_idx;
        let (target_bg, target_border) = if is_selected {
            (KEY_BADGE_BG_SELECTED, KEY_BADGE_BORDER_SELECTED)
        } else {
            (KEY_BADGE_BG_NORMAL, KEY_BADGE_BORDER_NORMAL)
        };
        if bg.0 != target_bg {
            bg.0 = target_bg;
        }
        let target_bc = BorderColor::all(target_border);
        if *border_color != target_bc {
            *border_color = target_bc;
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

fn sync_hotbar_xp_ui(
    xp_state: Option<Res<super::PlayerExperience>>,
    mut level_q: Query<&mut Text, (With<HotbarLevelText>, Without<HotbarXpText>)>,
    mut xp_text_q: Query<&mut Text, (With<HotbarXpText>, Without<HotbarLevelText>)>,
    mut xp_fill_q: Query<&mut Node, With<HotbarXpFill>>,
) {
    let Some(xp) = xp_state else {
        return;
    };
    if !xp.is_changed() {
        return;
    }

    let lvl_str = format!("{}", xp.level.max(1));
    for mut t in &mut level_q {
        if t.0 != lvl_str {
            t.0 = lvl_str.clone();
        }
    }

    let xp_str = format!("{} / {}", xp.xp, xp.xp_to_next.max(1));
    for mut t in &mut xp_text_q {
        if t.0 != xp_str {
            t.0 = xp_str.clone();
        }
    }

    let pct = ((xp.xp as f32 / xp.xp_to_next.max(1) as f32) * 100.0).clamp(0.0, 100.0);
    for mut node in &mut xp_fill_q {
        node.width = percent(pct);
    }
}

fn update_hotbar_tooltip(
    time: Res<Time>,
    hotbar: Res<Hotbar>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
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

    let explicit_key_press = HOTBAR_INPUT_ACTIONS
        .get(active_slot)
        .is_some_and(|&action| {
            control_settings.as_ref().map_or_else(
                || digit_keys.get(active_slot).is_some_and(|k| keyboard.just_pressed(*k)),
                |c| c.is_action_just_pressed(action, &keyboard, &mouse),
            )
        });
    let zoom_pressed = control_settings.as_ref().map_or_else(
        || keyboard.pressed(KeyCode::KeyZ),
        |c| c.is_action_pressed(crate::core::InputAction::Zoom, &keyboard, &mouse),
    );
    let explicit_scroll = !zoom_pressed && mouse_scroll.delta.y.abs() > 0.05;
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
        if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
        let zero = Color::srgba(1.0, 1.0, 1.0, 0.0);
        if color.0 != zero {
            color.0 = zero;
        }
        if let Some(ref mut s) = shadow {
            let shadow_zero = Color::srgba(0.0, 0.0, 0.0, 0.0);
            if s.color != shadow_zero {
                s.color = shadow_zero;
            }
        }
    } else {
        let alpha = if tooltip_state.timer > TOOLTIP_FADE_SECS {
            1.0
        } else {
            (tooltip_state.timer / TOOLTIP_FADE_SECS).clamp(0.0, 1.0)
        };

        let next_col = Color::srgba(1.0, 1.0, 1.0, alpha);
        if color.0 != next_col {
            color.0 = next_col;
        }
        if let Some(ref mut s) = shadow {
            let next_shadow = Color::srgba(0.0, 0.0, 0.0, 0.85 * alpha);
            if s.color != next_shadow {
                s.color = next_shadow;
            }
        }
        if *vis != Visibility::Inherited {
            *vis = Visibility::Inherited;
        }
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
