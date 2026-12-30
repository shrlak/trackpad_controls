//! The event tap: notices the hold key, keeps the pointer still during a
//! gesture, and swallows the clicks that belong to one.

use super::ffi::*;
use super::{permission, system};
use crate::shared::Shared;
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use trackpad_core::PointerVerdict;

// Event types, from CGEventTypes.h.
const LEFT_DOWN: u32 = 1;
const LEFT_UP: u32 = 2;
const MOVED: u32 = 5;
const LEFT_DRAGGED: u32 = 6;
const FLAGS_CHANGED: u32 = 12;
const TAP_TIMED_OUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED: u32 = 0xFFFF_FFFF;

const SESSION_TAP: u32 = 1;
const HEAD_INSERT: u32 = 0;
const ACTIVE: u32 = 0;

static TAP: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static RUNNING: AtomicBool = AtomicBool::new(false);
/// Where the pointer is being held, if it is.
static ANCHOR: Mutex<Option<CGPoint>> = Mutex::new(None);

/// Whether the app can see keys and act on them.
pub fn is_running() -> bool {
    RUNNING.load(Ordering::Relaxed)
}

pub fn cursor() -> CGPoint {
    unsafe {
        let event = CGEventCreate(ptr::null_mut());
        if event.is_null() {
            return CGPoint::default();
        }
        let point = CGEventGetLocation(event);
        CFRelease(event);
        point
    }
}

/// Freezes or frees the pointer. Cheap to call when nothing changes.
pub fn hold_pointer(hold: bool) {
    let mut anchor = ANCHOR.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if hold == anchor.is_some() || (hold && !is_running()) {
        return;
    }
    *anchor = hold.then(cursor);
    unsafe { CGAssociateMouseAndMouseCursorPosition(!hold as u32) };
}

/// Moves the pointer back if it slipped. Unhooking the mouse from the pointer
/// isn't always honoured for an app in the background, so this is the backstop.
fn pin(event: CGEventRef) {
    let Some(anchor) = *ANCHOR.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) else {
        return;
    };
    let at = unsafe { CGEventGetLocation(event) };
    if (at.x - anchor.x).abs() > 0.5 || (at.y - anchor.y).abs() > 0.5 {
        unsafe { CGWarpMouseCursorPosition(anchor) };
    }
}

unsafe extern "C" fn on_event(
    _proxy: *mut c_void,
    kind: u32,
    event: CGEventRef,
    _info: *mut c_void,
) -> CGEventRef {
    let Some(shared) = Shared::get() else { return event };
    if matches!(kind, TAP_TIMED_OUT | TAP_DISABLED) {
        // The key may have come up while the tap was off.
        shared.disarm();
        let tap = TAP.load(Ordering::Relaxed);
        if !tap.is_null() {
            CGEventTapEnable(tap, true);
        }
        return event;
    }
    if super::keys::is_ours(event) {
        return event;
    }
    let verdict = match kind {
        FLAGS_CHANGED => {
            shared.modifiers(CGEventGetFlags(event), system::front_app);
            PointerVerdict::Pass
        }
        LEFT_DOWN => shared.mouse_down(),
        LEFT_UP => shared.mouse_up(),
        MOVED | LEFT_DRAGGED if shared.holds_pointer() => {
            pin(event);
            PointerVerdict::Swallow
        }
        _ => PointerVerdict::Pass,
    };
    match verdict {
        PointerVerdict::Pass => event,
        PointerVerdict::Swallow => ptr::null_mut(),
    }
}

/// Runs the tap on its own thread for as long as the app lives. Waits for the
/// permission, and steps aside at once if it's taken away: a tap left behind
/// without it can block the mouse for the whole Mac.
pub fn start(on_change: impl Fn() + Send + 'static) {
    std::thread::Builder::new()
        .name("event-tap".into())
        .spawn(move || loop {
            if permission::is_granted() {
                if let Some(port) = create() {
                    RUNNING.store(true, Ordering::Relaxed);
                    on_change();
                    while permission::is_granted() {
                        unsafe { CFRunLoopRunInMode(kCFRunLoopDefaultMode, 1.0, 0) };
                    }
                    TAP.store(ptr::null_mut(), Ordering::Relaxed);
                    unsafe {
                        CGEventTapEnable(port, false);
                        CFMachPortInvalidate(port);
                        CFRelease(port);
                    }
                    if let Some(shared) = Shared::get() {
                        shared.disarm();
                    }
                    hold_pointer(false);
                    RUNNING.store(false, Ordering::Relaxed);
                    on_change();
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        })
        .expect("can start a thread");
}

fn create() -> Option<CFMachPortRef> {
    let mask = [LEFT_DOWN, LEFT_UP, MOVED, LEFT_DRAGGED, FLAGS_CHANGED]
        .iter()
        .fold(0u64, |mask, kind| mask | 1 << kind);
    unsafe {
        let port =
            CGEventTapCreate(SESSION_TAP, HEAD_INSERT, ACTIVE, mask, on_event, ptr::null_mut());
        if port.is_null() {
            return None;
        }
        TAP.store(port, Ordering::Relaxed);
        let source = CFMachPortCreateRunLoopSource(ptr::null(), port, 0);
        CFRunLoopAddSource(CFRunLoopGetCurrent(), source, kCFRunLoopCommonModes);
        CFRelease(source);
        CGEventTapEnable(port, true);
        Some(port)
    }
}
