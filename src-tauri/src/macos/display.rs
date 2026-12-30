//! Display and keyboard brightness, through the private frameworks macOS's own
//! controls use. There is no public API for either.

use super::ffi::*;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, NSObject};
use objc2::{msg_send, sel};
use std::ptr;
use std::sync::OnceLock;

struct DisplayServices {
    can_change: unsafe extern "C" fn(u32) -> bool,
    get: unsafe extern "C" fn(u32, *mut f32) -> i32,
    set: unsafe extern "C" fn(u32, f32) -> i32,
}

fn services() -> Option<&'static DisplayServices> {
    static SERVICES: OnceLock<Option<DisplayServices>> = OnceLock::new();
    SERVICES
        .get_or_init(|| {
            let path =
                c"/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices";
            unsafe {
                Some(DisplayServices {
                    can_change: symbol(path, c"DisplayServicesCanChangeBrightness")?,
                    get: symbol(path, c"DisplayServicesGetBrightness")?,
                    set: symbol(path, c"DisplayServicesSetBrightness")?,
                })
            }
        })
        .as_ref()
}

fn cursor_display() -> Option<u32> {
    let (mut display, mut count) = (0, 0);
    unsafe { CGGetDisplaysWithPoint(super::tap::cursor(), 1, &mut display, &mut count) };
    (count > 0).then_some(display)
}

/// The display the pointer is on if its brightness can be changed, otherwise
/// the first one that can.
pub fn adjustable() -> Option<u32> {
    let services = services()?;
    let mut displays = [0u32; 16];
    let mut count = 0;
    unsafe { CGGetActiveDisplayList(16, displays.as_mut_ptr(), &mut count) };
    cursor_display()
        .into_iter()
        .chain(displays[..count.min(16) as usize].iter().copied())
        .find(|&display| unsafe { (services.can_change)(display) })
}

pub fn brightness(display: u32) -> Option<f32> {
    let mut level = 0.0;
    let status = unsafe { (services()?.get)(display, &mut level) };
    (status == 0).then_some(level)
}

pub fn set_brightness(display: u32, level: f32) -> bool {
    services().is_some_and(|services| unsafe { (services.set)(display, level) } == 0)
}

/// Loads CoreBrightness's keyboard client. `None` on Macs without a backlight
/// or if the class changes shape.
fn keyboard() -> Option<(Retained<NSObject>, u64)> {
    let path = c"/System/Library/PrivateFrameworks/CoreBrightness.framework/CoreBrightness";
    unsafe {
        if libc::dlopen(path.as_ptr(), libc::RTLD_LAZY).is_null() {
            return None;
        }
        let class = AnyClass::get(c"KeyboardBrightnessClient")?;
        for selector in [
            sel!(copyKeyboardBacklightIDs),
            sel!(brightnessForKeyboard:),
            sel!(setBrightness:forKeyboard:),
        ] {
            class.instance_method(selector)?;
        }
        let client: Option<Retained<NSObject>> = msg_send![class, new];
        let client = client?;
        let ids: *mut NSObject = msg_send![&*client, copyKeyboardBacklightIDs];
        let ids = Retained::from_raw(ids)?;
        let first: *const NSObject = msg_send![&*ids, firstObject];
        if ptr::eq(first, ptr::null()) {
            return None;
        }
        let id: u64 = msg_send![first, unsignedLongLongValue];
        Some((client, id))
    }
}

pub fn keyboard_brightness() -> Option<f32> {
    let (client, id) = keyboard()?;
    Some(unsafe { msg_send![&*client, brightnessForKeyboard: id] })
}

pub fn set_keyboard_brightness(level: f32) -> bool {
    let Some((client, id)) = keyboard() else { return false };
    unsafe { msg_send![&*client, setBrightness: level, forKeyboard: id] }
}
