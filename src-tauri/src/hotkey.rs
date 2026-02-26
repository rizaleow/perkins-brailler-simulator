//! Global shortcut (hotkey) management.
//!
//! This module handles the registration and management of global keyboard
//! shortcuts for toggling braille mode.

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

/// Default hotkey for toggling braille mode.
///
/// - macOS: Cmd+Shift+B
/// - Windows/Linux: Ctrl+Shift+B
pub const DEFAULT_HOTKEY: &str = "CmdOrCtrl+Shift+B";

/// Setup the global hotkey for toggling braille mode.
///
/// Registers a global shortcut that can be pressed even when the
/// application doesn't have focus.
pub fn setup_global_hotkey<F>(app: &tauri::App, handler: F) -> Result<(), Box<dyn std::error::Error>>
where
    F: Fn() + Send + Sync + 'static,
{
    // Create the shortcut
    // The modifiers use CmdOrCtrl which automatically maps to Cmd on macOS
    // and Ctrl on Windows/Linux
    let shortcut = Shortcut::new(
        Some(Modifiers::SHIFT | Modifiers::CONTROL | Modifiers::SUPER),
        Code::KeyB,
    );

    // Register the shortcut with a handler
    let handler = Arc::new(handler);
    app.global_shortcut().on_shortcut(shortcut, move |_app, _shortcut, _event| {
        handler();
    })?;

    // Also register it for activation
    app.global_shortcut().register(shortcut)?;

    Ok(())
}

use std::sync::Arc;
use std::vec::Vec;

/// Register a global shortcut with the given modifiers and key code.
pub fn register_custom_hotkey(
    app: &AppHandle,
    modifiers_str: &str,
    key: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let modifiers = parse_modifiers(modifiers_str);
    let code = parse_key_code(key)?;

    let shortcut = Shortcut::new(modifiers, code);
    app.global_shortcut().register(shortcut)?;

    Ok(())
}

/// Unregister the current global hotkey.
pub fn unregister_hotkey(
    app: &AppHandle,
    modifiers_str: &str,
    key: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let modifiers = parse_modifiers(modifiers_str);
    let code = parse_key_code(key)?;

    let shortcut = Shortcut::new(modifiers, code);
    app.global_shortcut().unregister(shortcut)?;

    Ok(())
}

/// Check if a specific hotkey is currently registered.
pub fn is_hotkey_registered(
    app: &AppHandle,
    modifiers_str: &str,
    key: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    let modifiers = parse_modifiers(modifiers_str);
    let code = parse_key_code(key)?;

    let shortcut = Shortcut::new(modifiers, code);
    Ok(app.global_shortcut().is_registered(shortcut))
}

/// Parse a modifiers string into Modifiers flags.
///
/// Examples: "Ctrl+Shift", "Cmd+Alt", "Shift"
fn parse_modifiers(modifiers_str: &str) -> Option<Modifiers> {
    let mut modifiers = Modifiers::empty();

    for part in modifiers_str.split('+') {
        match part.trim().to_lowercase().as_str() {
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "shift" => modifiers |= Modifiers::SHIFT,
            "alt" | "option" => modifiers |= Modifiers::ALT,
            "meta" | "cmd" | "command" | "super" | "win" => modifiers |= Modifiers::SUPER,
            _ => {}
        }
    }

    if modifiers.is_empty() {
        None
    } else {
        Some(modifiers)
    }
}

/// Parse a key string into a Code.
///
/// Examples: "B", "Space", "F1"
fn parse_key_code(key: &str) -> Result<Code, Box<dyn std::error::Error>> {
    match key.to_uppercase().as_str() {
        "A" => Ok(Code::KeyA),
        "B" => Ok(Code::KeyB),
        "C" => Ok(Code::KeyC),
        "D" => Ok(Code::KeyD),
        "E" => Ok(Code::KeyE),
        "F" => Ok(Code::KeyF),
        "G" => Ok(Code::KeyG),
        "H" => Ok(Code::KeyH),
        "I" => Ok(Code::KeyI),
        "J" => Ok(Code::KeyJ),
        "K" => Ok(Code::KeyK),
        "L" => Ok(Code::KeyL),
        "M" => Ok(Code::KeyM),
        "N" => Ok(Code::KeyN),
        "O" => Ok(Code::KeyO),
        "P" => Ok(Code::KeyP),
        "Q" => Ok(Code::KeyQ),
        "R" => Ok(Code::KeyR),
        "S" => Ok(Code::KeyS),
        "T" => Ok(Code::KeyT),
        "U" => Ok(Code::KeyU),
        "V" => Ok(Code::KeyV),
        "W" => Ok(Code::KeyW),
        "X" => Ok(Code::KeyX),
        "Y" => Ok(Code::KeyY),
        "Z" => Ok(Code::KeyZ),
        "0" | "DIGIT0" => Ok(Code::Digit0),
        "1" | "DIGIT1" => Ok(Code::Digit1),
        "2" | "DIGIT2" => Ok(Code::Digit2),
        "3" | "DIGIT3" => Ok(Code::Digit3),
        "4" | "DIGIT4" => Ok(Code::Digit4),
        "5" | "DIGIT5" => Ok(Code::Digit5),
        "6" | "DIGIT6" => Ok(Code::Digit6),
        "7" | "DIGIT7" => Ok(Code::Digit7),
        "8" | "DIGIT8" => Ok(Code::Digit8),
        "9" | "DIGIT9" => Ok(Code::Digit9),
        "SPACE" => Ok(Code::Space),
        "ENTER" | "RETURN" => Ok(Code::Enter),
        "TAB" => Ok(Code::Tab),
        "ESCAPE" | "ESC" => Ok(Code::Escape),
        "BACKSPACE" => Ok(Code::Backspace),
        "F1" => Ok(Code::F1),
        "F2" => Ok(Code::F2),
        "F3" => Ok(Code::F3),
        "F4" => Ok(Code::F4),
        "F5" => Ok(Code::F5),
        "F6" => Ok(Code::F6),
        "F7" => Ok(Code::F7),
        "F8" => Ok(Code::F8),
        "F9" => Ok(Code::F9),
        "F10" => Ok(Code::F10),
        "F11" => Ok(Code::F11),
        "F12" => Ok(Code::F12),
        _ => Err(format!("Unknown key: {}", key).into()),
    }
}

/// Format a hotkey as a string for display.
///
/// Converts a (modifiers, key) pair into a human-readable string.
pub fn format_hotkey(modifiers: Modifiers, key: Code) -> String {
    let mut parts = Vec::new();

    if modifiers.contains(Modifiers::CONTROL) {
        parts.push(if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        });
    }

    if modifiers.contains(Modifiers::SHIFT) {
        parts.push("Shift");
    }

    if modifiers.contains(Modifiers::ALT) {
        parts.push(if cfg!(target_os = "macos") {
            "Option"
        } else {
            "Alt"
        });
    }

    if modifiers.contains(Modifiers::SUPER) {
        if cfg!(target_os = "macos") {
            parts.push("Cmd");
        } else if cfg!(target_os = "windows") {
            parts.push("Win");
        } else {
            parts.push("Super");
        }
    }

    let key_name = format!("{:?}", key);
    parts.push(key_name.as_str());

    parts.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_modifiers() {
        let modifiers = parse_modifiers("Ctrl+Shift").unwrap();
        assert!(modifiers.contains(Modifiers::CONTROL));
        assert!(modifiers.contains(Modifiers::SHIFT));
        assert!(!modifiers.contains(Modifiers::ALT));
    }

    #[test]
    fn test_parse_key_code() {
        assert_eq!(parse_key_code("B").unwrap(), Code::KeyB);
        assert_eq!(parse_key_code("Space").unwrap(), Code::Space);
        assert!(parse_key_code("Invalid").is_err());
    }

    #[test]
    fn test_format_hotkey() {
        let modifiers = Modifiers::CONTROL | Modifiers::SHIFT;
        let formatted = format_hotkey(modifiers, Code::KeyB);
        assert!(formatted.contains("Shift"));
        assert!(formatted.contains("B"));
    }
}
