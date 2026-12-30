//! The Accessibility permission, which Apple has renamed twice.

use super::ffi::*;
use objc2_foundation::NSProcessInfo;
use std::ptr;

pub fn is_granted() -> bool {
    unsafe { AXIsProcessTrusted() != 0 }
}

/// Has macOS show its own prompt, which also adds the app to the list.
pub fn prompt() {
    unsafe {
        let keys = [kAXTrustedCheckOptionPrompt];
        let values = [kCFBooleanTrue];
        let options = CFDictionaryCreate(
            ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            &raw const kCFTypeDictionaryKeyCallBacks as *const _,
            &raw const kCFTypeDictionaryValueCallBacks as *const _,
        );
        AXIsProcessTrustedWithOptions(options);
        CFRelease(options);
    }
}

pub fn os_version() -> (isize, isize) {
    let version = NSProcessInfo::processInfo().operatingSystemVersion();
    (version.majorVersion, version.minorVersion)
}

pub const SETTINGS_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
