use serde::{Deserialize, Serialize};

/// A key plus modifiers. `key` is a layout-independent name: a single
/// lowercase character ("c", "[") or a named key ("left", "return", "f5").
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KeyCombo {
    pub key: String,
    pub cmd: bool,
    pub opt: bool,
    pub ctrl: bool,
    pub shift: bool,
}

pub const NAMED_KEYS: &[&str] = &[
    "return", "tab", "space", "delete", "escape", "forwarddelete", "left", "right", "up", "down",
    "home", "end", "pageup", "pagedown", "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9",
    "f10", "f11", "f12",
];

impl KeyCombo {
    /// Parses "cmd+shift+t". A literal plus is written "plus".
    pub fn parse(text: &str) -> Option<Self> {
        let mut combo = Self::default();
        for part in text.split('+') {
            match part {
                "cmd" => combo.cmd = true,
                "opt" => combo.opt = true,
                "ctrl" => combo.ctrl = true,
                "shift" => combo.shift = true,
                key if combo.key.is_empty() => {
                    combo.key = if key == "plus" { "+".into() } else { key.into() }
                }
                _ => return None,
            }
        }
        combo.is_valid().then_some(combo)
    }

    pub fn is_valid(&self) -> bool {
        self.key.chars().count() == 1 || NAMED_KEYS.contains(&self.key.as_str())
    }
}

/// Something a button or a drawn shape can do.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    #[default]
    None,
    PlayPause,
    NextTrack,
    PreviousTrack,
    VolumeUp,
    VolumeDown,
    Mute,
    BrightnessUp,
    BrightnessDown,
    SleepDisplay,
    LockScreen,
    ScreenshotFull,
    ScreenshotArea,
    ScreenshotTools,
    MissionControl,
    AppWindows,
    ShowDesktop,
    Spotlight,
    DesktopLeft,
    DesktopRight,
    Copy,
    Paste,
    Cut,
    Undo,
    Redo,
    SelectAll,
    NewTab,
    CloseTab,
    NextTab,
    PreviousTab,
    Back,
    Forward,
    Reload,
    Minimize,
    FullScreen,
    LastApp,
    Shortcut { keys: KeyCombo },
    TypeText { text: String },
    OpenPath { path: String },
    OpenUrl { url: String },
    RunShortcut { name: String },
}

impl Action {
    /// The key press this action amounts to, if it is just a key press.
    pub fn key_combo(&self) -> Option<KeyCombo> {
        let text = match self {
            Action::Shortcut { keys } => return Some(keys.clone()),
            Action::Copy => "cmd+c",
            Action::Paste => "cmd+v",
            Action::Cut => "cmd+x",
            Action::Undo => "cmd+z",
            Action::Redo => "cmd+shift+z",
            Action::SelectAll => "cmd+a",
            Action::NewTab => "cmd+t",
            Action::CloseTab => "cmd+w",
            Action::NextTab => "ctrl+tab",
            Action::PreviousTab => "ctrl+shift+tab",
            Action::Back => "cmd+[",
            Action::Forward => "cmd+]",
            Action::Reload => "cmd+r",
            Action::Minimize => "cmd+m",
            Action::FullScreen => "ctrl+cmd+f",
            Action::Spotlight => "cmd+space",
            Action::ScreenshotFull => "cmd+shift+3",
            Action::ScreenshotArea => "cmd+shift+4",
            Action::ScreenshotTools => "cmd+shift+5",
            Action::DesktopLeft => "ctrl+left",
            Action::DesktopRight => "ctrl+right",
            _ => return None,
        };
        KeyCombo::parse(text)
    }

    /// Reads the shorthand used in templates.json: an action name
    /// ("missionControl") or a key combination ("cmd+shift+t").
    pub fn from_shorthand(text: &str) -> Option<Self> {
        let named = serde_json::from_value(serde_json::json!({ "type": text }));
        if let Ok(action) = named {
            return Some(action);
        }
        KeyCombo::parse(text).map(|keys| Action::Shortcut { keys })
    }
}

/// Something a slider can do.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SliderAction {
    #[default]
    Volume,
    Brightness,
    KeyboardBrightness,
    Scroll,
    Zoom,
    SwitchApps,
    SwitchTabs,
    SwitchDesktops,
    UndoRedo,
    /// Position in the current track, in Music or Spotify.
    TrackPosition,
    /// `up` runs for each step up (or right), `down` for each step back.
    Custom { up: Action, down: Action },
}

/// How finger travel turns into output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SliderKind {
    /// A 0–1 level that follows the finger.
    Level,
    /// Continuous travel, with no level to show.
    Free,
    /// One step each time the finger covers this fraction of the pad.
    Steps(f32),
}

impl SliderAction {
    pub fn kind(&self) -> SliderKind {
        match self {
            SliderAction::Volume | SliderAction::Brightness | SliderAction::KeyboardBrightness => {
                SliderKind::Level
            }
            SliderAction::Scroll => SliderKind::Free,
            SliderAction::Zoom | SliderAction::TrackPosition => SliderKind::Steps(0.07),
            SliderAction::SwitchApps | SliderAction::SwitchTabs | SliderAction::UndoRedo => {
                SliderKind::Steps(0.10)
            }
            SliderAction::SwitchDesktops => SliderKind::Steps(0.22),
            SliderAction::Custom { .. } => SliderKind::Steps(0.10),
        }
    }

    pub fn from_shorthand(text: &str) -> Option<Self> {
        if let Some((up, down)) = text.split_once('|') {
            return Some(SliderAction::Custom {
                up: Action::from_shorthand(up)?,
                down: Action::from_shorthand(down)?,
            });
        }
        serde_json::from_value(serde_json::json!({ "type": text })).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_combos() {
        let combo = KeyCombo::parse("cmd+shift+t").unwrap();
        assert!(combo.cmd && combo.shift && !combo.opt && combo.key == "t");
        assert_eq!(KeyCombo::parse("cmd+plus").unwrap().key, "+");
        assert!(KeyCombo::parse("cmd").is_none());
        assert!(KeyCombo::parse("a+b").is_none());
        assert!(KeyCombo::parse("cmd+banana").is_none());
    }

    #[test]
    fn built_in_combos_are_valid() {
        for action in [Action::Copy, Action::Spotlight, Action::FullScreen, Action::DesktopLeft] {
            assert!(action.key_combo().is_some(), "{action:?}");
        }
        assert!(Action::PlayPause.key_combo().is_none());
    }

    #[test]
    fn shorthand_covers_names_combos_and_pairs() {
        assert_eq!(Action::from_shorthand("missionControl"), Some(Action::MissionControl));
        assert!(matches!(Action::from_shorthand("cmd+k"), Some(Action::Shortcut { .. })));
        assert_eq!(Action::from_shorthand("bogus"), None);
        assert_eq!(SliderAction::from_shorthand("zoom"), Some(SliderAction::Zoom));
        assert!(matches!(
            SliderAction::from_shorthand("right|left"),
            Some(SliderAction::Custom { .. })
        ));
    }
}
