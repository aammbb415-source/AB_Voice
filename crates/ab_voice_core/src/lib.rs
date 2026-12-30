//! Platform-independent domain types and contracts for AB Voice.

/// Audio format expected by the initial TinyASR integration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    /// Samples per second. TinyASR integration is expected to use 16 kHz.
    pub sample_rate_hz: u32,
    /// Number of interleaved channels. The initial pipeline uses mono audio.
    pub channels: u16,
}

impl AudioFormat {
    pub const ASR_INPUT: Self = Self {
        sample_rate_hz: 16_000,
        channels: 1,
    };
}

/// Language selected for a recognition session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecognitionLanguage {
    English,
    Persian,
}

/// Runtime options for a recognition session.
#[derive(Debug, Clone, PartialEq)]
pub struct RecognitionConfig {
    pub language: RecognitionLanguage,
    pub audio_format: AudioFormat,
}

impl Default for RecognitionConfig {
    fn default() -> Self {
        Self {
            language: RecognitionLanguage::English,
            audio_format: AudioFormat::ASR_INPUT,
        }
    }
}

/// A partial or final text update produced by an ASR engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptUpdate {
    pub text: String,
    pub is_final: bool,
}

/// Errors returned by recognition implementations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecognitionError {
    InvalidConfiguration(String),
    EngineUnavailable(String),
    AudioProcessing(String),
    SessionNotStarted,
}

impl std::fmt::Display for RecognitionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfiguration(message) => write!(formatter, "Invalid configuration: {message}"),
            Self::EngineUnavailable(message) => write!(formatter, "Recognition engine unavailable: {message}"),
            Self::AudioProcessing(message) => write!(formatter, "Audio processing failed: {message}"),
            Self::SessionNotStarted => formatter.write_str("Recognition session has not been started"),
        }
    }
}

impl std::error::Error for RecognitionError {}

/// Contract implemented by a speech-recognition engine.
pub trait SpeechRecognizer {
    fn start(&mut self, config: RecognitionConfig) -> Result<(), RecognitionError>;

    /// Submit mono PCM samples normalized to the configured sample format.
    fn push_audio(&mut self, samples: &[f32]) -> Result<Vec<TranscriptUpdate>, RecognitionError>;

    fn finish(&mut self) -> Result<Vec<TranscriptUpdate>, RecognitionError>;

    fn reset(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_english_and_asr_audio_format() {
        let config = RecognitionConfig::default();

        assert_eq!(config.language, RecognitionLanguage::English);
        assert_eq!(config.audio_format, AudioFormat::ASR_INPUT);
    }

    #[test]
    fn asr_audio_format_is_mono_16khz() {
        assert_eq!(AudioFormat::ASR_INPUT.sample_rate_hz, 16_000);
        assert_eq!(AudioFormat::ASR_INPUT.channels, 1);
    }
}
