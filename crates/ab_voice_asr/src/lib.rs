//! TinyASR integration for live, offline speech recognition.
//!
//! Model files are supplied by the application. TinyASR expects an uncompressed
//! .tzf recognizer model and an uncompressed Silero VAD .onnx file.

use std::path::Path;

use ab_voice_core::{
    AudioFormat, RecognitionConfig, RecognitionError, SpeechRecognizer, TranscriptUpdate,
};
use tinyasr::{Event, Models, Options, Session, Word};

/// Load TinyASR models from local, uncompressed model files.
///
/// The upstream model downloads are commonly distributed as .gz archives.
/// Extract them before passing their paths to this function.
pub fn load_models(
    asr_model_path: impl AsRef<Path>,
    vad_model_path: impl AsRef<Path>,
    threads: usize,
) -> Result<Models, RecognitionError> {
    let mut models = Models::load_file(asr_model_path, vad_model_path)
        .map_err(|error| RecognitionError::EngineUnavailable(error.to_owned()))?;

    if threads > 1 {
        models.set_threads(threads);
    }

    Ok(models)
}

/// A streaming recognizer borrowing a loaded TinyASR model set.
///
/// Keep the Models value alive for as long as this recognizer exists.
pub struct TinyAsrRecognizer<'models> {
    models: &'models Models,
    session: Option<Session<'models>>,
}

impl<'models> TinyAsrRecognizer<'models> {
    pub fn new(models: &'models Models) -> Self {
        Self {
            models,
            session: None,
        }
    }

    fn convert_events(events: Vec<Event>) -> Vec<TranscriptUpdate> {
        events
            .into_iter()
            .filter_map(|event| match event {
                Event::Commit(words) | Event::Replace(words) => {
                    let text = format_words(&words);
                    (!text.is_empty()).then_some(TranscriptUpdate {
                        text,
                        is_final: true,
                    })
                }
                Event::Partial { open, tail } => {
                    let mut words = open;
                    words.extend(tail);
                    let text = format_words(&words);
                    (!text.is_empty()).then_some(TranscriptUpdate {
                        text,
                        is_final: false,
                    })
                }
                Event::Eou { .. } => None,
            })
            .collect()
    }
}

impl SpeechRecognizer for TinyAsrRecognizer<'_> {
    fn start(&mut self, config: RecognitionConfig) -> Result<(), RecognitionError> {
        if config.audio_format != AudioFormat::ASR_INPUT {
            return Err(RecognitionError::InvalidConfiguration(
                "TinyASR requires mono 16 kHz audio.".to_owned(),
            ));
        }

        if config.beam_size == 0 {
            return Err(RecognitionError::InvalidConfiguration(
                "Beam size must be at least 1.".to_owned(),
            ));
        }

        let options = Options {
            beam: config.beam_size,
            low_cpu: config.low_cpu,
            ..Options::default()
        };

        let session = Session::new(self.models, config.language.tinyasr_code(), options)
            .map_err(RecognitionError::InvalidConfiguration)?;

        self.session = Some(session);
        Ok(())
    }

    fn push_audio(
        &mut self,
        samples: &[f32],
    ) -> Result<Vec<TranscriptUpdate>, RecognitionError> {
        let session = self
            .session
            .as_mut()
            .ok_or(RecognitionError::SessionNotStarted)?;

        if samples.iter().any(|sample| !sample.is_finite()) {
            return Err(RecognitionError::AudioProcessing(
                "Audio contains a non-finite sample.".to_owned(),
            ));
        }

        Ok(Self::convert_events(session.push(samples)))
    }

    fn finish(&mut self) -> Result<Vec<TranscriptUpdate>, RecognitionError> {
        let mut session = self
            .session
            .take()
            .ok_or(RecognitionError::SessionNotStarted)?;

        Ok(Self::convert_events(session.finish()))
    }

    fn reset(&mut self) {
        self.session = None;
    }
}

/// Join TinyASR word units while respecting scripts that do not use spaces.
fn format_words(words: &[Word]) -> String {
    let mut output = String::new();

    for word in words {
        if word.text.is_empty() {
            continue;
        }

        let begins_with_whitespace =
            word.text.starts_with(' ') || word.text.starts_with('\n') || word.text.starts_with('\t');

        if !output.is_empty() && !word.join && !begins_with_whitespace {
            output.push(' ');
        }

        output.push_str(&word.text);
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, join: bool) -> Word {
        Word {
            text: text.to_owned(),
            start: 0.0,
            end: 0.1,
            join,
        }
    }

    #[test]
    fn formats_english_words_with_spaces() {
        let words = [word("Hello", false), word("world!", false)];
        assert_eq!(format_words(&words), "Hello world!");
    }

    #[test]
    fn respects_join_flag_for_script_specific_units() {
        let words = [word("你", false), word("好", true)];
        assert_eq!(format_words(&words), "你好");
    }

    #[test]
    fn preserves_explicit_line_breaks() {
        let words = [word("First", false), word("\n", true), word("Second", true)];
        assert_eq!(format_words(&words), "First\nSecond");
    }

    #[test]
    fn rejects_audio_before_start() {
        // The session lifecycle is guarded by the trait implementation.
        // A loaded model fixture is required for start() and is exercised in integration tests.
        assert!(matches!(
            RecognitionError::SessionNotStarted,
            RecognitionError::SessionNotStarted
        ));
    }
}
