# AB Voice

AB Voice is an offline-first Windows desktop voice typing application.

## Project goals

- Speech recognition powered by TinyASR.
- English-first application interface and documentation.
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

## Planned structure

```text
AB_Voice/
├── crates/
│   ├── ab_voice_core/
│   ├── ab_voice_asr/
│   └── ab_voice_platform/
├── docs/
├── tests/
├── Cargo.toml
└── README.md
```

The structure is provisional and will be refined after inspecting the upstream TinyASR API and its Windows build requirements.

## Status

Early project setup. No working speech-recognition pipeline is implemented yet.
