//! Transcribe a 16 kHz mono 16-bit PCM WAV file using the Persian TinyASR model.

use std::{env, error::Error, path::Path};

use ab_voice_core::{RecognitionConfig, SpeechRecognizer};
use ab_voice_asr::{TinyAsrRecognizer, load_models};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!("Usage: transcribe_wav <asr-model.tzf> <vad-model.onnx> <audio.wav>");
        std::process::exit(2);
    }

    let asr_path = Path::new(&args[1]);
    let vad_path = Path::new(&args[2]);
    let wav_path = Path::new(&args[3]);

    let mut reader = hound::WavReader::open(wav_path)?;
    let spec = reader.spec();
    if spec.channels != 1
        || spec.sample_rate != 16_000
        || spec.sample_format != hound::SampleFormat::Int
        || spec.bits_per_sample != 16
    {
        return Err(format!(
            "Unsupported WAV format: expected 16 kHz, mono, 16-bit PCM; got {} Hz, {} channel(s), {:?}, {} bits.",
            spec.sample_rate, spec.channels, spec.sample_format, spec.bits_per_sample
        ).into());
    }

    let models = load_models(asr_path, vad_path, 2)?;
    let mut recognizer = TinyAsrRecognizer::new(&models);
    recognizer.start(RecognitionConfig::default())?;

    let mut chunk = Vec::with_capacity(8_000);
    for sample in reader.samples::<i16>() {
        let sample = sample?;
        chunk.push(f32::from(sample) / 32_768.0);
        if chunk.len() == 8_000 {
            print_updates(recognizer.push_audio(&chunk)?);
            chunk.clear();
        }
    }
    if !chunk.is_empty() {
        print_updates(recognizer.push_audio(&chunk)?);
    }
    print_updates(recognizer.finish()?);
    println!();

    Ok(())
}

fn print_updates(updates: Vec<ab_voice_core::TranscriptUpdate>) {
    for update in updates {
        if update.is_final {
            print!("{}", update.text);
        }
    }
}
