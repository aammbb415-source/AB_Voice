# AB Voice

AB Voice is an offline-first Windows desktop Persian voice typing application.

## Project goals

- Offline Persian speech recognition powered by TinyASR.
- English application interface, logs, and documentation.
- Persian speech recognition only; English recognition is intentionally out of scope.
- Modular monolith architecture with clear, simple layers.
- Core engine and foundational behavior implemented and tested before the user interface.
- Windows desktop support, with microphone selection, global hotkey activation, and text insertion into the active application planned for later milestones.
- Keep resource usage practical for modest Windows systems.

## Development principles

1. Build and validate the Persian speech-recognition core first.
2. Keep platform-specific microphone and text-insertion code behind clear interfaces.
3. Add automated tests for logic that can be tested without physical audio devices.
4. Do not claim end-to-end microphone or global text-insertion support until tested on Windows.
5. Add the graphical user interface only after the core is stable.

## Architecture

- ab_voice_core: platform-independent types, configuration, errors, and contracts.
- ab_voice_asr: TinyASR adapter and model loading, fixed to Persian (fa).
- ab_voice_platform: Windows microphone, hotkey, and text-insertion integrations.
- Desktop UI: deferred until the core pipeline is stable.

## TinyASR model setup

The application uses the standalone Persian TinyASR model and the shared Silero VAD model. Model binaries are downloaded locally and are intentionally excluded from Git.

From the repository root, run this in Windows PowerShell:

    .\scripts\download-models.ps1

The script downloads and extracts these files into the models directory:

- models\fa.tzf
- models\silero_vad.onnx

Run it again to reuse existing files. To download them again, use:

    .\scripts\download-models.ps1 -Force

The Rust adapter currently expects the extracted, uncompressed files. Pass their paths to ab_voice_asr::load_models.

Model source: https://huggingface.co/TelegramMessenger/TinyASR
Engine source: https://github.com/dkaraush/tinyasr

## Status

The Rust workspace and streaming TinyASR adapter are in place, and the model setup script targets the standalone Persian model. A GitHub Actions validation run is required before marking the Rust integration as verified. Microphone capture, global hotkeys, active-window text insertion, and the graphical interface are not implemented yet.

## Persian model smoke test

After downloading the model files, run the model-loading and audio-session smoke test from Windows PowerShell:

    .\scripts\test-model.ps1

This runs the release example with two seconds of silent, synthetic audio. It verifies that the standalone Persian model and VAD files load and that a Persian recognition session can process audio and finish without a microphone. Silence is not a transcription-accuracy test; a real Persian speech sample is required for that later validation.

You can also run the example directly:

    cargo run --release -p ab_voice_asr --example model_smoke_test

## Transcribe a Persian WAV file

A real-speech test is available after the model files have been downloaded. The input must be a WAV file containing **16 kHz, mono, 16-bit PCM** audio.

From the repository root, run:

    cargo run --release -p ab_voice_asr --example transcribe_wav -- models/fa.tzf models/silero_vad.onnx path/to/persian-audio.wav

The example prints committed Persian transcription text. It does not record from a microphone or resample audio. Audio in another format must be converted to the required WAV format first.
