# Parasoc

An open-source desktop streaming companion for interacting with livestreams without interrupting gameplay.

## Status

Milestone 0 is complete. The Electron, React and TypeScript starter in `apps/desktop` builds and runs on Windows. The desktop window is the baseline for Milestone 1.

## Windows development

Run these commands from the repository root in PowerShell.

```powershell
npm.cmd ci
npm.cmd run electron:install --workspace apps/desktop
npm.cmd run typecheck --workspace apps/desktop
npm.cmd run dev --workspace apps/desktop
```

`npm ci` installs the workspace dependencies from the root lockfile. `electron:install` downloads the Electron runtime for the installed package version. `typecheck` checks the Electron and React TypeScript projects without emitting files. `dev` starts Vite on the loopback interface and opens the desktop window.

Close the dev window before building and previewing the production output.

```powershell
npm.cmd run build --workspace apps/desktop
npm.cmd run start --workspace apps/desktop
```

`build` checks types again and writes the main, preload and renderer bundles to `apps/desktop/out`. `start` opens that output directly from disk. Run `build` again before previewing after a dev session.

Verified on 2026-12-17 with Windows x64 (build 26300), Node.js 24.21.0, npm 12.2.0 and Electron 44.13.2. The runtime download, type check and production build succeeded. Dev mode and the built preview each opened a native window, rendered the Parasoc heading, and exited with code 0 after the window was closed.

## Documentation

- [Product](docs/PRODUCT.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Roadmap](docs/ROADMAP.md)
- [Decision records](docs/adr/)
- [Development handoff](docs/PROJECT_CONTEXT.md)

Windows is the first target. Linux and macOS support are planned.

## License

Parasoc is licensed under the [MIT License](LICENSE).
