//! What the settings window can ask for.

use crate::macos::{apps, multitouch, permission, system, tap};
use crate::shared::Shared;
use crate::store::{self, Store};
use base64::Engine as _;
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_autostart::ManagerExt;
use trackpad_core::config::{EdgeSize, Geometry};
use trackpad_core::shapes::{self, Point};
use trackpad_core::templates::{self, Template};
use trackpad_core::{Config, Layout, Shape};

pub const RELEASES: &str = "https://github.com/shrlak/trackpad_controls/releases";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// The permission is granted and the event tap is up.
    ready: bool,
    trackpads: usize,
}

pub fn status() -> Status {
    Status { ready: tap::is_running(), trackpads: multitouch::count() }
}

pub fn announce_status(app: &AppHandle) {
    let _ = app.emit_to("main", "status", status());
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bootstrap {
    config: Config,
    templates: Vec<Template>,
    geometry: Vec<(EdgeSize, Geometry)>,
    status: Status,
    version: &'static str,
    /// [major, minor]
    os: (isize, isize),
    launch_at_login: bool,
}

#[tauri::command]
pub fn bootstrap(app: AppHandle) -> Bootstrap {
    Bootstrap {
        config: Shared::get().map(Shared::config).unwrap_or_default(),
        templates: templates::all(),
        geometry: [EdgeSize::Narrow, EdgeSize::Regular, EdgeSize::Wide]
            .map(|size| (size, size.geometry()))
            .to_vec(),
        status: status(),
        version: env!("CARGO_PKG_VERSION"),
        os: permission::os_version(),
        launch_at_login: app.autolaunch().is_enabled().unwrap_or(false),
    }
}

/// Applies and saves the settings, and returns them as they were stored.
#[tauri::command]
pub fn save_config(
    app: AppHandle,
    store: State<Store>,
    mut config: Config,
) -> Result<Config, String> {
    config.tidy();
    if let Some(shared) = Shared::get() {
        shared.set_config(config.clone());
    }
    crate::tray::refresh(&app, config.enabled);
    store.save(&config).map_err(|error| error.to_string())?;
    Ok(config)
}

#[tauri::command]
pub fn set_launch_at_login(app: AppHandle, on: bool) -> Result<(), String> {
    let launcher = app.autolaunch();
    if on { launcher.enable() } else { launcher.disable() }.map_err(|error| error.to_string())
}

#[tauri::command(async)]
pub fn list_apps() -> Vec<apps::App> {
    apps::installed()
}

#[tauri::command]
pub fn read_app(path: PathBuf) -> Option<apps::App> {
    apps::read(&path)
}

/// An app's icon, as a data URL.
#[tauri::command]
pub fn app_icon(bundle_id: String) -> Option<String> {
    let png = apps::icon(&bundle_id)?;
    let data = base64::engine::general_purpose::STANDARD.encode(png);
    Some(format!("data:image/png;base64,{data}"))
}

#[tauri::command(async)]
pub fn list_shortcuts() -> Vec<String> {
    system::list_shortcuts()
}

#[tauri::command]
pub fn set_teaching(on: bool) {
    if let Some(shared) = Shared::get() {
        shared.set_teaching(on);
    }
}

/// While a layout is tried out, gestures show in Settings and run nothing.
#[tauri::command]
pub fn set_trying(layout_id: Option<String>) {
    if let Some(shared) = Shared::get() {
        shared.set_trying(layout_id);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeCheck {
    /// The newest sample was too short to use.
    too_short: bool,
    /// The name of an existing shape this would be mistaken for.
    clash: Option<String>,
}

#[tauri::command]
pub fn check_shape(samples: Vec<Vec<Point>>, others: Vec<Shape>) -> ShapeCheck {
    let library = others.iter().map(|shape| shape.samples.as_slice());
    ShapeCheck {
        too_short: samples.last().is_some_and(|sample| !shapes::is_usable(sample)),
        clash: shapes::too_close(&samples, library).map(|index| others[index].name.clone()),
    }
}

#[tauri::command(async)]
pub fn export_layout(path: PathBuf, layout: Layout) -> Result<(), String> {
    store::export_layout(&path, layout)
}

#[tauri::command(async)]
pub fn import_layout(path: PathBuf) -> Result<Layout, String> {
    store::import_layout(&path)
}

#[tauri::command]
pub fn request_permission() {
    permission::prompt();
}

#[tauri::command]
pub fn open_permission_settings() {
    system::open_url(permission::SETTINGS_URL);
}

#[tauri::command]
pub fn open_releases() {
    system::open_url(RELEASES);
}

#[tauri::command]
pub fn relaunch(app: AppHandle) {
    app.restart();
}
