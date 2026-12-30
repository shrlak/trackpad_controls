//! Finding installed apps, for giving one its own layout.

use objc2::AnyThread;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSWorkspace};
use objc2_foundation::{NSDictionary, NSSize, NSString};
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct App {
    pub name: String,
    pub bundle_id: String,
    pub path: String,
}

pub fn installed() -> Vec<App> {
    let mut roots = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
        PathBuf::from("/System/Cryptexes/App/System/Applications"),
        PathBuf::from("/System/Library/CoreServices/Finder.app"),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(Path::new(&home).join("Applications"));
    }
    let mut apps = vec![];
    for root in roots {
        collect(&root, 2, &mut apps);
    }
    let mut seen = HashSet::new();
    apps.retain(|app: &App| seen.insert(app.bundle_id.clone()));
    apps.sort_by_key(|app| app.name.to_lowercase());
    apps
}

fn collect(path: &Path, depth: u8, apps: &mut Vec<App>) {
    if path.extension().is_some_and(|extension| extension == "app") {
        apps.extend(read(path));
    } else if depth > 0 {
        for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
            if entry.path().is_dir() {
                collect(&entry.path(), depth - 1, apps);
            }
        }
    }
}

pub fn read(path: &Path) -> Option<App> {
    let info = plist::Value::from_file(path.join("Contents/Info.plist")).ok()?;
    let bundle_id = info.as_dictionary()?.get("CFBundleIdentifier")?.as_string()?.to_owned();
    Some(App {
        // What Finder shows, which is the file's name.
        name: path.file_stem()?.to_string_lossy().into_owned(),
        bundle_id,
        path: path.to_string_lossy().into_owned(),
    })
}

/// An app's icon as PNG data, found by bundle id.
pub fn icon(bundle_id: &str) -> Option<Vec<u8>> {
    let workspace = NSWorkspace::sharedWorkspace();
    let url = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))?;
    let image = workspace.iconForFile(&*url.path()?);
    image.setSize(NSSize::new(32.0, 32.0));
    let bitmap =
        NSBitmapImageRep::initWithData(NSBitmapImageRep::alloc(), &*image.TIFFRepresentation()?)?;
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    Some(png.to_vec())
}
