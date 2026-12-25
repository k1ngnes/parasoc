# ADR-0009: Local transcription from the Rust host

Status: Accepted for Milestone 2.2. Updates [ADR-0003](0003-speech-recognition-architecture.md).

## Context

The [Tauri host](0005-tauri-migration.md) already owns microphone capture and cancellation. The original TypeScript contract predates the host migration. React only needs status, levels and the resulting text.

## Decision

Rust owns the speech provider contract. Keep the existing level check independent. For an explicit transcription request, capture up to ten seconds in memory, mix channels to mono and encode signed 16-bit PCM WAV at the device rate. Python handles resampling through faster-whisper.

Start one local Python worker per completed clip. Write WAV to stdin and close the pipe. Read one bounded JSON reply on stdout. A text result may be empty when no speech is detected. Map failures to user-facing errors without logging audio or text. Cancel on request, focus loss or window teardown. Stop a stalled worker after 30 seconds.

## Trade-offs

This avoids temporary audio files, listening sockets and persistent worker state. Loading the model per request adds latency. Measure that cost before considering a persistent process. The development build expects the virtual environment and model in the source checkout. Packaging, cloud providers and gameplay activation remain separate work.
