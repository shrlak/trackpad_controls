//! The menu bar item.

use crate::shared::Shared;
use crate::store::Store;
use crate::window;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, Wry};

struct Toggle(CheckMenuItem<Wry>);

pub fn create(app: &AppHandle, enabled: bool) -> tauri::Result<()> {
    let toggle =
        CheckMenuItem::with_id(app, "toggle", "Trackpad Controls On", true, enabled, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings…", true, Some("Cmd+,"))?;
    let quit = MenuItem::with_id(app, "quit", "Quit Trackpad Controls", true, Some("Cmd+Q"))?;
    let line = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&toggle, &line, &settings, &line, &quit])?;
    app.manage(Toggle(toggle));
    TrayIconBuilder::with_id("tray")
        .icon_templated(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
        .tooltip("Trackpad Controls")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "toggle" => switch(app),
            "settings" => window::open(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

pub fn refresh(app: &AppHandle, enabled: bool) {
    if let Some(toggle) = app.try_state::<Toggle>() {
        let _ = toggle.0.set_checked(enabled);
    }
}

fn switch(app: &AppHandle) {
    let Some(shared) = Shared::get() else { return };
    let mut config = shared.config();
    config.enabled = !config.enabled;
    refresh(app, config.enabled);
    shared.set_config(config.clone());
    if let Err(error) = app.state::<Store>().save(&config) {
        eprintln!("Settings can't be saved: {error}");
    }
    let _ = app.emit_to("main", "enabled", config.enabled);
}
