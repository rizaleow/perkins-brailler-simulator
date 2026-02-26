//! Perkins Brailler Simulator - Core library.
//!
//! This library provides Tauri commands and application logic for
//! the Perkins Brailler Simulator desktop application.

// Module declarations
mod audio;
mod braille;
mod history;
mod hotkey;
mod injection;
mod keyboard;
mod settings;
mod tray;

use crate::audio::AudioManager;
use crate::history::InputLogger;
use crate::keyboard::{Keymap, KeyboardHook};
use crate::settings::{Settings, SettingsManager};
use parking_lot::Mutex;
use std::sync::Arc;
use tauri::{State, Manager};

/// Application state shared across all commands.
pub struct AppState {
    keyboard_hook: Arc<KeyboardHook>,
    audio_manager: Arc<Mutex<Option<AudioManager>>>,
    input_logger: Arc<Mutex<Option<InputLogger>>>,
    settings_manager: Arc<Mutex<Option<SettingsManager>>>,
}

// SAFETY: AppState is now Send + Sync because we've ensured AudioManager is Send + Sync
unsafe impl Send for AppState {}
unsafe impl Sync for AppState {}

impl AppState {
    pub fn new(keyboard_hook: KeyboardHook) -> Self {
        Self {
            keyboard_hook: Arc::new(keyboard_hook),
            audio_manager: Arc::new(Mutex::new(None)),
            input_logger: Arc::new(Mutex::new(None)),
            settings_manager: Arc::new(Mutex::new(None)),
        }
    }
}

// =============================================================================
// Tauri Commands
// =============================================================================

/// Toggle braille mode on/off.
#[tauri::command]
async fn toggle_braille_mode(state: State<'_, AppState>) -> Result<bool, String> {
    let enabled = state.keyboard_hook.toggle_braille_mode();
    Ok(enabled)
}

/// Get the current braille mode state.
#[tauri::command]
async fn get_braille_mode(state: State<'_, AppState>) -> Result<bool, String> {
    Ok(state.keyboard_hook.is_braille_mode_enabled())
}

/// Set the braille mode state.
#[tauri::command]
async fn set_braille_mode(enabled: bool, state: State<'_, AppState>) -> Result<(), String> {
    state.keyboard_hook.set_braille_mode(enabled);
    Ok(())
}

/// Get the current keymap configuration.
#[tauri::command]
async fn get_keymap(state: State<'_, AppState>) -> Result<Keymap, String> {
    Ok(state.keyboard_hook.get_keymap())
}

/// Set a new keymap configuration.
#[tauri::command]
async fn set_keymap(keymap: Keymap, state: State<'_, AppState>) -> Result<(), String> {
    state.keyboard_hook.set_keymap(keymap.clone());

    // Save to settings if available - clone the manager to avoid holding lock
    let settings_manager = state.settings_manager.lock().clone();
    if let Some(sm) = settings_manager {
        let _ = sm.set_keymap(keymap).await;
    }

    Ok(())
}

/// Update the key assigned to a specific dot.
#[tauri::command]
async fn set_dot_key(
    dot: u8,
    key: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut keymap = state.keyboard_hook.get_keymap();
    keymap.set_dot_key(dot, key);
    state.keyboard_hook.set_keymap(keymap.clone());

    // Save to settings - clone the manager to avoid holding lock
    let settings_manager = state.settings_manager.lock().clone();
    if let Some(sm) = settings_manager {
        let _ = sm.set_keymap(keymap).await;
    }

    Ok(())
}

/// Get the current global hotkey.
#[tauri::command]
async fn get_hotkey(state: State<'_, AppState>) -> Result<String, String> {
    let settings_manager = state.settings_manager.lock().clone();
    if let Some(sm) = settings_manager {
        Ok(sm.global_hotkey())
    } else {
        Ok(crate::hotkey::DEFAULT_HOTKEY.to_string())
    }
}

/// Set a new global hotkey.
#[tauri::command]
async fn set_hotkey(hotkey: String, state: State<'_, AppState>) -> Result<(), String> {
    let settings_manager = state.settings_manager.lock().clone();
    if let Some(sm) = settings_manager {
        sm.set_global_hotkey(hotkey)
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Get the current audio volume settings.
#[tauri::command]
async fn get_audio_volumes(state: State<'_, AppState>) -> Result<(f32, f32), String> {
    let settings_manager = state.settings_manager.lock().clone();
    if let Some(sm) = settings_manager {
        Ok(sm.audio_volumes())
    } else {
        Ok((0.5, 0.5))
    }
}

/// Set the audio volumes.
#[tauri::command]
async fn set_audio_volumes(
    click: f32,
    emboss: f32,
    state: State<'_, AppState>,
) -> Result<(), String> {
    // Update audio manager if available
    if let Some(audio) = state.audio_manager.lock().as_ref() {
        audio.set_click_volume(click);
        audio.set_emboss_volume(emboss);
    }

    // Save to settings - clone to avoid holding lock across await
    let settings_manager = state.settings_manager.lock().clone();
    if let Some(sm) = settings_manager {
        sm.set_audio_volumes(click, emboss)
            .await
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// Get the current language/translation table.
#[tauri::command]
async fn get_language(state: State<'_, AppState>) -> Result<String, String> {
    let settings_manager = state.settings_manager.lock().clone();
    if let Some(sm) = settings_manager {
        Ok(sm.get().language)
    } else {
        Ok("en-US-g2.ctb".to_string())
    }
}

/// Set a new language/translation table.
#[tauri::command]
async fn set_language(language: String, state: State<'_, AppState>) -> Result<(), String> {
    let settings_manager = state.settings_manager.lock().clone();
    if let Some(sm) = settings_manager {
        let mut settings = sm.get();
        settings.language = language.clone();
        sm.update(settings)
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Get a list of supported braille translation tables.
#[tauri::command]
async fn get_supported_languages() -> Result<Vec<String>, String> {
    // This would scan the liblouis tables directory
    // For now, return a hardcoded list of common tables
    Ok(vec![
        "en-US-g2.ctb".to_string(),
        "en-GB-g2.ctb".to_string(),
        "en-ueb-g2.ctb".to_string(),
        "es-ES-g2.ctb".to_string(),
        "fr-FR-g2.ctb".to_string(),
        "de-DE-g2.ctb".to_string(),
        "ar-ar-g1.ctb".to_string(),
    ])
}

/// Test a key during keymap configuration (plays sound).
#[tauri::command]
async fn test_keymap_key(state: State<'_, AppState>) -> Result<(), String> {
    if let Some(audio) = state.audio_manager.lock().as_ref() {
        audio.play_click();
    }
    Ok(())
}

/// Get the current active chord dots.
#[tauri::command]
async fn get_active_dots(state: State<'_, AppState>) -> Result<Vec<u8>, String> {
    Ok(state.keyboard_hook.get_active_dots())
}

/// Clear the current active chord.
#[tauri::command]
async fn clear_chord(state: State<'_, AppState>) -> Result<(), String> {
    state.keyboard_hook.clear_chord();
    Ok(())
}

/// Get all settings.
#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    let settings_manager = state.settings_manager.lock().clone();
    if let Some(sm) = settings_manager {
        Ok(sm.get())
    } else {
        Ok(Settings::default())
    }
}

/// Enable input history logging.
#[tauri::command]
async fn enable_logging(state: State<'_, AppState>) -> Result<(), String> {
    let logger = state.input_logger.lock().clone();
    if let Some(l) = logger {
        l.enable().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Disable input history logging.
#[tauri::command]
async fn disable_logging(state: State<'_, AppState>) -> Result<(), String> {
    let logger = state.input_logger.lock().clone();
    if let Some(l) = logger {
        l.disable();
    }
    Ok(())
}

/// Check if logging is enabled.
#[tauri::command]
async fn is_logging_enabled(state: State<'_, AppState>) -> Result<bool, String> {
    let logger = state.input_logger.lock().clone();
    if let Some(l) = logger {
        Ok(l.is_enabled())
    } else {
        Ok(false)
    }
}

/// Old greet command for compatibility.
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Perkins Brailler Simulator!", name)
}

// =============================================================================
// Application Entry Point
// =============================================================================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Initialize audio first (before creating any audio managers)
            crate::audio::init_audio()
                .map_err(|e| format!("Failed to initialize audio: {}", e))?;

            // Initialize keyboard hook with default keymap
            let keyboard_hook = KeyboardHook::new(Keymap::default());

            // Initialize audio manager
            let audio_manager = AudioManager::new()
                .map_err(|e| format!("Failed to create audio manager: {}", e))?;

            // Initialize input logger
            let input_logger = InputLogger::new(None)
                .map_err(|e| format!("Failed to initialize logger: {}", e))?;

            // Setup system tray
            tray::setup_tray(app)?;

            // Note: Global hotkey setup is commented out due to macOS accessibility permissions
            // Users can toggle braille mode via the tray icon instead
            // let keyboard_hook_for_hotkey = keyboard_hook.clone();
            // hotkey::setup_global_hotkey(app, move || {
            //     keyboard_hook_for_hotkey.toggle_braille_mode();
            // })?;

            // Create app state
            let app_state = AppState::new(keyboard_hook);

            // Store managers in state (they'll be initialized after settings load)
            // For now, store the audio manager and logger
            *app_state.audio_manager.lock() = Some(audio_manager);
            *app_state.input_logger.lock() = Some(input_logger);

            // Store state in Tauri app
            app.manage(app_state);

            // Load settings asynchronously
            let app_handle = app.handle().clone();
            let app_handle_for_state = app_handle.clone();
            tauri::async_runtime::spawn(async move {
                if let Ok(settings_manager) = SettingsManager::new(app_handle).await {
                    // Apply settings
                    let settings = settings_manager.get();

                    // Update audio volumes
                    if let Some(state) = app_handle_for_state.try_state::<AppState>() {
                        if let Some(audio) = state.audio_manager.lock().as_ref() {
                            audio.set_click_volume(settings.click_volume);
                            audio.set_emboss_volume(settings.emboss_volume);
                        }

                        // Update keymap
                        state.keyboard_hook.set_keymap(settings.keymap);

                        // Set initial braille mode
                        if settings.start_enabled {
                            state.keyboard_hook.set_braille_mode(true);
                        }

                        // Enable logging if configured
                        if settings.log_history {
                            if let Some(logger) = state.input_logger.lock().as_ref() {
                                let _ = logger.enable();
                            }
                        }
                    }

                    // Store settings manager
                    if let Some(state) = app_handle_for_state.try_state::<AppState>() {
                        *state.settings_manager.lock() = Some(settings_manager);
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Braille mode commands
            toggle_braille_mode,
            get_braille_mode,
            set_braille_mode,
            // Keymap commands
            get_keymap,
            set_keymap,
            set_dot_key,
            // Hotkey commands
            get_hotkey,
            set_hotkey,
            // Audio commands
            get_audio_volumes,
            set_audio_volumes,
            // Language commands
            get_language,
            set_language,
            get_supported_languages,
            // Testing commands
            test_keymap_key,
            // Chord commands
            get_active_dots,
            clear_chord,
            // Settings commands
            get_settings,
            // Logging commands
            enable_logging,
            disable_logging,
            is_logging_enabled,
            // Legacy command
            greet,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
