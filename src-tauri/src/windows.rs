//! The terminals window: the dock can live in its own window (e.g. on a second monitor).

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::state::AppState;

pub const TERMINALS: &str = "terminals";

#[derive(Serialize, Clone)]
struct Detached {
    detached: bool,
}

pub fn detach_label(detached: bool) -> &'static str {
    if detached {
        "Attach terminals"
    } else {
        "Detach terminals"
    }
}

pub fn is_detached(app: &AppHandle) -> bool {
    app.state::<AppState>()
        .snapshot()
        .map(|c| c.ui.terminals_detached)
        .unwrap_or(false)
}

fn open(app: &AppHandle) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window(TERMINALS) {
        w.show()?;
        return w.set_focus();
    }
    // Position, size and monitor come back from tauri-plugin-window-state.
    WebviewWindowBuilder::new(app, TERMINALS, WebviewUrl::App("terminals".into()))
        .title("2O — Terminals")
        .inner_size(1200.0, 720.0)
        .min_inner_size(480.0, 280.0)
        .build()?;
    Ok(())
}

/// Detach = open the terminals window; attach = close it. Remembered across restarts.
pub fn set_detached(app: &AppHandle, detached: bool) -> Result<(), String> {
    if detached {
        open(app).map_err(|e| e.to_string())?;
    } else if let Some(w) = app.get_webview_window(TERMINALS) {
        w.destroy().map_err(|e| e.to_string())?;
    }
    remember(app, detached)
}

/// The user closed the terminals window: terminals return to the main window.
pub fn on_closed(app: &AppHandle) {
    let _ = remember(app, false);
}

/// Reopens the terminals window when it was detached at the last exit.
pub fn restore(app: &AppHandle) {
    if is_detached(app) {
        let _ = open(app);
    }
}

fn remember(app: &AppHandle, detached: bool) -> Result<(), String> {
    app.state::<AppState>().set_terminals_detached(detached)?;
    crate::tray::set_detach_text(app, detached);
    let _ = app.emit("terminals-detached", Detached { detached });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_offers_the_opposite_action() {
        assert_eq!(detach_label(false), "Detach terminals");
        assert_eq!(detach_label(true), "Attach terminals");
    }
}
