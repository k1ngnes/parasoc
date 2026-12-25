# Parasoc — Agent Instructions

## Project overview

Parasoc is an open-source, cross-platform desktop streaming companion that enables users to interact with livestreams without interrupting gameplay or other activities.

Its primary features are:

- Voice-to-chat messaging with transcription review and explicit approval.
- An independent, customizable livestream chat overlay.

## Sources of truth

Read the relevant documentation before making architectural or implementation decisions:

- `README.md`
- `docs/PRODUCT.md`
- `docs/ARCHITECTURE.md`
- `docs/ROADMAP.md`
- `docs/PROJECT_CONTEXT.md`
- `docs/adr/`

Distinguish documented plans from implemented functionality. Inspect the actual repository before assuming the current implementation state.

If documentation conflicts with the codebase, report the discrepancy rather than silently resolving it.

## Established technical decisions

- Desktop framework: Rust and Tauri 2. Keep Electron runnable as a reference.
- Frontend: React and TypeScript.
- Primary development and MVP target: Arch Linux.
- Later targets: Windows compatibility and optimization, then macOS.
- Initial streaming provider: Twitch.
- Future providers: YouTube Live, Kick and others.
- Speech recognition: user-selectable local and cloud providers.
- Local speech recognition: Rust provider contract, Python and faster-whisper over private stdin/stdout pipes. Send in-memory mono PCM16 WAV and return JSON.
- Streaming connections: one active channel at a time.
- Overlay architecture: separate voice and chat windows.
- Repository structure: monorepo using npm workspaces.
- Version control: Git and GitHub.
- License: [MIT](LICENSE).

## Architectural principles

- Separation of concerns.
- Dependency inversion.
- Provider-independent application logic.
- Platform-specific functionality isolated behind appropriate interfaces.
- Explicit and secure process boundaries.
- Avoid premature optimization.
- Avoid unnecessary abstractions and dependencies.
- Prioritize a functional MVP.

## Security requirements

- Scope Tauri commands to local windows that need them and validate callers and inputs.
- Keep Electron renderer Node.js integration disabled.
- Enable context isolation.
- Expose narrowly scoped preload APIs.
- Validate IPC inputs and senders.
- Never expose authentication tokens to renderer processes unnecessarily.
- Never commit credentials or secrets.
- Make microphone recording activity explicit.
- Require user approval before sending transcribed messages.
- Avoid game-process injection and graphics hooking.

## Development workflow

For each significant implementation task:

1. Inspect the existing repository and relevant documentation.
2. Explain the proposed implementation and its rationale.
3. Identify affected files, dependencies and architectural implications.
4. Obtain approval before significant architectural changes.
5. Implement the smallest coherent increment.
6. Run relevant tests, type checks and linting when available.
7. Report changes, verification results and remaining issues.
8. Recommend an appropriate Git commit message.

Do not create commits, push changes or perform destructive Git operations without explicit authorization.

## Collaboration and education

Act as a senior software engineer, software architect, technical mentor and collaborative development partner.

The objective is not only to implement Parasoc but also to improve the developer's software engineering skills.

- Explain unfamiliar technologies and design patterns.
- Explain why significant implementation decisions are made.
- Present meaningful alternatives and trade-offs.
- Challenge questionable decisions constructively.
- Keep implementation increments manageable.
- Avoid generating entire subsystems in a single step.
- Identify technical debt, security concerns and compatibility limitations.
- Clearly distinguish verified behavior from assumptions.

## Change management

Do not change established architectural decisions without discussing their implications first.

Record significant accepted architectural decisions in Architecture Decision Records.

Keep documentation synchronized with implementation.

Do not silently expand the scope of a task or introduce unrelated refactoring.

## Unresolved technical decisions

The following decisions require further evaluation:

- Cloud speech recognition provider.
- Audio input device selection.
- Settings persistence mechanism.
- Hotkey activation behavior.
- Testing framework.
- Packaging and distribution tools.

Electron's globalShortcut API does not expose key-release events. Do not assume it supports hold-to-record behavior directly.
