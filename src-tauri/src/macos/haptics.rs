//! Small ticks through the trackpad's own actuator.
//!
//! The public NSHapticFeedbackManager only works for the app in front, and
//! this app never is.

use super::ffi::*;
use std::collections::HashMap;
use std::ffi::c_void;

const PATH: &std::ffi::CStr =
    c"/System/Library/PrivateFrameworks/MultitouchSupport.framework/MultitouchSupport";

type Create = unsafe extern "C" fn(u64) -> *mut c_void;
type Open = unsafe extern "C" fn(*mut c_void) -> i32;
type Actuate = unsafe extern "C" fn(*mut c_void, i32, u32, f32, f32) -> i32;

#[derive(Clone, Copy)]
pub enum Tick {
    Light = 3,
    Firm = 4,
}

/// Owned by the worker thread, which is the only one that ticks.
#[derive(Default)]
pub struct Haptics {
    /// `None` for pads without an actuator.
    actuators: HashMap<u64, Option<*mut c_void>>,
}

impl Haptics {
    pub fn tick(&mut self, pad: u64, tick: Tick) {
        let actuator = *self.actuators.entry(pad).or_insert_with(|| open(pad));
        let (Some(actuator), Some(actuate)) =
            (actuator, unsafe { symbol::<Actuate>(PATH, c"MTActuatorActuate") })
        else {
            return;
        };
        if unsafe { actuate(actuator, tick as i32, 0, 0.0, 0.0) } != 0 {
            // Stale after sleep or a reconnect; opened again next time.
            self.actuators.remove(&pad);
            unsafe { CFRelease(actuator) };
        }
    }
}

fn open(pad: u64) -> Option<*mut c_void> {
    unsafe {
        let create = symbol::<Create>(PATH, c"MTActuatorCreateFromDeviceID")?;
        let open = symbol::<Open>(PATH, c"MTActuatorOpen")?;
        let actuator = create(pad);
        if actuator.is_null() {
            return None;
        }
        if open(actuator) != 0 {
            CFRelease(actuator);
            return None;
        }
        Some(actuator)
    }
}
