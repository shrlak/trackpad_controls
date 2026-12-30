//! Which modifier keys wake the pad.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Modifier {
    Command,
    Option,
    Control,
    Shift,
    Fn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    Left,
    Right,
    Either,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldKey {
    pub modifier: Modifier,
    pub side: Side,
}

// Device-dependent modifier bits, from IOKit's IOLLEvent.h.
const LEFT_CONTROL: u64 = 0x0001;
const LEFT_SHIFT: u64 = 0x0002;
const RIGHT_SHIFT: u64 = 0x0004;
const LEFT_COMMAND: u64 = 0x0008;
const RIGHT_COMMAND: u64 = 0x0010;
const LEFT_OPTION: u64 = 0x0020;
const RIGHT_OPTION: u64 = 0x0040;
const RIGHT_CONTROL: u64 = 0x2000;
const FUNCTION: u64 = 0x80_0000;

fn bits(modifier: Modifier) -> (u64, u64) {
    match modifier {
        Modifier::Command => (LEFT_COMMAND, RIGHT_COMMAND),
        Modifier::Option => (LEFT_OPTION, RIGHT_OPTION),
        Modifier::Control => (LEFT_CONTROL, RIGHT_CONTROL),
        Modifier::Shift => (LEFT_SHIFT, RIGHT_SHIFT),
        Modifier::Fn => (FUNCTION, FUNCTION),
    }
}

/// True when exactly the chosen keys are down. An extra modifier means the
/// person is after a normal shortcut, so the pad stays out of the way.
pub fn is_held(keys: &[HoldKey], flags: u64) -> bool {
    if keys.is_empty() {
        return false;
    }
    let mut allowed = 0;
    for key in keys {
        let (left, right) = bits(key.modifier);
        let wanted = match key.side {
            Side::Left => left,
            Side::Right => right,
            Side::Either => left | right,
        };
        if flags & wanted == 0 {
            return false;
        }
        allowed |= wanted;
    }
    let all = [Modifier::Command, Modifier::Option, Modifier::Control, Modifier::Shift, Modifier::Fn]
        .into_iter()
        .map(bits)
        .fold(0, |sum, (left, right)| sum | left | right);
    flags & all & !allowed == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIGHT_CMD: HoldKey = HoldKey { modifier: Modifier::Command, side: Side::Right };

    #[test]
    fn sides_are_told_apart() {
        assert!(is_held(&[RIGHT_CMD], RIGHT_COMMAND | 0x10_0000));
        assert!(!is_held(&[RIGHT_CMD], LEFT_COMMAND | 0x10_0000));
        let either = HoldKey { modifier: Modifier::Command, side: Side::Either };
        assert!(is_held(&[either], LEFT_COMMAND));
        assert!(is_held(&[either], LEFT_COMMAND | RIGHT_COMMAND));
    }

    #[test]
    fn extra_modifiers_do_not_match() {
        assert!(!is_held(&[RIGHT_CMD], RIGHT_COMMAND | LEFT_SHIFT));
        assert!(!is_held(&[RIGHT_CMD], RIGHT_COMMAND | LEFT_COMMAND));
    }

    #[test]
    fn caps_lock_is_ignored() {
        assert!(is_held(&[RIGHT_CMD], RIGHT_COMMAND | 0x1_0000));
    }

    #[test]
    fn combinations_need_every_key() {
        let keys = [
            HoldKey { modifier: Modifier::Fn, side: Side::Either },
            HoldKey { modifier: Modifier::Control, side: Side::Left },
        ];
        assert!(is_held(&keys, FUNCTION | LEFT_CONTROL));
        assert!(!is_held(&keys, FUNCTION));
        assert!(!is_held(&[], 0));
    }
}
