use std::{cell::RefCell, process::Command};

use auto_launch::AutoLaunchBuilder;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

pub const ICON_PNG: &[u8] = include_bytes!("../assets/icons/icon.png");

// tray-icon is !Send (Rc/RefCell inside); all tray access stays on the main thread.
thread_local! {
    static TRAY: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
}

/// Decode the embedded PNG icon to RGBA pixels.
pub fn icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let mut decoder = png::Decoder::new(ICON_PNG);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let bytes = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => bytes
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => bytes
            .chunks_exact(2)
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Grayscale => bytes.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        _ => return None,
    };
    Some((rgba, info.width, info.height))
}

/// Create the tray icon. Must be called on the main thread before the winit event loop starts.
pub fn create_tray() -> bool {
    let Some((rgba, w, h)) = icon_rgba() else {
        return false;
    };
    let Ok(icon) = Icon::from_rgba(rgba, w, h) else {
        return false;
    };
    let show = MenuItem::with_id("show", "Tampilkan", true, None);
    let quit = MenuItem::with_id("quit", "Keluar", true, None);
    let sep = PredefinedMenuItem::separator();
    let Ok(menu) = Menu::with_items(&[&show, &sep, &quit]) else {
        return false;
    };
    let tray = TrayIconBuilder::new()
        .with_tooltip("PC Power Monitor")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build();
    match tray {
        Ok(t) => {
            TRAY.with(|cell| *cell.borrow_mut() = Some(t));
            true
        }
        Err(_) => false,
    }
}

pub fn set_tray_tooltip(text: &str) {
    TRAY.with(|cell| {
        if let Some(tray) = cell.borrow().as_ref() {
            let _ = tray.set_tooltip(Some(text));
        }
    });
}

pub fn drain_tray_events() -> Vec<TrayAction> {
    let mut out = Vec::new();
    while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
        if let tray_icon::TrayIconEvent::Click {
            button: tray_icon::MouseButton::Left,
            button_state: tray_icon::MouseButtonState::Up,
            ..
        } = ev
        {
            out.push(TrayAction::Toggle);
        }
    }
    while let Ok(ev) = MenuEvent::receiver().try_recv() {
        match ev.id.0.as_str() {
            "show" => out.push(TrayAction::Show),
            "quit" => out.push(TrayAction::Quit),
            _ => {}
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Toggle,
    Show,
    Quit,
}

fn exe_path() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn auto_launch() -> Option<auto_launch::AutoLaunch> {
    let exe = exe_path();
    if exe.is_empty() {
        return None;
    }
    AutoLaunchBuilder::new()
        .set_app_name("PC Power Monitor")
        .set_app_path(&exe)
        .set_args(&["--autostart"])
        .build()
        .ok()
}

pub fn autostart_enabled() -> bool {
    auto_launch().map(|a| a.is_enabled().unwrap_or(false)).unwrap_or(false)
}

pub fn set_autostart(enabled: bool) -> bool {
    let Some(a) = auto_launch() else {
        return false;
    };
    let _ = if enabled { a.enable() } else { a.disable() };
    a.is_enabled().unwrap_or(false)
}

/// Remove the old Tauri autostart entry (identifier `com.harit.pcpower`) if present.
pub fn cleanup_legacy_autostart() {
    use std::os::windows::process::CommandExt;
    let _ = Command::new("reg")
        .args([
            "delete",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            "com.harit.pcpower",
            "/f",
        ])
        .creation_flags(0x08000000)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

pub fn open_url(url: &str) {
    use std::os::windows::process::CommandExt;
    if !url.starts_with("https://") {
        return;
    }
    let _ = Command::new("cmd")
        .args(["/C", "start", "", url])
        .creation_flags(0x08000000)
        .spawn();
}

/// Bring the existing window of the first instance to the front (called by a second instance).
pub fn bring_to_front() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    let mut title: Vec<u16> = "PC Power Monitor".encode_utf16().collect();
    title.push(0);
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }
}
