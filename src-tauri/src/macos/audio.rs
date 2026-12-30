//! The volume of the current output device.

use super::ffi::*;
use std::ptr;

const fn code(text: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*text)
}

const SYSTEM: u32 = 1;
const GLOBAL: u32 = code(b"glob");
const OUTPUT: u32 = code(b"outp");
/// Follows the balance setting, like the volume keys do.
const MAIN_VOLUME: u32 = code(b"vmvc");
const CHANNEL_VOLUME: u32 = code(b"volm");
const MUTE: u32 = code(b"mute");

fn get<T: Copy + Default>(object: u32, address: &AudioAddress) -> Option<T> {
    let mut value = T::default();
    let mut size = size_of::<T>() as u32;
    let status = unsafe {
        AudioObjectGetPropertyData(object, address, 0, ptr::null(), &mut size, (&raw mut value).cast())
    };
    (status == 0).then_some(value)
}

fn set<T: Copy>(object: u32, address: &AudioAddress, value: T) -> bool {
    let size = size_of::<T>() as u32;
    unsafe {
        AudioObjectSetPropertyData(object, address, 0, ptr::null(), size, (&raw const value).cast())
            == 0
    }
}

fn output(selector: u32, element: u32) -> AudioAddress {
    AudioAddress { selector, scope: OUTPUT, element }
}

fn device() -> Option<u32> {
    let address = AudioAddress { selector: code(b"dOut"), scope: GLOBAL, element: 0 };
    get::<u32>(SYSTEM, &address).filter(|&device| device != 0)
}

/// `None` when the device has no volume of its own, as with many HDMI displays.
pub fn volume() -> Option<f32> {
    let device = device()?;
    get(device, &output(MAIN_VOLUME, 0))
        .or_else(|| get(device, &output(CHANNEL_VOLUME, 0)))
        .or_else(|| get(device, &output(CHANNEL_VOLUME, 1)))
}

pub fn set_volume(level: f32) -> bool {
    let Some(device) = device() else { return false };
    let mute = output(MUTE, 0);
    if level > 0.0 && unsafe { AudioObjectHasProperty(device, &mute) } != 0 {
        set(device, &mute, 0u32);
    }
    if set(device, &output(MAIN_VOLUME, 0), level) || set(device, &output(CHANNEL_VOLUME, 0), level) {
        return true;
    }
    let left = set(device, &output(CHANNEL_VOLUME, 1), level);
    let right = set(device, &output(CHANNEL_VOLUME, 2), level);
    left || right
}
