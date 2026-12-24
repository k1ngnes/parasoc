# Parasoc

An open-source desktop streaming companion for interacting with livestreams without interrupting gameplay.

## Status

[Arch Linux is the primary development and MVP target](docs/adr/0006-arch-linux-first.md). Windows compatibility testing and optimization will follow. macOS support is planned for later.

Milestones 0 (Repository) and 1 (Desktop foundation) are complete on Windows. The desktop app in `apps/desktop` provides separate transparent voice and chat placeholders alongside the main window. The placeholders are always on top and configured to pass mouse input through. Press `Ctrl+Shift+F9` to hide or restore both overlays while another application has focus.

[Milestone 1.5](docs/ROADMAP.md#milestone-15-tauri-feasibility) will evaluate moving the desktop app from Electron to Rust and Tauri 2 while keeping React and TypeScript. The existing Electron build is verified on Windows. Arch Linux compatibility is still unverified. The voice prototype follows the framework decision.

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
