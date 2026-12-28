pub mod catalog;
pub mod interactions;
pub mod tooltip;
pub mod ui;
use bevy::{picking::hover::Hovered, prelude::*, window::PrimaryWindow};
use catalog::*;
pub use catalog::{
    CreativeCategory, filtered_creative_blocks, max_filtered_scroll, total_filtered_rows,
};
use interactions::*;
use tooltip::*;
use ui::*;

use crate::{
    core::AppFont, gameplay::BlockIcons, player::hotbar::Hotbar,
    player::inventory::PlayerInventory, world::Voxel,
};

use super::{HeldInventoryItem, MenuState};

pub const GUI_SCALE: f32 = 4.0;

pub const WINDOW_WIDTH: f32 = 480.0 * GUI_SCALE; // 1920 px
pub const WINDOW_HEIGHT: f32 = 270.0 * GUI_SCALE; // 1080 px

pub const CATALOG_COLS: usize = 9;
pub const CATALOG_VISIBLE_ROWS: usize = 9;
pub const CATALOG_VISIBLE_SLOTS: usize = CATALOG_COLS * CATALOG_VISIBLE_ROWS; // 81 slots

pub const INVENTORY_SLOT_X_COORDS: [f32; 9] = [
    156.0, 175.0, 194.0, 213.0, 232.0, 251.0, 270.0, 289.0, 308.0,
];
pub const INVENTORY_ROW_Y_COORDS: [f32; 4] = [150.0, 168.0, 186.0, 204.0];
pub const HOTBAR_ROW_Y: f32 = 228.0;

pub const CATALOG_ROW_Y_COORDS: [f32; 9] =
    [60.0, 78.0, 96.0, 114.0, 132.0, 150.0, 168.0, 186.0, 204.0];

pub const CREATIVE_TAB_X: f32 = 128.0;
pub const CREATIVE_TAB_Y_COORDS: [f32; 9] =
    [65.0, 84.0, 103.0, 122.0, 141.0, 160.0, 179.0, 198.0, 217.0];

pub const AVAILABLE_BLOCKS: [Voxel; Voxel::ALL.len()] = Voxel::ALL;

/// The active inventory view mode.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InventoryTab {
    #[default]
    Creative,
    Player,
}

#[derive(Resource, Default)]
pub struct InventoryScrollState {
    pub scroll_row: usize,
    #[allow(dead_code)]
    pub is_dragging_thumb: bool,
}

#[derive(Resource, Default, Debug, Clone)]
pub struct CreativeSearchQuery {
    pub query: String,
    pub is_focused: bool,
    pub cursor: usize,
    pub selection: Option<(usize, usize)>,
}

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveCreativeCategory(pub CreativeCategory);

#[derive(Component)]
pub struct CreativeSearchBar;

#[derive(Component)]
pub struct CreativeSearchText;

#[derive(Component)]
pub struct InventoryMenuEntity;

#[derive(Component)]
pub struct InventoryMenuRoot;

#[derive(Component)]
pub struct InventoryCard;

#[derive(Component)]
pub struct InventoryToggleTabButton;

#[derive(Component)]
pub struct CategoryTabButton {
    pub category: CreativeCategory,
}

#[derive(Component)]
pub struct CategoryTabSelectionDock;

#[derive(Component)]
pub struct InventoryCatalogSlot {
    #[allow(dead_code)]
    pub slot_index: usize,
    pub voxel: Option<Voxel>,
}

#[derive(Component)]
pub struct InventoryCatalogSlotIcon {
    #[allow(dead_code)]
    pub slot_index: usize,
}

#[derive(Component)]
pub struct PlayerStorageSlot {
    pub slot_index: usize,
}

#[derive(Component)]
pub struct PlayerStorageSlotIcon {
    pub slot_index: usize,
}

#[derive(Component)]
pub struct PlayerStorageSlotCount {
    pub slot_index: usize,
}

#[derive(Component)]
pub struct InventoryOffhandSlot;

#[derive(Component)]
pub struct InventoryUtilitySlot;

#[derive(Component)]
pub struct InventoryOffhandIcon;

#[derive(Component)]
pub struct InventoryOffhandPlaceholder;

#[derive(Component)]
pub struct InventoryOffhandCount;

#[derive(Component)]
pub struct InventoryUtilityIcon;

#[derive(Component)]
pub struct InventoryUtilityPlaceholder;

#[derive(Component)]
pub(super) struct InventoryEquipSlotTooltip {
    pub(super) loc_key: &'static str,
    pub(super) fallback: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InvDurabilityKind {
    Storage(usize),
    Hotbar(usize),
    Offhand,
    Accessory(AccessorySlotKind),
    Armor(crate::world::ArmorSlotKind),
}

#[derive(Component, Clone, Copy)]
pub(super) struct InvDurabilityTrack(pub(super) InvDurabilityKind);

#[derive(Component, Clone, Copy)]
pub(super) struct InvDurabilityFill(pub(super) InvDurabilityKind);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AccessorySlotKind {
    Cloak,
    Necklace,
    Ring,
    Gloves,
}

impl AccessorySlotKind {
    pub(super) fn accepts(self, v: Voxel) -> bool {
        match self {
            Self::Cloak => v.is_cloak(),
            Self::Necklace => v.is_necklace(),
            Self::Ring => v.is_ring(),
            Self::Gloves => v.is_gloves(),
        }
    }
}

#[derive(Component)]
pub(super) struct InventoryAccessorySlot(pub(super) AccessorySlotKind);

#[derive(Component)]
pub(super) struct InventoryAccessoryIcon(pub(super) AccessorySlotKind);

#[derive(Component)]
pub(super) struct InventoryAccessoryPlaceholder(pub(super) AccessorySlotKind);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ArmorSlotButton(pub(super) crate::world::ArmorSlotKind);

#[derive(Component)]
pub(super) struct InventoryArmorIcon(pub(super) crate::world::ArmorSlotKind);

#[derive(Component)]
pub(super) struct InventoryArmorPlaceholder(pub(super) crate::world::ArmorSlotKind);

#[derive(Component)]
pub struct InventoryHotbarSlot {
    pub index: usize,
}

#[derive(Component)]
pub struct InventoryHotbarSlotIcon {
    pub index: usize,
}

#[derive(Component)]
pub struct InventoryHotbarSlotCount {
    pub index: usize,
}

#[derive(Component)]
pub struct SlotHoverHighlight;

#[derive(Component)]
pub struct InventoryScrollTrack;

#[derive(Component)]
pub struct InventoryScrollThumb;

#[derive(Component)]
pub struct InventoryTooltipBox;

#[derive(Component)]
pub struct InventoryTooltipText;

#[derive(Component)]
pub struct ActionBtnHover;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum InventoryAction {
    Sort,
    Lock,
    TransferUp,
    TransferDown,
}

#[derive(Resource, Default)]
pub(super) struct PocketCraftingState {
    pub(super) selected_idx: usize,
}

#[derive(Component)]
pub(super) struct PocketRecipeButton(pub(super) usize);

#[derive(Component)]
pub(super) struct PocketPreviewNameText;

#[derive(Component)]
pub(super) struct PocketPreviewIcon;

#[derive(Component)]
pub(super) struct PocketPreviewIngredientsText;

#[derive(Component)]
pub(super) struct InvCharPreviewBox;

#[derive(Component)]
pub(super) struct InvCharPreviewCamera;

#[derive(Component)]
pub(super) struct InvCharPreviewRoot;

#[derive(Component)]
pub(super) struct InvCharPreviewHead;

#[derive(Component)]
pub(super) struct InvCharPreviewTorso;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum InvCharPreviewLimbKind {
    Torso,
    Head,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

#[derive(Resource)]
pub(super) struct InventoryCharPreviewAssets {
    pub(super) image: Handle<Image>,
    pub(super) last_subrace: Option<crate::player::CharacterSubrace>,
    pub(super) last_mesh_sig: Option<(
        crate::player::HairStyle,
        crate::player::BeardStyle,
        crate::player::CharacterGender,
        bool,
    )>,
    pub(super) yaw: f32,
    pub(super) head_yaw: f32,
    pub(super) head_pitch: f32,
}

#[derive(Component)]
pub(super) struct InvCharNameLabel;

#[derive(Component)]
pub(super) struct InvCharSubraceLabel;

#[derive(Component)]
pub(super) struct InvStatHealthText;

#[derive(Component)]
pub(super) struct InvStatStaminaText;

#[derive(Component)]
pub(super) struct InvStatDefenseText;

#[derive(Component)]
pub(super) struct InvStatSpeedText;

pub(super) struct PocketRecipeStub {
    pub(super) voxel: Voxel,
    pub(super) ingredients: &'static [(u8, Voxel)],
}

impl PocketRecipeStub {
    pub(super) fn localized_name(&self, loc: Option<&crate::core::Localization>) -> String {
        loc.map_or_else(
            || self.voxel.label().to_uppercase(),
            |l| l.t_block(self.voxel).to_uppercase(),
        )
    }

    pub(super) fn localized_ingredients(&self, loc: Option<&crate::core::Localization>) -> String {
        self.ingredients
            .iter()
            .map(|(qty, v)| {
                let name = loc.map_or_else(|| v.label().to_string(), |l| l.t_block(*v).to_string());
                format!("{qty}x {name}")
            })
            .collect::<Vec<_>>()
            .join("  -  ")
    }
}

pub(super) const POCKET_RECIPES: [PocketRecipeStub; 9] = [
    PocketRecipeStub {
        voxel: Voxel::Campfire,
        ingredients: &[(4, Voxel::OakLog), (2, Voxel::DropRawCopper)],
    },
    PocketRecipeStub {
        voxel: Voxel::TorchFire,
        ingredients: &[(1, Voxel::DropStick), (1, Voxel::DropPlantFiber)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolWoodenFireStarter,
        ingredients: &[(2, Voxel::DropRawCopper), (1, Voxel::CraftPlantString)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolCopperPickaxe,
        ingredients: &[(3, Voxel::DropRawCopper), (2, Voxel::DropStick)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolCopperAxe,
        ingredients: &[(3, Voxel::DropRawCopper), (2, Voxel::DropStick)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolCopperShovel,
        ingredients: &[(1, Voxel::DropRawCopper), (2, Voxel::DropStick)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolCopperHoe,
        ingredients: &[(2, Voxel::DropRawCopper), (2, Voxel::DropStick)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolCopperKnife,
        ingredients: &[(1, Voxel::DropRawCopper), (1, Voxel::DropStick)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolCopperHammer,
        ingredients: &[(4, Voxel::DropRawCopper), (2, Voxel::DropStick)],
    },
];

pub struct InventoryMenuPlugin;

impl Plugin for InventoryMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryScrollState>()
            .init_resource::<InventoryTab>()
            .init_resource::<CreativeSearchQuery>()
            .init_resource::<ActiveCreativeCategory>()
            .init_resource::<CachedCreativeBlocks>()
            .init_resource::<PocketCraftingState>()
            .add_systems(Startup, setup_inventory_character_preview)
            .add_systems(OnEnter(MenuState::Inventory), spawn_inventory_menu)
            .add_systems(OnExit(MenuState::Inventory), despawn_inventory_menu)
            .add_systems(
                Update,
                (
                    handle_creative_toggle_interaction,
                    handle_category_tab_interaction,
                    handle_creative_search_input,
                    handle_inventory_scroll,
                    handle_inventory_action_buttons,
                    handle_inventory_slot_interaction,
                    handle_pocket_crafting_selection,
                    sync_inventory_character_panel,
                    update_inventory_tooltip,
                    sync_inventory_hotbar_icons,
                    sync_armor_slot_icons,
                    sync_inventory_durability_bars,
                )
                    .chain()
                    .run_if(in_state(MenuState::Inventory)),
            );
    }
}

pub(super) fn setup_inventory_character_preview(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    eq_assets: Option<Res<crate::player::model::equipment::EquipmentRenderAssets>>,
) {
    use crate::player::{CharacterSubrace, model::PIXEL_SCALE};
    use bevy::camera::{ClearColorConfig, RenderTarget, visibility::RenderLayers};
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};

    let size = Extent3d {
        width: 256,
        height: 400,
        depth_or_array_layers: 1,
    };
    let mut image = Image {
        data: Some(vec![0u8; (size.width * size.height * 4) as usize]),
        ..default()
    };
    image.texture_descriptor.size = size;
    image.texture_descriptor.dimension = TextureDimension::D2;
    image.texture_descriptor.format = TextureFormat::Bgra8UnormSrgb;
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    let image_handle = images.add(image);

    let preview_layer = RenderLayers::layer(7);

    // Isolated 3D camera framed generously for tall Elves (~2.02m) and short Dwarves (~1.42m)
    commands.spawn((
        InvCharPreviewCamera,
        Camera3d::default(),
        Camera {
            order: -2,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::Image(image_handle.clone().into()),
        Transform::from_xyz(0.0, 1.12, 3.30).looking_at(Vec3::new(0.0, 0.96, 0.0), Vec3::Y),
        preview_layer.clone(),
    ));

    // Soft ground contact shadow disc beneath the character's feet
    let shadow_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.0, 0.0, 0.0, 0.56),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Circle::new(0.56))),
        MeshMaterial3d(shadow_mat),
        Transform::from_xyz(0.0, 0.005, 0.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(1.0, 0.78, 1.0)),
        preview_layer.clone(),
    ));

    // Clean studio lighting on layer 7 so the preview hero is always crisp and well-lit
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.97, 0.92),
            illuminance: 14_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(2.5, 4.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
        preview_layer.clone(),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.68, 0.80, 1.0),
            intensity: 45_000.0,
            range: 12.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-2.2, 1.8, 2.2),
        preview_layer.clone(),
    ));

    let subrace = CharacterSubrace::default();
    let rig_race = subrace.rig_race();

    let skin_mat = materials.add(StandardMaterial {
        base_color: subrace.skin_color(),
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        cull_mode: None,
        ..default()
    });
    let torso_mat = materials.add(StandardMaterial {
        base_color: subrace.torso_color(),
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        cull_mode: None,
        ..default()
    });
    let arms_mat = materials.add(StandardMaterial {
        base_color: subrace.arms_color(),
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        cull_mode: None,
        ..default()
    });
    let legs_mat = materials.add(StandardMaterial {
        base_color: subrace.legs_color(),
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        cull_mode: None,
        ..default()
    });

    let root = commands
        .spawn((
            InvCharPreviewRoot,
            Transform::from_rotation(Quat::from_rotation_y(0.32)),
            Visibility::Visible,
            preview_layer.clone(),
        ))
        .id();

    let torso = commands
        .spawn((
            InvCharPreviewTorso,
            InvCharPreviewLimbKind::Torso,
            Mesh3d(meshes.add(crate::player::model::build_torso_mesh(
                rig_race,
                crate::player::CharacterGender::default(),
            ))),
            MeshMaterial3d(torso_mat.clone()),
            Transform::from_translation(Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0)),
            preview_layer.clone(),
        ))
        .id();

    let head = commands
        .spawn((
            InvCharPreviewHead,
            InvCharPreviewLimbKind::Head,
            Mesh3d(meshes.add(crate::player::model::build_head_mesh(
                rig_race,
                crate::player::HairStyle::default(),
                crate::player::BeardStyle::default(),
            ))),
            MeshMaterial3d(skin_mat.clone()),
            Transform::from_translation(Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0)),
            preview_layer.clone(),
        ))
        .id();

    let left_arm = commands
        .spawn((
            InvCharPreviewLimbKind::LeftArm,
            Mesh3d(meshes.add(crate::player::model::build_left_arm_mesh())),
            MeshMaterial3d(arms_mat.clone()),
            Transform::from_translation(Vec3::new(6.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0))
                .with_rotation(Quat::from_rotation_z(0.07)),
            preview_layer.clone(),
        ))
        .id();

    let right_arm = commands
        .spawn((
            InvCharPreviewLimbKind::RightArm,
            Mesh3d(meshes.add(crate::player::model::build_right_arm_mesh())),
            MeshMaterial3d(arms_mat.clone()),
            Transform::from_translation(Vec3::new(-6.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0))
                .with_rotation(Quat::from_rotation_z(-0.07)),
            preview_layer.clone(),
        ))
        .id();

    let left_leg = commands
        .spawn((
            InvCharPreviewLimbKind::LeftLeg,
            Mesh3d(meshes.add(crate::player::model::build_left_leg_mesh())),
            MeshMaterial3d(legs_mat.clone()),
            Transform::from_translation(Vec3::new(2.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            preview_layer.clone(),
        ))
        .id();

    let right_leg = commands
        .spawn((
            InvCharPreviewLimbKind::RightLeg,
            Mesh3d(meshes.add(crate::player::model::build_right_leg_mesh())),
            MeshMaterial3d(legs_mat.clone()),
            Transform::from_translation(Vec3::new(-2.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            preview_layer.clone(),
        ))
        .id();

    commands
        .entity(torso)
        .add_children(&[head, left_arm, right_arm]);
    commands
        .entity(root)
        .add_children(&[torso, left_leg, right_leg]);

    if let Some(ref eq) = eq_assets {
        crate::player::model::equipment::spawn_rig_equipment_children(
            &mut commands,
            eq,
            crate::player::model::equipment::EquipmentRigEntities {
                head,
                torso,
                left_arm,
                right_arm,
                left_forearm: None,
                right_forearm: None,
                left_leg: Some(left_leg),
                right_leg: Some(right_leg),
                left_shin: None,
                right_shin: None,
            },
            Some(preview_layer),
            false,
        );
    }

    commands.insert_resource(InventoryCharPreviewAssets {
        image: image_handle,
        last_subrace: None,
        last_mesh_sig: None,
        yaw: 0.22,
        head_yaw: 0.0,
        head_pitch: 0.0,
    });
}

pub(super) fn handle_pocket_crafting_selection(
    mouse: Res<ButtonInput<MouseButton>>,
    mut state: ResMut<PocketCraftingState>,
    icons: Option<Res<BlockIcons>>,
    loc: Option<Res<crate::core::Localization>>,
    mut recipe_btns: Query<(
        &Hovered,
        &PocketRecipeButton,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut name_q: Query<
        &mut Text,
        (
            With<PocketPreviewNameText>,
            Without<PocketPreviewIngredientsText>,
        ),
    >,
    mut ing_q: Query<
        &mut Text,
        (
            With<PocketPreviewIngredientsText>,
            Without<PocketPreviewNameText>,
        ),
    >,
    mut icon_q: Query<&mut ImageNode, With<PocketPreviewIcon>>,
) {
    let clicked = mouse.just_pressed(MouseButton::Left);
    let mut newly_selected = None;

    for (hovered, btn, mut bg, mut border) in &mut recipe_btns {
        if clicked && hovered.get() {
            state.selected_idx = btn.0;
            newly_selected = Some(btn.0);
        }
        let is_sel = btn.0 == state.selected_idx;
        let (next_bg, next_border) = if is_sel {
            (
                crate::menu::theme::palette::BTN_HOVER_BG,
                BorderColor::all(crate::menu::theme::palette::ACCENT_LINE),
            )
        } else if hovered.get() {
            (
                crate::menu::theme::palette::SLOT_HOVER_BG,
                BorderColor::all(crate::menu::theme::palette::SLOT_HOVER_BORDER),
            )
        } else {
            (
                crate::menu::theme::palette::SLOT_BG,
                BorderColor::all(crate::menu::theme::palette::SLOT_BORDER),
            )
        };
        if bg.0 != next_bg {
            bg.0 = next_bg;
        }
        if *border != next_border {
            *border = next_border;
        }
    }

    if let Some(idx) = newly_selected
        && let Some(recipe) = POCKET_RECIPES.get(idx)
    {
        let r_name = recipe.localized_name(loc.as_deref());
        let r_ing = recipe.localized_ingredients(loc.as_deref());
        for mut txt in &mut name_q {
            txt.0 = r_name.clone();
        }
        for mut txt in &mut ing_q {
            txt.0 = r_ing.clone();
        }
        if let Some(ref ic) = icons {
            let handle = ic.get(recipe.voxel);
            for mut img in &mut icon_q {
                img.image = handle.clone();
            }
        }
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn sync_inventory_character_panel(
    time: Res<Time<Real>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion_evr: MessageReader<bevy::input::mouse::MouseMotion>,
    tab_state: Res<InventoryTab>,
    (selected_subrace, appearance, char_mat, vitals, player_inv, loc, ui_scale): (
        Option<Res<crate::player::SelectedSubrace>>,
        Option<Res<crate::player::CharacterAppearance>>,
        Option<Res<crate::player::PlayerCharacterMaterial>>,
        Option<Res<crate::player::PlayerVitals>>,
        Option<Res<PlayerInventory>>,
        Option<Res<crate::core::Localization>>,
        Option<Res<UiScale>>,
    ),
    mut preview_assets: Option<ResMut<InventoryCharPreviewAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    root_added: Query<(), Added<InventoryMenuRoot>>,
    (
        mut preview_cam_q,
        mut preview_root_q,
        mut preview_limbs_q,
        mut preview_head_q,
        mut preview_torso_q,
        mut preview_img_q,
    ): (
        Query<&mut Camera, With<InvCharPreviewCamera>>,
        Query<&mut Transform, (With<InvCharPreviewRoot>, Without<InvCharPreviewLimbKind>)>,
        Query<
            (
                &InvCharPreviewLimbKind,
                &mut Transform,
                &mut MeshMaterial3d<StandardMaterial>,
            ),
            Without<InvCharPreviewRoot>,
        >,
        Query<&mut Mesh3d, (With<InvCharPreviewHead>, Without<InvCharPreviewTorso>)>,
        Query<&mut Mesh3d, (With<InvCharPreviewTorso>, Without<InvCharPreviewHead>)>,
        Query<(&Hovered, &mut ImageNode, &UiGlobalTransform), With<InvCharPreviewBox>>,
    ),
    (mut name_q, mut sub_q, mut hp_q, mut stam_q, mut def_q, mut spd_q): (
        Query<
            &mut Text,
            (
                With<InvCharNameLabel>,
                Without<InvCharSubraceLabel>,
                Without<InvStatHealthText>,
                Without<InvStatStaminaText>,
                Without<InvStatDefenseText>,
                Without<InvStatSpeedText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<InvCharSubraceLabel>,
                Without<InvCharNameLabel>,
                Without<InvStatHealthText>,
                Without<InvStatStaminaText>,
                Without<InvStatDefenseText>,
                Without<InvStatSpeedText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<InvStatHealthText>,
                Without<InvCharNameLabel>,
                Without<InvCharSubraceLabel>,
                Without<InvStatStaminaText>,
                Without<InvStatDefenseText>,
                Without<InvStatSpeedText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<InvStatStaminaText>,
                Without<InvCharNameLabel>,
                Without<InvCharSubraceLabel>,
                Without<InvStatHealthText>,
                Without<InvStatDefenseText>,
                Without<InvStatSpeedText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<InvStatDefenseText>,
                Without<InvCharNameLabel>,
                Without<InvCharSubraceLabel>,
                Without<InvStatHealthText>,
                Without<InvStatStaminaText>,
                Without<InvStatSpeedText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<InvStatSpeedText>,
                Without<InvCharNameLabel>,
                Without<InvCharSubraceLabel>,
                Without<InvStatHealthText>,
                Without<InvStatStaminaText>,
                Without<InvStatDefenseText>,
            ),
        >,
    ),
    mut last_panel_stats: Local<(
        Option<(crate::player::CharacterSubrace, crate::core::Locale)>,
        Option<(i32, i32)>,
        Option<(i32, i32)>,
        Option<(u32, i32)>,
        Option<String>,
    )>,
) {
    use crate::player::model::PIXEL_SCALE;

    if !root_added.is_empty() {
        *last_panel_stats = Default::default();
    }

    if *tab_state != InventoryTab::Player {
        for mut cam in &mut preview_cam_q {
            if cam.is_active {
                cam.is_active = false;
            }
        }
        motion_evr.clear();
        return;
    }

    let subrace = selected_subrace.map_or(crate::player::CharacterSubrace::default(), |s| s.0);
    let rig_race = subrace.rig_race();
    let mut props = rig_race.proportions();
    if let Some(ref app) = appearance {
        let (tx, ax, sh) = app.body_build.width_multipliers();
        let gm = app.gender.shoulder_multiplier();
        props.torso_scale.x *= tx * gm;
        props.arm_scale.x *= ax * gm;
        props.arm_scale.z *= ax;
        props.shoulder_spread *= sh * gm;
    }
    let attrs = subrace.attributes();

    // Activate isolated 3D preview camera while Inventory is open
    for mut cam in &mut preview_cam_q {
        if !cam.is_active {
            cam.is_active = true;
        }
    }

    // Drag left mouse on the character box to rotate the live 3D hero!
    let mut drag_dx = 0.0f32;
    for ev in motion_evr.read() {
        drag_dx += ev.delta.x;
    }

    let cursor_pos = window_q.single().ok().and_then(|w| w.cursor_position());
    let scale = ui_scale.map_or(1.0, |s| s.0);
    let dt = time.delta_secs().min(0.1);

    let mut box_hovered = false;
    let mut box_center_px: Option<Vec2> = None;

    if let Some(ref mut pa) = preview_assets {
        for (hovered, mut img, ui_gt) in &mut preview_img_q {
            if hovered.get() {
                box_hovered = true;
            }
            if img.image != pa.image {
                img.image = pa.image.clone();
            }
            box_center_px = Some(ui_gt.translation * scale);
        }

        if box_hovered && mouse.pressed(MouseButton::Left) {
            pa.yaw += drag_dx * 0.012;
        }

        // Minecraft-style mouse-tracking head look (smoothly tracks cursor)
        let (target_head_yaw, target_head_pitch) =
            if let (Some(cursor), Some(center)) = (cursor_pos, box_center_px) {
                let head_screen = Vec2::new(center.x, center.y - 42.0 * scale);
                let dx = cursor.x - head_screen.x;
                let dy = cursor.y - head_screen.y;
                let world_yaw = (dx * 0.0024).clamp(-0.75, 0.75);
                let mut rel_yaw = (world_yaw - pa.yaw) % std::f32::consts::TAU;
                if rel_yaw > std::f32::consts::PI {
                    rel_yaw -= std::f32::consts::TAU;
                } else if rel_yaw < -std::f32::consts::PI {
                    rel_yaw += std::f32::consts::TAU;
                }
                let hy = rel_yaw.clamp(-0.78, 0.78);
                let hp = (dy * 0.0022).clamp(-0.36, 0.40);
                (hy, hp)
            } else {
                (0.0, 0.0)
            };

        let lerp_t = (dt * 12.0).min(1.0);
        pa.head_yaw += (target_head_yaw - pa.head_yaw) * lerp_t;
        pa.head_pitch += (target_head_pitch - pa.head_pitch) * lerp_t;

        let breathe = (time.elapsed_secs() * 2.2).sin() * 0.018;
        let gentle_yaw = (time.elapsed_secs() * 1.1).sin() * 0.03;

        // Apply true race root scale & rotation
        for mut tf in &mut preview_root_q {
            tf.scale = props.root_scale;
            tf.rotation = Quat::from_rotation_y(pa.yaw + gentle_yaw);
        }

        // Apply true race proportions to every limb (matches src/player/model.rs 100%)
        let hip_y = 12.0 * PIXEL_SCALE * props.leg_scale.y;
        let shoulder_x = 6.0 * PIXEL_SCALE * props.shoulder_spread;
        let hip_x = 2.0 * PIXEL_SCALE * props.hip_spread;

        for (limb, mut tf, mut mat3d) in &mut preview_limbs_q {
            if let Some(ref cm) = char_mat
                && mat3d.0 != cm.material
            {
                mat3d.0 = cm.material.clone();
            }
            match limb {
                InvCharPreviewLimbKind::Torso => {
                    tf.scale = props.torso_scale;
                    tf.translation = Vec3::new(0.0, hip_y, 0.0);
                    tf.rotation = Quat::from_rotation_x(breathe * 0.5);
                }
                InvCharPreviewLimbKind::Head => {
                    tf.scale = props.head_scale / props.torso_scale;
                    tf.translation = Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0);
                    tf.rotation = Quat::from_rotation_y(pa.head_yaw)
                        * Quat::from_rotation_x(pa.head_pitch - breathe * 0.3);
                }
                InvCharPreviewLimbKind::LeftArm => {
                    tf.scale = props.arm_scale / props.torso_scale;
                    tf.translation =
                        Vec3::new(shoulder_x / props.torso_scale.x, 12.0 * PIXEL_SCALE, 0.0);
                    tf.rotation = Quat::from_rotation_x(breathe) * Quat::from_rotation_z(0.07);
                }
                InvCharPreviewLimbKind::RightArm => {
                    tf.scale = props.arm_scale / props.torso_scale;
                    tf.translation =
                        Vec3::new(-shoulder_x / props.torso_scale.x, 12.0 * PIXEL_SCALE, 0.0);
                    tf.rotation = Quat::from_rotation_x(-breathe) * Quat::from_rotation_z(-0.07);
                }
                InvCharPreviewLimbKind::LeftLeg => {
                    tf.scale = props.leg_scale;
                    tf.translation = Vec3::new(hip_x, hip_y, 0.0);
                    tf.rotation = Quat::IDENTITY;
                }
                InvCharPreviewLimbKind::RightLeg => {
                    tf.scale = props.leg_scale;
                    tf.translation = Vec3::new(-hip_x, hip_y, 0.0);
                    tf.rotation = Quat::IDENTITY;
                }
            }
        }

        let wearing_helmet = player_inv.as_ref().is_some_and(|i| i.helmet_slot.is_some());
        let mesh_sig = appearance.as_ref().map_or(
            (
                crate::player::HairStyle::default(),
                crate::player::BeardStyle::default(),
                crate::player::CharacterGender::default(),
                wearing_helmet,
            ),
            |a| (a.hair_style, a.beard_style, a.gender, wearing_helmet),
        );
        if pa.last_subrace != Some(subrace) || pa.last_mesh_sig != Some(mesh_sig) {
            pa.last_subrace = Some(subrace);
            pa.last_mesh_sig = Some(mesh_sig);
            let head_h = meshes.add(crate::player::model::build_head_mesh_with_helmet(
                rig_race, mesh_sig.0, mesh_sig.1, mesh_sig.3,
            ));
            let torso_h = meshes.add(crate::player::model::build_torso_mesh(rig_race, mesh_sig.2));
            for mut m3d in &mut preview_head_q {
                m3d.0 = head_h.clone();
            }
            for mut m3d in &mut preview_torso_q {
                m3d.0 = torso_h.clone();
            }
        }
    }

    if let Some(ref app) = appearance {
        let raw_name = app.name.trim();
        let changed = last_panel_stats.4.as_deref() != Some(raw_name);
        if changed {
            last_panel_stats.4 = Some(raw_name.to_string());
            let hero_name = if raw_name.is_empty() {
                "ADVENTURER".to_string()
            } else {
                raw_name.to_uppercase()
            };
            for mut txt in &mut name_q {
                if txt.0 != hero_name {
                    txt.0 = hero_name.clone();
                }
            }
        }
    }

    let locale_key = loc
        .as_ref()
        .map_or(crate::core::Locale::EnUs, |l| l.active_locale);
    if last_panel_stats.0 != Some((subrace, locale_key)) {
        last_panel_stats.0 = Some((subrace, locale_key));
        let sub_name = format!(" - {}", subrace.display_name(loc.as_deref()));
        for mut txt in &mut sub_q {
            if txt.0 != sub_name {
                txt.0 = sub_name.clone();
            }
        }
    }

    let (hp_cur, hp_max, st_cur, st_max) = vitals.as_ref().map_or(
        (
            attrs.max_health as f32,
            attrs.max_health as f32,
            attrs.max_stamina as f32,
            attrs.max_stamina as f32,
        ),
        |v| (v.health, v.max_health, v.stamina, v.max_stamina),
    );

    let hp_pair = (hp_cur.round() as i32, hp_max.round() as i32);
    if last_panel_stats.1 != Some(hp_pair) {
        last_panel_stats.1 = Some(hp_pair);
        let hp_str = format!("{}/{}", hp_pair.0, hp_pair.1);
        for mut txt in &mut hp_q {
            if txt.0 != hp_str {
                txt.0 = hp_str.clone();
            }
        }
    }

    let st_pair = (st_cur.round() as i32, st_max.round() as i32);
    if last_panel_stats.2 != Some(st_pair) {
        last_panel_stats.2 = Some(st_pair);
        let stam_str = format!("{}/{}", st_pair.0, st_pair.1);
        for mut txt in &mut stam_q {
            if txt.0 != stam_str {
                txt.0 = stam_str.clone();
            }
        }
    }

    let total_def = attrs.defense
        + player_inv
            .as_ref()
            .map_or(0, |inv| inv.total_armor_defense().round() as u32);
    let spd_pct = (attrs.move_speed_multiplier * 100.0).round() as i32;
    if last_panel_stats.3 != Some((total_def, spd_pct)) {
        last_panel_stats.3 = Some((total_def, spd_pct));
        let def_str = format!("{}", total_def);
        for mut txt in &mut def_q {
            if txt.0 != def_str {
                txt.0 = def_str.clone();
            }
        }

        let spd_str = format!("{spd_pct}%");
        for mut txt in &mut spd_q {
            if txt.0 != spd_str {
                txt.0 = spd_str.clone();
            }
        }
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn spawn_inventory_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    kit: Res<crate::menu::theme::DarkFantasyUiKit>,
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    icons: Res<BlockIcons>,
    mut tab_state: ResMut<InventoryTab>,
    mut last_was_creative: Local<Option<bool>>,
    game_mode: Option<Res<crate::player::GameMode>>,
    active_cat: Res<ActiveCreativeCategory>,
    scroll_state: Res<InventoryScrollState>,
    search_query: Res<CreativeSearchQuery>,
    (app_font, loc, local_config, appearance, selected_subrace): (
        Option<Res<AppFont>>,
        Option<Res<crate::core::Localization>>,
        Option<Res<crate::core::LocalConfig>>,
        Option<Res<crate::player::CharacterAppearance>>,
        Option<Res<crate::player::SelectedSubrace>>,
    ),
) {
    let is_creative = game_mode.is_none_or(|m| *m == crate::player::GameMode::Creative);
    if !is_creative {
        *tab_state = InventoryTab::Player;
        *last_was_creative = Some(false);
    } else if *last_was_creative != Some(true) {
        // First time opening Inventory in Creative mode (or just switched from Survival): open Creative catalog
        *tab_state = InventoryTab::Creative;
        *last_was_creative = Some(true);
    }
    // Otherwise in Creative mode, preserve whichever tab (Creative or Player) the user last left open!
    let dimming_alpha = local_config
        .as_ref()
        .map_or(0.75, |s| s.background_dimming.alpha());
    build_inventory_ui(
        &mut commands,
        &asset_server,
        &kit,
        &hotbar,
        &player_inv,
        &icons,
        *tab_state,
        is_creative,
        active_cat.0,
        &scroll_state,
        &search_query,
        app_font.as_ref().map(|f| f.source()),
        loc.as_deref(),
        dimming_alpha,
        appearance.as_deref(),
        selected_subrace.as_deref(),
    );
}

pub(super) fn despawn_inventory_menu(
    mut commands: Commands,
    query: Query<Entity, With<InventoryMenuRoot>>,
    mut preview_cam_q: Query<&mut Camera, With<InvCharPreviewCamera>>,
    mut held_item: ResMut<HeldInventoryItem>,
    mut player_inv: ResMut<PlayerInventory>,
    mut hotbar: ResMut<Hotbar>,
    selected_voxel: Option<ResMut<crate::gameplay::SelectedVoxel>>,
) {
    for mut cam in &mut preview_cam_q {
        cam.is_active = false;
    }
    if let Some(held) = held_item.voxel.take() {
        let count = held_item.count.max(1);
        let dur = held_item.durability.take();
        held_item.count = 0;
        let rem = player_inv.add_item_stack_with_durability(held, count, dur);
        if rem > 0 {
            let rem2 = if dur.is_some() {
                rem
            } else {
                hotbar.try_stack_existing(held, rem)
            };
            if rem2 > 0 {
                hotbar.add_to_empty_with_durability(held, rem2, dur);
            }
        }
    }
    if let Some(mut sel) = selected_voxel {
        sel.0 = hotbar.slots[hotbar.active_slot];
    }
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
