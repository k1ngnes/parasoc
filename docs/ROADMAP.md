# Development roadmap

Milestones 0 and 1 are complete and verified on Windows x64. See the [README](../README.md#windows-development) for commands and results.

| Milestone | Deliverable / exit criterion |
|---|---|
| 0. Repository | Complete. npm workspace root, Electron React TypeScript starter under `apps/desktop`, Git initialized, development and built preview verified on Windows |
| 1. Desktop foundation | Complete. Separate transparent voice and chat overlays, click-through, and a global `Ctrl+Shift+F9` visibility toggle verified on Windows. A borderless-windowed game retained keyboard focus when toggling the overlays |
| 1.5. Tauri feasibility | Rust and Tauri 2 adopted. Remaining comparisons tracked below. |
| 2. Voice prototype | Capture audio, local faster-whisper transcription, preview, approval/cancel; no live messages yet |
| 3. Chat core | Minimal provider contract and mock adapter; normalized incoming messages and approved outgoing messages |
| 4. Twitch | Supported OAuth, receive/send, reconnect, secure credentials; one active channel |
| 5. MVP completion | Independent customizable chat overlay, selectable cloud speech provider, error handling and end-to-end testing |
| 6. Arch Linux release | Packaging, documentation, automated checks and distribution |
| 7. Windows | Recheck overlays, shortcuts and audio during gameplay, optimize resource use and verify Windows packaging |
| Later | Broader Linux and macOS compatibility and additional streaming providers |

## Milestone 1.5: Tauri feasibility

The [migration decision](adr/0005-tauri-migration.md) is accepted. The remaining checks are follow-up work. Keep the Electron build runnable throughout. The shared React main window passed Tauri development and release checks on XWayland. See the [Arch Linux results](../README.md#arch-linux-development) for the WebKit workaround and unresolved Electron overlay visibility issue. Record the session, compositor, display backend and rendering settings for each comparison.

1. Both passive Tauri overlays passed XWayland geometry, input region, focus hint and shutdown checks. Manual testing confirmed visibility and click-through during gameplay. The [Wayland portal shortcut](adr/0007-wayland-shortcuts.md) registered across development and release launches on Umbriel. Verify focus changes with native Wayland apps and games.
2. Test both builds in the same windowed or borderless game on Arch Linux. Toggle both overlays repeatedly with `Ctrl+Shift+F9`. Verify that the game retains keyboard focus and receives mouse clicks after each restore.
3. Log shortcut press and release events during gameplay to assess hold-to-record reliability. Record missed or repeated events. Leave microphone capture for Milestone 2.
4. Compare idle CPU and memory use with overlays visible and hidden. Use production builds on the same machine, include child processes and record the measurement method and results.
5. Document regressions, workarounds and trade-offs. Use the results to prioritize compatibility work. If both builds fail a gameplay check, investigate the desktop environment before attributing the failure to either framework.

Milestone 2 is current. The desktop host decision is complete.

Test incrementally; introduce interfaces when they serve a real boundary. Keep documentation synchronized with accepted changes.

## Milestone 2: Voice prototype

1. **Microphone check.** Start explicitly from the main window. Show recording activity, stop or cancel, and release the device on error or exit. Verify an unavailable microphone and a second recording after cancellation. Measure the signal in memory and discard samples immediately.
   - **2.1.1 Live metering.** Show interval and session peaks in dBFS, flag full scale and clear the meter on cancellation.
2. **Local transcription.** The [standalone Python recognizer](../README.md#local-recognition-check) passed offline speech and silence checks. The [Rust provider](adr/0009-local-transcription.md) sends a bounded WAV to Python and receives JSON. Virtual ALSA speech reached the release UI. Verify physical microphone accuracy with English and Russian selected explicitly.
3. **Review and approval.** Show the transcript for review. Approval completes the local prototype without sending a message. Cancellation clears the draft. Test both actions and prevent duplicate approval.
4. **Gameplay check.** Validate the recording indicator, activation, cancellation and review while another application has focus. Confirm that overlay visibility controls cannot conceal active recording without another visible indication.

Keep chat delivery for Milestone 3 and Twitch integration for Milestone 4.
