use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const LABELS: [&str; 2] = ["voice", "chat"];

fn layout(width: f64, height: f64) -> (f64, f64, f64, f64) {
    // Leave room for two equal windows and three vertical gaps on small displays.
    let inset = 20.0_f64.min(width / 4.0);
    let gap = 20.0_f64.min(height / 5.0);
    let w = 260.0_f64.min(width - 2.0 * inset);
    let h = 64.0_f64.min((height - 3.0 * gap) / 2.0);
    (width - inset - w, gap, w, h)
}

pub fn create(main: &WebviewWindow) -> tauri::Result<()> {
    let app = main.app_handle();
    let monitor = match main.current_monitor() {
        Ok(Some(monitor)) => Some(monitor),
        _ => app.primary_monitor()?,
    };
    let Some(monitor) = monitor else {
        eprintln!("No monitor available for overlays");
        return Ok(());
    };

    // Monitor coordinates are physical pixels. The builder expects logical units.
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let origin = area.position.to_logical::<f64>(scale);
    let size = area.size.to_logical::<f64>(scale);
    let (left, gap, width, height) = layout(size.width, size.height);

    for (row, label) in LABELS.into_iter().enumerate() {
        let url = WebviewUrl::App(format!("index.html?overlay={label}").into());
        let top = origin.y + gap + row as f64 * (height + gap);
        let overlay = WebviewWindowBuilder::new(app, label, url)
            .title(format!("Parasoc — {label} overlay"))
            .position(origin.x + left, top)
            .inner_size(width, height)
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .focusable(false)
            .focused(false)
            .visible(false)
            .build()?;
        // Tao 0.38 expects a native surface that hidden GTK windows may lack.
        // GTK stores the empty input region until the widget is realized.
        #[cfg(target_os = "linux")]
        {
            use gtk::prelude::{ObjectExt, WidgetExt};
            let window = overlay.gtk_window()?;
            window.input_shape_combine_region(Some(&gtk::cairo::Region::create()));
            window.set_size_request(width as i32, height as i32);
            window.realize();
            // Prevent tiling window managers from centering both overlays together.
            if let Some(surface) = window.window()
                && surface.display().type_().name() == "GdkX11Display"
            {
                surface.set_override_redirect(true);
                surface.move_resize(
                    (origin.x + left) as i32,
                    top as i32,
                    width as i32,
                    height as i32,
                );
            }
        }
        #[cfg(not(target_os = "linux"))]
        overlay.set_ignore_cursor_events(true)?;
        overlay.show()?;
    }
    Ok(())
}

pub fn set_visible(app: &AppHandle, visible: bool) {
    for label in LABELS {
        if let Some(window) = app.get_webview_window(label) {
            let result = if visible {
                window.show()
            } else {
                window.hide()
            };
            if let Err(error) = result {
                eprintln!("Could not change {label} overlay visibility: {error}");
            }
        }
    }
}

pub fn close(app: &AppHandle) {
    for label in LABELS {
        if let Some(window) = app.get_webview_window(label)
            && let Err(error) = window.destroy()
        {
            eprintln!("Could not destroy {label} overlay: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_desktop_insets() {
        assert_eq!(layout(2560.0, 1440.0), (2280.0, 20.0, 260.0, 64.0));
    }

    #[test]
    fn both_overlays_fit_a_small_work_area() {
        let (left, gap, width, height) = layout(200.0, 100.0);
        assert!(left >= 0.0 && left + width <= 200.0);
        assert!(height > 0.0 && 3.0 * gap + 2.0 * height <= 100.0);
    }
}
