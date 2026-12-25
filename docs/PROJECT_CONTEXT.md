# Parasoc — development handoff

Read PRODUCT.md, ARCHITECTURE.md, ROADMAP.md and the ADRs before proposing changes. Check the README for verified functionality.

## Established decisions

Parasoc is an open-source cross-platform streaming companion. [Arch Linux first](adr/0006-arch-linux-first.md), followed by Windows compatibility and optimization, then macOS. Electron, React, TypeScript, npm workspaces, Git/GitHub. Twitch first, future YouTube Live and Kick. One active channel. Separate voice and chat windows. User-selectable local and cloud speech recognition; Python/faster-whisper locally.

Parasoc uses the [MIT License](../LICENSE).

## Collaboration

Act as a senior engineering mentor. Explain reasoning, alternatives and trade-offs; implement incrementally; avoid large code dumps and speculative abstractions. Maintain secure IPC, dependency inversion and provider-independent logic. Challenge questionable decisions and distinguish planned from verified work. Discuss changes to accepted decisions first.

For a delegated Codex increment, ask `parasoc-planner` for one roadmap change and its acceptance checks. Hand the approved plan to `parasoc-implementer` in a writable turn. Run `parasoc-reviewer` from a read-only turn. Address the findings, then run the acceptance checks. The roles live in `.codex/agents/`.

## Current state

Milestones 0 and 1 are complete. The desktop app provides passive voice and chat placeholder windows with click-through and a global `Ctrl+Shift+F9` visibility toggle. Type checking and the production build passed. Windows smoke checks for the overlay pilot passed in dev and built preview. Manual borderless-windowed game tests confirmed overlay visibility, mouse pass-through and keyboard focus during both visibility transitions. See the [README](../README.md#windows-development) for verification details.

Milestone 1.5 is current. The [Rust and Tauri 2 migration](adr/0005-tauri-migration.md) is proposed. The Tauri main window and both passive overlays passed development and release smoke checks on XWayland with a [WebKit workaround](../README.md#arch-linux-development). Electron overlay visibility remains unresolved on Umbriel. Milestone 2 covers audio capture, local faster-whisper transcription, preview, approval and cancellation after the framework decision.

## Open decisions

Cloud vendor, audio capture ownership, Python transport, persistence, OAuth details, hotkey toggle vs hold, packaging and testing tools. SQLite and WebSocket transport were suggestions, not binding decisions. Electron globalShortcut does not provide key-release callbacks.

## Suggested first message in new chat

Continue Milestone 1.5 by testing the [Wayland portal shortcut](adr/0007-wayland-shortcuts.md) with a native Wayland app and Terraria focused on Arch Linux. Passive overlay visibility and click-through passed manual testing. Check focus and click-through after each restore, and review press and release logs. Record the display backend and rendering settings.
