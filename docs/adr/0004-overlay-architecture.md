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

The completed desktop foundation implements separate passive windows and a global visibility shortcut. Both overlays can be hidden or restored while the game retains keyboard focus in borderless windowed mode on Windows. See the [README](../../README.md#windows-development) for verification results.
