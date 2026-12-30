//! The settings window. The app only shows in the Dock while it's open.

use crate::shared::Shared;
use tauri::{ActivationPolicy, AppHandle, Manager, WindowEvent};

pub const LABEL: &str = "main";

pub fn open(app: &AppHandle) {
    let _ = app.set_activation_policy(ActivationPolicy::Regular);
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Closing the window leaves the app running in the menu bar.
pub fn on_event(window: &tauri::Window, event: &WindowEvent) {
    if window.label() != LABEL {
        return;
    }
    if let WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        let _ = window.hide();
        let _ = window.app_handle().set_activation_policy(ActivationPolicy::Accessory);
        if let Some(shared) = Shared::get() {
            shared.set_teaching(false);
            shared.set_trying(None);
        }
    }
}
