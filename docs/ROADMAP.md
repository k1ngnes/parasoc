# Development roadmap

All milestones are planned; no code has been verified.

| Milestone | Deliverable / exit criterion |
|---|---|
| 0. Repository | npm workspace root, Electron React TypeScript starter under apps/desktop, Git initialized, starter runs on Windows |
| 1. Desktop foundation | Global toggle shortcut and separate transparent windows; test over a real borderless game without stealing focus |
| 2. Voice prototype | Capture audio, local faster-whisper transcription, preview, approval/cancel; no live messages yet |
| 3. Chat core | Minimal provider contract and mock adapter; normalized incoming messages and approved outgoing messages |
| 4. Twitch | Supported OAuth, receive/send, reconnect, secure credentials; one active channel |
| 5. MVP completion | Independent customizable chat overlay, selectable cloud speech provider, error handling and end-to-end testing |
| 6. Windows release | Packaging, documentation, automated checks, license selection and distribution |
| Later | Linux/macOS compatibility and additional streaming providers |

## Next implementation session

Check Node/npm/Git versions and current starter requirements. Inspect existing repository if any. Scaffold directly into the intended workspace layout rather than creating a standalone root app that must later be moved. Run the starter and commit the verified baseline. Explain Electron main, preload and renderer before implementing hotkeys.

Test incrementally; introduce interfaces when they serve a real boundary. Keep documentation synchronized with accepted changes.
