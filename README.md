# AB Voice

AB Voice is an offline-first Windows desktop voice typing application.

## Project goals

- Offline speech recognition powered by TinyASR.
- English-first application interface, logs, and documentation.
- English and Persian speech recognition.
- Modular monolith architecture with clear, simple layers.
- Core engine and foundational behavior implemented and tested before the user interface.
- Windows desktop support, with microphone selection, global hotkey activation, and text insertion into the active application planned for later milestones.
- Keep resource usage practical for modest Windows systems.

## Development principles

1. Build and validate the speech-recognition core first.
2. Keep platform-specific microphone and text-insertion code behind clear interfaces.
3. Add automated tests for logic that can be tested without physical audio devices.
4. Do not claim end-to-end microphone or global text-insertion support until tested on Windows.
5. Add the graphical user interface only after the core is stable.

## Architecture

- `ab_voice_core`: platform-independent types, configuration, errors, and contracts.
- `ab_voice_asr`: TinyASR adapter and model loading.
- `ab_voice_platform`: Windows microphone, hotkey, and text-insertion integrations.
- Desktop UI: deferred until the core pipeline is stable.

## TinyASR models

The current TinyASR integration expects:

- An uncompressed `.tzf` recognizer model.
- An uncompressed `silero_vad.onnx` file.

The upstream repository provides an English/Persian model pack named `en-fa.tzf.gz` and a compressed VAD asset named `silero_vad.onnx.gz`. Extract both archives before loading them with `ab_voice_asr::load_models`. Model assets are not committed to this repository.

Upstream: https://github.com/dkaraush/tinyasr

## Status

The Rust workspace and streaming TinyASR adapter are in place. Model loading requires local model assets. Microphone capture, global hotkeys, active-window text insertion, and the graphical interface are not implemented yet.
