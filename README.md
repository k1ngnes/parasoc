<p align="center">
  <img src="./assets/branding/icon.svg"
       alt="Parasoc Logo"
       width="400" />
</p>

# Parasoc

An open-source desktop streaming companion for interacting with livestreams without interrupting gameplay.

## Status

[Arch Linux is the primary development and MVP target](docs/adr/0006-arch-linux-first.md). Windows compatibility testing and optimization will follow. macOS support is planned for later.

Milestones 0 (Repository) and 1 (Desktop foundation) are complete on Windows. The desktop app in `apps/desktop` provides separate transparent voice and chat placeholders alongside the main window. The placeholders are always on top and configured to pass mouse input through. Press `Ctrl+Shift+F9` to hide or restore both overlays while another application has focus.

[Rust and Tauri 2](docs/adr/0005-tauri-migration.md) are the primary desktop host. Electron remains a runnable reference. [Milestone 2](docs/ROADMAP.md#milestone-2-voice-prototype) starts with a local microphone check. Tauri can transcribe a short recording locally. Approval and chat delivery remain planned.

## Arch Linux development

Use Node.js and npm, stable Rust via rustup, and the [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/) including WebKitGTK 4.1. CPAL also needs `alsa-lib` and `pkgconf` on Arch Linux. Run from the repository root.

```bash
npm ci
npm run tauri --workspace apps/desktop -- dev
```

The workspace CLI starts Vite on `127.0.0.1:1420` and Cargo builds the Rust host. Close the development window before testing the release build.

On Umbriel (Wayland session), the XWayland development window opened blank with GBM buffer errors. These per-launch settings worked for both builds. Each displayed the React heading and exited cleanly after a close request.

```bash
GDK_BACKEND=x11 WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run tauri --workspace apps/desktop -- dev
npm run tauri --workspace apps/desktop -- build --no-bundle
GDK_BACKEND=x11 WEBKIT_DISABLE_DMABUF_RENDERER=1 ./apps/desktop/src-tauri/target/release/parasoc
```

Tauri places both overlays near the upper-right corner of the monitor where the main window opens. Moving the main window later leaves the overlays in place. If the startup monitor is unavailable, Tauri uses the primary monitor. On Umbriel with XWayland, release launches on the left 1920 × 1080 and right 2560 × 1440 displays each placed both overlays on the same display as the main window, 20 pixels from the right edge.

With these settings on Umbriel, development and release checks found two separate 260 × 64 overlays with a 20-pixel gap. XWayland reported empty mouse input regions and disabled input focus for both. The main window held focus and closing it exited the app. Release window captures showed the voice and chat labels.

Manual Arch Linux testing confirmed Tauri overlay visibility and click-through both in and out of a game before the shortcut was added. Native Wayland rendering remains unverified.

With the original X11 shortcut backend on Umbriel, the shortcut worked while Parasoc or Terraria had focus and failed with other Linux apps focused. Their individual display backends were not confirmed. Simulated X11 input also produced inconsistent press and release counts.

### Microphone check

In the Tauri main window, choose **Microphone check**, speak and select **Stop**. The check ends automatically after 10 seconds. Watch the live level while speaking. Stop preserves the elapsed time and the highest sample peak. **Cancel** discards the result. Switching windows, reloading or closing the main window cancels capture. Try starting again after cancellation.

The bar spans −60 to 0 dBFS. Green indicates levels below −12 dBFS, yellow begins at −12 and red begins at −6. These are visual guides. A white marker holds the highest peak. Reaching full scale triggers a clipping risk warning until the next check or cancellation. Silence reads −∞. A sample at 25% of full amplitude reads about −12.0 dBFS.

Only the default input is used. Samples are discarded immediately after measuring the peak. No audio files, network requests or transcripts are produced by this check. If opening the device fails, check the system default input and microphone access, then retry. The overlay shortcut controls visibility only.

Release checks on Umbriel with XWayland and an isolated ALSA null input verified recording status, stop, cancellation, restart, the 10-second limit and cancellation on focus loss. An unavailable input produced a visible error with the option to retry. Manual testing with a physical microphone confirmed input on the earlier percentage meter. Manual testing also confirmed the live dBFS meter.

### Local recognition check

Milestone 2.2 starts with an isolated Python recognizer in `services/speech`. With `uv` installed, run the following from the repository root. Setup downloads the Python 3.12 environment, locked dependencies and a pinned revision of Systran’s multilingual faster-whisper tiny model (about 75 MiB). The environment and weights stay outside Git.

```bash
cd services/speech
uv sync --locked
.venv/bin/python prepare_model.py
HF_HUB_OFFLINE=1 .venv/bin/python -m unittest -v
```

The check uses CPU int8 inference and voice activity detection. It tests silence, missing model files and the spoken ALSA fixture at `/usr/share/sounds/alsa/Front_Center.wav` when available. It never opens the microphone. Keep PyAV 16.1.0 pinned with faster-whisper 1.2.1 because PyAV 19.1.0 rejected its `metadata_errors` argument. The Tauri microphone check still discards samples immediately.

### Desktop transcription

After setup, launch Tauri from the repository root using the Arch Linux command above. Select **English** or **Русский** under **Spoken language**. Choose **Record and transcribe**, speak, then select **Stop and transcribe** or wait ten seconds. Stay in the window during recognition. **Cancel** or switching windows discards the pending result. **Clear text** removes the displayed transcript. Nothing is sent to chat.

English is selected on launch. Your choice stays selected for the session and is locked while a request is active. Each recording uses one explicit language with automatic language detection and translation disabled. This avoids wrong language guesses on short clips. The Tiny model can still misrecognize words.

The local worker starts once per clip. This development setup requires the checkout and its prepared Python environment at the original build location. The recording stays in memory. To run the Rust integration test from the repository root with the ALSA speech fixture installed, use the following command.

```bash
cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml offline_worker_round_trip -- --ignored
```

On Umbriel with XWayland, the release app displayed “Front Center.” with virtual ALSA input after both manual stop and the ten-second cutoff. Switching focus during transcription cancelled the result and the Python worker exited. Manual testing found incorrect language detection before the selector was added. The release build transcribed the English fixture correctly with English selected. With Russian selected, a synthesized Russian phrase produced Cyrillic text with word errors. Physical microphone accuracy with explicit selection remains unverified.

### Tauri shortcut on Wayland

For an unbundled checkout, build the release binary above once and run the following from the repository root before testing either build.

```bash
sh apps/desktop/scripts/install-portal-entry.sh
```

The portal needs a desktop entry to identify the host app. This script creates a hidden entry at `${XDG_DATA_HOME:-$HOME/.local/share}/applications/dev.parasoc.desktop.desktop` and refuses to overwrite an existing file. The first `.desktop` belongs to the Tauri ID. Remove this file to uninstall the development entry or before reinstalling after moving the checkout. Restart Parasoc after installation. Umbriel assigned `Ctrl+Shift+F9` to the development build and reused it for the release build. Two release-build activations produced two ordered press and release pairs. Both restored overlays retained their positions and empty input regions. The focused application was not independently verified.

Parasoc uses the desktop GlobalShortcuts portal even with `GDK_BACKEND=x11`. Approve “Show or hide Parasoc overlays” if prompted. The requested shortcut is `Ctrl+Shift+F9`. Check the terminal for `Wayland overlay shortcut` and use the combination assigned by the desktop. If registration fails, check that the desktop portal supports GlobalShortcuts and that the shortcut is allowed. Restart Parasoc after changing settings. X11 sessions, Windows and macOS use the Tauri plugin.

Test the assigned shortcut with Parasoc focused, then a native Wayland application, then a windowed or borderless game. Both overlays should hide or return together. Check keyboard focus and click-through after each restore. The terminal logs `Pressed` and `Released` for this shortcut. Check for missing or repeated events, including when holding F9. Close Parasoc before testing Electron so the two hosts do not compete for the shortcut.

### Electron comparison

Run the following after `npm ci`.

```bash
npm run electron:install --workspace apps/desktop
npm run build --workspace apps/desktop
./node_modules/.bin/electron --ozone-platform=x11 --disable-gpu ./apps/desktop
```

Electron created all three windows on XWayland, but the overlays were reported invisible despite being mapped. Gameplay behavior on Arch Linux remains unresolved.

## Windows development

Run these commands from the repository root in PowerShell.

```powershell
npm.cmd ci
npm.cmd run electron:install --workspace apps/desktop
npm.cmd run typecheck --workspace apps/desktop
npm.cmd run dev --workspace apps/desktop
```

`npm ci` installs the workspace dependencies from the root lockfile. `electron:install` downloads the Electron runtime for the installed package version. `typecheck` checks the Electron and React TypeScript projects without emitting files. `dev` starts Vite on the loopback interface and opens the desktop app.

Close the dev window before building and previewing the production output.

```powershell
npm.cmd run build --workspace apps/desktop
npm.cmd run start --workspace apps/desktop
```

`build` checks types again and writes the main, preload and renderer bundles to `apps/desktop/out`. `start` opens that output directly from disk. Run `build` again before previewing after a dev session.

The Milestone 0 scaffold was verified on 2026-12-17 with Windows x64 (build 26300), Node.js 24.21.0, npm 12.2.0 and Electron 44.13.2. The runtime download, type check and production build succeeded. Dev mode and the built preview each opened a native window, rendered the Parasoc heading, and exited with code 0 after the window was closed.

For the Milestone 1 pilot, the type check and production build passed on Windows. The dev and built preview smoke checks confirmed that all three windows rendered and both overlays stayed unfocused at launch. Closing the main window during or after startup closed both overlays and exited the app. In a manual test with a game in borderless windowed mode, both overlays were visible and mouse clicks passed through.

After the global shortcut was implemented, the type check and production build passed again. A follow-up manual test in a borderless-windowed game confirmed that `Ctrl+Shift+F9` hides and restores both overlays while the game retains keyboard focus. This completes the Windows desktop foundation milestone.

## Documentation

- [Product](docs/PRODUCT.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Roadmap](docs/ROADMAP.md)
- [Decision records](docs/adr/)
- [Development handoff](docs/PROJECT_CONTEXT.md)

## License

Parasoc is licensed under the [MIT License](LICENSE).
