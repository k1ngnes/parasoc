use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

const TOGGLE: &str = "Ctrl+Shift+F9";

enum Registration {
    Plugin,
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
        None => {}
    }
}
