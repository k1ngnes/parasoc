use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[cfg(target_os = "linux")]
mod portal;

const TOGGLE: &str = "Ctrl+Shift+F9";

enum Registration {
    Plugin,
    #[cfg(target_os = "linux")]
    Portal(tokio::sync::watch::Sender<()>),
}

struct Toggle {
    visible: AtomicBool,
}

impl Toggle {
    fn handle(&self, app: &AppHandle, state: ShortcutState) {
        eprintln!("toggle-overlay {state:?}");
        if state == ShortcutState::Pressed {
            let was_visible = self.visible.fetch_xor(true, Ordering::Relaxed);
            crate::overlays::set_visible(app, !was_visible);
        }
    }
}

pub fn start(app: &AppHandle) {
    let toggle = Toggle {
        visible: AtomicBool::new(true),
    };
    #[cfg(target_os = "linux")]
    if portal::use_portal(
        std::env::var("XDG_SESSION_TYPE").ok().as_deref(),
        std::env::var_os("WAYLAND_DISPLAY").is_some_and(|s| !s.is_empty()),
    ) {
        let (stop, stopped) = tokio::sync::watch::channel(());
        app.manage(Registration::Portal(stop));
        tauri::async_runtime::spawn(portal::run(app.clone(), toggle, stopped));
        return;
    }

    let plugin = tauri_plugin_global_shortcut::Builder::new().build();
    if let Err(error) = app.plugin(plugin) {
        eprintln!("Global shortcuts unavailable: {error}");
    } else if let Err(error) = app
        .global_shortcut()
        .on_shortcut(TOGGLE, move |app, _, event| {
            toggle.handle(app, event.state);
        })
    {
        eprintln!("Could not register {TOGGLE}: {error}");
    } else {
        app.manage(Registration::Plugin);
        eprintln!("Global shortcut plugin: {TOGGLE}");
    }
}

pub fn stop(app: &AppHandle) {
    match app.try_state::<Registration>().as_deref() {
        Some(Registration::Plugin) => {
            if let Err(error) = app.global_shortcut().unregister(TOGGLE) {
                eprintln!("Could not unregister {TOGGLE}: {error}");
            }
        }
        #[cfg(target_os = "linux")]
        Some(Registration::Portal(stop)) => {
            let _ = stop.send(());
        }
        None => {}
    }
}
