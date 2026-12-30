//! Operating-system integrations live here.
//!
//! Planned Windows implementations include microphone capture, global hotkey
//! registration, and inserting recognized text into the foreground app.
//! These are deliberately not implemented until the core ASR pipeline is
//! working and the Windows-specific behavior can be tested.

/// Identifies the platform services required by the desktop application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformCapability {
    MicrophoneCapture,
    GlobalHotkey,
    ActiveWindowTextInsertion,
}
