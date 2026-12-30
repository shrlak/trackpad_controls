//! Turns raw touches into effects.
//!
//! The engine is a small state machine per trackpad. It has no clock and does
//! no I/O: the caller passes times in and carries effects out, which is what
//! makes the whole thing testable without a Mac.
//!
//! Three rules keep it out of the way:
//! * Nothing happens unless the hold key went down *before* the finger did.
//! * A second finger always hands the touch back to macOS.
//! * A tap that doesn't move, anywhere but on a button, stays a normal click.

use crate::action::{Action, SliderAction, SliderKind};
use crate::config::{Config, Geometry, Layout};
use crate::shapes::{self, Point};
use serde::Serialize;
use std::collections::HashMap;

/// Movement (in pad widths) that turns a resting finger into a gesture.
const SLIDE_START: f32 = 0.018;
const DRAW_START: f32 = 0.03;
/// Sliders reach their full range a little before the end of the edge.
const SIDE_GAIN: f32 = 1.3;
const BOTTOM_GAIN: f32 = 1.15;
/// How far below the row a finger can drift and still be on its button.
const BUTTON_SLACK: f32 = 0.05;
/// With tap to click on, macOS sends the click just after the finger lifts.
const TAP_CLICK_WINDOW: f64 = 0.4;
const MAX_POINTS: usize = 4000;

/// A finger that is touching the pad. `x` and `y` run 0–1, `y` upwards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Touch {
    pub id: i32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Edge {
    Left,
    Right,
    Bottom,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Armed { layout: Box<Layout>, geometry: Geometry },
    Disarmed,
    SliderBegan { edge: Edge, action: SliderAction },
    /// Travel since the last effect; 1.0 is the slider's whole range.
    SliderMoved { edge: Edge, delta: f32 },
    SliderStepped { edge: Edge, up: bool, action: SliderAction },
    SliderEnded { edge: Edge, action: SliderAction },
    ButtonHovered { index: Option<usize> },
    ButtonFired { index: usize, label: String, action: Action },
    StrokePoint { point: Point, first: bool },
    StrokeMatched { name: String, action: Action },
    StrokeUnmatched,
    StrokeCancelled,
    /// A stroke drawn while Settings is learning a shape.
    StrokeTaught { points: Vec<Point> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerVerdict {
    /// Let macOS have the event.
    Pass,
    Swallow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Zone {
    Edge(Edge),
    Buttons,
    Middle,
}

#[derive(Debug, Default)]
enum Phase {
    #[default]
    Idle,
    /// This touch belongs to macOS until every finger lifts.
    Yielded,
    /// Down, but not moved enough to know what it is.
    Pending { id: i32, zone: Zone, trail: Vec<Point> },
    Sliding { id: i32, edge: Edge, last: f32, carry: f32, action: SliderAction, inverted: bool },
    Pressing { id: i32, hover: Option<usize> },
    Drawing { id: i32, points: Vec<Point> },
}

impl Phase {
    fn id(&self) -> Option<i32> {
        match self {
            Phase::Idle | Phase::Yielded => None,
            Phase::Pending { id, .. }
            | Phase::Sliding { id, .. }
            | Phase::Pressing { id, .. }
            | Phase::Drawing { id, .. } => Some(*id),
        }
    }
}

#[derive(Debug, Default)]
pub struct Engine {
    config: Config,
    /// The layout in use while the key is held.
    armed: Option<Layout>,
    teaching: bool,
    pads: HashMap<u64, Phase>,
    swallow_clicks_until: f64,
    swallowed_down: bool,
}

impl Engine {
    pub fn new(config: Config) -> Self {
        Self { config, ..Default::default() }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn set_config(&mut self, config: Config) {
        self.config = config;
    }

    pub fn is_armed(&self) -> bool {
        self.armed.is_some()
    }

    /// While teaching, the whole pad draws and nothing runs.
    pub fn set_teaching(&mut self, teaching: bool) {
        self.teaching = teaching;
    }

    /// The hold key went down, with this app in front.
    pub fn arm(&mut self, bundle_id: Option<&str>) -> Vec<Effect> {
        if self.armed.is_some() || !(self.config.enabled || self.teaching) {
            return vec![];
        }
        let Some(layout) = self.config.layout_for(bundle_id).cloned() else {
            return vec![];
        };
        self.armed = Some(layout.clone());
        vec![Effect::Armed { layout: Box::new(layout), geometry: self.config.edge_size.geometry() }]
    }

    /// The hold key came up. Whatever was under way stops without firing.
    pub fn disarm(&mut self) -> Vec<Effect> {
        if self.armed.is_none() {
            return vec![];
        }
        let mut effects = vec![];
        for phase in self.pads.values_mut() {
            if phase.id().is_some() {
                cancel(std::mem::replace(phase, Phase::Yielded), &mut effects);
            }
        }
        self.armed = None;
        effects.push(Effect::Disarmed);
        effects
    }

    /// Forgets all touches, for when trackpads come and go.
    pub fn reset_touches(&mut self) -> Vec<Effect> {
        let mut effects = vec![];
        for (_, phase) in self.pads.drain() {
            cancel(phase, &mut effects);
        }
        effects
    }

    /// A frame from one trackpad. `aspect` is its height over its width.
    pub fn touches(&mut self, pad: u64, aspect: f32, touches: &[Touch], now: f64) -> Vec<Effect> {
        let mut effects = vec![];
        let busy_elsewhere =
            self.pads.iter().any(|(&other, phase)| other != pad && phase.id().is_some());
        let mut phase = self.pads.remove(&pad).unwrap_or_default();

        let Some(layout) = &self.armed else {
            // Keeps track of fingers that were down before the key.
            if !touches.is_empty() {
                self.pads.insert(pad, Phase::Yielded);
            }
            return effects;
        };

        match touches {
            [] => {
                // Empty frames keep coming after a lift; only the lift counts.
                match phase {
                    Phase::Idle | Phase::Yielded => {}
                    Phase::Pending { .. } => self.swallow_clicks_until = 0.0,
                    _ => self.swallow_clicks_until = now + TAP_CLICK_WINDOW,
                }
                self.lift(phase, &mut effects);
                return effects;
            }
            [touch] => {
                if phase.id().is_some_and(|id| id != touch.id) {
                    // One finger left and another landed between two frames.
                    self.lift(std::mem::take(&mut phase), &mut effects);
                }
                let geometry = self.config.edge_size.geometry();
                let point = [touch.x, (1.0 - touch.y) * aspect];
                phase = match phase {
                    Phase::Idle if busy_elsewhere => Phase::Yielded,
                    Phase::Idle => {
                        match zone(layout, geometry, self.teaching, touch.x, touch.y) {
                            None => Phase::Yielded,
                            Some(Zone::Buttons) => {
                                let hover = layout.top.at(touch.x);
                                effects.push(Effect::ButtonHovered { index: hover });
                                Phase::Pressing { id: touch.id, hover }
                            }
                            Some(zone) => {
                                Phase::Pending { id: touch.id, zone, trail: vec![point] }
                            }
                        }
                    }
                    Phase::Pending { id, zone, trail } => {
                        self.settle(id, zone, trail, touch, point, &mut effects)
                    }
                    Phase::Sliding { id, edge, last, carry, action, inverted } => {
                        let at = along(edge, touch);
                        let sign = if inverted { -1.0 } else { 1.0 };
                        let gain = if edge == Edge::Bottom { BOTTOM_GAIN } else { SIDE_GAIN };
                        let delta = (at - last) * sign * gain * self.config.slider_speed;
                        let carry = slide(edge, &action, carry + delta, &mut effects);
                        Phase::Sliding { id, edge, last: at, carry, action, inverted }
                    }
                    Phase::Pressing { id, hover } => {
                        let on_row = touch.y >= 1.0 - geometry.top - BUTTON_SLACK;
                        let now_over = on_row.then(|| layout.top.at(touch.x)).flatten();
                        if now_over != hover {
                            effects.push(Effect::ButtonHovered { index: now_over });
                        }
                        Phase::Pressing { id, hover: now_over }
                    }
                    Phase::Drawing { id, mut points } => {
                        if points.len() < MAX_POINTS && points.last() != Some(&point) {
                            points.push(point);
                            effects.push(Effect::StrokePoint { point, first: false });
                        }
                        Phase::Drawing { id, points }
                    }
                    Phase::Yielded => Phase::Yielded,
                };
            }
            _ => {
                cancel(phase, &mut effects);
                phase = Phase::Yielded;
            }
        }
        self.pads.insert(pad, phase);
        effects
    }

    /// Decides what a pending touch is, once it has moved far enough.
    fn settle(
        &self,
        id: i32,
        zone: Zone,
        mut trail: Vec<Point>,
        touch: &Touch,
        point: Point,
        effects: &mut Vec<Effect>,
    ) -> Phase {
        let layout = self.armed.as_ref().expect("only called while armed");
        let start = trail[0];
        let (dx, dy) = ((point[0] - start[0]).abs(), (point[1] - start[1]).abs());
        trail.push(point);
        if let Zone::Edge(edge) = zone {
            let (with, across) = if edge == Edge::Bottom { (dx, dy) } else { (dy, dx) };
            if with > SLIDE_START && with >= across {
                let slider = slider(layout, edge);
                effects.push(Effect::SliderBegan { edge, action: slider.action.clone() });
                return Phase::Sliding {
                    id,
                    edge,
                    last: along(edge, touch),
                    carry: 0.0,
                    action: slider.action.clone(),
                    inverted: slider.inverted,
                };
            }
        }
        if dx.hypot(dy) > DRAW_START {
            // Heading inwards from an edge can still become a drawing.
            if !can_draw(layout, self.teaching) {
                return Phase::Yielded;
            }
            for (index, &point) in trail.iter().enumerate() {
                effects.push(Effect::StrokePoint { point, first: index == 0 });
            }
            return Phase::Drawing { id, points: trail };
        }
        Phase::Pending { id, zone, trail }
    }

    fn lift(&self, phase: Phase, effects: &mut Vec<Effect>) {
        let Some(layout) = &self.armed else { return };
        match phase {
            Phase::Idle | Phase::Yielded | Phase::Pending { .. } => {}
            Phase::Sliding { edge, action, .. } => {
                effects.push(Effect::SliderEnded { edge, action })
            }
            Phase::Pressing { hover, .. } => {
                effects.push(Effect::ButtonHovered { index: None });
                if let Some((index, button)) =
                    hover.and_then(|index| Some((index, layout.top.buttons.get(index)?)))
                {
                    effects.push(Effect::ButtonFired {
                        index,
                        label: button.label.clone(),
                        action: button.action.clone(),
                    });
                }
            }
            Phase::Drawing { points, .. } => effects.push(if self.teaching {
                Effect::StrokeTaught { points }
            } else {
                let library = layout.draw.shapes.iter().map(|shape| shape.samples.as_slice());
                match shapes::recognise(&points, library) {
                    Some(index) => {
                        let shape = &layout.draw.shapes[index];
                        Effect::StrokeMatched {
                            name: shape.name.clone(),
                            action: shape.action.clone(),
                        }
                    }
                    None => Effect::StrokeUnmatched,
                }
            }),
        }
    }

    /// Whether the pointer should be held still right now.
    pub fn holds_pointer(&self) -> bool {
        self.pads.values().any(|phase| phase.id().is_some())
    }

    pub fn mouse_down(&mut self, now: f64) -> PointerVerdict {
        for phase in self.pads.values_mut() {
            match phase {
                Phase::Pending { .. } => {
                    // Pressed without moving: an ordinary click or drag.
                    *phase = Phase::Yielded;
                    self.swallowed_down = false;
                    return PointerVerdict::Pass;
                }
                Phase::Sliding { .. } | Phase::Pressing { .. } | Phase::Drawing { .. } => {
                    self.swallowed_down = true;
                    return PointerVerdict::Swallow;
                }
                Phase::Idle | Phase::Yielded => {}
            }
        }
        self.swallowed_down = now < self.swallow_clicks_until;
        if self.swallowed_down {
            PointerVerdict::Swallow
        } else {
            PointerVerdict::Pass
        }
    }

    /// Follows whatever happened to the matching `mouse_down`, so apps never
    /// see half a click.
    pub fn mouse_up(&mut self) -> PointerVerdict {
        if std::mem::take(&mut self.swallowed_down) {
            PointerVerdict::Swallow
        } else {
            PointerVerdict::Pass
        }
    }
}

fn cancel(phase: Phase, effects: &mut Vec<Effect>) {
    match phase {
        Phase::Sliding { edge, action, .. } => effects.push(Effect::SliderEnded { edge, action }),
        Phase::Pressing { .. } => effects.push(Effect::ButtonHovered { index: None }),
        Phase::Drawing { .. } => effects.push(Effect::StrokeCancelled),
        Phase::Idle | Phase::Yielded | Phase::Pending { .. } => {}
    }
}

/// Emits movement for a slider and returns the travel left over.
fn slide(edge: Edge, action: &SliderAction, travel: f32, effects: &mut Vec<Effect>) -> f32 {
    match action.kind() {
        SliderKind::Level | SliderKind::Free => {
            if travel != 0.0 {
                effects.push(Effect::SliderMoved { edge, delta: travel });
            }
            0.0
        }
        SliderKind::Steps(size) => {
            let steps = (travel / size).trunc();
            for _ in 0..steps.abs() as u32 {
                let action = action.clone();
                effects.push(Effect::SliderStepped { edge, up: steps > 0.0, action });
            }
            travel - steps * size
        }
    }
}

fn along(edge: Edge, touch: &Touch) -> f32 {
    if edge == Edge::Bottom {
        touch.x
    } else {
        touch.y
    }
}

fn slider(layout: &Layout, edge: Edge) -> &crate::config::Slider {
    match edge {
        Edge::Left => &layout.left,
        Edge::Right => &layout.right,
        Edge::Bottom => &layout.bottom,
    }
}

fn can_draw(layout: &Layout, teaching: bool) -> bool {
    teaching || (layout.draw.enabled && !layout.draw.shapes.is_empty())
}

/// The part of the pad under a point, or `None` where macOS keeps the touch.
fn zone(layout: &Layout, geometry: Geometry, teaching: bool, x: f32, y: f32) -> Option<Zone> {
    if teaching {
        return Some(Zone::Middle);
    }
    if layout.top.enabled && !layout.top.buttons.is_empty() && y >= 1.0 - geometry.top {
        return Some(Zone::Buttons);
    }
    if layout.left.enabled && x <= geometry.side {
        return Some(Zone::Edge(Edge::Left));
    }
    if layout.right.enabled && x >= 1.0 - geometry.side {
        return Some(Zone::Edge(Edge::Right));
    }
    if layout.bottom.enabled && y <= geometry.bottom {
        return Some(Zone::Edge(Edge::Bottom));
    }
    can_draw(layout, teaching).then_some(Zone::Middle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use PointerVerdict::{Pass, Swallow};

    const PAD: u64 = 1;
    const ASPECT: f32 = 0.65;

    struct Bench {
        engine: Engine,
        now: f64,
    }

    impl Bench {
        fn new() -> Self {
            Self::with(Config::default())
        }

        fn with(config: Config) -> Self {
            Self { engine: Engine::new(config), now: 10.0 }
        }

        fn armed() -> Self {
            let mut bench = Self::new();
            bench.engine.arm(None);
            bench
        }

        fn frame(&mut self, points: &[(f32, f32)]) -> Vec<Effect> {
            self.now += 0.008;
            let touches: Vec<_> = points
                .iter()
                .enumerate()
                .map(|(id, &(x, y))| Touch { id: id as i32, x, y })
                .collect();
            self.engine.touches(PAD, ASPECT, &touches, self.now)
        }

        /// Moves one finger along a path, without lifting it.
        fn drag(&mut self, path: &[(f32, f32)]) -> Vec<Effect> {
            let mut effects = self.frame(&path[..1]);
            for pair in path.windows(2) {
                for i in 1..=20 {
                    let t = i as f32 / 20.0;
                    let x = pair[0].0 + t * (pair[1].0 - pair[0].0);
                    let y = pair[0].1 + t * (pair[1].1 - pair[0].1);
                    effects.extend(self.frame(&[(x, y)]));
                }
            }
            effects
        }
    }

    fn travel(effects: &[Effect]) -> f32 {
        effects.iter().map(|e| if let Effect::SliderMoved { delta, .. } = e { *delta } else { 0.0 }).sum()
    }

    fn steps(effects: &[Effect]) -> i32 {
        effects
            .iter()
            .map(|e| match e {
                Effect::SliderStepped { up, .. } => if *up { 1 } else { -1 },
                _ => 0,
            })
            .sum()
    }

    fn circle() -> Vec<(f32, f32)> {
        (0..=24)
            .map(|i| {
                let a = i as f32 / 24.0 * std::f32::consts::TAU;
                (0.5 + 0.15 * a.cos(), 0.45 + 0.15 / ASPECT * a.sin())
            })
            .collect()
    }

    #[test]
    fn nothing_happens_without_the_key() {
        let mut bench = Bench::new();
        assert!(bench.drag(&[(0.98, 0.2), (0.98, 0.7)]).is_empty());
        assert!(!bench.engine.holds_pointer());
        assert_eq!(bench.engine.mouse_down(bench.now), Pass);
        assert_eq!(bench.engine.mouse_up(), Pass);
    }

    #[test]
    fn a_finger_already_down_stays_with_the_mac() {
        let mut bench = Bench::new();
        bench.frame(&[(0.98, 0.2)]);
        bench.engine.arm(None);
        assert!(bench.drag(&[(0.98, 0.2), (0.98, 0.7)]).is_empty());
        bench.frame(&[]);
        assert!(!bench.drag(&[(0.98, 0.2), (0.98, 0.7)]).is_empty());
    }

    #[test]
    fn right_edge_slides_volume_up_and_down() {
        let mut bench = Bench::armed();
        let up = bench.drag(&[(0.97, 0.2), (0.97, 0.6)]);
        assert_eq!(up.iter().filter(|e| matches!(e, Effect::SliderBegan { edge: Edge::Right, action: SliderAction::Volume })).count(), 1);
        assert!((0.4..0.55).contains(&travel(&up)), "{}", travel(&up));
        assert!(bench.engine.holds_pointer());
        assert!(travel(&bench.drag(&[(0.97, 0.6), (0.97, 0.3)])) < -0.3);
        let end = bench.frame(&[]);
        assert!(matches!(end[..], [Effect::SliderEnded { edge: Edge::Right, .. }]));
        assert!(!bench.engine.holds_pointer());
    }

    #[test]
    fn a_slider_keeps_going_when_the_finger_wanders_inwards() {
        let mut bench = Bench::armed();
        bench.drag(&[(0.97, 0.2), (0.97, 0.4)]);
        assert!(travel(&bench.drag(&[(0.8, 0.4), (0.8, 0.6)])) > 0.2);
    }

    #[test]
    fn speed_and_direction_settings_apply() {
        let mut config = Config { slider_speed: 2.0, ..Default::default() };
        config.layouts[0].right.inverted = true;
        let mut bench = Bench::with(config);
        bench.engine.arm(None);
        assert!(travel(&bench.drag(&[(0.97, 0.2), (0.97, 0.6)])) < -0.8);
    }

    #[test]
    fn stepped_sliders_count_whole_steps() {
        let mut config = Config::default();
        config.layouts[0].bottom.enabled = true;
        config.layouts[0].bottom.action = SliderAction::SwitchTabs;
        let mut bench = Bench::with(config);
        bench.engine.arm(None);
        let there = steps(&bench.drag(&[(0.2, 0.05), (0.65, 0.05)]));
        assert!((4..=5).contains(&there), "{there}");
        let back = steps(&bench.drag(&[(0.65, 0.05), (0.2, 0.05)]));
        assert!((there + back).abs() <= 1, "{there} {back}");
    }

    #[test]
    fn a_button_fires_once_when_the_finger_lifts() {
        let mut bench = Bench::armed();
        assert_eq!(bench.frame(&[(0.5, 0.95)]), [Effect::ButtonHovered { index: Some(1) }]);
        let lift = bench.frame(&[]);
        assert!(matches!(&lift[1], Effect::ButtonFired { index: 1, action: Action::PlayPause, .. }));
        assert_eq!(lift.len(), 2);
        assert!(bench.frame(&[]).is_empty());
    }

    #[test]
    fn sliding_along_the_row_changes_button_and_sliding_off_cancels() {
        let mut bench = Bench::armed();
        bench.drag(&[(0.1, 0.95), (0.9, 0.95)]);
        assert!(bench.frame(&[]).iter().any(|e| matches!(e, Effect::ButtonFired { index: 2, .. })));
        bench.drag(&[(0.5, 0.95), (0.5, 0.5)]);
        assert!(!bench.frame(&[]).iter().any(|e| matches!(e, Effect::ButtonFired { .. })));
    }

    #[test]
    fn button_clicks_are_swallowed_whole() {
        // Pressed down.
        let mut bench = Bench::armed();
        bench.frame(&[(0.5, 0.95)]);
        assert_eq!(bench.engine.mouse_down(bench.now), Swallow);
        assert_eq!(bench.engine.mouse_up(), Swallow);
        // Tap to click: the click comes after the lift, and even after the key.
        bench.frame(&[]);
        bench.frame(&[]);
        bench.engine.disarm();
        assert_eq!(bench.engine.mouse_down(bench.now + 0.1), Swallow);
        assert_eq!(bench.engine.mouse_up(), Swallow);
        assert_eq!(bench.engine.mouse_down(bench.now + 1.0), Pass);
        assert_eq!(bench.engine.mouse_up(), Pass);
    }

    #[test]
    fn a_still_tap_in_the_middle_is_a_click() {
        let mut bench = Bench::armed();
        bench.frame(&[(0.5, 0.5)]);
        assert!(bench.frame(&[]).is_empty());
        assert_eq!(bench.engine.mouse_down(bench.now + 0.05), Pass);
        assert_eq!(bench.engine.mouse_up(), Pass);
    }

    #[test]
    fn pressing_in_the_middle_then_dragging_is_a_normal_drag() {
        let mut bench = Bench::armed();
        bench.frame(&[(0.5, 0.5)]);
        assert_eq!(bench.engine.mouse_down(bench.now), Pass);
        assert!(bench.drag(&[(0.5, 0.5), (0.8, 0.5)]).is_empty());
        assert!(!bench.engine.holds_pointer());
        assert_eq!(bench.engine.mouse_up(), Pass);
    }

    #[test]
    fn a_circle_runs_its_action() {
        let mut bench = Bench::armed();
        let drawn = bench.drag(&circle());
        assert!(matches!(drawn[0], Effect::StrokePoint { first: true, .. }));
        let end = bench.frame(&[]);
        assert!(matches!(&end[..], [Effect::StrokeMatched { action: Action::MissionControl, .. }]), "{end:?}");
        bench.drag(&[(0.3, 0.5), (0.7, 0.5)]);
        assert_eq!(bench.frame(&[]), [Effect::StrokeUnmatched]);
    }

    #[test]
    fn two_fingers_belong_to_the_mac() {
        let mut bench = Bench::armed();
        bench.drag(&circle()[..12]);
        assert_eq!(bench.frame(&[(0.4, 0.5), (0.6, 0.5)]), [Effect::StrokeCancelled]);
        assert!(!bench.engine.holds_pointer());
        // Lifting one of the two doesn't restart anything.
        assert!(bench.drag(&[(0.97, 0.2), (0.97, 0.6)]).is_empty());
        assert!(bench.frame(&[]).is_empty());
    }

    #[test]
    fn letting_go_of_the_key_cancels() {
        let mut bench = Bench::armed();
        bench.frame(&[(0.5, 0.95)]);
        assert_eq!(bench.engine.disarm(), [Effect::ButtonHovered { index: None }, Effect::Disarmed]);
        assert!(bench.frame(&[]).is_empty());
        assert!(bench.engine.disarm().is_empty());
    }

    #[test]
    fn parts_that_are_off_belong_to_the_mac() {
        let mut config = Config::default();
        config.layouts[0].right.enabled = false;
        config.layouts[0].top.enabled = false;
        config.layouts[0].draw.enabled = false;
        let mut bench = Bench::with(config);
        bench.engine.arm(None);
        for path in [[(0.98, 0.2), (0.98, 0.7)], [(0.5, 0.95), (0.5, 0.9)], [(0.5, 0.5), (0.7, 0.5)]] {
            assert!(bench.drag(&path).is_empty());
            assert!(!bench.engine.holds_pointer());
            bench.frame(&[]);
        }
    }

    #[test]
    fn turning_it_off_turns_it_off() {
        let mut bench = Bench::with(Config { enabled: false, ..Default::default() });
        assert!(bench.engine.arm(None).is_empty());
        assert!(bench.drag(&[(0.98, 0.2), (0.98, 0.7)]).is_empty());
    }

    #[test]
    fn teaching_captures_the_stroke_and_runs_nothing() {
        let mut bench = Bench::new();
        bench.engine.set_teaching(true);
        bench.engine.arm(None);
        // Starts on the button row, which is just more pad while teaching.
        bench.drag(&[(0.5, 0.95), (0.5, 0.2)]);
        let end = bench.frame(&[]);
        assert!(matches!(&end[..], [Effect::StrokeTaught { points }] if points.len() > 10));
    }

    #[test]
    fn a_swapped_finger_ends_the_first_gesture() {
        let mut bench = Bench::armed();
        bench.frame(&[(0.5, 0.95)]);
        let effects = bench.engine.touches(PAD, ASPECT, &[Touch { id: 9, x: 0.5, y: 0.5 }], bench.now);
        assert!(effects.iter().any(|e| matches!(e, Effect::ButtonFired { .. })));
    }

    #[test]
    fn a_second_trackpad_waits_its_turn() {
        let mut bench = Bench::armed();
        bench.drag(&[(0.97, 0.2), (0.97, 0.5)]);
        let touch = [Touch { id: 0, x: 0.5, y: 0.95 }];
        assert!(bench.engine.touches(2, ASPECT, &touch, bench.now).is_empty());
        assert!(bench.engine.touches(2, ASPECT, &[], bench.now).is_empty());
        assert!(matches!(bench.engine.reset_touches()[..], [Effect::SliderEnded { .. }]));
    }
}
