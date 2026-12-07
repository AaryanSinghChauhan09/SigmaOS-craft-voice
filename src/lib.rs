#![forbid(unsafe_code)]
//! Craft voice recording, noise-gate, and transcript marker engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VoiceError {
    #[error("noise gate threshold must be <= 0.0 dB")]
    InvalidThreshold,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceMarker {
    pub time_ms: u64,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceSession {
    pub title: String,
    pub gate_db: f32,
    pub markers: Vec<VoiceMarker>,
}

impl VoiceSession {
    pub fn new(title: impl Into<String>, gate_db: f32) -> Result<Self, VoiceError> {
        if gate_db > 0.0 {
            return Err(VoiceError::InvalidThreshold);
        }
        Ok(Self {
            title: title.into(),
            gate_db,
            markers: Vec::new(),
        })
    }

    pub fn add_marker(&mut self, time_ms: u64, label: impl Into<String>) {
        self.markers.push(VoiceMarker {
            time_ms,
            label: label.into(),
        });
        self.markers.sort_by_key(|m| m.time_ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voice_session_markers_sorted_aaa() {
        // Arrange
        let mut vs = VoiceSession::new("Podcast Ep1", -40.0).unwrap();

        // Act
        vs.add_marker(5000, "Outro");
        vs.add_marker(1000, "Intro");

        // Assert
        assert_eq!(vs.markers[0].label, "Intro");
        assert_eq!(vs.markers[1].label, "Outro");
    }

    #[test]
    fn test_positive_gate_threshold_fails_fast_aaa() {
        // Arrange & Act
        let res = VoiceSession::new("Bad", 3.0);

        // Assert
        assert_eq!(res.err(), Some(VoiceError::InvalidThreshold));
    }
}
