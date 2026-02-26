//! Input history logging for debugging and learning.
//!
//! This module handles logging of braille input to a file for
//! debugging purposes and user review.

use crate::braille::BrailleCell;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// A single input event in the history log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputEvent {
    /// Timestamp of the event.
    pub timestamp: DateTime<Local>,

    /// The braille cell that was committed.
    pub cell: BrailleCell,

    /// The Unicode character output.
    pub output: char,

    /// Optional context (e.g., which app had focus).
    pub context: Option<String>,
}

/// Input logger for recording braille input history.
pub struct InputLogger {
    log_file: Arc<Mutex<Option<File>>>,
    enabled: Arc<Mutex<bool>>,
    log_path: PathBuf,
}

impl InputLogger {
    /// Create a new input logger.
    ///
    /// If `log_path` is None, a default path will be used.
    pub fn new(log_path: Option<PathBuf>) -> Result<Self, Box<dyn std::error::Error>> {
        let log_path = log_path.unwrap_or_else(|| {
            let mut path = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
            path.push(".perkins-brailler-simulator");
            path.push("input-history.log");
            path
        });

        // Ensure the directory exists
        if let Some(parent) = log_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        Ok(Self {
            log_file: Arc::new(Mutex::new(None)),
            enabled: Arc::new(Mutex::new(false)),
            log_path,
        })
    }

    /// Enable logging.
    pub fn enable(&self) -> Result<(), Box<dyn std::error::Error>> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)?;

        *self.log_file.lock().unwrap() = Some(file);
        *self.enabled.lock().unwrap() = true;

        // Write header if file is new or empty
        if let Ok(metadata) = std::fs::metadata(&self.log_path) {
            if metadata.len() == 0 {
                self.write_header()?;
            }
        }

        Ok(())
    }

    /// Disable logging.
    pub fn disable(&self) {
        *self.enabled.lock().unwrap() = false;
        *self.log_file.lock().unwrap() = None;
    }

    /// Check if logging is enabled.
    pub fn is_enabled(&self) -> bool {
        *self.enabled.lock().unwrap()
    }

    /// Get the log file path.
    pub fn log_path(&self) -> &PathBuf {
        &self.log_path
    }

    /// Write a header to the log file.
    fn write_header(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut file = self.log_file.lock().unwrap();
        if let Some(ref mut f) = *file {
            writeln!(
                f,
                "# Perkins Brailler Simulator Input Log"
            )?;
            writeln!(
                f,
                "# Started: {}",
                Local::now().format("%Y-%m-%d %H:%M:%S %:z")
            )?;
            writeln!(f, "# Format: timestamp | dots | unicode | context")?;
            writeln!(f, "#")?;
        }
        Ok(())
    }

    /// Log a braille cell input.
    pub fn log_cell(&self, cell: BrailleCell, context: Option<String>) {
        if !self.is_enabled() {
            return;
        }

        let event = InputEvent {
            timestamp: Local::now(),
            cell,
            output: cell.to_unicode(),
            context,
        };

        let mut file = self.log_file.lock().unwrap();
        if let Some(ref mut f) = *file {
            let dots = event.cell.dots();
            let dots_str = if dots.is_empty() {
                "space".to_string()
            } else {
                dots.iter()
                    .map(|d| d.to_string())
                    .collect::<Vec<_>>()
                    .join("-")
            };

            let context_str = event.context.as_deref().unwrap_or("none");

            writeln!(
                f,
                "{} | {} | {} | {}",
                event.timestamp.format("%Y-%m-%d %H:%M:%S%.3f"),
                dots_str,
                event.output,
                context_str
            ).ok();
        }
    }

    /// Log a space (empty cell).
    pub fn log_space(&self, context: Option<String>) {
        self.log_cell(BrailleCell::new(), context);
    }

    /// Get all log entries as a vector.
    pub fn read_history(&self) -> Result<Vec<InputEvent>, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(&self.log_path)?;

        let mut events = Vec::new();
        for line in content.lines() {
            // Skip comments and empty lines
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            // Parse: timestamp | dots | unicode | context
            let parts: Vec<&str> = line.split(" | ").collect();
            if parts.len() >= 3 {
                // Parse dots from "1-2-3" or "space" format
                let dots = if parts[1] == "space" {
                    vec![]
                } else {
                    parts[1]
                        .split('-')
                        .filter_map(|s| s.parse::<u8>().ok())
                        .collect()
                };

                let cell = BrailleCell::from_dots(&dots);

                // Get output character
                let output = parts[2].chars().next().unwrap_or(' ');

                // Parse timestamp
                let timestamp = parts[0].parse().unwrap_or_else(|_| Local::now());

                // Get context if present
                let context = if parts.len() > 3 && parts[3] != "none" {
                    Some(parts[3].to_string())
                } else {
                    None
                };

                events.push(InputEvent {
                    timestamp,
                    cell,
                    output,
                    context,
                });
            }
        }

        Ok(events)
    }

    /// Clear the log file.
    pub fn clear_log(&self) -> Result<(), Box<dyn std::error::Error>> {
        std::fs::write(&self.log_path, "")?;
        if self.is_enabled() {
            self.write_header()?;
        }
        Ok(())
    }

    /// Get the size of the log file in bytes.
    pub fn log_size(&self) -> Result<u64, Box<dyn std::error::Error>> {
        Ok(std::fs::metadata(&self.log_path)?.len())
    }
}

impl Clone for InputLogger {
    fn clone(&self) -> Self {
        Self {
            log_file: self.log_file.clone(),
            enabled: self.enabled.clone(),
            log_path: self.log_path.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_event() {
        let cell = BrailleCell::from_dots(&[1, 2, 4]);
        let event = InputEvent {
            timestamp: Local::now(),
            cell,
            output: '⠍',
            context: Some("test.txt".to_string()),
        };

        assert_eq!(event.cell.bits(), 0b00001101);
        assert_eq!(event.output, '⠍');
        assert_eq!(event.context, Some("test.txt".to_string()));
    }

    #[test]
    fn test_logger_creation() {
        let logger = InputLogger::new(None).unwrap();
        assert!(!logger.is_enabled());
        assert!(logger.log_path().ends_with("input-history.log"));
    }

    #[test]
    fn test_enable_disable() {
        let logger = InputLogger::new(Some(PathBuf::from("/tmp/test-braille-log.log"))).unwrap();
        logger.enable().unwrap();
        assert!(logger.is_enabled());

        logger.disable();
        assert!(!logger.is_enabled());

        // Clean up
        let _ = std::fs::remove_file("/tmp/test-braille-log.log");
    }
}
