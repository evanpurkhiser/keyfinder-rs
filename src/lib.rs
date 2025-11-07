//! High-level musical key detection for audio files.
//!
//! This crate provides a simple, batteries-included API for detecting the musical
//! key of audio files. It handles audio decoding (via ffmpeg) and key detection
//! (via libkeyfinder) with a clean Rust interface.
//!
//! # Quick Start
//!
//! ```no_run
//! use keyfinder::{detect_key_from_file, KeyNotation};
//!
//! let key = detect_key_from_file("song.mp3", KeyNotation::Standard)?;
//! println!("Key: {}", key);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Working with decoded audio
//!
//! If you already have decoded audio samples, you can use the lower-level API:
//!
//! ```
//! use keyfinder::detect_key;
//! use libkeyfinder_sys::KeyFinderKey;
//!
//! let samples: Vec<f32> = vec![0.0; 44100]; // Your decoded PCM audio
//! let key = detect_key(&samples, 44100, 2)?;
//!
//! match key {
//!     KeyFinderKey::AMajor => println!("A Major"),
//!     KeyFinderKey::Silence => println!("Silent audio"),
//!     _ => println!("{:?}", key),
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub mod audio;
mod notation;

pub use libkeyfinder_sys::{AudioData, KeyFinder, KeyFinderKey};
pub use notation::KeyNotation;

use anyhow::{Context, Result};

/// Detect the musical key from decoded PCM audio samples.
///
/// # Arguments
///
/// * `samples` - Decoded PCM audio samples in the range [-1.0, 1.0]
/// * `sample_rate` - Sample rate in Hz (e.g., 44100)
/// * `channels` - Number of audio channels (1 for mono, 2 for stereo)
///
/// # Example
///
/// ```
/// use keyfinder::detect_key;
///
/// let samples: Vec<f32> = vec![0.0; 44100];
/// let key = detect_key(&samples, 44100, 2)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn detect_key(samples: &[f32], sample_rate: u32, channels: u32) -> Result<KeyFinderKey> {
    let mut audio = AudioData::new();
    audio.set_frame_rate(sample_rate);
    audio.set_channels(channels);
    audio.extend(samples.iter().copied());

    let mut kf = KeyFinder::new();
    Ok(kf.key_of_audio(&audio))
}

/// Detect the musical key from an audio file and return it as a formatted string.
///
/// This function handles audio decoding and returns the key in the specified notation.
///
/// # Arguments
///
/// * `path` - Path to the audio file
/// * `notation` - Key notation format to use
///
/// # Example
///
/// ```no_run
/// use keyfinder::{detect_key_from_file, KeyNotation};
///
/// let key = detect_key_from_file("song.mp3", KeyNotation::Standard)?;
/// println!("Key: {}", key);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn detect_key_from_file(path: &str, notation: KeyNotation) -> Result<String> {
    let audio = audio::decode_audio_file(path)
        .with_context(|| format!("Failed to decode audio file: {}", path))?;

    let mut kf = KeyFinder::new();
    let key = kf.key_of_audio(&audio);

    Ok(notation.format(key).to_string())
}
