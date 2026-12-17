# Development roadmap

Milestone 0 is complete and verified on Windows x64. See the [README](../README.md#windows-development) for commands and results.

| Milestone | Deliverable / exit criterion |
|---|---|
| 0. Repository | Complete. npm workspace root, Electron React TypeScript starter under `apps/desktop`, Git initialized, development and built preview verified on Windows |
| 1. Desktop foundation | Separate transparent placeholders passed Windows smoke checks. Visibility and click-through passed in a borderless-windowed game. Add a global toggle shortcut and verify keyboard focus during gameplay |
| 2. Voice prototype | Capture audio, local faster-whisper transcription, preview, approval/cancel; no live messages yet |
| 3. Chat core | Minimal provider contract and mock adapter; normalized incoming messages and approved outgoing messages |
| 4. Twitch | Supported OAuth, receive/send, reconnect, secure credentials; one active channel |
| 5. MVP completion | Independent customizable chat overlay, selectable cloud speech provider, error handling and end-to-end testing |
| 6. Windows release | Packaging, documentation, automated checks, license selection and distribution |
| Later | Linux/macOS compatibility and additional streaming providers |

## Next implementation session

Plan the global toggle shortcut and explain how Electron main, preload and renderer participate. Verify that keyboard focus stays with the game when the shortcut toggles the overlays in borderless windowed mode.

Test incrementally; introduce interfaces when they serve a real boundary. Keep documentation synchronized with accepted changes.
