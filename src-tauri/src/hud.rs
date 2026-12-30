//! The on-screen indicator: a see-through window that never takes focus or
//! clicks.

use crate::macos::keys;
use crate::shared::Shared;
use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSEvent, NSScreen, NSWindow, NSWindowCollectionBehavior};
use objc2_foundation::{NSPoint, NSRect};
use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use trackpad_core::config::{Geometry, IndicatorMode, IndicatorPosition};
use trackpad_core::shapes::Point;
use trackpad_core::{Action, Edge, Layout, SliderAction};

const LABEL: &str = "hud";
const WIDTH: f64 = 480.0;
const HEIGHT: f64 = 320.0;
const GAP: f64 = 28.0;
/// Long enough for the last indicator to fade out.
const LINGER: Duration = Duration::from_millis(900);
/// Above full-screen apps and the Dock.
const LEVEL: isize = 1000;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Anchor {
    Top,
    Bottom,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum HudEvent {
    #[serde(rename_all = "camelCase")]
    Armed { layout: Box<Layout>, geometry: Geometry, full_pad: bool, anchor: Anchor },
    Disarmed,
    Slider { edge: Edge, action: SliderAction, level: Option<f32> },
    Level { edge: Edge, level: f32 },
    Step { edge: Edge, up: bool },
    SliderEnded,
    Button { index: Option<usize> },
    Fired { label: String, action: Action },
    Point { point: Point, first: bool },
    Unmatched,
    Cancelled,
}

pub fn send(app: &AppHandle, event: HudEvent) {
    let _ = app.emit_to(LABEL, "hud", event);
}

/// Counts showings, so a late hide doesn't close a newer one.
static SHOWING: AtomicU64 = AtomicU64::new(0);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("hud.html".into()))
        .title("Trackpad Controls Indicator")
        .inner_size(WIDTH, HEIGHT)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .focusable(false)
        .focused(false)
        .visible(false)
        .build()?;
    window.set_ignore_cursor_events(true)?;
    if let Some(window) = native(app) {
        window.setLevel(LEVEL);
        window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
        window.setHidesOnDeactivate(false);
    }
    Ok(())
}

/// The AppKit window. Only to be used on the main thread.
fn native(app: &AppHandle) -> Option<Retained<NSWindow>> {
    MainThreadMarker::new()?;
    let pointer = app.get_webview_window(LABEL)?.ns_window().ok()?;
    unsafe { Retained::retain(pointer.cast::<NSWindow>()) }
}

/// Shows the window for a freshly held key. Waits for the main thread, so the
/// window is in place before the events that follow.
pub fn arm(app: &AppHandle, layout: Layout, geometry: Geometry) {
    let Some(config) = Shared::get().map(Shared::config) else { return };
    SHOWING.fetch_add(1, Ordering::SeqCst);
    let visible = config.indicator_mode != IndicatorMode::Off;
    let position = config.indicator_position;
    let (send_anchor, anchor) = mpsc::channel();
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        keys::read_keyboard_layout();
        let anchor = if visible { place(&handle, position) } else { None };
        let _ = send_anchor.send(anchor);
    });
    let anchor = anchor.recv_timeout(Duration::from_millis(300)).ok().flatten();
    send(
        app,
        HudEvent::Armed {
            layout: Box::new(layout),
            geometry,
            full_pad: config.indicator_mode == IndicatorMode::FullPad,
            anchor: anchor.unwrap_or(Anchor::Bottom),
        },
    );
}

pub fn disarm(app: &AppHandle) {
    send(app, HudEvent::Disarmed);
    let showing = SHOWING.load(Ordering::SeqCst);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(LINGER);
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if SHOWING.load(Ordering::SeqCst) == showing {
                if let Some(window) = native(&handle) {
                    window.orderOut(None);
                }
            }
        });
    });
}

fn contains(frame: NSRect, point: NSPoint) -> bool {
    (frame.origin.x..=frame.origin.x + frame.size.width).contains(&point.x)
        && (frame.origin.y..=frame.origin.y + frame.size.height).contains(&point.y)
}

/// Puts the window on the pointer's screen and in front, without activating.
fn place(app: &AppHandle, position: IndicatorPosition) -> Option<Anchor> {
    let window = native(app)?;
    let pointer = NSEvent::mouseLocation();
    let screens = NSScreen::screens(MainThreadMarker::new()?);
    let screen = screens
        .iter()
        .find(|screen| contains(screen.frame(), pointer))
        .or_else(|| screens.firstObject())?;
    let area = screen.visibleFrame();
    let (left, bottom) = (area.origin.x, area.origin.y);
    let (origin, anchor) = match position {
        IndicatorPosition::Bottom => {
            (NSPoint::new(left + (area.size.width - WIDTH) / 2.0, bottom + GAP), Anchor::Bottom)
        }
        IndicatorPosition::Pointer => {
            let x = (pointer.x - WIDTH / 2.0).clamp(left, left + (area.size.width - WIDTH).max(0.0));
            let below = pointer.y - GAP - HEIGHT;
            if below >= bottom {
                (NSPoint::new(x, below), Anchor::Top)
            } else {
                (NSPoint::new(x, pointer.y + GAP), Anchor::Bottom)
            }
        }
    };
    window.setFrameOrigin(origin);
    window.orderFrontRegardless();
    Some(anchor)
}
