# ADR-0008: Rust owns microphone capture

Status: Accepted for the Milestone 2 microphone check.

## Decision

Use CPAL in the Tauri host to open the default input after an explicit action in the focused main window. The host owns stream cleanup independently of the React component. Keep Python focused on local speech recognition as planned in [ADR-0003](0003-speech-recognition-architecture.md).

## Rationale

A renderer-owned stream would tie device access to a WebView. Python capture would require a running speech process before we could test audio. Rust already observes window focus and shutdown. CPAL adds a native audio dependency and requires testing each platform's input formats.

## Scope

Measure peak amplitude in the callback and elapsed time with a monotonic clock. Discard samples immediately. Stop after ten seconds, or earlier on request, cancellation or failure. Cancel on focus loss or page reload so the recording indicator cannot be left behind during this manual test.

Gameplay capture needs a persistent indicator and a separate activation decision. Audio buffering, conversion, Python transport and provider contracts remain outside this check.
