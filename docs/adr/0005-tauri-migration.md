# ADR-0005: Migrate the desktop host to Rust and Tauri 2

Status: Proposed. [ADR-0001](0001-desktop-framework.md) remains accepted.

## Context

Parasoc runs alongside games. We want to see whether a Rust host can reduce idle resource use and support reliable shortcut release detection for push-to-talk. Evaluating this now limits rework because audio capture, transcription and Twitch integration are still ahead.

## Proposal

Replace Electron with Tauri 2 on [Arch Linux first](0006-arch-linux-first.md). Retain React and TypeScript for the UI, [separate overlay windows](0004-overlay-architecture.md) and Python with faster-whisper for local transcription.

## Alternatives and trade-offs

Electron has verified gameplay behavior on Windows and a shared TypeScript stack. Both frameworks need testing on Arch Linux. Tauri introduces Rust and Cargo alongside npm and requires testing with each target platform's WebView. Resource savings and shortcut reliability remain open questions.

## Decision criteria

Use the [Milestone 1.5 checks](../ROADMAP.md#milestone-15-tauri-feasibility) to assess gameplay compatibility, shortcut behavior and resource use. Weigh measured benefits against maintenance costs before approving a migration.

If accepted, mark ADR-0001 as superseded and update the development instructions. If speech orchestration moves to Rust, revisit the TypeScript contract in [ADR-0003](0003-speech-recognition-architecture.md) explicitly.
