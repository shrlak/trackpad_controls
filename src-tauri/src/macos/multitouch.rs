//! Raw finger positions from every connected trackpad, through the private
//! MultitouchSupport framework. macOS has no public API for touches outside an
//! app's own windows.

use super::ffi::*;
use crate::shared::Shared;
use std::ffi::{c_void, CStr};
use std::ptr;
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, Instant, SystemTime};
use trackpad_core::Touch;

const PATH: &CStr =
    c"/System/Library/PrivateFrameworks/MultitouchSupport.framework/MultitouchSupport";
const CHECK_EVERY: Duration = Duration::from_secs(3);

type Device = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Vector {
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
}

/// The framework's finger record. Only the layout up to `position` matters,
/// but the size has to be right to step through the array.
#[repr(C)]
#[derive(Clone, Copy)]
struct Finger {
    frame: i32,
    timestamp: f64,
    id: i32,
    state: i32,
    _finger: i32,
    _hand: i32,
    position: Vector,
    _size: f32,
    _unknown1: i32,
    _angle: f32,
    _major: f32,
    _minor: f32,
    _absolute: Vector,
    _unknown2: [i32; 2],
    _density: f32,
}

const _: () = assert!(size_of::<Finger>() == 96);

// Finger states. Others mean hovering, lifting or gone.
const MAKING_TOUCH: i32 = 3;
const TOUCHING: i32 = 4;

const MOST_FINGERS: usize = 11;

type FrameCallback = unsafe extern "C" fn(Device, *const Finger, i32, f64, i32) -> i32;

struct Api {
    list: unsafe extern "C" fn() -> CFTypeRef,
    id: unsafe extern "C" fn(Device, *mut u64) -> i32,
    surface: unsafe extern "C" fn(Device, *mut i32, *mut i32) -> i32,
    register: unsafe extern "C" fn(Device, FrameCallback),
    unregister: unsafe extern "C" fn(Device, FrameCallback),
    start: unsafe extern "C" fn(Device, i32) -> i32,
    stop: unsafe extern "C" fn(Device) -> i32,
}

fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| unsafe {
        Some(Api {
            list: symbol(PATH, c"MTDeviceCreateList")?,
            id: symbol(PATH, c"MTDeviceGetDeviceID")?,
            surface: symbol(PATH, c"MTDeviceGetSensorSurfaceDimensions")?,
            register: symbol(PATH, c"MTRegisterContactFrameCallback")?,
            unregister: symbol(PATH, c"MTUnregisterContactFrameCallback")?,
            start: symbol(PATH, c"MTDeviceStart")?,
            stop: symbol(PATH, c"MTDeviceStop")?,
        })
    })
    .as_ref()
}

#[derive(Clone, Copy)]
struct Pad {
    device: usize,
    id: u64,
    aspect: f32,
}

static PADS: RwLock<Vec<Pad>> = RwLock::new(Vec::new());

/// Every trackpad that's connected now. Devices are retained and never
/// released: the framework can still be delivering a frame from one.
fn find() -> Vec<Pad> {
    let Some(api) = api() else { return vec![] };
    let mut pads = vec![];
    unsafe {
        let Some(list) = Owned::new((api.list)()) else { return pads };
        for index in 0..CFArrayGetCount(list.0) {
            let device = CFArrayGetValueAtIndex(list.0, index) as Device;
            let (mut id, mut width, mut height) = (0, 0, 0);
            if (api.id)(device, &mut id) != 0 || (api.surface)(device, &mut width, &mut height) != 0
            {
                continue;
            }
            // In hundredths of a millimetre. Skips the Magic Mouse, which is
            // taller than wide, and the Touch Bar, which is a thin strip.
            if width <= height || height < 3000 {
                continue;
            }
            pads.push(Pad { device: device as usize, id, aspect: height as f32 / width as f32 });
        }
    }
    pads
}

pub fn count() -> usize {
    PADS.read().unwrap().len()
}

/// Whether a pad seen earlier is still there.
pub fn is_connected(id: u64) -> bool {
    PADS.read().unwrap().iter().any(|pad| pad.id == id)
}

unsafe extern "C" fn on_frame(
    device: Device,
    fingers: *const Finger,
    count: i32,
    _timestamp: f64,
    _frame: i32,
) -> i32 {
    let Some(shared) = Shared::get() else { return 0 };
    let pad = PADS.read().unwrap().iter().find(|pad| pad.device == device as usize).copied();
    let Some(pad) = pad else { return 0 };
    let fingers = if fingers.is_null() || count <= 0 {
        &[]
    } else {
        std::slice::from_raw_parts(fingers, count as usize)
    };
    // On the stack, since this runs a hundred times a second.
    let mut touches = [Touch { id: 0, x: 0.0, y: 0.0 }; MOST_FINGERS];
    let mut found = 0;
    let touching = fingers.iter().filter(|f| matches!(f.state, MAKING_TOUCH | TOUCHING));
    for finger in touching.take(MOST_FINGERS) {
        touches[found] = Touch { id: finger.id, x: finger.position.x, y: finger.position.y };
        found += 1;
    }
    shared.touches(pad.id, pad.aspect, &touches[..found]);
    0
}

/// Starts listening, and keeps listening as trackpads come and go. The
/// framework also goes quiet after sleep, so waking counts as a change.
pub fn watch(on_change: impl Fn() + Send + 'static) {
    std::thread::Builder::new()
        .name("trackpads".into())
        .spawn(move || {
            let mut known: Option<Vec<u64>> = None;
            loop {
                let found = find();
                let ids: Vec<u64> = found.iter().map(|pad| pad.id).collect();
                if known.as_ref() != Some(&ids) {
                    restart(found);
                    on_change();
                    known = Some(ids);
                }
                // `Instant` stops while the Mac sleeps and `SystemTime` doesn't.
                let (awake, wall) = (Instant::now(), SystemTime::now());
                std::thread::sleep(CHECK_EVERY);
                let wall = wall.elapsed().unwrap_or_default();
                if wall > awake.elapsed() + Duration::from_secs(2) {
                    known = None;
                }
            }
        })
        .expect("can start a thread");
}

fn restart(found: Vec<Pad>) {
    let Some(api) = api() else { return };
    let old = std::mem::take(&mut *PADS.write().unwrap());
    unsafe {
        for pad in old {
            (api.unregister)(pad.device as Device, on_frame);
            (api.stop)(pad.device as Device);
        }
        if let Some(shared) = Shared::get() {
            shared.reset_touches();
        }
        for pad in &found {
            CFRetain(ptr::without_provenance::<c_void>(pad.device));
        }
        *PADS.write().unwrap() = found.clone();
        for pad in &found {
            (api.register)(pad.device as Device, on_frame);
            (api.start)(pad.device as Device, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_framework_still_has_what_we_need() {
        assert!(super::api().is_some());
        super::find();
    }
}
