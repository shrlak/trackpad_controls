//! Everything in Trackpad Controls that doesn't need a Mac: the settings
//! model, the gesture state machine, and the shape matcher.

pub mod action;
pub mod config;
pub mod engine;
pub mod hold;
pub mod shapes;
pub mod templates;

pub use action::{Action, KeyCombo, SliderAction};
pub use config::{Button, ButtonRow, Config, DrawPad, Layout, Shape, Slider};
pub use engine::{Edge, Effect, Engine, Finger, PointerVerdict, Touch};
