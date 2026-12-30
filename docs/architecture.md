# Architecture

## Direction

AB Voice uses a modular monolith with simple layering. The Persian recognition
core is implemented and validated before the graphical interface is started.

## Workspace

- ab_voice_core: platform-independent configuration, domain types, errors,
  and the speech-recognizer contract.
- ab_voice_asr: TinyASR model loading and streaming Persian recognition adapter.
- ab_voice_platform: operating-system integrations such as audio capture,
  global hotkeys, and active-window text insertion.
- Desktop UI: intentionally deferred until the foundational pipeline is stable.

## Audio contract

TinyASR accepts mono f32 PCM samples at 16,000 Hz, normalized to [-1, 1].
Audio capture and resampling will be implemented in the platform/audio layer.

## Language behavior

The application interface, logs, and documentation are English. Speech
recognition is Persian only and uses TinyASR language code fa. There is no
runtime language selector and no English recognition mode.

The standalone upstream model pack fa.tzf.gz is used instead of the
combined en-fa.tzf.gz pack. The VAD asset is distributed separately as
silero_vad.onnx.gz. Both must be extracted before the current Rust loader
can read them. Model binaries are not stored in this source repository.

## TinyASR integration

The adapter uses TinyASR's native Rust API directly and pins the dependency to
an upstream commit for reproducible builds. It does not use the C API or unsafe
FFI.

The loaded tinyasr::Models value must outlive every recognition session.
TinyAsrRecognizer therefore borrows the model set rather than owning it.
Streaming events are converted into application-level partial and final text
updates. End-of-turn diagnostic events are not exposed as transcript text.

The default recognition options use a modest beam width and TinyASR's
low-CPU live-session mode. These are configurable in RecognitionConfig.

## Implementation sequence

1. Verify the upstream TinyASR API, Persian model asset, licensing, and Windows build.
2. Integrate and test the TinyASR streaming adapter with the Persian-only model.
3. Add microphone capture and audio-format conversion.
4. Add session lifecycle, partial/final transcript handling, and error recovery.
5. Add Windows global hotkey and text insertion integrations.
6. Add automated CI checks and Windows-specific validation.
7. Build the graphical interface last.

## Current limitations

The ASR adapter is implemented, but real transcription still requires local
model assets and a Windows/runtime integration test. Microphone capture,
global hotkeys, active-window text insertion, and the graphical interface are
not implemented yet.

## Model smoke test

Once models/fa.tzf and models/silero_vad.onnx are downloaded, run scripts/test-model.ps1 on Windows. The example loads the standalone Persian model, starts a session fixed to language code fa, feeds two seconds of synthetic silence, and finishes the session. This validates model loading and the runtime audio path without a microphone. It does not measure recognition accuracy; that requires a real Persian speech sample.
