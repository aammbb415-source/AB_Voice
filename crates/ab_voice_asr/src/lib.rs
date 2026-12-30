//! TinyASR integration for live, offline Persian speech recognition.

use std::path::Path;

use ab_voice_core::{AudioFormat, RecognitionConfig, RecognitionError, SpeechRecognizer, TranscriptUpdate};
use tinyasr::{Event, Models, Options, Session, Word};

const RECOGNITION_LANGUAGE: &str = "fa";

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

/// A streaming Persian recognizer borrowing a loaded TinyASR model set.
pub struct TinyAsrRecognizer<'models> {
    models: &'models Models,
    session: Option<Session<'models>>,
}

impl<'models> TinyAsrRecognizer<'models> {
    pub fn new(models: &'models Models) -> Self {
        Self { models, session: None }
    }

    fn convert_events(events: Vec<Event>) -> Vec<TranscriptUpdate> {
        events.into_iter().filter_map(|event| match event {
            Event::Commit(words) | Event::Replace(words) => {
                let text = format_words(&words);
                (!text.is_empty()).then_some(TranscriptUpdate { text, is_final: true })
            }
            Event::Partial { open, tail } => {
                let mut words = open;
                words.extend(tail);
                let text = format_words(&words);
                (!text.is_empty()).then_some(TranscriptUpdate { text, is_final: false })
            }
            Event::Eou { .. } => None,
        }).collect()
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
        let session = Session::new(self.models, RECOGNITION_LANGUAGE, options)
            .map_err(RecognitionError::InvalidConfiguration)?;
        self.session = Some(session);
        Ok(())
    }

    fn push_audio(&mut self, samples: &[f32]) -> Result<Vec<TranscriptUpdate>, RecognitionError> {
        let session = self.session.as_mut().ok_or(RecognitionError::SessionNotStarted)?;
        if samples.iter().any(|sample| !sample.is_finite() || !(-1.0..=1.0).contains(sample)) {
            return Err(RecognitionError::AudioProcessing(
                "PCM samples must be finite and normalized to [-1.0, 1.0].".to_owned(),
            ));
        }
        Ok(Self::convert_events(session.push(samples)))
    }

    fn finish(&mut self) -> Result<Vec<TranscriptUpdate>, RecognitionError> {
        let mut session = self.session.take().ok_or(RecognitionError::SessionNotStarted)?;
        Ok(Self::convert_events(session.finish()))
    }

    fn reset(&mut self) {
        self.session = None;
    }
}

fn format_words(words: &[Word]) -> String {
    let mut output = String::new();
    for word in words {
        if word.text.is_empty() {
            continue;
        }
        let begins_with_whitespace = word.text.starts_with(' ')
            || word.text.starts_with('\n')
            || word.text.starts_with('\t');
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
        Word { text: text.to_owned(), start: 0.0, end: 0.1, join }
    }

    #[test]
    fn formats_persian_words_with_spaces() {
        let words = [word("سلام", false), word("دنیا!", false)];
        assert_eq!(format_words(&words), "سلام دنیا!");
    }

    #[test]
    fn respects_join_flag_for_persian_half_space() {
        let words = [word("می", false), word("روم", true)];
        assert_eq!(format_words(&words), "می‌روم");
    }

    #[test]
    fn preserves_explicit_line_breaks() {
        let words = [word("اول", false), word("\n", true), word("دوم", true)];
        assert_eq!(format_words(&words), "اول\nدوم");
    }
}
