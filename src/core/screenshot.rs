use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    text::FontSize,
};

use crate::{
    core::{
        AppFont, ControlSettings, FontSource, InputAction, LocalConfig, Localization,
        text_shadow_default,
    },
    menu::{MenuState, theme::palette},
};

/// Resolves the external screenshots directory (`Pictures/VoxelEngine`) and creates it if needed.
pub fn screenshots_dir() -> PathBuf {
    static DIR_ENSURED: std::sync::Once = std::sync::Once::new();
    let base = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .map(|home| home.join("Pictures").join("VoxelEngine"))
        .unwrap_or_else(|| PathBuf::from("screenshots"));
    DIR_ENSURED.call_once(|| {
        let _ = std::fs::create_dir_all(&base);
    });
    base
}

/// Lists all `.png` screenshots inside `screenshots_dir()` sorted newest-first.
pub fn list_screenshots() -> Vec<PathBuf> {
    let dir = screenshots_dir();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
        })
        .collect();
    files.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
    files
}

/// Opens the external screenshots directory in the OS file explorer.
pub fn open_screenshots_folder() {
    let dir = screenshots_dir();
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer").arg(&dir).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(&dir).spawn();
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(&dir).spawn();
    }
}

/// Generates a unique timestamped filename (`VoxelEngine_YYYY-MM-DD_HH-MM-SS.png`) inside `screenshots_dir()`.
fn next_screenshot_path() -> PathBuf {
    let dir = screenshots_dir();
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());

    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    let base_name = format!(
        "VoxelEngine_{year:04}-{m:02}-{d:02}_{hour:02}-{minute:02}-{second:02}"
    );
    let candidate = dir.join(format!("{base_name}.png"));
    if !candidate.exists() {
        return candidate;
    }
    for suffix in 1..1000u32 {
        let numbered = dir.join(format!("{base_name}_{suffix:02}.png"));
        if !numbered.exists() {
            return numbered;
        }
    }
    candidate
}

#[derive(Resource, Default)]
struct ScreenshotCaptureState {
    phase: CapturePhase,
    /// Saved `(entity, original_visibility, original_display)` for root UI nodes hidden during Clean mode.
    saved_ui: Vec<(Entity, Visibility, Display)>,
}

#[derive(Default)]
enum CapturePhase {
    #[default]
    Idle,
    /// Hiding HUD in PostUpdate for 1 frame before spawning the Screenshot entity.
    PreparingClean { path: PathBuf },
    /// Screenshot entity spawned this frame; keep HUD hidden in PostUpdate during render, then restore next frame.
    CapturingClean { path: PathBuf, frames_left: u8 },
    /// Full/Menu screenshot spawned; wait 1 frame before showing shutter flash & toast so neither appears in the image.
    AfterFullCapture { path: PathBuf, frames_left: u8 },
}

#[derive(Component)]
struct ScreenshotToastRoot {
    timer: f32,
}

#[derive(Component)]
struct ScreenshotFlashOverlay {
    age: f32,
    duration: f32,
}

pub struct ScreenshotPlugin;

impl Plugin for ScreenshotPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ScreenshotCaptureState>()
            .add_systems(
                Update,
                (
                    handle_screenshot_capture,
                    update_screenshot_toast,
                    update_screenshot_flash,
                ),
            )
            // Runs in PostUpdate strictly BEFORE VisibilityPropagate and UiSystems::Layout
            // so NO Update HUD system can re-show HUD and ALL children inherit Hidden / Display::None!
            .add_systems(
                PostUpdate,
                enforce_clean_screenshot_hide_hud
                    .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate)
                    .before(bevy::ui::UiSystems::Layout),
            );
    }
}

fn handle_screenshot_capture(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    controls: Res<ControlSettings>,
    local_config: Option<Res<LocalConfig>>,
    menu_state: Option<Res<State<MenuState>>>,
    mut state: ResMut<ScreenshotCaptureState>,
    mut root_ui_query: Query<
        (&mut Visibility, &mut Node),
        (
            Without<ChildOf>,
            Without<crate::core::render_scale::RenderScaleBackgroundNode>,
        ),
    >,
    existing_toasts: Query<Entity, With<ScreenshotToastRoot>>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<Localization>>,
) {
    let phase = std::mem::take(&mut state.phase);
    match phase {
        CapturePhase::Idle => {
            if !controls.is_action_just_pressed(InputAction::Screenshot, &keyboard, &mouse) {
                return;
            }
            // Clear any previous toast so it never leaks into a rapid follow-up screenshot
            for e in &existing_toasts {
                commands.entity(e).despawn();
            }

            let path = next_screenshot_path();
            let in_gameplay = menu_state
                .as_ref()
                .is_some_and(|s| *s.get() == MenuState::None);
            let mode = local_config
                .as_ref()
                .map_or(crate::core::ScreenshotMode::Clean, |c| c.screenshot_mode);

            if in_gameplay && mode == crate::core::ScreenshotMode::Clean {
                state.saved_ui.clear();
                state.phase = CapturePhase::PreparingClean { path };
            } else {
                commands
                    .spawn(Screenshot::primary_window())
                    .observe(save_to_disk(path.clone()));
                state.phase = CapturePhase::AfterFullCapture {
                    path,
                    frames_left: 1,
                };
            }
        }
        CapturePhase::PreparingClean { path } => {
            // HUD was hidden in PostUpdate last frame and remains hidden in PostUpdate this frame
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path.clone()));
            state.phase = CapturePhase::CapturingClean {
                path,
                frames_left: 2,
            };
        }
        CapturePhase::CapturingClean { path, frames_left } => {
            if frames_left > 0 {
                state.phase = CapturePhase::CapturingClean {
                    path,
                    frames_left: frames_left - 1,
                };
            } else {
                for (entity, prev_vis, prev_display) in state.saved_ui.drain(..) {
                    if let Ok((mut vis, mut node)) = root_ui_query.get_mut(entity) {
                        *vis = prev_vis;
                        node.display = prev_display;
                    }
                }
                spawn_shutter_flash(&mut commands);
                spawn_screenshot_toast(&mut commands, &path, app_font.as_deref(), loc.as_deref());
                state.phase = CapturePhase::Idle;
            }
        }
        CapturePhase::AfterFullCapture { path, frames_left } => {
            if frames_left > 0 {
                state.phase = CapturePhase::AfterFullCapture {
                    path,
                    frames_left: frames_left - 1,
                };
            } else {
                spawn_shutter_flash(&mut commands);
                spawn_screenshot_toast(&mut commands, &path, app_font.as_deref(), loc.as_deref());
                state.phase = CapturePhase::Idle;
            }
        }
    }
}

/// Runs in `PostUpdate` strictly BEFORE `VisibilityPropagate` and `UiSystems::Layout`
/// to guarantee 100% of gameplay HUD root nodes (excluding `RenderScaleBackgroundNode`)
/// are completely hidden during Clean screenshot capture frames.
fn enforce_clean_screenshot_hide_hud(
    mut state: ResMut<ScreenshotCaptureState>,
    mut root_ui_query: Query<
        (Entity, &mut Visibility, &mut Node),
        (
            Without<ChildOf>,
            Without<crate::core::render_scale::RenderScaleBackgroundNode>,
        ),
    >,
) {
    let hiding = matches!(
        state.phase,
        CapturePhase::PreparingClean { .. } | CapturePhase::CapturingClean { .. }
    );
    if !hiding {
        return;
    }

    for (entity, mut vis, mut node) in &mut root_ui_query {
        if *vis != Visibility::Hidden || node.display != Display::None {
            if !state.saved_ui.iter().any(|(e, _, _)| *e == entity) {
                state.saved_ui.push((entity, *vis, node.display));
            }
            *vis = Visibility::Hidden;
            node.display = Display::None;
        }
    }
}

fn spawn_shutter_flash(commands: &mut Commands) {
    commands.spawn((
        ScreenshotFlashOverlay {
            age: 0.0,
            duration: 0.24,
        },
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            bottom: Val::Px(0.0),
            border: UiRect::all(Val::Px(6.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.42)),
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.85)),
        bevy::picking::Pickable::IGNORE,
        ZIndex(180),
    ));
}

fn update_screenshot_flash(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut ScreenshotFlashOverlay, &mut BackgroundColor, &mut BorderColor)>,
) {
    let dt = time.delta_secs();
    for (entity, mut flash, mut bg, mut border) in &mut query {
        flash.age += dt;
        if flash.age >= flash.duration {
            commands.entity(entity).despawn();
        } else {
            let t = 1.0 - (flash.age / flash.duration).clamp(0.0, 1.0);
            let ease = t * t;
            bg.0 = Color::srgba(1.0, 1.0, 1.0, 0.42 * ease);
            *border = BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.85 * ease));
        }
    }
}

fn spawn_screenshot_toast(
    commands: &mut Commands,
    path: &Path,
    app_font: Option<&AppFont>,
    loc: Option<&Localization>,
) {
    let label = loc.map_or("Screenshot Saved", |l| l.t("screenshot.toast.saved"));
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("screenshot.png");
    let font = app_font
        .map(|f| FontSource::from(f.handle.clone()))
        .unwrap_or_default();

    // Centered horizontally near top-center (below top menu bar, well clear of minimap & crosshair)
    commands
        .spawn((
            ScreenshotToastRoot { timer: 2.4 },
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(68.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            bevy::picking::Pickable::IGNORE,
            ZIndex(200),
        ))
        .with_children(|wrapper| {
            wrapper
                .spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(9.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(2.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.07, 0.095, 0.92)),
                    BorderColor::all(palette::PANEL_BORDER),
                ))
                .with_children(|pill| {
                    pill.spawn((
                        Text::new(label),
                        TextFont {
                            font: font.clone(),
                            font_size: FontSize::Px(15.0),
                            ..default()
                        },
                        TextColor(palette::ACCENT_LINE),
                        text_shadow_default(),
                    ));
                    pill.spawn((
                        Text::new(filename.to_string()),
                        TextFont {
                            font,
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(palette::TEXT_MUTED),
                    ));
                });
        });
}

fn update_screenshot_toast(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut ScreenshotToastRoot)>,
) {
    let dt = time.delta_secs();
    for (entity, mut toast) in &mut query {
        toast.timer -= dt;
        if toast.timer <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
