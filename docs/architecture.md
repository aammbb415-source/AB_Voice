# Architecture

## Direction

AB Voice uses a modular monolith with simple layering. The first milestone is
the recognition core, not the graphical interface.

## Workspace

- `ab_voice_core`: platform-independent configuration, domain types, errors,
  and the speech-recognizer contract.
- `ab_voice_asr`: ASR engine adapters. TinyASR belongs here.
- `ab_voice_platform`: operating-system integrations such as audio capture,
  global hotkeys, and active-window text insertion.
- Desktop UI: intentionally deferred until the foundational pipeline is stable.

## Initial audio contract

The initial ASR input contract is mono, 16,000 samples per second, represented
as normalized `f32` PCM samples at the application boundary. The actual
TinyASR adapter must verify and perform any conversion required by the upstream
API.

## Language behavior

The application interface, logs, documentation, and default recognition
language are English. Persian recognition remains an explicit selectable
recognition language; it does not imply a Persian user interface.

## Implementation sequence

1. Verify the upstream TinyASR API, model assets, licensing, and Windows build.
2. Implement and test the TinyASR adapter.
3. Add microphone capture and audio-format conversion.
4. Add session lifecycle, partial/final transcript handling, and error recovery.
5. Add Windows global hotkey and text insertion integrations.
6. Add automated CI checks and Windows-specific validation.
7. Build the graphical interface last.

## Current limitations

No actual speech recognition, microphone capture, global hotkey, or text
insertion is implemented yet. The current crates define boundaries only.
