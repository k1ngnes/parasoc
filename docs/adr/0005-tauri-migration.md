# ADR-0005: Migrate the desktop host to Rust and Tauri 2

Status: Accepted. Supersedes [ADR-0001](0001-desktop-framework.md).

## Context

Parasoc runs alongside games. We want to see whether a Rust host can reduce idle resource use and support reliable shortcut release detection for push-to-talk. Evaluating this now limits rework because audio capture, transcription and Twitch integration are still ahead.

## Decision

Use Rust and Tauri 2 as the primary desktop host on [Arch Linux first](0006-arch-linux-first.md). Retain React and TypeScript for the UI, [separate overlay windows](0004-overlay-architecture.md) and Python with faster-whisper for local transcription.

## Alternatives and trade-offs

Electron has verified gameplay behavior on Windows and a shared TypeScript stack. Both frameworks need testing on Arch Linux. Tauri introduces Rust and Cargo alongside npm and requires testing with each target platform's WebView. Resource savings and shortcut reliability remain open questions.

## Rationale and follow-up

The Tauri host demonstrated visible, click-through overlays in gameplay on Arch Linux, portal shortcut registration and startup placement on both monitors. Electron overlay visibility on Umbriel remains unresolved. Keep Electron runnable as a reference. The decision prioritizes the working Arch path. Comparative resource usage and extended gameplay shortcut reliability remain open [follow-up checks](../ROADMAP.md#milestone-15-tauri-feasibility).

[ADR-0003](0003-speech-recognition-architecture.md) still specifies a TypeScript speech contract. Revisit that decision explicitly before moving speech orchestration into Rust.
