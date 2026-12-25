# Development roadmap

Milestones 0 and 1 are complete and verified on Windows x64. See the [README](../README.md#windows-development) for commands and results.

| Milestone | Deliverable / exit criterion |
|---|---|
| 0. Repository | Complete. npm workspace root, Electron React TypeScript starter under `apps/desktop`, Git initialized, development and built preview verified on Windows |
| 1. Desktop foundation | Complete. Separate transparent voice and chat overlays, click-through, and a global `Ctrl+Shift+F9` visibility toggle verified on Windows. A borderless-windowed game retained keyboard focus when toggling the overlays |
| 1.5. Tauri feasibility | Compare a Rust and Tauri 2 prototype with Electron on Arch Linux and record whether to migrate |
| 2. Voice prototype | Capture audio, local faster-whisper transcription, preview, approval/cancel; no live messages yet |
| 3. Chat core | Minimal provider contract and mock adapter; normalized incoming messages and approved outgoing messages |
| 4. Twitch | Supported OAuth, receive/send, reconnect, secure credentials; one active channel |
| 5. MVP completion | Independent customizable chat overlay, selectable cloud speech provider, error handling and end-to-end testing |
| 6. Arch Linux release | Packaging, documentation, automated checks and distribution |
| 7. Windows | Recheck overlays, shortcuts and audio during gameplay, optimize resource use and verify Windows packaging |
| Later | Broader Linux and macOS compatibility and additional streaming providers |

## Milestone 1.5: Tauri feasibility

The [migration proposal](adr/0005-tauri-migration.md) is under evaluation. Keep the Electron build runnable throughout. The shared React main window passed Tauri development and release checks on XWayland. See the [Arch Linux results](../README.md#arch-linux-development) for the WebKit workaround and unresolved Electron overlay visibility issue. Record the session, compositor, display backend and rendering settings for each comparison.

1. Both passive Tauri overlays passed XWayland geometry, input region, focus hint and shutdown checks. Manual testing confirmed visibility and click-through during gameplay. The [Wayland portal shortcut](adr/0007-wayland-shortcuts.md) registered across development and release launches on Umbriel. Verify focus changes with native Wayland apps and games.
2. Test both builds in the same windowed or borderless game on Arch Linux. Toggle both overlays repeatedly with `Ctrl+Shift+F9`. Verify that the game retains keyboard focus and receives mouse clicks after each restore.
3. Log shortcut press and release events during gameplay to assess hold-to-record reliability. Record missed or repeated events. Leave microphone capture for Milestone 2.
4. Compare idle CPU and memory use with overlays visible and hidden. Use production builds on the same machine, include child processes and record the measurement method and results.
5. Document regressions, workarounds and trade-offs. Review the results before accepting or rejecting the proposal. If both builds fail a gameplay check, investigate the desktop environment before attributing the failure to either framework.

Resume Milestone 2 on the selected framework after the decision. Start with microphone capture ownership, visible recording state and cancellation.

Test incrementally; introduce interfaces when they serve a real boundary. Keep documentation synchronized with accepted changes.
