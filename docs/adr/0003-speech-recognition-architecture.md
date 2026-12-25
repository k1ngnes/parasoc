# ADR-0003: Selectable speech recognition

Status: Accepted. Contract ownership updated by [ADR-0009](0009-local-transcription.md).

## Context

Users need privacy, performance and recognition choices.

## Decision

Support local and cloud adapters behind a Rust contract; Python/faster-whisper locally. Separate capture from recognition.

## Alternatives

Local-only or cloud-only.

## Consequences

Local hardware and packaging costs; cloud latency, privacy and possible fees. The cloud vendor remains open. The local adapter uses private child-process pipes.
