//! A scripted self-test for CI, where there's a Mac but no fingers.
//!
//! It presses the hold key and moves the mouse through real macOS events,
//! makes up the touches, and checks what the Mac did. Built only with the
//! `e2e` feature, and never part of a release.

use crate::macos::ffi::*;
use crate::macos::{audio, keys, system, tap};
use crate::shared::Shared;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr;
use std::thread::sleep;
use std::time::{Duration, Instant};
use tauri::AppHandle;
use trackpad_core::config::IndicatorMode;
use trackpad_core::{Action, Config, KeyCombo, SliderAction, Touch};

const PAD: u64 = 1;
const ASPECT: f32 = 0.65;
const RIGHT_COMMAND: u16 = 54;
const RIGHT_COMMAND_FLAGS: u64 = 0x10_0000 | 0x10;
const MARKER: &str = "Zażółć 👋 trackpad";

struct Test {
    folder: PathBuf,
    failures: Vec<String>,
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let folder = PathBuf::from(std::env::var("E2E_FOLDER").expect("E2E_FOLDER is set"));
        let mut test = Test { folder, failures: vec![] };
        test.run();
        println!("{} failed: {:?}", test.failures.len(), test.failures);
        app.exit(if test.failures.is_empty() { 0 } else { 1 });
    });
}

fn pause(milliseconds: u64) {
    sleep(Duration::from_millis(milliseconds));
}

fn wait_for(condition: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(12) {
        if condition() {
            return true;
        }
        pause(50);
    }
    false
}

fn hold(down: bool) {
    const FLAGS_CHANGED: u32 = 12;
    unsafe {
        let event = CGEventCreateKeyboardEvent(ptr::null_mut(), RIGHT_COMMAND, down);
        CGEventSetType(event, FLAGS_CHANGED);
        CGEventSetFlags(event, if down { RIGHT_COMMAND_FLAGS } else { 0 });
        CGEventPost(0, event);
        CFRelease(event);
    }
    pause(400);
}

fn touch(points: &[(f32, f32)]) {
    let touches: Vec<_> =
        points.iter().enumerate().map(|(id, &(x, y))| Touch { id: id as i32, x, y }).collect();
    Shared::get().unwrap().touches(PAD, ASPECT, &touches);
    pause(12);
}

fn drag(from: (f32, f32), to: (f32, f32)) {
    for step in 0..=30 {
        let t = step as f32 / 30.0;
        touch(&[(from.0 + t * (to.0 - from.0), from.1 + t * (to.1 - from.1))]);
    }
}

fn circle() {
    for step in 0..=30 {
        let angle = step as f32 / 30.0 * std::f32::consts::TAU;
        touch(&[(0.5 + 0.15 * angle.cos(), 0.45 + 0.15 / ASPECT * angle.sin())]);
    }
}

fn move_mouse(x: f64, y: f64) {
    extern "C" {
        fn CGEventCreateMouseEvent(
            source: CGEventSourceRef,
            kind: u32,
            point: CGPoint,
            button: u32,
        ) -> CGEventRef;
    }
    unsafe {
        let event = CGEventCreateMouseEvent(ptr::null_mut(), 5, CGPoint { x, y }, 0);
        CGEventPost(0, event);
        CFRelease(event);
    }
    pause(150);
}

/// Presses ⌘S, with nothing held, and reads what was saved.
fn save_and_read(path: &Path) -> String {
    keys::press_combo(&KeyCombo { key: "s".into(), cmd: true, ..Default::default() });
    pause(1500);
    std::fs::read_to_string(path).unwrap_or_else(|error| error.to_string())
}

impl Test {
    fn check(&mut self, name: &str, passed: bool, detail: impl std::fmt::Debug) {
        println!("{} {name} ({detail:?})", if passed { "ok  " } else { "FAIL" });
        if !passed {
            self.failures.push(name.to_owned());
        }
    }

    fn shot(&self, name: &str) {
        let path = self.folder.join(format!("{name}.png"));
        let _ = Command::new("/usr/sbin/screencapture").arg("-x").arg(path).status();
    }

    fn configure(&self, change: impl FnOnce(&mut Config)) {
        let mut config = Config::default();
        change(&mut config);
        Shared::get().unwrap().set_config(config);
    }

    fn run(&mut self) {
        let shared = Shared::get().unwrap();
        self.check("the event tap starts", wait_for(tap::is_running), ());
        self.configure(|_| {});
        pause(2500);
        self.shot("1-settings");

        // The key wakes the pad, and only then do touches count.
        drag((0.97, 0.2), (0.97, 0.3));
        self.check("without the key, touches are the Mac's", !shared.holds_pointer(), ());
        touch(&[]);
        hold(true);
        touch(&[(0.5, 0.5)]);
        self.check("the hold key arms the pad", shared.holds_pointer(), ());

        // The pointer stays put during a gesture, and moves again after.
        let before = tap::cursor();
        move_mouse(before.x + 200.0, before.y + 100.0);
        let during = tap::cursor();
        let slipped = (during.x - before.x).hypot(during.y - before.y);
        self.check("the pointer is held still", slipped < 2.0, (before, during));
        touch(&[]);
        move_mouse(300.0, 300.0);
        let after = tap::cursor();
        self.check("the pointer is let go", (after.x - 300.0).abs() < 2.0, after);

        // Sliding the right edge changes the real volume, where there is one.
        let volume = audio::volume();
        let settable = volume.is_some_and(audio::set_volume);
        if settable {
            audio::set_volume(0.2);
        }
        drag((0.97, 0.2), (0.97, 0.6));
        self.shot("2-slider");
        pause(100);
        if settable {
            let now = audio::volume().unwrap_or(0.0);
            self.check("sliding up raises the volume", (0.55..0.85).contains(&now), now);
        } else {
            println!("skip the volume: this Mac has no output device to set ({volume:?})");
        }
        touch(&[]);
        if settable {
            // Again with a thumb resting, and then only trying it out.
            audio::set_volume(0.2);
            for step in 0..=30 {
                touch(&[(0.4, 0.08), (0.97, 0.2 + 0.4 * step as f32 / 30.0)]);
            }
            pause(100);
            let now = audio::volume().unwrap_or(0.0);
            self.check("a resting thumb doesn't get in the way", now > 0.5, now);
            touch(&[]);
            hold(false);

            audio::set_volume(0.2);
            shared.set_trying(Some("everything".into()));
            hold(true);
            drag((0.97, 0.2), (0.97, 0.6));
            pause(100);
            let now = audio::volume().unwrap_or(1.0);
            self.check("trying a layout changes nothing", (now - 0.2).abs() < 0.02, now);
            touch(&[]);
            shared.set_trying(None);
        }
        hold(false);

        // Buttons type into the app in front.
        self.configure(|config| {
            let button = &mut config.layouts[0].top.buttons[1];
            button.label = "Type".into();
            button.action = Action::TypeText { text: MARKER.into() };
            config.layouts[0].bottom.enabled = true;
            config.layouts[0].bottom.action = SliderAction::SwitchApps;
        });
        let document = self.folder.join("typed.txt");
        std::fs::write(&document, "Początek").unwrap();
        // Not AppleScript: that needs a permission nobody is here to give.
        let _ = Command::new("/usr/bin/open").arg("-e").arg(&document).status();
        let front = wait_for(|| system::front_app().as_deref() == Some("com.apple.TextEdit"));
        self.check("TextEdit comes to the front", front, system::front_app());
        pause(1000);
        hold(true);
        touch(&[(0.5, 0.95)]);
        pause(200);
        self.shot("3-button");
        touch(&[]);
        pause(800);
        hold(false);
        let typed = save_and_read(&document);
        self.check("a button types text with the key held", typed.contains(MARKER), &typed);
        let still = system::front_app();
        self.check("the indicator doesn't take focus", still.as_deref() == Some("com.apple.TextEdit"), still);

        // A keyboard shortcut reaches the app without the held key mixed in.
        self.configure(|config| {
            config.layouts[0].top.buttons[0].action = Action::SelectAll;
            config.layouts[0].top.buttons[2].action = Action::Cut;
        });
        hold(true);
        for x in [0.1, 0.9] {
            touch(&[(x, 0.95)]);
            touch(&[]);
            pause(400);
        }
        hold(false);
        let left = save_and_read(&document);
        self.check("select all and cut empty the document", left.is_empty(), &left);

        // The app switcher opens while sliding, and closes after.
        self.configure(|config| {
            config.layouts[0].bottom.enabled = true;
            config.layouts[0].bottom.action = SliderAction::SwitchApps;
        });
        hold(true);
        drag((0.2, 0.05), (0.45, 0.05));
        pause(500);
        self.shot("4-switcher");
        touch(&[]);
        hold(false);
        pause(500);

        // The whole pad, then a circle for Mission Control.
        self.configure(|config| config.indicator_mode = IndicatorMode::FullPad);
        hold(true);
        circle();
        self.shot("5-full-pad");
        touch(&[]);
        pause(1500);
        self.shot("6-mission-control");
        hold(false);
        system::expose(system::Expose::MissionControl);
        pause(1000);
        keys::press_combo(&KeyCombo { key: "escape".into(), ..Default::default() });
        pause(1200);
        self.shot("7-after");
        let _ = Command::new("/usr/bin/pkill").args(["-x", "TextEdit"]).status();
    }
}
