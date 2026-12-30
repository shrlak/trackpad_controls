//! The settings model. This is what's saved on disk and what the UI edits.

use crate::action::{Action, SliderAction};
use crate::hold::{HoldKey, Modifier, Side};
use crate::shapes::{self, Point};
use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 1;
pub const MAX_BUTTONS: usize = 8;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IndicatorMode {
    /// Only what's in use: a level, a button, a stroke.
    #[default]
    Minimal,
    /// The whole pad, for as long as the key is held.
    FullPad,
    Off,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IndicatorPosition {
    #[default]
    Bottom,
    Pointer,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EdgeSize {
    Narrow,
    #[default]
    Regular,
    Wide,
}

/// Zone sizes, as fractions of the pad.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Geometry {
    pub side: f32,
    pub top: f32,
    pub bottom: f32,
}

impl EdgeSize {
    pub fn geometry(self) -> Geometry {
        match self {
            EdgeSize::Narrow => Geometry { side: 0.07, top: 0.14, bottom: 0.11 },
            EdgeSize::Regular => Geometry { side: 0.10, top: 0.19, bottom: 0.15 },
            EdgeSize::Wide => Geometry { side: 0.14, top: 0.25, bottom: 0.20 },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Slider {
    pub enabled: bool,
    pub action: SliderAction,
    pub inverted: bool,
}

impl Default for Slider {
    fn default() -> Self {
        Self { enabled: false, action: SliderAction::Volume, inverted: false }
    }
}

impl Slider {
    pub fn on(action: SliderAction) -> Self {
        Self { enabled: true, action, inverted: false }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Button {
    pub id: String,
    pub label: String,
    pub action: Action,
    /// Relative to the other buttons in the row.
    pub width: f32,
}

impl Default for Button {
    fn default() -> Self {
        Self { id: String::new(), label: String::new(), action: Action::None, width: 1.0 }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ButtonRow {
    pub enabled: bool,
    pub buttons: Vec<Button>,
}

impl ButtonRow {
    /// Which button is under `x` (0–1 across the pad).
    pub fn at(&self, x: f32) -> Option<usize> {
        let total: f32 = self.buttons.iter().map(|b| b.width).sum();
        let mut right = 0.0;
        for (index, button) in self.buttons.iter().enumerate() {
            right += button.width / total;
            if x < right {
                return Some(index);
            }
        }
        self.buttons.len().checked_sub(1)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Shape {
    pub id: String,
    pub name: String,
    pub action: Action,
    pub samples: Vec<Vec<Point>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DrawPad {
    pub enabled: bool,
    pub shapes: Vec<Shape>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Layout {
    pub id: String,
    pub name: String,
    /// The app this layout belongs to. `None` is the layout for everything else.
    pub bundle_id: Option<String>,
    pub left: Slider,
    pub right: Slider,
    pub bottom: Slider,
    pub top: ButtonRow,
    pub draw: DrawPad,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub version: u32,
    pub enabled: bool,
    pub hold_keys: Vec<HoldKey>,
    pub indicator_mode: IndicatorMode,
    pub indicator_position: IndicatorPosition,
    pub edge_size: EdgeSize,
    /// 1.0 means one full slide covers the whole range.
    pub slider_speed: f32,
    pub haptics: bool,
    pub layouts: Vec<Layout>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: VERSION,
            enabled: true,
            hold_keys: vec![HoldKey { modifier: Modifier::Command, side: Side::Right }],
            indicator_mode: IndicatorMode::default(),
            indicator_position: IndicatorPosition::default(),
            edge_size: EdgeSize::default(),
            slider_speed: 1.0,
            haptics: true,
            layouts: vec![Layout::everything()],
        }
    }
}

impl Layout {
    /// What a new install starts with.
    pub fn everything() -> Self {
        let button = |id: &str, label: &str, action| Button {
            id: id.into(),
            label: label.into(),
            action,
            width: 1.0,
        };
        Self {
            id: "everything".into(),
            name: "Everything".into(),
            bundle_id: None,
            left: Slider::on(SliderAction::Brightness),
            right: Slider::on(SliderAction::Volume),
            bottom: Slider { enabled: false, action: SliderAction::SwitchDesktops, inverted: false },
            top: ButtonRow {
                enabled: true,
                buttons: vec![
                    button("previous", "Previous", Action::PreviousTrack),
                    button("play", "Play/Pause", Action::PlayPause),
                    button("next", "Next", Action::NextTrack),
                ],
            },
            draw: DrawPad {
                enabled: true,
                shapes: vec![Shape {
                    id: "circle".into(),
                    name: "Mission Control".into(),
                    action: Action::MissionControl,
                    samples: shapes::built_in("circle").unwrap_or_default(),
                }],
            },
        }
    }

    /// Repairs values that hand-edited or imported files can get wrong.
    pub fn tidy(&mut self) {
        self.top.buttons.truncate(MAX_BUTTONS);
        for button in &mut self.top.buttons {
            button.width = if button.width.is_finite() { button.width.clamp(0.25, 4.0) } else { 1.0 };
        }
        for shape in &mut self.draw.shapes {
            shape.samples.retain(|sample| shapes::is_usable(sample));
        }
        self.draw.shapes.retain(|shape| !shape.samples.is_empty());
    }
}

impl Config {
    /// Repairs a loaded config, so the engine can rely on it: exactly one
    /// "everything" layout, first, and at most one layout for each app.
    pub fn tidy(&mut self) {
        self.version = VERSION;
        if !self.slider_speed.is_finite() {
            self.slider_speed = 1.0;
        }
        self.slider_speed = self.slider_speed.clamp(0.25, 3.0);
        let mut seen: Vec<Option<String>> = Vec::new();
        self.layouts.retain(|layout| {
            let fresh = !seen.contains(&layout.bundle_id);
            seen.push(layout.bundle_id.clone());
            fresh
        });
        match self.layouts.iter().position(|layout| layout.bundle_id.is_none()) {
            Some(index) => {
                let layout = self.layouts.remove(index);
                self.layouts.insert(0, layout);
            }
            None => self.layouts.insert(0, Layout::everything()),
        }
        self.layouts.iter_mut().for_each(Layout::tidy);
    }

    pub fn layout_for(&self, bundle_id: Option<&str>) -> Option<&Layout> {
        self.layouts
            .iter()
            .find(|layout| layout.bundle_id.is_some() && layout.bundle_id.as_deref() == bundle_id)
            .or_else(|| self.layouts.iter().find(|layout| layout.bundle_id.is_none()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_survives_a_round_trip() {
        let config = Config::default();
        let text = serde_json::to_string(&config).unwrap();
        assert_eq!(serde_json::from_str::<Config>(&text).unwrap(), config);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let config: Config = serde_json::from_str(r#"{"haptics":false}"#).unwrap();
        assert!(!config.haptics && config.enabled);
        assert_eq!(config.layouts.len(), 1);
    }

    #[test]
    fn tidy_repairs_layouts() {
        let safari = Layout { bundle_id: Some("com.apple.Safari".into()), ..Default::default() };
        let mut config = Config {
            layouts: vec![safari.clone(), safari],
            slider_speed: f32::NAN,
            ..Default::default()
        };
        config.tidy();
        assert_eq!(config.layouts.len(), 2);
        assert_eq!(config.layouts[0].bundle_id, None);
        assert_eq!(config.slider_speed, 1.0);
    }

    #[test]
    fn app_layouts_win_over_everything() {
        let mut config = Config::default();
        config.layouts.push(Layout {
            id: "s".into(),
            bundle_id: Some("com.apple.Safari".into()),
            ..Default::default()
        });
        assert_eq!(config.layout_for(Some("com.apple.Safari")).unwrap().id, "s");
        assert_eq!(config.layout_for(Some("com.apple.mail")).unwrap().id, "everything");
        assert_eq!(config.layout_for(None).unwrap().id, "everything");
    }

    #[test]
    fn button_widths_decide_which_is_hit() {
        let mut row = Layout::everything().top;
        assert_eq!((row.at(0.1), row.at(0.5), row.at(0.99), row.at(1.0)), (Some(0), Some(1), Some(2), Some(2)));
        row.buttons[1].width = 2.0;
        assert_eq!((row.at(0.24), row.at(0.26), row.at(0.74), row.at(0.76)), (Some(0), Some(1), Some(1), Some(2)));
        row.buttons.clear();
        assert_eq!(row.at(0.5), None);
    }
}
