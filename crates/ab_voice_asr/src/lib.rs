//! Speech-recognition engine integrations.
//!
//! The TinyASR adapter will be implemented here after its current public Rust
//! API, model-loading flow, and Windows build requirements have been verified.
//! Keeping this boundary separate prevents upstream-specific details from
//! leaking into the application core.

use ab_voice_core::{RecognitionConfig, RecognitionError, SpeechRecognizer, TranscriptUpdate};

/// Temporary adapter boundary. This type intentionally reports that the
/// engine is not wired up yet rather than pretending to perform recognition.
#[derive(Debug, Default)]
pub struct TinyAsrRecognizer {
    session_started: bool,
}

impl SpeechRecognizer for TinyAsrRecognizer {
    fn start(&mut self, _config: RecognitionConfig) -> Result<(), RecognitionError> {
        Err(RecognitionError::EngineUnavailable(
            "TinyASR integration is not implemented yet".to_owned(),
        ))
    }

    fn push_audio(&mut self, _samples: &[f32]) -> Result<Vec<TranscriptUpdate>, RecognitionError> {
        if !self.session_started {
            return Err(RecognitionError::SessionNotStarted);
        }

        Err(RecognitionError::EngineUnavailable(
            "TinyASR integration is not implemented yet".to_owned(),
        ))
    }

    fn finish(&mut self) -> Result<Vec<TranscriptUpdate>, RecognitionError> {
        if !self.session_started {
            return Err(RecognitionError::SessionNotStarted);
        }

        Err(RecognitionError::EngineUnavailable(
            "TinyASR integration is not implemented yet".to_owned(),
        ))
    }

    fn reset(&mut self) {
        self.session_started = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unimplemented_engine_fails_explicitly() {
        let mut recognizer = TinyAsrRecognizer::default();

        let result = recognizer.start(RecognitionConfig::default());

        assert!(matches!(result, Err(RecognitionError::EngineUnavailable(_))));
    }

    #[test]
    fn audio_cannot_be_submitted_before_session_start() {
        let mut recognizer = TinyAsrRecognizer::default();

        assert_eq!(
            recognizer.push_audio(&[0.0; 160]),
            Err(RecognitionError::SessionNotStarted)
        );
    }
}
