//! Platform-independent domain types and contracts for AB Voice.

/// Audio format expected by the TinyASR integration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    /// Samples per second.
    pub sample_rate_hz: u32,
    /// Number of interleaved channels.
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

impl RecognitionLanguage {
    pub const fn tinyasr_code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Persian => "fa",
        }
    }
}

/// Runtime options for a recognition session.
#[derive(Debug, Clone, PartialEq)]
pub struct RecognitionConfig {
    pub language: RecognitionLanguage,
    pub audio_format: AudioFormat,
    /// Beam width for full-context decoding. 1 is fastest; larger values may improve accuracy.
    pub beam_size: usize,
    /// Prefer lower CPU usage during live recognition.
    pub low_cpu: bool,
}

impl Default for RecognitionConfig {
    fn default() -> Self {
        Self {
            language: RecognitionLanguage::English,
            audio_format: AudioFormat::ASR_INPUT,
            beam_size: 2,
            low_cpu: true,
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
    fn default_config_uses_english_and_low_cpu_settings() {
        let config = RecognitionConfig::default();

        assert_eq!(config.language, RecognitionLanguage::English);
        assert_eq!(config.audio_format, AudioFormat::ASR_INPUT);
        assert_eq!(config.beam_size, 2);
        assert!(config.low_cpu);
    }

    #[test]
    fn language_codes_match_tinyasr_model_codes() {
        assert_eq!(RecognitionLanguage::English.tinyasr_code(), "en");
        assert_eq!(RecognitionLanguage::Persian.tinyasr_code(), "fa");
    }

    #[test]
    fn asr_audio_format_is_mono_16khz() {
        assert_eq!(AudioFormat::ASR_INPUT.sample_rate_hz, 16_000);
        assert_eq!(AudioFormat::ASR_INPUT.channels, 1);
    }
}
