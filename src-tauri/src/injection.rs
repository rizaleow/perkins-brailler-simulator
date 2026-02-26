//! Keyboard output via Enigo.
//!
//! This module handles the injection of Unicode braille characters
//! and regular keystrokes into the focused window using the Enigo library.

use enigo::{Enigo, Key, Keyboard, Settings};
use std::sync::{Arc, Mutex};

/// Keyboard injector for typing braille into other applications.
pub struct KeyboardInjector {
    enigo: Arc<Mutex<Enigo>>,
}

impl KeyboardInjector {
    /// Create a new keyboard injector.
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            enigo: Arc::new(Mutex::new(Enigo::new(&Settings::default())?)),
        })
    }

    /// Type a Unicode character into the focused window.
    ///
    /// This uses Enigo's `text` method which can handle
    /// Unicode characters. For braille, this is the primary method.
    pub fn type_unicode(&self, c: char) -> Result<(), Box<dyn std::error::Error>> {
        let mut enigo = self.enigo.lock().unwrap();
        enigo.text(&c.to_string())?;
        Ok(())
    }

    /// Type a string of Unicode characters.
    pub fn type_string(&self, s: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut enigo = self.enigo.lock().unwrap();
        enigo.text(s)?;
        Ok(())
    }

    /// Type a regular key (for spaces, backspace, etc.).
    pub fn type_key(&self, key: Key) -> Result<(), Box<dyn std::error::Error>> {
        let mut enigo = self.enigo.lock().unwrap();
        enigo.key(key, enigo::Direction::Click)?;
        Ok(())
    }

    /// Simulate pressing a key with modifiers.
    pub fn type_key_with_modifiers(
        &self,
        key: Key,
        modifiers: &[Key],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut enigo = self.enigo.lock().unwrap();

        // Press modifiers
        for modifier in modifiers {
            enigo.key(*modifier, enigo::Direction::Press)?;
        }

        // Press and release the key
        enigo.key(key, enigo::Direction::Click)?;

        // Release modifiers
        for modifier in modifiers {
            enigo.key(*modifier, enigo::Direction::Release)?;
        }

        Ok(())
    }

    /// Type a space character.
    pub fn type_space(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.type_key(Key::Space)
    }

    /// Type a backspace.
    pub fn type_backspace(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.type_key(Key::Backspace)
    }

    /// Type an enter/return.
    pub fn type_enter(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.type_key(Key::Return)
    }

    /// Delete the last character (backspace).
    pub fn delete_last(&self, count: usize) -> Result<(), Box<dyn std::error::Error>> {
        for _ in 0..count {
            self.type_backspace()?;
        }
        Ok(())
    }
}

impl Clone for KeyboardInjector {
    fn clone(&self) -> Self {
        Self {
            enigo: self.enigo.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: These tests require a display environment and will fail in headless CI.
    // They're included for local testing during development.

    #[test]
    #[ignore] // Requires display
    fn test_type_unicode() {
        let injector = KeyboardInjector::new().unwrap();
        injector.type_unicode('⠁').unwrap();
    }

    #[test]
    #[ignore] // Requires display
    fn test_type_space() {
        let injector = KeyboardInjector::new().unwrap();
        injector.type_space().unwrap();
    }
}
