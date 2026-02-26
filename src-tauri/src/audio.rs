//! Audio synthesis for mechanical brailler sounds.
//!
//! This module generates and plays synthesized mechanical sounds
//! using the rodio library, avoiding the need for external audio files.

use rodio::{OutputStream, OutputStreamHandle, Sink, Source};
use std::sync::{Arc, Mutex, OnceLock};

/// Global audio output stream handle.
/// This is lazy-initialized because it can only be created once per process.
static OUTPUT_STREAM_HANDLE: OnceLock<OutputStreamHandle> = OnceLock::new();

/// Initialize the global audio output stream.
pub fn init_audio() -> Result<(), Box<dyn std::error::Error>> {
    let (_stream, stream_handle) = OutputStream::try_default()?;
    // We need to keep the stream alive, but we can't store it in a static
    // We'll leak it to keep it alive for the program duration
    Box::leak(Box::new(_stream));
    OUTPUT_STREAM_HANDLE
        .set(stream_handle)
        .map_err(|_| "Audio already initialized")?;
    Ok(())
}

/// Audio manager for playing synthesized mechanical sounds.
///
/// Note: This doesn't own the OutputStream to avoid Send/Sync issues.
/// The stream is kept alive globally.
pub struct AudioManager {
    sink: Arc<Mutex<Sink>>,
    click_volume: Arc<Mutex<f32>>,
    emboss_volume: Arc<Mutex<f32>>,
}

impl AudioManager {
    /// Create a new audio manager.
    ///
    /// Returns an error if audio output has not been initialized.
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let stream_handle = OUTPUT_STREAM_HANDLE
            .get()
            .ok_or("Audio not initialized. Call init_audio() first.")?;

        let sink = Sink::try_new(stream_handle)?;

        // Don't block when sound finishes
        sink.sleep_until_end();

        Ok(Self {
            sink: Arc::new(Mutex::new(sink)),
            click_volume: Arc::new(Mutex::new(0.5)),
            emboss_volume: Arc::new(Mutex::new(0.5)),
        })
    }

    /// Play a mechanical click sound (when a dot key is pressed).
    pub fn play_click(&self) {
        let click_sound = self.synthesize_click();
        let volume = *self.click_volume.lock().unwrap();
        let sink = self.sink.lock().unwrap();
        sink.append(click_sound.amplify(volume));
    }

    /// Play an embossing sound (when a braille cell is committed).
    pub fn play_emboss(&self) {
        let emboss_sound = self.synthesize_emboss();
        let volume = *self.emboss_volume.lock().unwrap();
        let sink = self.sink.lock().unwrap();
        sink.append(emboss_sound.amplify(volume));
    }

    /// Set the click volume (0.0 to 1.0).
    pub fn set_click_volume(&self, volume: f32) {
        *self.click_volume.lock().unwrap() = volume.clamp(0.0, 1.0);
    }

    /// Set the emboss volume (0.0 to 1.0).
    pub fn set_emboss_volume(&self, volume: f32) {
        *self.emboss_volume.lock().unwrap() = volume.clamp(0.0, 1.0);
    }

    /// Get the current click volume.
    pub fn click_volume(&self) -> f32 {
        *self.click_volume.lock().unwrap()
    }

    /// Get the current emboss volume.
    pub fn emboss_volume(&self) -> f32 {
        *self.emboss_volume.lock().unwrap()
    }

    /// Stop all currently playing sounds.
    pub fn stop_all(&self) {
        let sink = self.sink.lock().unwrap();
        sink.stop();
    }

    /// Synthesize a mechanical click sound.
    ///
    /// Creates a short, sharp transient with exponential decay
    /// and some noise for mechanical texture.
    fn synthesize_click(&self) -> rodio::source::TakeDuration<rodio::source::SineWave> {
        // For now, use a simple sine wave as a placeholder
        // A proper implementation would use custom audio samples
        rodio::source::SineWave::new(440.0).take_duration(std::time::Duration::from_millis(5))
    }

    /// Synthesize an embossing sound (deeper, longer).
    ///
    /// Creates a lower-frequency sound that simulates the paper
    /// being embossed by the brailler mechanism.
    fn synthesize_emboss(&self) -> rodio::source::TakeDuration<rodio::source::SineWave> {
        // For now, use a simple lower-frequency sine wave as a placeholder
        // A proper implementation would use custom audio samples
        rodio::source::SineWave::new(150.0).take_duration(std::time::Duration::from_millis(80))
    }
}

impl Clone for AudioManager {
    fn clone(&self) -> Self {
        Self {
            sink: self.sink.clone(),
            click_volume: self.click_volume.clone(),
            emboss_volume: self.emboss_volume.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // Requires audio device
    fn test_audio_manager() {
        init_audio().unwrap();
        let audio = AudioManager::new().unwrap();
        audio.set_click_volume(0.7);
        assert_eq!(audio.click_volume(), 0.7);

        audio.play_click();
        std::thread::sleep(Duration::from_millis(100));

        audio.play_emboss();
        std::thread::sleep(Duration::from_millis(200));
    }
}
