//! Braille cell representation and Unicode conversion.
//!
//! This module handles the core braille cell data structure and conversion
//! to Unicode braille characters. Future versions will integrate liblouis
//! for Grade 2 contracted braille translation.

use serde::{Deserialize, Serialize};

/// A 6-dot braille cell represented as 6 bits (dots 1-6).
///
/// The bits are arranged as follows:
/// - Bit 0: dot 1 (top-left)
/// - Bit 1: dot 2 (middle-left)
/// - Bit 2: dot 3 (bottom-left)
/// - Bit 3: dot 4 (top-right)
/// - Bit 4: dot 5 (middle-right)
/// - Bit 5: dot 6 (bottom-right)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrailleCell {
    dots: u8,
}

impl BrailleCell {
    /// Create a new empty braille cell.
    #[inline]
    pub const fn new() -> Self {
        Self { dots: 0 }
    }

    /// Create a braille cell from a dot pattern (6-bit value).
    #[inline]
    pub const fn from_bits(dots: u8) -> Self {
        Self { dots: dots & 0x3F }
    }

    /// Set a specific dot (1-6) in the cell.
    ///
    /// # Panics
    /// Panics if dot is not in the range 1-6.
    #[inline]
    pub fn set_dot(&mut self, dot: u8) {
        assert!(dot >= 1 && dot <= 6, "dot must be between 1 and 6");
        self.dots |= 1 << (dot - 1);
    }

    /// Clear (unset) a specific dot (1-6) in the cell.
    ///
    /// # Panics
    /// Panics if dot is not in the range 1-6.
    #[inline]
    pub fn clear_dot(&mut self, dot: u8) {
        assert!(dot >= 1 && dot <= 6, "dot must be between 1 and 6");
        self.dots &= !(1 << (dot - 1));
    }

    /// Check if a specific dot (1-6) is set in the cell.
    ///
    /// # Panics
    /// Panics if dot is not in the range 1-6.
    #[inline]
    pub fn has_dot(&self, dot: u8) -> bool {
        assert!(dot >= 1 && dot <= 6, "dot must be between 1 and 6");
        (self.dots & (1 << (dot - 1))) != 0
    }

    /// Clear all dots in the cell.
    #[inline]
    pub fn clear(&mut self) {
        self.dots = 0;
    }

    /// Get the raw bit representation of the cell.
    #[inline]
    pub const fn bits(&self) -> u8 {
        self.dots
    }

    /// Check if the cell is empty (no dots set).
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.dots == 0
    }

    /// Get the number of dots set in the cell.
    #[inline]
    pub fn dot_count(&self) -> u32 {
        self.dots.count_ones()
    }

    /// Convert the braille cell to a Unicode braille character.
    ///
    /// Unicode braille patterns are in the range U+2800 to U+28FF.
    /// The offset from U+2800 corresponds directly to the 6-bit pattern.
    ///
    /// # Examples
    /// ```
    /// let cell = BrailleCell::from_bits(0b000001); // dot 1
    /// assert_eq!(cell.to_unicode(), '⠁');
    ///
    /// let cell = BrailleCell::from_bits(0b000011); // dots 1-2 = 'b'
    /// assert_eq!(cell.to_unicode(), '⠃');
    /// ```
    #[inline]
    pub fn to_unicode(self) -> char {
        char::from_u32(0x2800 + self.dots as u32).unwrap_or(' ')
    }

    /// Create a braille cell from a set of dots.
    pub fn from_dots(dots: &[u8]) -> Self {
        let mut cell = Self::new();
        for &dot in dots {
            if dot >= 1 && dot <= 6 {
                cell.set_dot(dot);
            }
        }
        cell
    }

    /// Get all dots that are set in the cell as a vector.
    pub fn dots(&self) -> Vec<u8> {
        let mut result = Vec::new();
        for dot in 1..=6 {
            if self.has_dot(dot) {
                result.push(dot);
            }
        }
        result
    }
}

impl std::fmt::Display for BrailleCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_unicode())
    }
}

/// Braille translator for converting braille cells to characters.
///
/// This will be extended with liblouis integration for Grade 2
/// contracted braille translation.
pub struct BrailleTranslator {
    _language: String,
}

impl BrailleTranslator {
    /// Create a new braille translator.
    ///
    /// The `language` parameter specifies the braille translation table to use.
    /// For now, we support direct Unicode braille output.
    pub fn new(language: String) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            _language: language,
        })
    }

    /// Translate a single braille cell to its Unicode representation.
    ///
    /// This is a simple pass-through for now. Future versions will use
    /// liblouis for contracted braille translation.
    pub fn translate_cell(&self, cell: BrailleCell) -> String {
        cell.to_unicode().to_string()
    }

    /// Translate a sequence of braille cells to a string.
    pub fn translate_cells(&self, cells: &[BrailleCell]) -> String {
        cells.iter().map(|&c| c.to_unicode()).collect()
    }

    /// Get the current language/table being used.
    pub fn language(&self) -> &str {
        &self._language
    }

    /// Set a new translation table/language.
    pub fn set_language(&mut self, language: String) -> Result<(), Box<dyn std::error::Error>> {
        self._language = language;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_cell() {
        let cell = BrailleCell::new();
        assert!(cell.is_empty());
        assert_eq!(cell.dot_count(), 0);
        assert_eq!(cell.to_unicode(), ' '); // U+2800 is braille blank
    }

    #[test]
    fn test_single_dot() {
        let mut cell = BrailleCell::new();
        cell.set_dot(1);
        assert_eq!(cell.dots(), vec![1]);
        assert_eq!(cell.dot_count(), 1);
        assert_eq!(cell.to_unicode(), '\u{2801}'); // ⠁
    }

    #[test]
    fn test_multiple_dots() {
        let cell = BrailleCell::from_dots(&[1, 2, 4]);
        assert_eq!(cell.bits(), 0b00001101);
        assert_eq!(cell.dot_count(), 3);
        assert!(cell.has_dot(1));
        assert!(cell.has_dot(2));
        assert!(!cell.has_dot(3));
        assert!(cell.has_dot(4));
    }

    #[test]
    fn test_from_bits() {
        let cell = BrailleCell::from_bits(0b001111);
        assert_eq!(cell.dots(), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_clear_dot() {
        let mut cell = BrailleCell::from_dots(&[1, 2, 3]);
        cell.clear_dot(2);
        assert_eq!(cell.dots(), vec![1, 3]);
    }

    #[test]
    fn test_unicode_conversion() {
        // Test some common braille patterns
        assert_eq!(BrailleCell::from_bits(0b000001).to_unicode(), '\u{2801}'); // ⠁ a
        assert_eq!(BrailleCell::from_bits(0b000011).to_unicode(), '\u{2803}'); // ⠃ b
        assert_eq!(BrailleCell::from_bits(0b000101).to_unicode(), '\u{2805}'); // ⠅ c
        assert_eq!(BrailleCell::from_bits(0b000111).to_unicode(), '\u{2807}'); // ⠇ d
        assert_eq!(BrailleCell::from_bits(0b001001).to_unicode(), '\u{2809}'); // ⠉ e
        assert_eq!(BrailleCell::from_bits(0b001011).to_unicode(), '\u{280B}'); // ⠋ f
        assert_eq!(BrailleCell::from_bits(0b001101).to_unicode(), '\u{280D}'); // ⠍ g
        assert_eq!(BrailleCell::from_bits(0b001111).to_unicode(), '\u{280F}'); // ⠏ h
        assert_eq!(BrailleCell::from_bits(0b010001).to_unicode(), '\u{2811}'); // ⠑ i
        assert_eq!(BrailleCell::from_bits(0b010011).to_unicode(), '\u{2813}'); // ⠓ j
    }
}
