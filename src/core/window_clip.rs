use bevy::{prelude::*, window::PrimaryWindow};

use crate::menu::{GameSettings, MenuState, ScreenMode};

#[cfg(target_os = "windows")]
pub fn confine_mouse_to_window(enable: bool, target_hwnd: Option<*mut core::ffi::c_void>) {
    #[repr(C)]
    struct WinRect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct WinPoint {
        x: i32,
        y: i32,
    }

    unsafe extern "system" {
        fn ClipCursor(lpRect: *const WinRect) -> i32;
        fn GetClientRect(hWnd: *mut core::ffi::c_void, lpRect: *mut WinRect) -> i32;
        fn ClientToScreen(hWnd: *mut core::ffi::c_void, lpPoint: *mut WinPoint) -> i32;
        fn GetForegroundWindow() -> *mut core::ffi::c_void;
    }

    unsafe {
        if !enable {
            ClipCursor(std::ptr::null());
            return;
        }

        let hwnd = target_hwnd.unwrap_or_else(|| GetForegroundWindow());
        if hwnd.is_null() {
            return;
        }

        let mut rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };

        if GetClientRect(hwnd, &mut rect) == 0 {
            return;
        }

        let mut top_left = WinPoint {
            x: rect.left,
            y: rect.top,
        };

        let mut bottom_right = WinPoint {
            x: rect.right,
            y: rect.bottom,
        };

        ClientToScreen(hwnd, &mut top_left);
        ClientToScreen(hwnd, &mut bottom_right);

        let screen_rect = WinRect {
            left: top_left.x,
            top: top_left.y,
            right: bottom_right.x,
            bottom: bottom_right.y,
        };

        ClipCursor(&screen_rect);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn confine_mouse_to_window(_enable: bool, _target_hwnd: Option<*mut core::ffi::c_void>) {}

#[cfg(target_os = "windows")]
fn primary_window_hwnd(
    entity: Entity,
    winit_windows: Option<&bevy::winit::WinitWindows>,
) -> Option<*mut core::ffi::c_void> {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let win = winit_windows?.get_window(entity)?;
    let handle = win.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as *mut core::ffi::c_void),
        _ => None,
    }
}

#[cfg(not(target_os = "windows"))]
fn primary_window_hwnd(
    _entity: Entity,
    _winit_windows: Option<&bevy::winit::WinitWindows>,
) -> Option<*mut core::ffi::c_void> {
    None
}

/// System monitoring window focus and screen mode to trap/confine cursor within the screen.
#[allow(clippy::type_complexity)]
pub fn manage_cursor_confinement(
    window_query: Query<(Entity, &Window), With<PrimaryWindow>>,
    winit_windows: Option<NonSend<bevy::winit::WinitWindows>>,
    game_settings: Option<Res<GameSettings>>,
    menu_state: Option<Res<State<MenuState>>>,
    inspector: Option<Res<crate::player::InspectorInteraction>>,
    mut resized: MessageReader<bevy::window::WindowResized>,
    mut moved: MessageReader<bevy::window::WindowMoved>,
    mut last_state: Local<Option<(bool, usize, IVec2, UVec2)>>,
) {
    let geometry_event = !resized.is_empty() || !moved.is_empty();
    resized.clear();
    moved.clear();

    let Ok((window_entity, window)) = window_query.single() else {
        if last_state.as_ref().is_none_or(|s| s.0) {
            confine_mouse_to_window(false, None);
            *last_state = Some((false, 0, IVec2::ZERO, UVec2::ZERO));
        }
        return;
    };

    if !window.focused {
        if last_state.as_ref().is_none_or(|s| s.0) {
            confine_mouse_to_window(false, None);
            *last_state = Some((false, 0, IVec2::ZERO, UVec2::ZERO));
        }
        return;
    }

    let is_inspector = inspector.as_ref().is_some_and(|i| i.active);

    let confine_in_menus = game_settings.as_ref().is_some_and(|s| {
        s.screen_mode == ScreenMode::ExclusiveFullscreen
            || (s.screen_mode == ScreenMode::BorderlessFullscreen && s.mouse_lock_borderless)
    });

    // Confine mouse in menus only for Exclusive Fullscreen or Borderless when Mouse Lock is ON.
    // During active gameplay (MenuState::None), always confine so FPS mouse-look doesn't escape.
    let is_gameplay = menu_state
        .as_ref()
        .is_some_and(|m| *m.get() == MenuState::None)
        && !is_inspector;

    let enable = (confine_in_menus && !is_inspector) || is_gameplay;
    let hwnd = if enable {
        primary_window_hwnd(window_entity, winit_windows.as_deref())
    } else {
        None
    };
    let hwnd_key = hwnd.map_or(0, |p| p as usize);
    let pos_key = match window.position {
        bevy::window::WindowPosition::At(p) => p,
        _ => IVec2::MIN,
    };
    let size_key = window.physical_size();
    let current = (enable, hwnd_key, pos_key, size_key);

    if !geometry_event && last_state.as_ref() == Some(&current) {
        return;
    }

    confine_mouse_to_window(enable, hwnd);
    *last_state = Some(current);
}

pub struct WindowClipPlugin;

impl Plugin for WindowClipPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, manage_cursor_confinement);
    }
}
