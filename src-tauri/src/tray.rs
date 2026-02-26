//! System tray icon management.
//!
//! This module handles the creation and management of the system tray icon,
//! including the context menu and tray icon events.

use tauri::{Emitter, Manager, image::Image, menu::{Menu, MenuItem}, tray::{TrayIconBuilder, TrayIconEvent}};

/// Setup the system tray icon with menu.
///
/// Creates a tray icon with a context menu containing options to:
/// - Toggle braille mode
/// - Open settings
/// - Quit the application
pub fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Create tray menu items
    let toggle_item = MenuItem::with_id(
        app,
        "toggle",
        "Enable Braille Mode",
        true,
        None::<&str>,
    )?;

    let settings_item = MenuItem::with_id(
        app,
        "settings",
        "Settings...",
        true,
        None::<&str>,
    )?;

    let quit_item = MenuItem::with_id(
        app,
        "quit",
        "Quit",
        true,
        None::<&str>,
    )?;

    // Create the menu (no separator in new API)
    let menu = Menu::with_items(
        app,
        &[&toggle_item, &settings_item, &quit_item],
    )?;

    // Load icon from bytes
    let icon_bytes = include_bytes!("../icons/32x32.png");
    // For now, use a simple approach - load PNG dimensions
    // PNG is 32x32, we'll create an Image from the bytes
    let icon = Image::new(icon_bytes, 32, 32);

    // Create the tray icon
    let _tray = TrayIconBuilder::new()
        .icon(icon)
        .menu(&menu)
        .tooltip("Perkins Brailler Simulator")
        .on_tray_icon_event(|tray, event| {
            handle_tray_event(tray, event);
        })
        .build(app)?;

    Ok(())
}

/// Handle tray icon events.
fn handle_tray_event(tray: &tauri::tray::TrayIcon, event: TrayIconEvent) {
    let app = tray.app_handle();

    match event {
        TrayIconEvent::Click {
            button: tauri::tray::MouseButton::Left,
            button_state: tauri::tray::MouseButtonState::Up,
            ..
        } => {
            // Show and focus the main window on left click
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        TrayIconEvent::DoubleClick {
            button: tauri::tray::MouseButton::Left,
            ..
        } => {
            // Toggle braille mode on double click
            // This will be handled by emitting an event to the main window
            let _ = app.emit("toggle-braille-mode", ());
        }
        TrayIconEvent::Click {
            button: tauri::tray::MouseButton::Right,
            ..
        } => {
            // Show menu on right click (this is the default behavior)
        }
        _ => {}
    }
}
