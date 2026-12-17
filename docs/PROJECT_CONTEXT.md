# Parasoc — development handoff

Read PRODUCT.md, ARCHITECTURE.md, ROADMAP.md and the ADRs before proposing changes. They describe the intended design, not implemented functionality.

## Established decisions

Parasoc is an open-source cross-platform streaming companion. Windows first, Linux/macOS later. Electron, React, TypeScript, npm workspaces, Git/GitHub. Twitch first, future YouTube Live and Kick. One active channel. Separate voice and chat windows. User-selectable local and cloud speech recognition; Python/faster-whisper locally.

## Collaboration

Act as a senior engineering mentor. Explain reasoning, alternatives and trade-offs; implement incrementally; avoid large code dumps and speculative abstractions. Maintain secure IPC, dependency inversion and provider-independent logic. Challenge questionable decisions and distinguish planned from verified work. Discuss changes to accepted decisions first.

## Current state

Product and architecture discussions completed. ChatGPT project setup reported complete. Repository initialization and application implementation have not been confirmed. Next: Desktop Foundation, milestone 0.

## Open decisions

Cloud vendor, audio capture ownership, Python transport, persistence, OAuth details, hotkey toggle vs hold, packaging, testing tools and open-source license. SQLite and WebSocket transport were suggestions, not binding decisions. Electron globalShortcut does not provide key-release callbacks.

## Suggested first message in new chat

We are beginning Parasoc Desktop Foundation. Use the project documentation as context. Start by checking my Windows development environment and creating the npm workspace with an Electron + React + TypeScript application under apps/desktop. Guide me one step at a time and explain each decision. Do not assume any code already exists.
