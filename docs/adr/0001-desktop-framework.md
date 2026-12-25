# ADR-0001: Use Electron

Status: Superseded by [ADR-0005](0005-tauri-migration.md). [ADR-0006](0006-arch-linux-first.md) supersedes the original platform priority.

## Context

Transparent overlays, global shortcuts and cross-platform desktop integration are required.

## Decision

Electron with React and TypeScript; Windows first.

The Milestone 0 desktop scaffold was verified on Windows x64. See the [README](../../README.md#windows-development) for commands and results.

## Alternatives

Tauri and native platform-specific apps.

## Consequences

Mature ecosystem and shared TypeScript stack; higher resource usage, IPC security and game compatibility constraints.
