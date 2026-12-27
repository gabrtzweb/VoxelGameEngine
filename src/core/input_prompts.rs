use bevy::{picking::Pickable, prelude::*};

use super::controls::{ControlSettings, InputAction, InputBinding};

const KBM_TILEMAP_PATH: &str = "textures/interfaces/icons/ui/inputs_kbm.png";
const XBOX_TILEMAP_PATH: &str = "textures/interfaces/icons/ui/inputs_xbox.png";
const KBM_COLS: u32 = 17;
const KBM_ROWS: u32 = 9;
const XBOX_COLS: u32 = 9;
const XBOX_ROWS: u32 = 5;
const TILE_SIZE: u32 = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputPromptStyle {
    #[default]
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputPromptDevice {
    #[default]
    KeyboardMouse,
    Gamepad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputPromptTiles {
    Single(usize),
    Wide(usize, usize),
}

#[derive(Resource, Clone)]
pub struct InputPromptAtlas {
    pub texture: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub xbox_texture: Handle<Image>,
    pub xbox_layout: Handle<TextureAtlasLayout>,
    pub style: InputPromptStyle,
    pub device: InputPromptDevice,
}

impl InputPromptAtlas {
    #[inline]
    const fn idx(col: usize, row: usize) -> usize {
        row * (KBM_COLS as usize) + col
    }

    pub fn tiles_for_key(&self, key: KeyCode) -> InputPromptTiles {
        match key {
            // Function row (row 0)
            KeyCode::Escape => InputPromptTiles::Single(Self::idx(0, 0)),
            KeyCode::F1 => InputPromptTiles::Single(Self::idx(1, 0)),
            KeyCode::F2 => InputPromptTiles::Single(Self::idx(2, 0)),
            KeyCode::F3 => InputPromptTiles::Single(Self::idx(3, 0)),
            KeyCode::F4 => InputPromptTiles::Single(Self::idx(4, 0)),
            KeyCode::F5 => InputPromptTiles::Single(Self::idx(5, 0)),
            KeyCode::F6 => InputPromptTiles::Single(Self::idx(6, 0)),
            KeyCode::F7 => InputPromptTiles::Single(Self::idx(7, 0)),
            KeyCode::F8 => InputPromptTiles::Single(Self::idx(8, 0)),
            KeyCode::F9 => InputPromptTiles::Single(Self::idx(9, 0)),
            KeyCode::F10 => InputPromptTiles::Single(Self::idx(10, 0)),
            KeyCode::F11 => InputPromptTiles::Single(Self::idx(11, 0)),
            KeyCode::F12 => InputPromptTiles::Single(Self::idx(12, 0)),
            KeyCode::Backquote => InputPromptTiles::Single(Self::idx(13, 0)),

            // Number row (row 1)
            KeyCode::Digit1 | KeyCode::Numpad1 => InputPromptTiles::Single(Self::idx(0, 1)),
            KeyCode::Digit2 | KeyCode::Numpad2 => InputPromptTiles::Single(Self::idx(1, 1)),
            KeyCode::Digit3 | KeyCode::Numpad3 => InputPromptTiles::Single(Self::idx(2, 1)),
            KeyCode::Digit4 | KeyCode::Numpad4 => InputPromptTiles::Single(Self::idx(3, 1)),
            KeyCode::Digit5 | KeyCode::Numpad5 => InputPromptTiles::Single(Self::idx(4, 1)),
            KeyCode::Digit6 | KeyCode::Numpad6 => InputPromptTiles::Single(Self::idx(5, 1)),
            KeyCode::Digit7 | KeyCode::Numpad7 => InputPromptTiles::Single(Self::idx(6, 1)),
            KeyCode::Digit8 | KeyCode::Numpad8 => InputPromptTiles::Single(Self::idx(7, 1)),
            KeyCode::Digit9 | KeyCode::Numpad9 => InputPromptTiles::Single(Self::idx(8, 1)),
            KeyCode::Digit0 | KeyCode::Numpad0 => InputPromptTiles::Single(Self::idx(9, 1)),
            KeyCode::Minus | KeyCode::NumpadSubtract => InputPromptTiles::Single(Self::idx(10, 1)),
            KeyCode::NumpadAdd => InputPromptTiles::Single(Self::idx(11, 1)),
            KeyCode::Equal => InputPromptTiles::Single(Self::idx(12, 1)),
            KeyCode::Backspace => InputPromptTiles::Wide(Self::idx(15, 1), Self::idx(16, 1)),

            // QWERTY row (row 2)
            KeyCode::KeyQ => InputPromptTiles::Single(Self::idx(0, 2)),
            KeyCode::KeyW => InputPromptTiles::Single(Self::idx(1, 2)),
            KeyCode::KeyE => InputPromptTiles::Single(Self::idx(2, 2)),
            KeyCode::KeyR => InputPromptTiles::Single(Self::idx(3, 2)),
            KeyCode::KeyT => InputPromptTiles::Single(Self::idx(4, 2)),
            KeyCode::KeyY => InputPromptTiles::Single(Self::idx(5, 2)),
            KeyCode::KeyU => InputPromptTiles::Single(Self::idx(6, 2)),
            KeyCode::KeyI => InputPromptTiles::Single(Self::idx(7, 2)),
            KeyCode::KeyO => InputPromptTiles::Single(Self::idx(8, 2)),
            KeyCode::KeyP => InputPromptTiles::Single(Self::idx(9, 2)),
            KeyCode::BracketLeft => InputPromptTiles::Single(Self::idx(10, 2)),
            KeyCode::BracketRight => InputPromptTiles::Single(Self::idx(11, 2)),
            KeyCode::Backslash => InputPromptTiles::Single(Self::idx(14, 2)),

            // ASDF row (row 3)
            KeyCode::KeyA => InputPromptTiles::Single(Self::idx(1, 3)),
            KeyCode::KeyS => InputPromptTiles::Single(Self::idx(2, 3)),
            KeyCode::KeyD => InputPromptTiles::Single(Self::idx(3, 3)),
            KeyCode::KeyF => InputPromptTiles::Single(Self::idx(4, 3)),
            KeyCode::KeyG => InputPromptTiles::Single(Self::idx(5, 3)),
            KeyCode::KeyH => InputPromptTiles::Single(Self::idx(6, 3)),
            KeyCode::KeyJ => InputPromptTiles::Single(Self::idx(7, 3)),
            KeyCode::KeyK => InputPromptTiles::Single(Self::idx(8, 3)),
            KeyCode::KeyL => InputPromptTiles::Single(Self::idx(9, 3)),
            KeyCode::Quote => InputPromptTiles::Single(Self::idx(10, 3)),
            KeyCode::Semicolon => InputPromptTiles::Single(Self::idx(13, 3)),
            KeyCode::NumpadMultiply => InputPromptTiles::Single(Self::idx(14, 3)),
            KeyCode::Enter | KeyCode::NumpadEnter => {
                InputPromptTiles::Wide(Self::idx(15, 3), Self::idx(16, 3))
            }

            // ZXCV + Arrows row (row 4)
            KeyCode::Space => InputPromptTiles::Single(Self::idx(0, 4)),
            KeyCode::KeyZ => InputPromptTiles::Single(Self::idx(2, 4)),
            KeyCode::KeyX => InputPromptTiles::Single(Self::idx(3, 4)),
            KeyCode::KeyC => InputPromptTiles::Single(Self::idx(4, 4)),
            KeyCode::KeyV => InputPromptTiles::Single(Self::idx(5, 4)),
            KeyCode::KeyB => InputPromptTiles::Single(Self::idx(6, 4)),
            KeyCode::KeyN => InputPromptTiles::Single(Self::idx(7, 4)),
            KeyCode::KeyM => InputPromptTiles::Single(Self::idx(8, 4)),
            KeyCode::Comma => InputPromptTiles::Single(Self::idx(10, 6)),
            KeyCode::Period => InputPromptTiles::Single(Self::idx(10, 5)),
            KeyCode::Slash | KeyCode::NumpadDivide => InputPromptTiles::Single(Self::idx(12, 4)),
            KeyCode::ArrowUp => InputPromptTiles::Single(Self::idx(13, 4)),
            KeyCode::ArrowRight => InputPromptTiles::Single(Self::idx(14, 4)),
            KeyCode::ArrowDown => InputPromptTiles::Single(Self::idx(15, 4)),
            KeyCode::ArrowLeft => InputPromptTiles::Single(Self::idx(16, 4)),

            // Wide modifier & navigation keys (rows 5..=7)
            KeyCode::AltLeft | KeyCode::AltRight => {
                InputPromptTiles::Wide(Self::idx(0, 5), Self::idx(1, 5))
            }
            KeyCode::Tab => InputPromptTiles::Wide(Self::idx(2, 5), Self::idx(3, 5)),
            KeyCode::Delete => InputPromptTiles::Wide(Self::idx(4, 5), Self::idx(5, 5)),
            KeyCode::End => InputPromptTiles::Wide(Self::idx(6, 5), Self::idx(7, 5)),
            KeyCode::NumLock => InputPromptTiles::Wide(Self::idx(8, 5), Self::idx(9, 5)),

            KeyCode::ControlLeft | KeyCode::ControlRight => {
                InputPromptTiles::Wide(Self::idx(0, 6), Self::idx(1, 6))
            }
            KeyCode::CapsLock => InputPromptTiles::Wide(Self::idx(2, 6), Self::idx(3, 6)),
            KeyCode::Home => InputPromptTiles::Wide(Self::idx(4, 6), Self::idx(5, 6)),
            KeyCode::PageUp => InputPromptTiles::Wide(Self::idx(6, 6), Self::idx(7, 6)),
            KeyCode::PageDown => InputPromptTiles::Wide(Self::idx(8, 6), Self::idx(9, 6)),

            KeyCode::ShiftLeft | KeyCode::ShiftRight => {
                InputPromptTiles::Wide(Self::idx(0, 7), Self::idx(1, 7))
            }
            KeyCode::Insert => InputPromptTiles::Wide(Self::idx(2, 7), Self::idx(3, 7)),
            KeyCode::PrintScreen => InputPromptTiles::Wide(Self::idx(4, 7), Self::idx(5, 7)),
            KeyCode::ScrollLock => InputPromptTiles::Wide(Self::idx(6, 7), Self::idx(7, 7)),
            KeyCode::Pause => InputPromptTiles::Wide(Self::idx(8, 7), Self::idx(9, 7)),

            // Blank light keycap fallback
            _ => InputPromptTiles::Single(Self::idx(12, 6)),
        }
    }

    pub fn tiles_for_mouse(&self, button: MouseButton) -> InputPromptTiles {
        let col = match button {
            MouseButton::Left => 1,
            MouseButton::Right => 2,
            MouseButton::Middle => 3,
            _ => 0,
        };
        InputPromptTiles::Single(Self::idx(col, 8))
    }

    pub fn tiles_for_mouse_scroll(&self) -> InputPromptTiles {
        InputPromptTiles::Single(Self::idx(6, 8))
    }

    pub fn tiles_for_binding(&self, binding: InputBinding) -> InputPromptTiles {
        match binding {
            InputBinding::Key(key) => self.tiles_for_key(key),
            InputBinding::Mouse(btn) => self.tiles_for_mouse(btn),
        }
    }

    pub fn tiles_for_action(
        &self,
        action: InputAction,
        controls: Option<&ControlSettings>,
    ) -> InputPromptTiles {
        let binding = controls.map_or_else(
            || ControlSettings::default_binding(action),
            |c| c.get_binding(action),
        );
        self.tiles_for_binding(binding)
    }

    pub fn tiles_for_prompt(
        &self,
        prompt: DynamicInputPrompt,
        controls: Option<&ControlSettings>,
    ) -> InputPromptTiles {
        match prompt {
            DynamicInputPrompt::Action(action) => self.tiles_for_action(action, controls),
            DynamicInputPrompt::Key(key) => self.tiles_for_key(key),
            DynamicInputPrompt::Mouse(btn) => self.tiles_for_mouse(btn),
            DynamicInputPrompt::MouseScroll => self.tiles_for_mouse_scroll(),
        }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicInputPrompt {
    Action(InputAction),
    Key(KeyCode),
    Mouse(MouseButton),
    MouseScroll,
}

#[derive(Component)]
struct InputPromptPrimaryTile;

#[derive(Component)]
struct InputPromptSecondaryTile;

pub fn spawn_input_prompt(
    parent: &mut ChildSpawnerCommands,
    atlas: &InputPromptAtlas,
    prompt: DynamicInputPrompt,
    controls: Option<&ControlSettings>,
    tile_px: f32,
) {
    let tiles = atlas.tiles_for_prompt(prompt, controls);
    let (primary_idx, secondary_idx) = match tiles {
        InputPromptTiles::Single(i) => (i, None),
        InputPromptTiles::Wide(a, b) => (a, Some(b)),
    };

    parent
        .spawn((
            prompt,
            Pickable::IGNORE,
            Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(0.0),
                ..default()
            },
        ))
        .with_children(|row| {
            row.spawn((
                InputPromptPrimaryTile,
                Pickable::IGNORE,
                ImageNode::from_atlas_image(
                    atlas.texture.clone(),
                    TextureAtlas {
                        layout: atlas.layout.clone(),
                        index: primary_idx,
                    },
                ),
                Node {
                    width: px(tile_px),
                    height: px(tile_px),
                    ..default()
                },
            ));

            row.spawn((
                InputPromptSecondaryTile,
                Pickable::IGNORE,
                ImageNode::from_atlas_image(
                    atlas.texture.clone(),
                    TextureAtlas {
                        layout: atlas.layout.clone(),
                        index: secondary_idx.unwrap_or(primary_idx),
                    },
                ),
                Node {
                    width: px(tile_px),
                    height: px(tile_px),
                    display: if secondary_idx.is_some() {
                        Display::Flex
                    } else {
                        Display::None
                    },
                    ..default()
                },
            ));
        });
}

pub struct InputPromptsPlugin;

impl Plugin for InputPromptsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, setup_input_prompt_atlas)
            .add_systems(Update, sync_dynamic_input_prompts);
    }
}

fn setup_input_prompt_atlas(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let texture = asset_server
        .load_builder()
        .with_settings(|s: &mut bevy::image::ImageLoaderSettings| {
            s.sampler = bevy::image::ImageSampler::linear();
        })
        .load(KBM_TILEMAP_PATH);
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(TILE_SIZE),
        KBM_COLS,
        KBM_ROWS,
        None,
        None,
    ));

    let xbox_texture = asset_server
        .load_builder()
        .with_settings(|s: &mut bevy::image::ImageLoaderSettings| {
            s.sampler = bevy::image::ImageSampler::linear();
        })
        .load(XBOX_TILEMAP_PATH);
    let xbox_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(TILE_SIZE),
        XBOX_COLS,
        XBOX_ROWS,
        None,
        None,
    ));

    commands.insert_resource(InputPromptAtlas {
        texture,
        layout,
        xbox_texture,
        xbox_layout,
        style: InputPromptStyle::Light,
        device: InputPromptDevice::KeyboardMouse,
    });
}

fn sync_dynamic_input_prompts(
    atlas: Option<Res<InputPromptAtlas>>,
    controls: Option<Res<ControlSettings>>,
    prompt_q: Query<(&DynamicInputPrompt, &Children)>,
    mut primary_q: Query<
        &mut ImageNode,
        (
            With<InputPromptPrimaryTile>,
            Without<InputPromptSecondaryTile>,
        ),
    >,
    mut secondary_q: Query<
        (&mut ImageNode, &mut Node),
        (
            With<InputPromptSecondaryTile>,
            Without<InputPromptPrimaryTile>,
        ),
    >,
) {
    let Some(atlas) = atlas else {
        return;
    };
    let controls_changed = controls.as_ref().is_some_and(|c| c.is_changed());
    if !controls_changed && !atlas.is_changed() {
        return;
    }

    for (&prompt, children) in &prompt_q {
        let tiles = atlas.tiles_for_prompt(prompt, controls.as_deref());
        let (primary_idx, secondary_idx) = match tiles {
            InputPromptTiles::Single(i) => (i, None),
            InputPromptTiles::Wide(a, b) => (a, Some(b)),
        };

        for child in children.iter() {
            if let Ok(mut img) = primary_q.get_mut(child)
                && let Some(ref mut ta) = img.texture_atlas
                && ta.index != primary_idx
            {
                ta.index = primary_idx;
            }
            if let Ok((mut img, mut node)) = secondary_q.get_mut(child) {
                if let Some(sec_idx) = secondary_idx {
                    if let Some(ref mut ta) = img.texture_atlas
                        && ta.index != sec_idx
                    {
                        ta.index = sec_idx;
                    }
                    if node.display != Display::Flex {
                        node.display = Display::Flex;
                    }
                } else if node.display != Display::None {
                    node.display = Display::None;
                }
            }
        }
    }
}
