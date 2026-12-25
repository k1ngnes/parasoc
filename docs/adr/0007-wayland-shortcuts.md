# ADR-0007: Use the desktop portal for Wayland shortcuts

Status: Accepted for the Tauri prototype. [ADR-0005](0005-tauri-migration.md) remains proposed.

## Context

On Umbriel, the X11 shortcut worked with Parasoc and Terraria focused but failed with other Linux applications focused. Their display backends were not individually verified. Parasoc currently needs XWayland for rendering. The desktop session determines how global shortcuts should be registered.

## Decision

Use the [GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html) through ashpd on Linux Wayland sessions, including when GTK runs on X11. Keep the Tauri global shortcut plugin on X11 sessions, Windows and macOS. Both backends send press and release events to the same Rust handler. The renderer needs no privileges.

Register the existing Tauri identifier with the host portal registry before creating the session. Unbundled builds need a matching [local desktop entry](../../README.md#tauri-shortcut-on-wayland).

Ask for the stable action ID `toggle-overlay` with the [preferred trigger](https://specifications.freedesktop.org/shortcuts/latest/) `CTRL+SHIFT+F9`. Respect the desktop assignment and user consent. Only one backend runs per session.

## Consequences

The portal adds Linux dependencies and requires compositor support. Registration can be denied or reassigned. Report the result in the terminal and leave the app usable if unavailable. Avoid automatic X11 fallback after a denial. Desktop-specific keybindings would require manual configuration and an additional command interface.

Verify activation, release, keyboard focus and restored click-through across applications before relying on this mechanism for recording.
