//! Actions that aren't a key press: Mission Control, locking, opening things.

use super::ffi::*;
use super::keys;
use objc2_app_kit::{NSRunningApplication, NSWorkspace};
use objc2_foundation::{NSString, NSURL};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use trackpad_core::KeyCombo;

pub fn front_app() -> Option<String> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    Some(app.bundleIdentifier()?.to_string())
}

/// Runs a program and forgets it, without leaving a zombie behind.
fn run(program: &str, arguments: &[&str]) {
    let child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(mut child) = child {
        std::thread::spawn(move || child.wait());
    }
}

#[derive(Clone, Copy)]
pub enum Expose {
    MissionControl,
    AppWindows,
    ShowDesktop,
}

pub fn expose(which: Expose) {
    type Notify = unsafe extern "C" fn(CFStringRef, i32) -> i32;
    let library = c"/System/Library/Frameworks/ApplicationServices.framework/ApplicationServices";
    let (message, argument) = match which {
        Expose::MissionControl => ("com.apple.expose.awake", None),
        Expose::ShowDesktop => ("com.apple.showdesktop.awake", Some("1")),
        Expose::AppWindows => ("com.apple.expose.front.awake", Some("2")),
    };
    let notify = unsafe { symbol::<Notify>(library, c"CoreDockSendNotification") };
    if let (Some(notify), Some(message)) = (notify, cf_string(message)) {
        if unsafe { notify(message.0, 0) } == 0 {
            return;
        }
    }
    let app = "/System/Applications/Mission Control.app/Contents/MacOS/Mission Control";
    run(app, argument.as_slice());
}

pub fn sleep_display() {
    run("/usr/bin/pmset", &["displaysleepnow"]);
}

pub fn lock_screen() {
    type Lock = unsafe extern "C" fn() -> i32;
    let library = c"/System/Library/PrivateFrameworks/login.framework/login";
    match unsafe { symbol::<Lock>(library, c"SACLockScreenImmediate") } {
        Some(lock) => {
            unsafe { lock() };
        }
        None => {
            let combo = KeyCombo { key: "q".into(), cmd: true, ctrl: true, ..Default::default() };
            keys::press_combo(&combo);
        }
    }
}

/// Opens an app, a file or a folder.
pub fn open_path(path: &str) {
    if !path.is_empty() {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

pub fn open_url(text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    let full = if text.contains(':') { text.to_owned() } else { format!("https://{text}") };
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(&full)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

pub fn run_shortcut(name: &str) {
    if !name.is_empty() {
        run("/usr/bin/shortcuts", &["run", name]);
    }
}

pub fn list_shortcuts() -> Vec<String> {
    let output = Command::new("/usr/bin/shortcuts").arg("list").stdin(Stdio::null()).output();
    let Ok(output) = output else { return vec![] };
    let mut names: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names
}

const PLAYERS: [&str; 2] = ["com.spotify.client", "com.apple.Music"];
const SECONDS_PER_STEP: i32 = 5;

/// Skips within the current track. AppleScript is slow, so steps that arrive
/// while one is running are added up and sent together.
pub fn skip(steps: i32) {
    static PENDING: AtomicI32 = AtomicI32::new(0);
    static BUSY: AtomicBool = AtomicBool::new(false);
    PENDING.fetch_add(steps, Ordering::SeqCst);
    if BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| loop {
        let steps = PENDING.swap(0, Ordering::SeqCst);
        if steps != 0 {
            skip_now(steps * SECONDS_PER_STEP);
            continue;
        }
        BUSY.store(false, Ordering::SeqCst);
        // A step may have slipped in just before that.
        if PENDING.load(Ordering::SeqCst) == 0 || BUSY.swap(true, Ordering::SeqCst) {
            return;
        }
    });
}

fn skip_now(seconds: i32) {
    let front = front_app();
    for player in PLAYERS {
        // Asking an app that isn't running would launch it.
        let id = NSString::from_str(player);
        if NSRunningApplication::runningApplicationsWithBundleIdentifier(&id).is_empty() {
            continue;
        }
        let paused_counts = front.as_deref() == Some(player);
        let script = format!(
            "tell application id \"{player}\"\n\
             if {paused_counts} or player state is playing then\n\
             set target to player position + ({seconds})\n\
             if target < 0 then set target to 0\n\
             set player position to target\n\
             return \"done\"\n\
             end if\n\
             end tell"
        );
        let output = Command::new("/usr/bin/osascript").args(["-e", &script]).output();
        if output.is_ok_and(|output| output.stdout.starts_with(b"done")) {
            return;
        }
    }
}
