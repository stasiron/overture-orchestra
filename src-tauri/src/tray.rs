//! Tray icon: 2O keeps running in the background; quitting happens here.

use serde::Serialize;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::pty::SessionManager;
use crate::windows::{detach_label, is_detached, set_detached};

const TRAY_ID: &str = "main";

pub fn tooltip(running: usize, waiting: usize) -> String {
    format!("2O — {running} running, {waiting} waiting")
}

pub fn now_text(running: usize, waiting: usize) -> String {
    format!("Now: {running} running, {waiting} waiting")
}

#[derive(Debug, PartialEq)]
pub enum QuitAction {
    Exit,
    Confirm,
}

/// Live sessions need the user's confirmation unless the user already gave it.
pub fn quit_action(live_sessions: usize, force: bool) -> QuitAction {
    if force || live_sessions == 0 {
        QuitAction::Exit
    } else {
        QuitAction::Confirm
    }
}

/// Menu entries that change while the app runs.
pub struct TrayItems {
    now: MenuItem<Wry>,
    detach: MenuItem<Wry>,
}

#[derive(Serialize, Clone)]
struct ConfirmQuit {
    running: usize,
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show 2O", true, None::<&str>)?;
    let now = MenuItem::with_id(app, "now", now_text(0, 0), false, None::<&str>)?;
    let label = detach_label(is_detached(app));
    let detach = MenuItem::with_id(app, "detach", label, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&show, &now, &detach, &sep, &quit])?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(tooltip(0, 0))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "show" => show_main(app),
            "detach" => {
                let _ = set_detached(app, !is_detached(app));
            }
            "quit" => request_quit(app, false),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    app.manage(TrayItems { now, detach });
    Ok(())
}

/// Updates the tooltip and the "Now" entry from the current sessions.
pub fn refresh(app: &AppHandle) {
    let Some(sessions) = app.try_state::<SessionManager>() else {
        return;
    };
    let (running, waiting) = sessions.summary();
    if let Some(items) = app.try_state::<TrayItems>() {
        let _ = items.now.set_text(now_text(running, waiting));
    }
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(tooltip(running, waiting)));
    }
}

pub fn set_detach_text(app: &AppHandle, detached: bool) {
    if let Some(items) = app.try_state::<TrayItems>() {
        let _ = items.detach.set_text(detach_label(detached));
    }
}

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Quits at once, or shows the window and asks it to confirm (`confirm-quit`).
pub fn request_quit(app: &AppHandle, force: bool) {
    let sessions = app.state::<SessionManager>();
    let (running, waiting) = sessions.summary();
    match quit_action(running + waiting, force) {
        QuitAction::Exit => {
            sessions.kill_all();
            app.exit(0);
        }
        QuitAction::Confirm => {
            show_main(app);
            let _ = app.emit_to(
                "main",
                "confirm-quit",
                ConfirmQuit {
                    running: running + waiting,
                },
            );
        }
    }
}

#[cfg(test)]
#[path = "tray_tests.rs"]
mod tests;
