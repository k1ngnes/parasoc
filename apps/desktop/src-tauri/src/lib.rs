use tauri::{Manager, WebviewWindow};

mod microphone;
mod overlays;
mod shortcuts;
mod speech;

fn start(main: &WebviewWindow) -> tauri::Result<()> {
    overlays::create(main)?;
    shortcuts::start(main.app_handle());
    Ok(())
}

#[cfg(target_os = "linux")]
fn start_when_placed(main: &WebviewWindow) -> tauri::Result<()> {
    use gtk::prelude::*;
    use std::time::{Duration, Instant};

    // XWayland may report (0, 0) even after the page loads. Give the compositor
    // time to place the window, but allow a real origin at (0, 0) too.
    let deadline = Instant::now() + Duration::from_millis(500);
    let app = main.app_handle().clone();
    main.gtk_window()?.add_tick_callback(move |window, _| {
        if Instant::now() < deadline
            && window.window().is_none_or(|w| {
                let (_, x, y) = w.origin();
                x == 0 && y == 0
            })
        {
            return gtk::glib::ControlFlow::Continue;
        }
        if let Some(main) = app.get_webview_window("main")
            && let Err(error) = start(&main)
        {
            overlays::close(&app);
            eprintln!("Could not create overlays: {error}");
        }
        gtk::glib::ControlFlow::Break
    });
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .manage(microphone::Check::default())
        .invoke_handler(tauri::generate_handler![
            microphone::start_check,
            microphone::end_check
        ])
        .on_page_load(|view, payload| {
            if view.label() == "main"
                && matches!(payload.event(), tauri::webview::PageLoadEvent::Started)
            {
                view.state::<microphone::Check>().cancel();
            }
        })
        .setup(|app| {
            if let Some(main) = app.get_webview_window("main") {
                #[cfg(target_os = "linux")]
                start_when_placed(&main)?;
                #[cfg(not(target_os = "linux"))]
                start(&main)?;
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if matches!(
                event,
                tauri::WindowEvent::Focused(false) | tauri::WindowEvent::Destroyed
            ) {
                window.state::<microphone::Check>().cancel();
            }
            if matches!(event, tauri::WindowEvent::Destroyed) {
                let app = window.app_handle();
                shortcuts::stop(app);
                overlays::close(app);
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to run Parasoc");
}
