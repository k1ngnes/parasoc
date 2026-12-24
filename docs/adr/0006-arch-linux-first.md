# ADR-0006: Develop on Arch Linux first

Status: Accepted. Supersedes only the Windows-first priority in [ADR-0001](0001-desktop-framework.md).

## Context

The primary development PC now runs Arch Linux. Requiring a Windows session for each change would slow development and gameplay testing.

## Decision

Starting with Milestone 1.5, develop and validate the MVP on Arch Linux. Keep platform-specific behavior behind interfaces so Windows compatibility testing and optimization can follow. macOS remains a future target.

## Consequences

Record the Linux desktop environment, compositor and session type with overlay and shortcut results. Scope compatibility claims to tested configurations. Preserve the existing Windows results for later regression testing. Routine development can proceed without switching to Windows.

The [Tauri proposal](0005-tauri-migration.md) remains a separate decision.
