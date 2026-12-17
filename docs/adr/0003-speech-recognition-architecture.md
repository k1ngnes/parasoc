# ADR-0003: Selectable speech recognition

Status: Accepted (design decision; implementation unverified)

## Context

Users need privacy, performance and recognition choices.

## Decision

Support local and cloud adapters behind a TypeScript contract; Python/faster-whisper locally. Separate capture from recognition.

## Alternatives

Local-only or cloud-only.

## Consequences

Local hardware and packaging costs; cloud latency, privacy and possible fees. Vendor and transport remain open.
