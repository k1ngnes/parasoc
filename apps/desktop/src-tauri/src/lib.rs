use tauri::Manager;

mod overlays;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            overlays::create(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                overlays::close(window.app_handle());
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to run Parasoc");
}
