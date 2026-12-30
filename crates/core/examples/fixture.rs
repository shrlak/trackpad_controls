//! Prints the data the UI uses when it runs in a plain browser:
//! `npm run fixture`
use trackpad_core::config::EdgeSize;
use trackpad_core::{templates, Config, Layout};

fn main() {
    let mut config = Config::default();
    for template in templates::all().into_iter().filter(|t| ["safari", "notes"].contains(&t.id.as_str())) {
        config.layouts.push(Layout {
            bundle_id: template.apps.first().cloned(),
            ..template.layout
        });
    }
    let geometry = [EdgeSize::Narrow, EdgeSize::Regular, EdgeSize::Wide].map(|s| (s, s.geometry()));
    let fixture = serde_json::json!({
        "config": config,
        "templates": templates::all(),
        "geometry": geometry,
        "status": { "ready": false, "trackpads": 1 },
        "version": env!("CARGO_PKG_VERSION"),
        "os": [26, 1],
        "launchAtLogin": false,
    });
    println!("{fixture}");
}
