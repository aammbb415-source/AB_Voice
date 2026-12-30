//! Platform-independent domain types and contracts for AB Voice.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    pub sample_rate_hz: u32,
    pub channels: u16,
}

impl AudioFormat {
    pub const ASR_INPUT: Self = Self { sample_rate_hz: 16_000, channels: 1 };
}

/// Runtime options for Persian-only recognition.
#[derive(Debug, Clone, PartialEq)]
pub struct RecognitionConfig {
    pub audio_format: AudioFormat,
    pub beam_size: usize,
    pub low_cpu: bool,
}

impl Default for RecognitionConfig {
    fn default() -> Self {
        Self { audio_format: AudioFormat::ASR_INPUT, beam_size: 2, low_cpu: true }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptUpdate {
    pub text: String,
    pub is_final: bool,
}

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

/// Contract implemented by a Persian-only speech-recognition engine.
pub trait SpeechRecognizer {
    fn start(&mut self, config: RecognitionConfig) -> Result<(), RecognitionError>;
    fn push_audio(&mut self, samples: &[f32]) -> Result<Vec<TranscriptUpdate>, RecognitionError>;
    fn finish(&mut self) -> Result<Vec<TranscriptUpdate>, RecognitionError>;
    fn reset(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_persian_ready_low_cpu_settings() {
        let config = RecognitionConfig::default();
        assert_eq!(config.audio_format, AudioFormat::ASR_INPUT);
        assert_eq!(config.beam_size, 2);
        assert!(config.low_cpu);
    }

    #[test]
    fn asr_audio_format_is_mono_16khz() {
        assert_eq!(AudioFormat::ASR_INPUT.sample_rate_hz, 16_000);
        assert_eq!(AudioFormat::ASR_INPUT.channels, 1);
    }
}
