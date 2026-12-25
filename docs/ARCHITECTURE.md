# Architecture

Milestones 0 and 1 provide a verified Windows desktop scaffold and overlay foundation. The application workflows and provider adapters below describe the intended design.

## Stack and boundaries

Rust and Tauri 2, React, TypeScript, npm workspaces; Python and faster-whisper for local recognition. Twitch first. [Arch Linux is the primary development target](adr/0006-arch-linux-first.md), with Windows optimization planned later.

The Electron reference uses electron-vite to build separate main, preload and renderer bundles. The main window and both overlay windows use sandboxed renderers with context isolation enabled and renderer Node integration disabled. The preload script exposes no API yet.

```mermaid
flowchart TD
  UI[Main UI] <-->|Scoped commands| Main[Rust host]
  Main --> Core[Application workflows]
  Core --> OS[Platform interfaces]
  Core --> Audio[Audio capture interface]
  Core --> Speech[Speech recognition interface]
  Core --> Chat[Streaming provider interface]
  Speech --> Local[Python faster-whisper adapter]
  Speech --> Cloud[Cloud adapter]
  Chat --> Twitch[Twitch adapter]
  OS --> Desktop[Tauri and platform APIs]
```

Arrows from core denote dependencies on contracts, not concrete adapters. Main wires implementations together. Keep core independent of Electron, Python and provider SDKs. Audio capture is separate from transcription; the Rust host owns microphone access. Renderer processes display state and issue restricted commands; privileged operations remain outside renderers.

## Tauri desktop host

The Tauri 2 host in `apps/desktop/src-tauri` opens the main window and two passive overlays. The main window can still be awaiting compositor placement during setup. On Linux, GTK checks the main window position each frame until it leaves the initial (0, 0) position or 500 ms have elapsed. Rust then selects the current monitor, falling back to the primary monitor if needed. Later navigation and window moves leave the overlays in place. Rust creates the overlays hidden, configures mouse pass-through and then shows them. Destroying the main window closes both overlays. Linux uses an empty GTK input region because Tao 0.38 can panic on a hidden window without a native surface. On X11 and XWayland, GTK uses override-redirect to position the overlays directly because Umbriel otherwise centered both at the same location. This bypasses normal window manager placement and stacking rules. Other platforms use Tauri’s cursor ignore API.

The [shortcut backend](adr/0007-wayland-shortcuts.md) follows the desktop session. Linux checks `XDG_SESSION_TYPE`, using `WAYLAND_DISPLAY` when the session type is inconclusive. The Wayland backend listens asynchronously for portal events matching the session and action ID. Other sessions use `tauri-plugin-global-shortcut`. Both feed the same Rust handler. Each press flips a shared visibility flag and shows or hides both windows. Press and release events are logged for the feasibility study. Registration failures leave the overlays visible and produce a terminal warning. Destroying the main window requests portal session closure or unregisters the plugin shortcut.

Standalone Vite builds the existing React renderer into `apps/desktop/dist`. Electron continues to use electron-vite and `out`. Cargo manages Rust dependencies alongside the npm workspace. Packaging is disabled.

## Microphone check

[ADR-0008](adr/0008-microphone-check.md) covers the first capture increment. Only the local main window has the `microphone-check` permission. Rust validates the caller, requires a visible and focused window to start, and runs a single CPAL stream on a blocking worker. A Tauri channel reports startup and sends the latest interval peak and session peak about every 50 ms. The callback tracks absolute sample maxima across channels. The worker converts amplitude to dBFS with `20 × log10(amplitude)`, using `null` for silence. The start command takes a language code (`en` or `ru`, with `null` for a level check) and returns elapsed milliseconds, peak dBFS and optional text, or a cancelled result. A null channel update marks the transition to transcription. The end command accepts a boolean cancellation flag. The overlays have no microphone permissions.

## Local transcription

[ADR-0009](adr/0009-local-transcription.md) places the speech provider contract in Rust. Only transcription mode allocates a bounded sample buffer. After releasing CPAL, Rust encodes mono PCM16 WAV at the device rate and pipes it to the checkout’s Python worker. Rust validates the requested language before capture and passes it as a fixed worker argument. The worker checks the language and clip, loads local model files and calls faster-whisper with the selected language and the transcribe task. It returns JSON. React receives text and status without raw audio. No chat delivery is implemented.

## Workflows

Voice: idle → recording → transcribing → review → sending → idle. Cancellation and errors must be handled; reject stale transcription results and duplicate sends. Bind a draft to its intended channel and invalidate or reconfirm it if the channel changes.

Chat: authenticate, select channel, subscribe to normalized messages, display them, send approved messages, handle reconnect and disconnect. One active channel. Provider-specific authentication and message formats stay inside adapters. Add capability abstractions only as needed.

## Desktop windows and overlays

The Electron desktop foundation creates separate voice and chat windows in the primary display's work area. Each shares the main window's renderer bundle and selects its placeholder through an `overlay` query parameter. The windows are frameless, transparent, always on top, non-focusable and click-through.

Main owns both windows and registers the global `Ctrl+Shift+F9` visibility shortcut after their initial renderer load attempts finish. The shortcut toggles a shared visibility state and uses `hide()` and `showInactive()` to hide or restore the surviving overlays. Main destroys the overlays and unregisters the shortcut when the main window closes. The shortcut is handled directly in the main process.

Windows smoke checks for the overlay pilot covered renderer startup, overlay focus at launch and shutdown from the main window. Manual borderless-windowed gameplay tests confirmed overlay visibility, mouse pass-through and retained keyboard focus when toggling visibility. Multi-monitor behavior, DPI behavior, exclusive fullscreen and anti-cheat compatibility remain unverified. Push-to-talk needs separate investigation because Electron's `globalShortcut` API has no key-release events.

## Security

Enable context isolation and sandboxing where practical; disable renderer Node integration. Expose narrow preload APIs, validate IPC payloads and senders, and render untrusted chat as text. Store credentials using OS-backed protection, not plaintext settings. Never embed confidential OAuth client secrets in distributed clients. Confirm the supported Twitch desktop OAuth flow before implementation. Do not retain audio by default; disclose cloud processing and avoid logging credentials or transcripts. Secure any local speech-service transport and manage child-process lifecycle.

## Intended repository layout

```text
apps/desktop/        Tauri Rust host, React renderer and Electron reference
packages/core/       Provider-independent workflows and contracts
packages/providers/ Streaming and speech adapters
packages/shared/    Shared types when justified
services/speech/    Python local recognition
docs/               Product, architecture, roadmap and ADRs
```

Create packages only when needed. npm workspaces manage JavaScript packages, not Python dependencies.

## Proposed, not accepted implementation details

Twitch EventSub WebSockets for receiving and Send Chat Message API for sending (verify current documentation and auth constraints); JSON settings or SQLite depending on requirements. Cloud vendor, credential library, hotkey semantics, test framework and packaging remain open.
