use super::{ShortcutState, Toggle};
use ashpd::desktop::{
    Session,
    global_shortcuts::{Activated, Deactivated, GlobalShortcuts, NewShortcut, Shortcut},
};
use ashpd::zbus;
use futures_util::StreamExt;
use tauri::AppHandle;
use tokio::sync::watch;

const ID: &str = "toggle-overlay";

pub(super) fn use_portal(session: Option<&str>, wayland_display: bool) -> bool {
    // GTK may use XWayland even when the compositor owns global shortcuts.
    match session {
        Some("wayland") => true,
        Some("x11") => false,
        _ => wayland_display,
    }
}

pub(super) async fn run(app: AppHandle, toggle: Toggle, mut stop: watch::Receiver<()>) {
    eprintln!("Requesting Wayland GlobalShortcuts portal for Parasoc");
    let result = async {
        // Unbundled host processes need an identity before their first portal request.
        let bus = zbus::Connection::session().await?;
        ashpd::register_host_app_with_connection(
            bus.clone(),
            app.config().identifier.as_str().try_into()?,
        )
        .await?;
        let portal = GlobalShortcuts::with_connection(bus.clone()).await?;
        let session = portal.create_session(Default::default()).await?;
        let result = tokio::select! {
            _ = stop.changed() => Ok(()),
            result = listen(&bus, &portal, &session, &app, &toggle) => result,
        };
        if let Err(error) = session.close().await {
            eprintln!("Could not close shortcut session: {error}");
        }
        result
    }
    .await;
    if let Err(error) = result {
        eprintln!("Wayland overlay shortcut unavailable: {error}");
    }
}

fn binding(shortcuts: &[Shortcut]) -> Option<&str> {
    shortcuts
        .iter()
        .find(|s| s.id() == ID)
        .map(Shortcut::trigger_description)
}

async fn listen(
    bus: &zbus::Connection,
    portal: &GlobalShortcuts,
    session: &Session<GlobalShortcuts>,
    app: &AppHandle,
    toggle: &Toggle,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // ashpd serializes a session as its D-Bus object path.
    let path = serde_json::to_value(session)?;
    // Separate activation and release streams can reorder queued signals.
    let proxy = zbus::Proxy::new(
        bus,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.GlobalShortcuts",
    )
    .await?;
    let mut signals = proxy.receive_all_signals().await?;
    let mut closed = session.receive_closed().await?;
    let existing = portal
        .list_shortcuts(session, Default::default())
        .await?
        .response()?;
    let assigned;
    let trigger = if let Some(trigger) = binding(existing.shortcuts()) {
        trigger
    } else {
        let shortcut = NewShortcut::new(ID, "Show or hide Parasoc overlays")
            .preferred_trigger("CTRL+SHIFT+F9");
        assigned = portal
            .bind_shortcuts(session, &[shortcut], None, Default::default())
            .await?
            .response()?;
        binding(assigned.shortcuts()).ok_or("no overlay shortcut assigned")?
    };
    if trigger.is_empty() {
        return Err("overlay shortcut is disabled in desktop settings".into());
    }
    eprintln!("Wayland overlay shortcut: {trigger}");
    loop {
        let signal = tokio::select! {
            signal = signals.next() => signal.ok_or("shortcut signal stream ended")?,
            _ = closed.next() => return Err("desktop closed the shortcut session".into()),
        };
        match signal.header().member().map(|name| name.as_str()) {
            Some("Activated") => {
                let event: Activated = signal.body().deserialize()?;
                if event.shortcut_id() == ID && path == event.session_handle().as_str() {
                    toggle.handle(app, ShortcutState::Pressed);
                }
            }
            Some("Deactivated") => {
                let event: Deactivated = signal.body().deserialize()?;
                if event.shortcut_id() == ID && path == event.session_handle().as_str() {
                    toggle.handle(app, ShortcutState::Released);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_type_takes_priority_over_display_variables() {
        assert!(use_portal(Some("wayland"), false));
        assert!(!use_portal(Some("x11"), true));
        assert!(use_portal(None, true));
        assert!(!use_portal(None, false));
    }
}
