//! Pressing keys on the person's behalf.

use super::ffi::*;
use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};
use objc2_foundation::NSPoint;
use std::collections::HashMap;
use std::sync::Mutex;
use trackpad_core::KeyCombo;

const HID_TAP: u32 = 0;
const PRIVATE_STATE: i32 = -1;
const USER_DATA_FIELD: u32 = 42;
/// Marks events this app posts, so its own tap leaves them alone.
const OURS: i64 = 0x7470_6374;
const FLAGS_CHANGED: u32 = 12;

const SHIFT: u64 = 0x2_0000;
const CONTROL: u64 = 0x4_0000;
const OPTION: u64 = 0x8_0000;
const COMMAND: u64 = 0x10_0000;
const NUMERIC_PAD: u64 = 0x20_0000;
const FUNCTION: u64 = 0x80_0000;

const TAB: u16 = 48;
const RETURN: u16 = 36;
const LEFT_COMMAND: u16 = 55;

pub fn is_ours(event: CGEventRef) -> bool {
    unsafe { CGEventGetIntegerValueField(event, USER_DATA_FIELD) == OURS }
}

fn post(event: CGEventRef, flags: Option<u64>) {
    if event.is_null() {
        return;
    }
    unsafe {
        if let Some(flags) = flags {
            CGEventSetFlags(event, flags);
        }
        CGEventSetIntegerValueField(event, USER_DATA_FIELD, OURS);
        CGEventPost(HID_TAP, event);
        CFRelease(event);
    }
}

fn source() -> Option<Owned> {
    let source = unsafe { CGEventSourceCreate(PRIVATE_STATE) };
    if !source.is_null() {
        // Without this, macOS ignores the real mouse for a moment after.
        unsafe { CGEventSourceSetLocalEventsSuppressionInterval(source, 0.0) };
    }
    Owned::new(source)
}

fn press(code: u16, flags: u64) {
    let Some(source) = source() else { return };
    for down in [true, false] {
        post(unsafe { CGEventCreateKeyboardEvent(source.0.cast_mut(), code, down) }, Some(flags));
    }
}

/// Which key, and whether it needs shift, types each character on the current
/// keyboard layout. "z" isn't in the same place on every keyboard.
static CHARACTERS: Mutex<Option<HashMap<char, (u16, bool)>>> = Mutex::new(None);

/// Must run on the main thread; the input source API insists on it.
pub fn read_keyboard_layout() {
    let map = characters();
    if !map.is_empty() {
        *CHARACTERS.lock().unwrap() = Some(map);
    }
}

fn characters() -> HashMap<char, (u16, bool)> {
    let mut map = HashMap::new();
    unsafe {
        let Some(input) = Owned::new(TISCopyCurrentKeyboardLayoutInputSource()) else {
            return map;
        };
        let data = TISGetInputSourceProperty(input.0, kTISPropertyUnicodeKeyLayoutData);
        if data.is_null() {
            return map;
        }
        let layout = CFDataGetBytePtr(data);
        const DISPLAY: u16 = 3;
        const NO_DEAD_KEYS: u32 = 1;
        // Carbon's shift bit, shifted down the way UCKeyTranslate wants it.
        for (shift, modifiers) in [(false, 0), (true, 2)] {
            // Past 50 are the keypad and keys that don't type.
            for code in 0..=50u16 {
                let (mut dead, mut length, mut text) = (0, 0, [0u16; 4]);
                let status = UCKeyTranslate(
                    layout,
                    code,
                    DISPLAY,
                    modifiers,
                    LMGetKbdType() as u32,
                    NO_DEAD_KEYS,
                    &mut dead,
                    text.len(),
                    &mut length,
                    text.as_mut_ptr(),
                );
                if status == 0 && length == 1 {
                    if let Some(character) = char::from_u32(text[0] as u32) {
                        if !character.is_control() {
                            map.entry(character).or_insert((code, shift));
                        }
                    }
                }
            }
        }
    }
    map
}

/// US positions, for layouts without Latin letters.
fn us_position(character: char) -> Option<u16> {
    const KEYS: &str = "asdfhgzxcv\u{0}bqweryt123465=97-80]ou[ip\u{0}lj'k;\\,/nm.\u{0} `";
    let index = KEYS.chars().position(|key| key == character && key != '\0')?;
    Some(index as u16)
}

fn named(key: &str) -> Option<(u16, u64)> {
    Some(match key {
        "return" => (RETURN, 0),
        "tab" => (TAB, 0),
        "space" => (49, 0),
        "delete" => (51, 0),
        "escape" => (53, 0),
        "forwarddelete" => (117, FUNCTION),
        "left" => (123, FUNCTION | NUMERIC_PAD),
        "right" => (124, FUNCTION | NUMERIC_PAD),
        "down" => (125, FUNCTION | NUMERIC_PAD),
        "up" => (126, FUNCTION | NUMERIC_PAD),
        "home" => (115, FUNCTION),
        "end" => (119, FUNCTION),
        "pageup" => (116, FUNCTION),
        "pagedown" => (121, FUNCTION),
        "f1" => (122, FUNCTION),
        "f2" => (120, FUNCTION),
        "f3" => (99, FUNCTION),
        "f4" => (118, FUNCTION),
        "f5" => (96, FUNCTION),
        "f6" => (97, FUNCTION),
        "f7" => (98, FUNCTION),
        "f8" => (100, FUNCTION),
        "f9" => (101, FUNCTION),
        "f10" => (109, FUNCTION),
        "f11" => (103, FUNCTION),
        "f12" => (111, FUNCTION),
        _ => return None,
    })
}

/// The key code and flags for a key name.
fn locate(key: &str) -> Option<(u16, u64)> {
    if let Some(found) = named(key) {
        return Some(found);
    }
    let character = key.chars().next()?;
    let on_layout =
        CHARACTERS.lock().unwrap().as_ref().and_then(|map| map.get(&character).copied());
    match on_layout {
        Some((code, shift)) => Some((code, if shift { SHIFT } else { 0 })),
        None => us_position(character).map(|code| (code, 0)),
    }
}

pub fn press_combo(combo: &KeyCombo) {
    let Some((code, mut flags)) = locate(&combo.key) else { return };
    for (on, flag) in [
        (combo.cmd, COMMAND),
        (combo.opt, OPTION),
        (combo.ctrl, CONTROL),
        (combo.shift, SHIFT),
    ] {
        if on {
            flags |= flag;
        }
    }
    press(code, flags);
}

/// ⌘+ where "+" has its own key, ⌘= where it's the shifted "=".
pub fn zoom(closer: bool) {
    let key = match (closer, locate("+")) {
        (false, _) => "-",
        (true, Some((_, 0))) => "+",
        (true, _) => "=",
    };
    press_combo(&KeyCombo { key: key.into(), cmd: true, ..Default::default() });
}

/// Types text as is, whatever the keyboard layout.
pub fn type_text(text: &str) {
    let Some(source) = source() else { return };
    for (index, line) in text.split('\n').enumerate() {
        if index > 0 {
            press(RETURN, 0);
        }
        // An event holds about 20 UTF-16 units, and pairs mustn't be split.
        let mut chunk: Vec<u16> = Vec::new();
        let send = |chunk: &mut Vec<u16>| {
            for down in [true, false] {
                unsafe {
                    let event = CGEventCreateKeyboardEvent(source.0.cast_mut(), 0, down);
                    if !event.is_null() {
                        CGEventKeyboardSetUnicodeString(event, chunk.len(), chunk.as_ptr());
                    }
                    post(event, Some(0));
                }
            }
            chunk.clear();
            std::thread::sleep(std::time::Duration::from_millis(4));
        };
        for character in line.chars() {
            if chunk.len() + character.len_utf16() > 16 {
                send(&mut chunk);
            }
            chunk.extend_from_slice(character.encode_utf16(&mut [0; 2]));
        }
        if !chunk.is_empty() {
            send(&mut chunk);
        }
    }
}

/// Holds or releases ⌘, for the app switcher.
fn hold_command(down: bool) {
    let Some(source) = source() else { return };
    unsafe {
        let event = CGEventCreateKeyboardEvent(source.0.cast_mut(), LEFT_COMMAND, down);
        if !event.is_null() {
            CGEventSetType(event, FLAGS_CHANGED);
        }
        post(event, Some(if down { COMMAND } else { 0 }));
    }
}

/// The app switcher, open for as long as this value lives.
pub struct AppSwitcher(());

impl AppSwitcher {
    pub fn open() -> Self {
        hold_command(true);
        Self(())
    }

    pub fn step(&self, forward: bool) {
        press(TAB, if forward { COMMAND } else { COMMAND | SHIFT });
    }
}

impl Drop for AppSwitcher {
    fn drop(&mut self) {
        hold_command(false);
    }
}

pub fn scroll(pixels: i32) {
    const PIXELS: u32 = 0;
    let Some(source) = source() else { return };
    let event =
        unsafe { CGEventCreateScrollWheelEvent2(source.0.cast_mut(), PIXELS, 1, pixels, 0, 0) };
    // No modifiers, or the held key would turn this into a zoom.
    post(event, Some(0));
}

/// The special keys on the top row, from IOKit's ev_keymap.h.
#[derive(Debug, Clone, Copy)]
pub enum MediaKey {
    VolumeUp = 0,
    VolumeDown = 1,
    BrightnessUp = 2,
    BrightnessDown = 3,
    Mute = 7,
    Play = 16,
    Next = 17,
    Previous = 18,
    KeyboardUp = 21,
    KeyboardDown = 22,
}

/// The Core Graphics event inside an `NSEvent`, which still owns it.
unsafe fn cg_event(event: &NSEvent) -> CGEventRef {
    // Sent by hand: the typed binding needs another crate for one pointer.
    type Send = unsafe extern "C" fn(*const NSEvent, objc2::runtime::Sel) -> CGEventRef;
    let send: Send = std::mem::transmute(objc2::ffi::objc_msgSend as *const ());
    send(event, objc2::sel!(CGEvent))
}

/// Must run on the main thread.
pub fn press_media_key(key: MediaKey) {
    const AUX_BUTTONS: i16 = 8;
    for state in [0xA, 0xB] {
        let event = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
            NSEventType::SystemDefined,
            NSPoint::new(0.0, 0.0),
            NSEventModifierFlags(state << 8),
            0.0,
            0,
            None,
            AUX_BUTTONS,
            ((key as isize) << 16) | ((state as isize) << 8),
            -1,
        );
        let Some(event) = event else { continue };
        unsafe {
            let raw = cg_event(&event);
            if !raw.is_null() {
                CGEventPost(HID_TAP, raw);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn us_positions_match_apples_key_codes() {
        for (character, code) in
            [('a', 0), ('v', 9), ('b', 11), ('t', 17), ('=', 24), ('l', 37), (',', 43), ('.', 47), (' ', 49), ('`', 50)]
        {
            assert_eq!(us_position(character), Some(code), "{character}");
        }
        assert_eq!(us_position('\0'), None);
    }

    #[test]
    fn every_named_key_has_a_code() {
        for key in trackpad_core::action::NAMED_KEYS {
            assert!(named(key).is_some(), "{key}");
        }
    }
}
