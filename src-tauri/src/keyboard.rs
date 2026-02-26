//! Keyboard hooking and braille chord detection.
//!
//! This module handles the mapping of keyboard keys to braille dots,
//! detection of chorded keypresses, and keymap configuration.

use crate::braille::BrailleCell;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Active braille dots being pressed (a chord in progress).
#[derive(Debug, Clone, Default)]
pub struct ActiveChord {
    dots: HashSet<u8>,
}

impl ActiveChord {
    pub fn new() -> Self {
        Self {
            dots: HashSet::new(),
        }
    }

    /// Add a dot to the active chord.
    pub fn add_dot(&mut self, dot: u8) {
        if dot >= 1 && dot <= 6 {
            self.dots.insert(dot);
        }
    }

    /// Remove a dot from the active chord (on key release).
    pub fn remove_dot(&mut self, dot: u8) {
        self.dots.remove(&dot);
    }

    /// Clear all dots from the active chord.
    pub fn clear(&mut self) {
        self.dots.clear();
    }

    /// Get the current dots as a vector.
    pub fn dots(&self) -> Vec<u8> {
        let mut dots: Vec<_> = self.dots.iter().copied().collect();
        dots.sort_unstable();
        dots
    }

    /// Check if the chord is empty.
    pub fn is_empty(&self) -> bool {
        self.dots.is_empty()
    }

    /// Convert the chord to a BrailleCell.
    pub fn to_cell(&self) -> BrailleCell {
        BrailleCell::from_dots(&self.dots())
    }
}

/// Keymap configuration for braille dot keys.
///
/// Maps physical keyboard keys to braille dots (1-6).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Keymap {
    /// Maps key codes to braille dots.
    /// Key codes use the same naming as the Tauri global-shortcut plugin:
    /// "KeyS", "KeyD", "KeyF", "KeyJ", "KeyK", "KeyL", etc.
    #[serde(default)]
    pub dot_keys: HashMap<String, u8>,

    /// The key used to commit a braille cell.
    #[serde(default = "default_space_key")]
    pub space_key: String,

    /// Modifier keys that should always pass through (not trigger braille).
    #[serde(default)]
    pub modifiers_passthrough: Vec<String>,
}

fn default_space_key() -> String {
    "Space".to_string()
}

impl Default for Keymap {
    fn default() -> Self {
        let mut dot_keys = HashMap::new();
        // Default Perkins-style mapping (home row)
        // Left hand: s (dot 1), d (dot 2), f (dot 3)
        // Right hand: j (dot 4), k (dot 5), l (dot 6)
        dot_keys.insert("KeyS".to_string(), 1);
        dot_keys.insert("KeyD".to_string(), 2);
        dot_keys.insert("KeyF".to_string(), 3);
        dot_keys.insert("KeyJ".to_string(), 4);
        dot_keys.insert("KeyK".to_string(), 5);
        dot_keys.insert("KeyL".to_string(), 6);

        Self {
            dot_keys,
            space_key: default_space_key(),
            modifiers_passthrough: vec![
                "MetaLeft".to_string(),
                "MetaRight".to_string(), // Cmd/Win
                "ControlLeft".to_string(),
                "ControlRight".to_string(),
                "AltLeft".to_string(),
                "AltRight".to_string(),
                "ShiftLeft".to_string(),
                "ShiftRight".to_string(),
            ],
        }
    }
}

impl Keymap {
    /// Create a new keymap from a mapping of dot numbers to key codes.
    pub fn from_mapping(mapping: HashMap<u8, String>) -> Self {
        let mut dot_keys = HashMap::new();
        for (dot, key) in mapping {
            if dot >= 1 && dot <= 6 {
                dot_keys.insert(key, dot);
            }
        }
        Self {
            dot_keys,
            ..Default::default()
        }
    }

    /// Get the dot number for a given key code, if any.
    pub fn get_dot_for_key(&self, key: &str) -> Option<u8> {
        self.dot_keys.get(key).copied()
    }

    /// Check if a key should pass through (not be handled by braille mode).
    pub fn should_passthrough(&self, key: &str) -> bool {
        self.modifiers_passthrough.contains(&key.to_string())
    }

    /// Update the key for a specific dot.
    pub fn set_dot_key(&mut self, dot: u8, key: String) {
        if dot >= 1 && dot <= 6 {
            // Remove old mapping for this dot
            self.dot_keys.retain(|_, &mut v| v != dot);
            // Remove old mapping for this key (if it was mapped to another dot)
            self.dot_keys.retain(|k, _| k != &key);
            // Add new mapping
            self.dot_keys.insert(key, dot);
        }
    }

    /// Get the key assigned to a specific dot.
    pub fn get_key_for_dot(&self, dot: u8) -> Option<String> {
        self.dot_keys
            .iter()
            .find(|(_, &d)| d == dot)
            .map(|(k, _)| k.clone())
    }
}

/// Keyboard hook state for braille input.
///
/// Manages the active chord and handles key events.
pub struct KeyboardHook {
    keymap: Arc<parking_lot::Mutex<Keymap>>,
    active_chord: Arc<parking_lot::Mutex<ActiveChord>>,
    braille_mode: Arc<parking_lot::Mutex<bool>>,
}

impl KeyboardHook {
    /// Create a new keyboard hook with the given keymap.
    pub fn new(keymap: Keymap) -> Self {
        Self {
            keymap: Arc::new(parking_lot::Mutex::new(keymap)),
            active_chord: Arc::new(parking_lot::Mutex::new(ActiveChord::new())),
            braille_mode: Arc::new(parking_lot::Mutex::new(false)),
        }
    }

    /// Check if braille mode is currently enabled.
    pub fn is_braille_mode_enabled(&self) -> bool {
        *self.braille_mode.lock()
    }

    /// Toggle braille mode on/off.
    pub fn toggle_braille_mode(&self) -> bool {
        let mut mode = self.braille_mode.lock();
        *mode = !*mode;
        *mode
    }

    /// Set braille mode state.
    pub fn set_braille_mode(&self, enabled: bool) {
        *self.braille_mode.lock() = enabled;
        if !enabled {
            self.active_chord.lock().clear();
        }
    }

    /// Get a copy of the current keymap.
    pub fn get_keymap(&self) -> Keymap {
        self.keymap.lock().clone()
    }

    /// Update the keymap.
    pub fn set_keymap(&self, keymap: Keymap) {
        *self.keymap.lock() = keymap;
    }

    /// Handle a key press event.
    ///
    /// Returns Some(BrailleCell) if a cell should be committed,
    /// None otherwise (either building a chord or not in braille mode).
    pub fn handle_key_press(&self, key: &str) -> Option<BrailleCell> {
        let keymap = self.keymap.lock();
        let mode = *self.braille_mode.lock();

        if !mode {
            return None;
        }

        // Check if this key is a passthrough key
        if keymap.should_passthrough(key) {
            return None;
        }

        // Check if it's a dot key
        if let Some(dot) = keymap.get_dot_for_key(key) {
            let mut chord = self.active_chord.lock();
            chord.add_dot(dot);
            drop(chord);
            return None; // Don't commit yet, still building
        }

        // Check if it's the space/commit key
        if key == keymap.space_key {
            let chord = self.active_chord.lock();
            if chord.is_empty() {
                // Just a regular space, no dots pressed
                drop(chord);
                return Some(BrailleCell::new());
            }
            let cell = chord.to_cell();
            drop(chord);
            self.active_chord.lock().clear();
            return Some(cell);
        }

        // Unknown key, pass through
        None
    }

    /// Handle a key release event.
    ///
    /// This is important for tracking which keys are currently held.
    pub fn handle_key_release(&self, key: &str) {
        let keymap = self.keymap.lock();
        if let Some(dot) = keymap.get_dot_for_key(key) {
            self.active_chord.lock().remove_dot(dot);
        }
    }

    /// Get the current active chord as a vector of dots.
    pub fn get_active_dots(&self) -> Vec<u8> {
        self.active_chord.lock().dots()
    }

    /// Get the current active chord as a BrailleCell.
    pub fn get_active_cell(&self) -> BrailleCell {
        self.active_chord.lock().to_cell()
    }

    /// Clear the active chord.
    pub fn clear_chord(&self) {
        self.active_chord.lock().clear();
    }
}

impl Clone for KeyboardHook {
    fn clone(&self) -> Self {
        Self {
            keymap: self.keymap.clone(),
            active_chord: self.active_chord.clone(),
            braille_mode: self.braille_mode.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_keymap() {
        let keymap = Keymap::default();
        assert_eq!(keymap.get_dot_for_key("KeyS"), Some(1));
        assert_eq!(keymap.get_dot_for_key("KeyD"), Some(2));
        assert_eq!(keymap.get_dot_for_key("KeyF"), Some(3));
        assert_eq!(keymap.get_dot_for_key("KeyJ"), Some(4));
        assert_eq!(keymap.get_dot_for_key("KeyK"), Some(5));
        assert_eq!(keymap.get_dot_for_key("KeyL"), Some(6));
        assert_eq!(keymap.get_dot_for_key("KeyA"), None);
    }

    #[test]
    fn test_active_chord() {
        let mut chord = ActiveChord::new();
        assert!(chord.is_empty());

        chord.add_dot(1);
        chord.add_dot(2);
        chord.add_dot(4);

        assert!(!chord.is_empty());
        assert_eq!(chord.dots(), vec![1, 2, 4]);

        let cell = chord.to_cell();
        assert_eq!(cell.bits(), 0b00001101);

        chord.clear();
        assert!(chord.is_empty());
    }

    #[test]
    fn test_keyboard_hook() {
        let hook = KeyboardHook::new(Keymap::default());

        assert!(!hook.is_braille_mode_enabled());
        assert_eq!(hook.toggle_braille_mode(), true);
        assert!(hook.is_braille_mode_enabled());

        // Simulate pressing dot keys
        hook.handle_key_press("KeyS");
        hook.handle_key_press("KeyF");
        hook.handle_key_press("KeyJ");

        assert_eq!(hook.get_active_dots(), vec![1, 3, 4]);

        // Commit with space
        let cell = hook.handle_key_press("Space");
        assert!(cell.is_some());
        assert_eq!(cell.unwrap().bits(), 0b00001101);

        // Chord should be cleared
        assert!(hook.get_active_dots().is_empty());
    }

    #[test]
    fn test_keymap_modification() {
        let mut keymap = Keymap::default();
        keymap.set_dot_key(1, "KeyA".to_string());

        assert_eq!(keymap.get_dot_for_key("KeyS"), None);
        assert_eq!(keymap.get_dot_for_key("KeyA"), Some(1));
        assert_eq!(keymap.get_key_for_dot(1), Some("KeyA".to_string()));
    }
}
