# Parasoc — development handoff

Read PRODUCT.md, ARCHITECTURE.md, ROADMAP.md and the ADRs before proposing changes. Check the README for verified functionality.

## Established decisions

Parasoc is an open-source cross-platform streaming companion. Windows first, Linux/macOS later. Electron, React, TypeScript, npm workspaces, Git/GitHub. Twitch first, future YouTube Live and Kick. One active channel. Separate voice and chat windows. User-selectable local and cloud speech recognition; Python/faster-whisper locally.

Parasoc uses the [MIT License](../LICENSE).

## Collaboration

Act as a senior engineering mentor. Explain reasoning, alternatives and trade-offs; implement incrementally; avoid large code dumps and speculative abstractions. Maintain secure IPC, dependency inversion and provider-independent logic. Challenge questionable decisions and distinguish planned from verified work. Discuss changes to accepted decisions first.

For a delegated Codex increment, ask `parasoc-planner` for one roadmap change and its acceptance checks. Hand the approved plan to `parasoc-implementer` in a writable turn. Run `parasoc-reviewer` from a read-only turn. Address the findings, then run the acceptance checks. The roles live in `.codex/agents/`.

## Current state

Milestone 0 is complete. The Milestone 1 pilot adds passive voice and chat placeholder windows. Type checking, the production build, and Windows smoke checks passed in dev and built preview. A manual borderless-windowed game test confirmed overlay visibility and mouse pass-through. A dedicated gameplay keyboard-focus check remains open. See the [README](../README.md#windows-development) for verification details.

## Open decisions

Cloud vendor, audio capture ownership, Python transport, persistence, OAuth details, hotkey toggle vs hold, packaging and testing tools. SQLite and WebSocket transport were suggestions, not binding decisions. Electron globalShortcut does not provide key-release callbacks.

## Suggested first message in new chat

We are working on Milestone 1, Desktop Foundation. Use the project documentation and `apps/desktop` as context. Start by reviewing the overlay pilot and its Windows verification status. Then propose the first increment for a global toggle shortcut. Guide me one step at a time and explain each decision.
