# ADR-0004: Separate overlay windows

Status: Accepted

## Context

Voice review and persistent chat have different visibility and input requirements.

## Decision

Use separate voice and chat windows.

## Alternatives

Unified overlay or user-selectable layouts.

## Consequences

Independent positioning and lifecycle; additional window coordination and focus management.

The desktop foundation pilot implements separate passive windows. See the [README](../../README.md#windows-development) for verification results.
