# ADR-0001: Use Electron

Status: Accepted (design decision; implementation unverified)

## Context

Transparent overlays, global shortcuts and cross-platform desktop integration are required.

## Decision

Electron with React and TypeScript; Windows first.

## Alternatives

Tauri and native platform-specific apps.

## Consequences

Mature ecosystem and shared TypeScript stack; higher resource usage, IPC security and game compatibility constraints.
