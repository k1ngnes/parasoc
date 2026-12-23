# Development roadmap

Milestones 0 and 1 are complete and verified on Windows x64. See the [README](../README.md#windows-development) for commands and results.

| Milestone | Deliverable / exit criterion |
|---|---|
| 0. Repository | Complete. npm workspace root, Electron React TypeScript starter under `apps/desktop`, Git initialized, development and built preview verified on Windows |
| 1. Desktop foundation | Complete. Separate transparent voice and chat overlays, click-through, and a global `Ctrl+Shift+F9` visibility toggle verified on Windows. A borderless-windowed game retained keyboard focus when toggling the overlays |
| 2. Voice prototype | Capture audio, local faster-whisper transcription, preview, approval/cancel; no live messages yet |
| 3. Chat core | Minimal provider contract and mock adapter; normalized incoming messages and approved outgoing messages |
| 4. Twitch | Supported OAuth, receive/send, reconnect, secure credentials; one active channel |
| 5. MVP completion | Independent customizable chat overlay, selectable cloud speech provider, error handling and end-to-end testing |
| 6. Windows release | Packaging, documentation, automated checks and distribution |
| Later | Linux/macOS compatibility and additional streaming providers |

## Next implementation session

Plan the first increment of Milestone 2, the voice prototype. Evaluate microphone capture ownership and the recording lifecycle, including explicit recording state and cancellation. Review the audio capture and local speech recognition boundaries before implementation.

Test incrementally; introduce interfaces when they serve a real boundary. Keep documentation synchronized with accepted changes.
