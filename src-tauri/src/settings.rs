//! Settings persistence using Tauri store plugin.
//!
//! This module handles loading and saving user settings including:
//! - Keymap configuration
//! - Global hotkey
//! - Language/translation table
//! - Audio volume settings

use crate::keyboard::Keymap;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::AppHandle;
use tauri_plugin_store::StoreBuilder;

/// Application settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Keyboard mapping for braille dots.
    #[serde(default)]
    pub keymap: Keymap,

    /// Global hotkey string (e.g., "Cmd+Shift+B").
    #[serde(default = "default_hotkey")]
    pub global_hotkey: String,

    /// Language/translation table for braille.
    #[serde(default = "default_language")]
    pub language: String,

    /// Click sound volume (0.0 to 1.0).
    #[serde(default = "default_volume")]
    pub click_volume: f32,

    /// Emboss sound volume (0.0 to 1.0).
    #[serde(default = "default_volume")]
    pub emboss_volume: f32,

    /// Whether braille mode starts enabled.
    #[serde(default)]
    pub start_enabled: bool,

    /// Whether to log input history.
    #[serde(default = "default_log_history")]
    pub log_history: bool,

    /// Path to the input history log file.
    #[serde(default)]
    pub history_log_path: Option<PathBuf>,
}

fn default_hotkey() -> String {
    crate::hotkey::DEFAULT_HOTKEY.to_string()
}

fn default_language() -> String {
    "en-US-g2.ctb".to_string()
}

fn default_volume() -> f32 {
    0.5
}

fn default_log_history() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            keymap: Keymap::default(),
            global_hotkey: default_hotkey(),
            language: default_language(),
            click_volume: default_volume(),
            emboss_volume: default_volume(),
            start_enabled: false,
            log_history: default_log_history(),
            history_log_path: None,
        }
    }
}

impl Settings {
    /// Load settings from the Tauri store.
    pub async fn load(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let store = StoreBuilder::new(app, "settings.json").build()?;

        // Try to load from store
        let _ = store.reload();
        if let Some(settings) = store.get("settings") {
            // Try to deserialize the JSON value
            if let Ok(settings_value) = serde_json::from_value::<Settings>(settings.clone()) {
                return Ok(settings_value);
            }
        }

        // Return default settings if load failed
        Ok(Settings::default())
    }

    /// Save settings to the Tauri store.
    pub async fn save(&self, app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
        let store = StoreBuilder::new(app, "settings.json").build()?;
        store.set("settings", serde_json::to_value(self)?);
        store.save()?;
        Ok(())
    }

    /// Update the keymap.
    pub fn with_keymap(mut self, keymap: Keymap) -> Self {
        self.keymap = keymap;
        self
    }

    /// Update the global hotkey.
    pub fn with_hotkey(mut self, hotkey: String) -> Self {
        self.global_hotkey = hotkey;
        self
    }

    /// Update the language.
    pub fn with_language(mut self, language: String) -> Self {
        self.language = language;
        self
    }

    /// Update the click volume.
    pub fn with_click_volume(mut self, volume: f32) -> Self {
        self.click_volume = volume.clamp(0.0, 1.0);
        self
    }

    /// Update the emboss volume.
    pub fn with_emboss_volume(mut self, volume: f32) -> Self {
        self.emboss_volume = volume.clamp(0.0, 1.0);
        self
    }

    /// Validate the settings.
    pub fn validate(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Validate keymap has exactly 6 dot keys
        if self.keymap.dot_keys.len() != 6 {
            return Err("Keymap must have exactly 6 dot keys defined".into());
        }

        // Validate volume ranges
        if !(0.0..=1.0).contains(&self.click_volume) {
            return Err("Click volume must be between 0.0 and 1.0".into());
        }
        if !(0.0..=1.0).contains(&self.emboss_volume) {
            return Err("Emboss volume must be between 0.0 and 1.0".into());
        }

        Ok(())
    }
}

/// Settings manager for handling app settings.
pub struct SettingsManager {
    settings: Arc<parking_lot::Mutex<Settings>>,
    app: AppHandle,
}

impl SettingsManager {
    /// Create a new settings manager.
    pub async fn new(app: AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let settings = Settings::load(&app).await?;
        Ok(Self {
            settings: Arc::new(parking_lot::Mutex::new(settings)),
            app,
        })
    }

    /// Get the current settings.
    pub fn get(&self) -> Settings {
        self.settings.lock().clone()
    }

    /// Update the settings.
    pub async fn update(&self, settings: Settings) -> Result<(), Box<dyn std::error::Error>> {
        settings.validate()?;
        *self.settings.lock() = settings.clone();
        settings.save(&self.app).await?;
        Ok(())
    }

    /// Get the keymap.
    pub fn keymap(&self) -> Keymap {
        self.settings.lock().keymap.clone()
    }

    /// Update the keymap.
    pub async fn set_keymap(&self, keymap: Keymap) -> Result<(), Box<dyn std::error::Error>> {
        // Clone settings before modifying to avoid holding lock
        let mut settings = self.settings.lock().clone();
        settings.keymap = keymap;
        // Save the updated settings
        settings.save(&self.app).await?;
        // Update the cached settings
        *self.settings.lock() = settings;
        Ok(())
    }

    /// Get the global hotkey.
    pub fn global_hotkey(&self) -> String {
        self.settings.lock().global_hotkey.clone()
    }

    /// Update the global hotkey.
    pub async fn set_global_hotkey(&self, hotkey: String) -> Result<(), Box<dyn std::error::Error>> {
        let mut settings = self.settings.lock().clone();
        settings.global_hotkey = hotkey;
        settings.save(&self.app).await?;
        *self.settings.lock() = settings;
        Ok(())
    }

    /// Get the audio volume settings.
    pub fn audio_volumes(&self) -> (f32, f32) {
        let settings = self.settings.lock();
        (settings.click_volume, settings.emboss_volume)
    }

    /// Update the audio volumes.
    pub async fn set_audio_volumes(&self, click: f32, emboss: f32) -> Result<(), Box<dyn std::error::Error>> {
        let mut settings = self.settings.lock().clone();
        settings.click_volume = click.clamp(0.0, 1.0);
        settings.emboss_volume = emboss.clamp(0.0, 1.0);
        settings.save(&self.app).await?;
        *self.settings.lock() = settings;
        Ok(())
    }
}

impl Clone for SettingsManager {
    fn clone(&self) -> Self {
        Self {
            settings: self.settings.clone(),
            app: self.app.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_settings() {
        let settings = Settings::default();
        assert_eq!(settings.global_hotkey, "CmdOrCtrl+Shift+B");
        assert_eq!(settings.click_volume, 0.5);
        assert_eq!(settings.emboss_volume, 0.5);
        assert!(!settings.start_enabled);
    }

    #[test]
    fn test_settings_builder() {
        let settings = Settings::default()
            .with_click_volume(0.8)
            .with_emboss_volume(0.6)
            .with_hotkey("Ctrl+Alt+B".to_string());

        assert_eq!(settings.click_volume, 0.8);
        assert_eq!(settings.emboss_volume, 0.6);
        assert_eq!(settings.global_hotkey, "Ctrl+Alt+B");
    }

    #[test]
    fn test_validate_settings() {
        let mut settings = Settings::default();
        assert!(settings.validate().is_ok());

        settings.click_volume = 1.5;
        assert!(settings.validate().is_err());
    }
}
