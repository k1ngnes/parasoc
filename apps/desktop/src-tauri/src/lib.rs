use tauri::Manager;

mod overlays;
mod shortcuts;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            overlays::create(app)?;
            shortcuts::start(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                let app = window.app_handle();
                shortcuts::stop(app);
                overlays::close(app);
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to run Parasoc");
}
