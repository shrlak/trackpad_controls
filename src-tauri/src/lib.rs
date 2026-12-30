//! Trackpad Controls: hold a key, and the trackpad becomes a control pad.
//!
//! Touches (`macos::multitouch`) and keys (`macos::tap`) feed the engine in
//! `trackpad-core` through `shared`. What it decides goes to `worker`, which
//! does the work and tells `hud` what to show.

#[cfg(not(target_os = "macos"))]
compile_error!("Trackpad Controls only runs on macOS. `cargo test` still works for trackpad-core.");

mod commands;
#[cfg(feature = "e2e")]
mod e2e;
mod hud;
mod macos;
mod shared;
mod store;
mod tray;
mod window;
mod worker;

use macos::{multitouch, permission, tap};
use shared::Shared;
use std::sync::mpsc;
use store::Store;
use tauri::{ActivationPolicy, Manager, RunEvent};
use tauri_plugin_autostart::MacosLauncher;

/// Passed when macOS opens the app at login: no window, just the menu bar.
const HIDDEN: &str = "--hidden";

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| window::open(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN])))
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::save_config,
            commands::set_launch_at_login,
            commands::list_apps,
            commands::read_app,
            commands::app_icon,
            commands::list_shortcuts,
            commands::set_teaching,
            commands::set_trying,
            commands::check_shape,
            commands::export_layout,
            commands::import_layout,
            commands::request_permission,
            commands::open_permission_settings,
            commands::open_releases,
            commands::relaunch,
        ])
        .on_window_event(window::on_event)
        .setup(|app| {
            let app = app.handle().clone();
            let store = Store::new(app.path().app_config_dir()?);
            let config = store.load();
            app.manage(store);

            let (send, jobs) = mpsc::channel();
            let enabled = config.enabled;
            Shared::init(config, send);
            worker::Worker::start(app.clone(), jobs);
            hud::create(&app)?;
            tray::create(&app, enabled)?;
            macos::keys::read_keyboard_layout();

            let handle = app.clone();
            tap::start(move || commands::announce_status(&handle));
            let handle = app.clone();
            multitouch::watch(move || commands::announce_status(&handle));

            #[cfg(feature = "e2e")]
            e2e::start(app.clone());

            if std::env::args().any(|argument| argument == HIDDEN) && permission::is_granted() {
                app.set_activation_policy(ActivationPolicy::Accessory)?;
            } else {
                window::open(&app);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the app can start")
        .run(|app, event| {
            if let RunEvent::Reopen { .. } = event {
                window::open(app);
            }
        });
}
