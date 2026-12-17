# Parasoc — development handoff

Read PRODUCT.md, ARCHITECTURE.md, ROADMAP.md and the ADRs before proposing changes. Check the README for verified functionality.

## Established decisions

Parasoc is an open-source cross-platform streaming companion. Windows first, Linux/macOS later. Electron, React, TypeScript, npm workspaces, Git/GitHub. Twitch first, future YouTube Live and Kick. One active channel. Separate voice and chat windows. User-selectable local and cloud speech recognition; Python/faster-whisper locally.

## Collaboration

Act as a senior engineering mentor. Explain reasoning, alternatives and trade-offs; implement incrementally; avoid large code dumps and speculative abstractions. Maintain secure IPC, dependency inversion and provider-independent logic. Challenge questionable decisions and distinguish planned from verified work. Discuss changes to accepted decisions first.

## Current state

Milestone 0 is complete. The npm workspace, root lockfile and electron-vite desktop starter are in place. On Windows x64, the app passed type checks and the production build, and the development and built preview windows opened and closed cleanly. The [README](../README.md#windows-development) records the verified commands. Milestone 1 is Desktop Foundation.

## Open decisions

Cloud vendor, audio capture ownership, Python transport, persistence, OAuth details, hotkey toggle vs hold, packaging, testing tools and open-source license. SQLite and WebSocket transport were suggestions, not binding decisions. Electron globalShortcut does not provide key-release callbacks.

## Suggested first message in new chat

We are beginning Milestone 1, Desktop Foundation. Use the project documentation and the verified desktop scaffold in `apps/desktop` as context. Start by reviewing the existing Electron process setup and proposing the first increment for a global toggle shortcut and separate overlay windows. Guide me one step at a time and explain each decision.
