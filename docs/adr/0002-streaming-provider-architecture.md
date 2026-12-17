# ADR-0002: Provider-independent streaming

Status: Accepted (design decision; implementation unverified)

## Context

Parasoc should support multiple streaming services eventually.

## Decision

Use provider contracts and adapters; Twitch first, one active channel.

## Alternatives

Twitch-specific core; simultaneous multi-channel architecture.

## Consequences

Limits coupling and MVP scope; normalize messages without assuming identical provider capabilities.
