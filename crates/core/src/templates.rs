//! Ready-made layouts, kept as shorthand in `templates.json`.
//!
//! A slider is a slider action name, or "up|down" for two actions. Everything
//! else is an action name or a key combination.

use crate::action::{Action, SliderAction};
use crate::config::{Button, ButtonRow, DrawPad, Layout, Shape, Slider};
use crate::shapes;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct Source {
    id: String,
    name: String,
    category: Category,
    /// Bundle ids of the app this is for.
    apps: Vec<String>,
    left: Option<String>,
    right: Option<String>,
    bottom: Option<String>,
    /// [label, action]
    buttons: Vec<(String, String)>,
    /// [built-in shape, label, action]
    shapes: Vec<(String, String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    Apps,
    Everyday,
}

#[derive(Debug, Clone, Serialize)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub category: Category,
    pub apps: Vec<String>,
    pub layout: Layout,
}

fn slider(shorthand: &Option<String>) -> Result<Slider, String> {
    let Some(text) = shorthand else { return Ok(Slider::default()) };
    SliderAction::from_shorthand(text)
        .map(Slider::on)
        .ok_or_else(|| format!("unknown slider action {text:?}"))
}

fn action(text: &str) -> Result<Action, String> {
    Action::from_shorthand(text).ok_or_else(|| format!("unknown action {text:?}"))
}

fn build(source: Source) -> Result<Template, String> {
    let buttons = source
        .buttons
        .iter()
        .enumerate()
        .map(|(i, (label, text))| {
            Ok(Button {
                id: format!("{}-button-{i}", source.id),
                label: label.clone(),
                action: action(text)?,
                width: 1.0,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let shapes = source
        .shapes
        .iter()
        .enumerate()
        .map(|(i, (shape, label, text))| {
            Ok(Shape {
                id: format!("{}-shape-{i}", source.id),
                name: label.clone(),
                action: action(text)?,
                samples: shapes::built_in(shape).ok_or(format!("unknown shape {shape:?}"))?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Template {
        layout: Layout {
            id: source.id.clone(),
            name: source.name.clone(),
            bundle_id: None,
            left: slider(&source.left)?,
            right: slider(&source.right)?,
            bottom: slider(&source.bottom)?,
            top: ButtonRow { enabled: !buttons.is_empty(), buttons },
            draw: DrawPad { enabled: !shapes.is_empty(), shapes },
        },
        id: source.id,
        name: source.name,
        category: source.category,
        apps: source.apps,
    })
}

fn load() -> Result<Vec<Template>, String> {
    let sources: Vec<Source> =
        serde_json::from_str(include_str!("templates.json")).map_err(|e| e.to_string())?;
    sources
        .into_iter()
        .map(|source| {
            let id = source.id.clone();
            build(source).map_err(|e| format!("{id}: {e}"))
        })
        .collect()
}

pub fn all() -> Vec<Template> {
    load().expect("templates.json is checked by tests")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::MAX_BUTTONS;
    use std::collections::HashSet;

    #[test]
    fn every_template_is_valid() {
        let templates = load().unwrap();
        let ids: HashSet<_> = templates.iter().map(|t| &t.id).collect();
        assert_eq!(ids.len(), templates.len(), "duplicate ids");
        for template in &templates {
            let mut tidied = template.layout.clone();
            tidied.tidy();
            assert_eq!(tidied, template.layout, "{} needs repair", template.id);
            assert!(template.layout.top.buttons.len() <= MAX_BUTTONS);
            assert_eq!(template.apps.is_empty(), template.category == Category::Everyday);
        }
    }

    #[test]
    fn shapes_within_a_template_are_easy_to_tell_apart() {
        for template in load().unwrap() {
            let shapes = &template.layout.draw.shapes;
            for (index, shape) in shapes.iter().enumerate() {
                let others = shapes[..index].iter().map(|s| s.samples.as_slice());
                assert_eq!(shapes::too_close(&shape.samples, others), None, "{}", template.id);
            }
        }
    }
}
