//! Carries out what the engine decides. Runs on its own thread, so a slow
//! action never holds up touches or the event tap.

use crate::hud::{self, Anchor, HudEvent};
use crate::macos::haptics::{Haptics, Tick};
use crate::macos::keys::{self, AppSwitcher, MediaKey};
use crate::macos::system::{self, Expose};
use crate::macos::{audio, display, multitouch};
use crate::shared::Shared;
use std::sync::mpsc::{Receiver, TryRecvError};
use tauri::{AppHandle, Emitter};
use trackpad_core::shapes::Point;
use trackpad_core::{Action, Edge, Effect, Finger, KeyCombo, SliderAction};

pub enum Job {
    /// `trying` means to show what would happen, and do nothing.
    Effect { pad: Option<u64>, effect: Effect, trying: bool },
    /// Where the fingers are, while a layout is tried out.
    Fingers(Vec<Finger>),
}

/// macOS moves volume and brightness in sixteenths, and so do the ticks.
const NOTCHES: f32 = 16.0;
/// How far one full slide scrolls.
const SCROLL_PIXELS: f32 = 2400.0;

#[derive(Clone, Copy)]
enum Dial {
    /// Moves like the real thing, but only on screen.
    Pretend,
    Volume,
    Brightness(u32),
    Keyboard,
}

impl Dial {
    fn read(self) -> Option<f32> {
        match self {
            Dial::Pretend => Some(0.5),
            Dial::Volume => audio::volume(),
            Dial::Brightness(display) => display::brightness(display),
            Dial::Keyboard => display::keyboard_brightness(),
        }
    }

    fn write(self, level: f32) -> bool {
        match self {
            Dial::Pretend => true,
            Dial::Volume => audio::set_volume(level),
            Dial::Brightness(display) => display::set_brightness(display, level),
            Dial::Keyboard => display::set_keyboard_brightness(level),
        }
    }
}

enum Sliding {
    Level { dial: Dial, level: f32 },
    /// No way to read a level, so the media keys do the work instead.
    Keys { up: MediaKey, down: MediaKey, carry: f32 },
    Scroll { carry: f32 },
    Steps { switcher: Option<AppSwitcher> },
}

pub struct Worker {
    app: AppHandle,
    haptics: Haptics,
    ticks: bool,
    trying: bool,
    pad: Option<u64>,
    sliding: Option<Sliding>,
}

impl Worker {
    pub fn start(app: AppHandle, jobs: Receiver<Job>) {
        std::thread::Builder::new()
            .name("actions".into())
            .spawn(move || {
                let mut worker = Worker {
                    app,
                    haptics: Haptics::default(),
                    ticks: true,
                    trying: false,
                    pad: None,
                    sliding: None,
                };
                let mut waiting = None;
                while let Some(job) = waiting.take().or_else(|| jobs.recv().ok()) {
                    match job {
                        Job::Effect { pad, effect, trying } => {
                            let effect = gather(effect, &jobs, &mut waiting);
                            worker.pad = pad.or(worker.pad);
                            worker.trying = trying;
                            worker.handle(effect);
                        }
                        Job::Fingers(fingers) => {
                            let _ = worker.app.emit_to("main", "fingers", fingers);
                        }
                    }
                }
            })
            .expect("can start a thread");
    }

    fn hud(&self, event: HudEvent) {
        if self.trying {
            let _ = self.app.emit_to("main", "try", event);
        } else {
            hud::send(&self.app, event);
        }
    }

    fn tick(&mut self, tick: Tick) {
        if let Some(pad) = self.pad.filter(|&pad| self.ticks && multitouch::is_connected(pad)) {
            self.haptics.tick(pad, tick);
        }
    }

    fn media_key(&self, key: MediaKey) {
        let _ = self.app.run_on_main_thread(move || keys::press_media_key(key));
    }

    fn handle(&mut self, effect: Effect) {
        match effect {
            Effect::Armed { layout, geometry } => {
                if let Some(shared) = Shared::get() {
                    self.ticks = shared.config().haptics;
                }
                if self.trying {
                    let anchor = Anchor::Bottom;
                    self.hud(HudEvent::Armed { layout, geometry, full_pad: true, anchor });
                } else {
                    hud::arm(&self.app, *layout, geometry);
                }
            }
            Effect::Disarmed => {
                self.sliding = None;
                if self.trying {
                    self.hud(HudEvent::Disarmed);
                } else {
                    hud::disarm(&self.app);
                }
            }
            Effect::SliderBegan { edge, action } => self.begin(edge, action),
            Effect::SliderMoved { edge, delta } => self.slide(edge, delta),
            Effect::SliderStepped { edge, up, action } => self.step(edge, up, action),
            Effect::SliderEnded { .. } => {
                self.sliding = None;
                self.hud(HudEvent::SliderEnded);
            }
            Effect::ButtonHovered { index } => {
                if index.is_some() {
                    self.tick(Tick::Light);
                }
                self.hud(HudEvent::Button { index });
            }
            Effect::ButtonFired { label, action, .. } => self.fire(label, action),
            Effect::StrokePoint { point, first } => self.hud(HudEvent::Point { point, first }),
            Effect::StrokeMatched { name, action } => self.fire(name, action),
            Effect::StrokeUnmatched => self.hud(HudEvent::Unmatched),
            Effect::StrokeCancelled => self.hud(HudEvent::Cancelled),
            Effect::StrokeTaught { points } => {
                self.tick(Tick::Firm);
                self.hud(HudEvent::Cancelled);
                let _ = self.app.emit_to("main", "taught", Taught { points });
            }
        }
    }

    fn fire(&mut self, label: String, action: Action) {
        self.tick(Tick::Firm);
        self.hud(HudEvent::Fired { label, action: action.clone() });
        if !self.trying {
            self.perform(action);
        }
    }

    fn begin(&mut self, edge: Edge, action: SliderAction) {
        let dial = match action {
            SliderAction::Volume
            | SliderAction::Brightness
            | SliderAction::KeyboardBrightness
                if self.trying =>
            {
                Some(Dial::Pretend)
            }
            SliderAction::Volume => Some(Dial::Volume),
            SliderAction::Brightness => display::adjustable().map(Dial::Brightness),
            SliderAction::KeyboardBrightness => Some(Dial::Keyboard),
            _ => None,
        };
        let reading = dial.and_then(|dial| Some((dial, dial.read()?)));
        let keys = |up, down| Sliding::Keys { up, down, carry: 0.0 };
        self.sliding = Some(match (reading, &action) {
            // Writing the level back is how we learn whether it can be set.
            (Some((dial, level)), _) if dial.write(level) => Sliding::Level { dial, level },
            (_, SliderAction::Volume) => keys(MediaKey::VolumeUp, MediaKey::VolumeDown),
            (_, SliderAction::Brightness) => {
                keys(MediaKey::BrightnessUp, MediaKey::BrightnessDown)
            }
            (_, SliderAction::KeyboardBrightness) => {
                keys(MediaKey::KeyboardUp, MediaKey::KeyboardDown)
            }
            (_, SliderAction::Scroll) => Sliding::Scroll { carry: 0.0 },
            _ => Sliding::Steps { switcher: None },
        });
        let level = match &self.sliding {
            Some(Sliding::Level { level, .. }) => Some(*level),
            _ => None,
        };
        self.tick(Tick::Light);
        self.hud(HudEvent::Slider { edge, action, level });
    }

    fn slide(&mut self, edge: Edge, delta: f32) {
        match &mut self.sliding {
            Some(Sliding::Level { dial, level }) => {
                let before = *level;
                *level = (before + delta).clamp(0.0, 1.0);
                let after = *level;
                if after == before {
                    return;
                }
                dial.write(after);
                self.hud(HudEvent::Level { edge, level: after });
                if after == 0.0 || after == 1.0 {
                    self.tick(Tick::Firm);
                } else if (before * NOTCHES).floor() != (after * NOTCHES).floor() {
                    self.tick(Tick::Light);
                }
            }
            Some(Sliding::Keys { up, down, carry }) => {
                *carry += delta * NOTCHES;
                let presses = carry.trunc();
                *carry -= presses;
                let key = if presses > 0.0 { *up } else { *down };
                for _ in 0..presses.abs() as u32 {
                    self.media_key(key);
                    self.tick(Tick::Light);
                }
            }
            Some(Sliding::Scroll { carry }) => {
                // The page follows the finger, as it does with two of them.
                *carry -= delta * SCROLL_PIXELS;
                let pixels = carry.trunc();
                *carry -= pixels;
                if pixels != 0.0 && !self.trying {
                    keys::scroll(pixels as i32);
                }
            }
            Some(Sliding::Steps { .. }) | None => {}
        }
    }

    fn step(&mut self, edge: Edge, up: bool, action: SliderAction) {
        if !self.trying {
            self.run_step(up, action);
        }
        self.tick(Tick::Light);
        self.hud(HudEvent::Step { edge, up });
    }

    fn run_step(&mut self, up: bool, action: SliderAction) {
        let pick = |forward, back| if up { forward } else { back };
        match action {
            SliderAction::Zoom => keys::zoom(up),
            SliderAction::SwitchTabs => self.perform(pick(Action::NextTab, Action::PreviousTab)),
            SliderAction::SwitchDesktops => {
                self.perform(pick(Action::DesktopRight, Action::DesktopLeft))
            }
            SliderAction::UndoRedo => self.perform(pick(Action::Redo, Action::Undo)),
            SliderAction::TrackPosition => system::skip(if up { 1 } else { -1 }),
            SliderAction::SwitchApps => {
                if let Some(Sliding::Steps { switcher }) = &mut self.sliding {
                    switcher.get_or_insert_with(AppSwitcher::open).step(up);
                }
            }
            SliderAction::Custom { up: forward, down: back } => self.perform(pick(forward, back)),
            SliderAction::Volume
            | SliderAction::Brightness
            | SliderAction::KeyboardBrightness
            | SliderAction::Scroll => {}
        }
    }

    fn perform(&self, action: Action) {
        if let Some(combo) = action.key_combo() {
            keys::press_combo(&combo);
            return;
        }
        match action {
            Action::PlayPause => self.media_key(MediaKey::Play),
            Action::NextTrack => self.media_key(MediaKey::Next),
            Action::PreviousTrack => self.media_key(MediaKey::Previous),
            Action::VolumeUp => self.media_key(MediaKey::VolumeUp),
            Action::VolumeDown => self.media_key(MediaKey::VolumeDown),
            Action::Mute => self.media_key(MediaKey::Mute),
            Action::BrightnessUp => self.media_key(MediaKey::BrightnessUp),
            Action::BrightnessDown => self.media_key(MediaKey::BrightnessDown),
            Action::SleepDisplay => system::sleep_display(),
            Action::LockScreen => system::lock_screen(),
            Action::MissionControl => system::expose(Expose::MissionControl),
            Action::AppWindows => system::expose(Expose::AppWindows),
            Action::ShowDesktop => system::expose(Expose::ShowDesktop),
            Action::LastApp => {
                let combo = KeyCombo { key: "tab".into(), cmd: true, ..Default::default() };
                let switcher = AppSwitcher::open();
                keys::press_combo(&combo);
                drop(switcher);
            }
            Action::TypeText { text } => keys::type_text(&text),
            Action::OpenPath { path } => system::open_path(&path),
            Action::OpenUrl { url } => system::open_url(&url),
            Action::RunShortcut { name } => system::run_shortcut(&name),
            // Everything else was a key combination.
            _ => {}
        }
    }
}

#[derive(Clone, serde::Serialize)]
struct Taught {
    points: Vec<Point>,
}

/// Adds up slider movement that piled up while the last action ran.
fn gather(effect: Effect, jobs: &Receiver<Job>, waiting: &mut Option<Job>) -> Effect {
    let Effect::SliderMoved { edge, mut delta } = effect else { return effect };
    loop {
        match jobs.try_recv() {
            Ok(Job::Effect { effect: Effect::SliderMoved { edge: other, delta: more }, .. })
                if other == edge =>
            {
                delta += more;
            }
            Ok(job) => {
                *waiting = Some(job);
                break;
            }
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
        }
    }
    Effect::SliderMoved { edge, delta }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piled_up_movement_is_summed_and_nothing_is_lost() {
        let (send, receive) = std::sync::mpsc::channel();
        let moved = |delta| Effect::SliderMoved { edge: Edge::Left, delta };
        for effect in [moved(0.25), moved(0.5), Effect::Disarmed, moved(1.0)] {
            send.send(Job::Effect { pad: None, effect, trying: false }).unwrap();
        }
        let mut waiting = None;
        assert_eq!(gather(moved(0.25), &receive, &mut waiting), moved(1.0));
        assert!(matches!(waiting, Some(Job::Effect { effect: Effect::Disarmed, .. })));
        assert!(receive.try_recv().is_ok());
    }
}
