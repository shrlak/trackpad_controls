//! Matching a drawn stroke against the shapes someone has taught.
//!
//! Strokes are resampled to evenly spaced points, centred, and scaled
//! uniformly, then compared point by point. Size and position don't matter;
//! direction and rotation do, apart from a small tilt allowance. A stroke that
//! ends where it began is also compared from other starting points, so a
//! circle can be started anywhere.
//!
//! Points use x across the pad (0–1) and y downwards, in units of pad *width*,
//! so a circle on the trackpad is a circle here.

pub type Point = [f32; 2];

const SAMPLES: usize = 48;
/// Shorter strokes than this (in pad widths) are treated as slips.
pub const MIN_LENGTH: f32 = 0.10;
/// Mean point distance, relative to the shape's size, that counts as a match.
const MATCH: f32 = 0.27;
/// How much closer the best shape must be than the runner-up.
const MARGIN: f32 = 0.78;
/// Taught shapes closer than this would be hard to tell apart.
const TOO_CLOSE: f32 = 0.30;
const TILTS_DEGREES: [f32; 5] = [0.0, -7.0, 7.0, -14.0, 14.0];

#[derive(Debug, Clone)]
struct Normalised {
    points: Vec<Point>,
    closed: bool,
}

fn distance(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn length(stroke: &[Point]) -> f32 {
    stroke.windows(2).map(|pair| distance(pair[0], pair[1])).sum()
}

fn resample(stroke: &[Point], count: usize) -> Vec<Point> {
    let step = length(stroke) / (count - 1) as f32;
    let mut out = Vec::with_capacity(count);
    out.push(stroke[0]);
    let mut previous = stroke[0];
    let mut travelled = 0.0;
    for &next in &stroke[1..] {
        let mut gap = distance(previous, next);
        while travelled + gap >= step && out.len() < count {
            let t = (step - travelled) / gap;
            previous = [
                previous[0] + t * (next[0] - previous[0]),
                previous[1] + t * (next[1] - previous[1]),
            ];
            out.push(previous);
            gap = distance(previous, next);
            travelled = 0.0;
        }
        travelled += gap;
        previous = next;
    }
    out.resize(count, stroke[stroke.len() - 1]);
    out
}

fn normalise(stroke: &[Point]) -> Option<Normalised> {
    if stroke.iter().flatten().any(|value| !value.is_finite()) {
        return None;
    }
    let total = length(stroke);
    if stroke.len() < 2 || total < MIN_LENGTH {
        return None;
    }
    let closed = distance(stroke[0], stroke[stroke.len() - 1]) < total * 0.16;
    let mut points = resample(stroke, SAMPLES);
    let n = points.len() as f32;
    let centre = points.iter().fold([0.0, 0.0], |c, p| [c[0] + p[0] / n, c[1] + p[1] / n]);
    let size = (points.iter().map(|p| distance(*p, centre).powi(2)).sum::<f32>() / n).sqrt();
    if size < 1e-4 {
        return None;
    }
    for p in &mut points {
        *p = [(p[0] - centre[0]) / size, (p[1] - centre[1]) / size];
    }
    Some(Normalised { points, closed })
}

fn difference(a: &Normalised, b: &Normalised) -> f32 {
    let shifts: Vec<usize> = if a.closed && b.closed {
        (0..SAMPLES).step_by(2).collect()
    } else {
        vec![0]
    };
    let mut best = f32::MAX;
    for tilt in TILTS_DEGREES {
        let (sin, cos) = tilt.to_radians().sin_cos();
        for &shift in &shifts {
            let mut sum = 0.0;
            for (i, p) in a.points.iter().enumerate() {
                let q = b.points[(i + shift) % SAMPLES];
                let turned = [p[0] * cos - p[1] * sin, p[0] * sin + p[1] * cos];
                sum += distance(turned, q);
            }
            best = best.min(sum / SAMPLES as f32);
        }
    }
    best
}

/// The distance from a stroke to the nearest of a shape's samples.
fn nearest(stroke: &Normalised, samples: &[Vec<Point>]) -> f32 {
    samples
        .iter()
        .filter_map(|sample| normalise(sample))
        .map(|sample| difference(stroke, &sample))
        .fold(f32::MAX, f32::min)
}

/// The index of the shape this stroke clearly matches. Anything doubtful is
/// `None`: running the wrong action is worse than running nothing.
pub fn recognise<'a>(
    stroke: &[Point],
    shapes: impl IntoIterator<Item = &'a [Vec<Point>]>,
) -> Option<usize> {
    let stroke = normalise(stroke)?;
    let mut scores: Vec<(usize, f32)> = shapes
        .into_iter()
        .enumerate()
        .map(|(index, samples)| (index, nearest(&stroke, samples)))
        .collect();
    scores.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (index, best) = *scores.first()?;
    let runner_up = scores.get(1).map_or(f32::MAX, |score| score.1);
    (best < MATCH && best < runner_up * MARGIN).then_some(index)
}

/// The existing shape that the new samples would be confused with, if any.
pub fn too_close<'a>(
    samples: &[Vec<Point>],
    shapes: impl IntoIterator<Item = &'a [Vec<Point>]>,
) -> Option<usize> {
    let samples: Vec<_> = samples.iter().filter_map(|s| normalise(s)).collect();
    shapes
        .into_iter()
        .enumerate()
        .map(|(index, existing)| {
            let gap = samples.iter().map(|s| nearest(s, existing)).fold(f32::MAX, f32::min);
            (index, gap)
        })
        .filter(|(_, gap)| *gap < TOO_CLOSE)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// True when a stroke is long enough to be used as a sample.
pub fn is_usable(stroke: &[Point]) -> bool {
    normalise(stroke).is_some()
}

pub const BUILT_IN: &[&str] = &[
    "circle", "tick", "z", "swipeUp", "swipeDown", "swipeLeft", "swipeRight", "caretUp",
    "caretDown", "l", "s",
];

/// Ready-made samples for common shapes, used by the starting layout and the
/// templates.
pub fn built_in(name: &str) -> Option<Vec<Vec<Point>>> {
    let circle = |direction: f32| -> Vec<Point> {
        (0..=40)
            .map(|i| {
                let angle = -std::f32::consts::FRAC_PI_2
                    + direction * i as f32 / 40.0 * std::f32::consts::TAU;
                [0.5 + 0.15 * angle.cos(), 0.32 + 0.15 * angle.sin()]
            })
            .collect()
    };
    let s_curve = || -> Vec<Point> {
        (0..=40)
            .map(|i| {
                let t = i as f32 / 40.0;
                let angle = t * std::f32::consts::TAU;
                [0.5 + 0.10 * (angle + 0.6).sin() * (1.0 - 0.1 * t), 0.16 + 0.32 * t]
            })
            .collect()
    };
    Some(match name {
        // Drawn either way round.
        "circle" => vec![circle(1.0), circle(-1.0)],
        "tick" => vec![
            vec![[0.35, 0.34], [0.45, 0.46], [0.65, 0.16]],
            vec![[0.38, 0.32], [0.45, 0.42], [0.66, 0.20]],
        ],
        "z" => vec![vec![[0.36, 0.18], [0.64, 0.18], [0.36, 0.46], [0.64, 0.46]]],
        "swipeUp" => vec![vec![[0.5, 0.48], [0.5, 0.16]]],
        "swipeDown" => vec![vec![[0.5, 0.16], [0.5, 0.48]]],
        "swipeLeft" => vec![vec![[0.68, 0.32], [0.32, 0.32]]],
        "swipeRight" => vec![vec![[0.32, 0.32], [0.68, 0.32]]],
        "caretUp" => vec![vec![[0.36, 0.44], [0.5, 0.2], [0.64, 0.44]]],
        "caretDown" => vec![vec![[0.36, 0.2], [0.5, 0.44], [0.64, 0.2]]],
        "l" => vec![vec![[0.42, 0.16], [0.42, 0.46], [0.62, 0.46]]],
        "s" => vec![s_curve()],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic noise, so failures repeat.
    struct Noise(u32);
    impl Noise {
        fn next(&mut self) -> f32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (self.0 >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
        }
    }

    /// A person's version of a shape: moved, resized, tilted, stretched, shaky.
    fn sloppy(shape: &[Point], noise: &mut Noise) -> Vec<Point> {
        let scale = 0.8 + 0.4 * noise.next();
        let stretch = 1.0 + 0.15 * noise.next();
        let (sin, cos) = (noise.next() * 10.0).to_radians().sin_cos();
        let (dx, dy) = (noise.next() * 0.1, noise.next() * 0.1);
        resample(shape, 60)
            .into_iter()
            .map(|[x, y]| {
                let (x, y) = ((x - 0.5) * scale * stretch, (y - 0.3) * scale);
                [
                    x * cos - y * sin + 0.5 + dx + noise.next() * 0.004,
                    x * sin + y * cos + 0.3 + dy + noise.next() * 0.004,
                ]
            })
            .collect()
    }

    fn library() -> Vec<Vec<Vec<Point>>> {
        BUILT_IN.iter().map(|name| built_in(name).unwrap()).collect()
    }

    #[test]
    fn sloppy_shapes_are_recognised_and_never_mistaken() {
        let library = library();
        let mut noise = Noise(7);
        for (index, name) in BUILT_IN.iter().enumerate() {
            let (mut hits, mut wrong) = (0, 0);
            for round in 0..100 {
                let sample = &library[index][round % library[index].len()];
                let drawn = sloppy(sample, &mut noise);
                match recognise(&drawn, library.iter().map(Vec::as_slice)) {
                    Some(found) if found == index => hits += 1,
                    Some(_) => wrong += 1,
                    None => {}
                }
            }
            assert_eq!(wrong, 0, "{name} was mistaken for something else");
            assert!(hits >= 95, "{name} recognised only {hits}/100");
        }
    }

    #[test]
    fn scribbles_match_nothing() {
        let library = library();
        let mut noise = Noise(99);
        let mut matched = 0;
        for _ in 0..200 {
            let scribble: Vec<Point> =
                (0..9).map(|_| [0.5 + noise.next() * 0.3, 0.3 + noise.next() * 0.25]).collect();
            matched += recognise(&scribble, library.iter().map(Vec::as_slice)).is_some() as u32;
        }
        assert!(matched <= 2, "{matched}/200 scribbles matched");
    }

    #[test]
    fn a_circle_can_start_anywhere() {
        let circle: Vec<Point> = (0..=50)
            .map(|i| {
                let angle = 2.0 + i as f32 / 50.0 * std::f32::consts::TAU;
                [0.3 + 0.1 * angle.cos(), 0.3 + 0.1 * angle.sin()]
            })
            .collect();
        assert_eq!(recognise(&circle, library().iter().map(Vec::as_slice)), Some(0));
    }

    #[test]
    fn slips_and_bad_input_are_ignored() {
        let library = library();
        let all = || library.iter().map(Vec::as_slice);
        assert_eq!(recognise(&[], all()), None);
        assert_eq!(recognise(&[[0.5, 0.5]], all()), None);
        assert_eq!(recognise(&[[0.5, 0.5], [0.52, 0.5]], all()), None);
        assert_eq!(recognise(&[[0.5, 0.5], [f32::NAN, 0.5]], all()), None);
        assert_eq!(recognise(&built_in("circle").unwrap()[0], std::iter::empty()), None);
    }

    #[test]
    fn built_ins_are_far_enough_apart_to_teach_together() {
        let library = library();
        for (index, samples) in library.iter().enumerate() {
            let others = library.iter().enumerate().filter(|(i, _)| *i != index);
            let clash = too_close(samples, others.clone().map(|(_, s)| s.as_slice()));
            let clash = clash.map(|i| BUILT_IN[others.clone().nth(i).unwrap().0]);
            assert_eq!(clash, None, "{} clashes", BUILT_IN[index]);
        }
        assert_eq!(too_close(&library[0], library.iter().map(Vec::as_slice)), Some(0));
    }
}
