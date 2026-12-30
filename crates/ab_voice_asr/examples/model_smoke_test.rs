//! Loads the local Persian model and runs a short silent audio session.
//!
//! Run from the repository root:
//! cargo run --release -p ab_voice_asr --example model_smoke_test

use std::error::Error;
use std::io;
use std::path::PathBuf;

use ab_voice_core::{RecognitionConfig, SpeechRecognizer};
use ab_voice_asr::{load_models, TinyAsrRecognizer};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let asr_path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("models/fa.tzf"));
    let vad_path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("models/silero_vad.onnx"));

    if !asr_path.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Persian ASR model not found: {}", asr_path.display()),
        )
        .into());
    }
    if !vad_path.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Silero VAD model not found: {}", vad_path.display()),
        )
        .into());
    }

    println!("Loading Persian TinyASR model...");
    let models = load_models(&asr_path, &vad_path, 2)?;
    let mut recognizer = TinyAsrRecognizer::new(&models);

    println!("Starting Persian recognition session...");
    recognizer.start(RecognitionConfig::default())?;

    // Feed two seconds of silence in short chunks. This checks the complete
    // model/session/audio path without requiring a microphone or recording.
    let silence = vec![0.0_f32; 8_000];
    let mut update_count = 0usize;
    for _ in 0..4 {
        update_count += recognizer.push_audio(&silence)?.len();
    }
    update_count += recognizer.finish()?.len();

    println!("PASS: Persian model loaded and audio session completed.");
    println!("Transcript updates produced for silence: {update_count}");
    println!("No microphone or network access was used by this test.");
    Ok(())
}
