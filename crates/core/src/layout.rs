//! Turns a document into filled shapes. All units are centimetres.
use crate::color::SignColor;
use crate::shields::*;
use crate::font::{self, BOLD, REGULAR};
use crate::geom::{Path, Seg};
use crate::model::*;

#[derive(Clone, Debug)]
pub struct Shape {
    pub path: Path,
    pub color: SignColor,
}

#[derive(Debug, Default)]
pub struct Scene {
    pub width: f32,
    pub height: f32,
    pub shapes: Vec<Shape>,
    /// Problems to show to the person (text that had to shrink, missing files).
    pub warnings: Vec<Warning>,
    /// Font weight of the board being drawn.
    weight: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Warning {
    TextShrunk(String),
    /// A gantry board without room for its lines.
    BoardTooLow(String),
    Pictogram(String),
}

use SignColor::*;

impl Scene {
    fn add(&mut self, path: Path, color: SignColor) {
        if !path.0.is_empty() {
            self.shapes.push(Shape { path, color });
        }
    }

    /// Background framed by a border line (filete) flush with the sheet edge.
    #[allow(clippy::too_many_arguments)]
    fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, line: f32, bg: SignColor, fg: SignColor) {
        self.add(Path::rounded_rect(x, y, w, h, r), fg);
        let inner = (r - line).max(0.0);
        self.add(Path::rounded_rect(x + line, y + line, w - 2.0 * line, h - 2.0 * line, inner), bg);
    }

    /// Draws text fitted to `max` in the widest series that holds it;
    /// `anchor` 0 = left, 0.5 = centred, 1 = right.
    fn text(&mut self, s: &str, x: f32, baseline: f32, cap: f32, max: f32, anchor: f32, color: SignColor) {
        self.text_in(font::WIDTH_MAX, s, x, baseline, cap, max, anchor, color);
    }

    /// Like `text`, for legends that the Manual sets in a narrower series.
    #[allow(clippy::too_many_arguments)]
    fn text_in(&mut self, series: f32, s: &str, x: f32, baseline: f32, cap: f32, max: f32, anchor: f32, color: SignColor) {
        if s.is_empty() || max <= 0.0 {
            return;
        }
        let (p, w, shrunk) = font::fit(s, cap, max, self.weight, series);
        if shrunk {
            self.warnings.push(Warning::TextShrunk(s.into()));
        }
        self.add(p.transform([1.0, 0.0, 0.0, 1.0, x - w * anchor, baseline]), color);
    }

    /// Arrow inside a `size` square with its top-left corner at (x, y).
    fn arrow(&mut self, a: Arrow, x: f32, y: f32, size: f32, color: SignColor) {
        for p in arrow_paths(a) {
            self.add(p.transform([size, 0.0, 0.0, size, x, y]), color);
        }
    }

    /// Black on white; outlines and positions traced from the SII drawings.
    fn shield(&mut self, s: &Shield, x: f32, y: f32, h: f32) {
        let w = h * shield_aspect(s.kind);
        let place = |segs: &[Seg]| Path(segs.to_vec()).transform([w, 0.0, 0.0, h, x, y]);
        let layers = match s.kind {
            ShieldKind::Federal => [FEDERAL_BOARD, FEDERAL_BAND, FEDERAL_TOP, FEDERAL_BOTTOM],
            ShieldKind::State => [STATE_BOARD, STATE_BAND, STATE_TOP, STATE_BOTTOM],
            ShieldKind::Rural => [RURAL_BOARD, RURAL_BAND, RURAL_TOP, RURAL_BOTTOM],
            ShieldKind::Cycle => [CYCLE_BOARD, CYCLE_BAND, CYCLE_TOP, CYCLE_BOTTOM],
        };
        for (segs, color) in layers.into_iter().zip([White, Black, White, White]) {
            self.add(place(segs), color);
        }
        // Shields always use the series of the Manual, whatever the board says.
        let weight = std::mem::replace(&mut self.weight, BOLD);
        // Fitting inside the shield is normal, not something to warn about.
        let warned = self.warnings.len();
        let m = x + w / 2.0;
        match s.kind {
            ShieldKind::Federal => self.text("MÉXICO", m, y + h * 0.269, h * 0.100, w * 0.72, 0.5, Black),
            ShieldKind::State => self.text(&s.state, m, y + h * 0.244, h * 0.116, w * 0.66, 0.5, Black),
            ShieldKind::Rural => self.text("RURAL", m, y + h * 0.262, h * 0.111, w * 0.62, 0.5, Black),
            ShieldKind::Cycle => self.add(place(BICYCLE), Black),
        }
        let suffix = !s.suffix.is_empty() && matches!(s.kind, ShieldKind::Federal | ShieldKind::State);
        let (base, cap) = match s.kind {
            ShieldKind::Cycle => (0.710, 0.254),
            ShieldKind::Rural => (0.765, 0.328),
            _ if suffix => (0.715, 0.305),
            _ => (0.737, 0.340),
        };
        // Figures III.4-23 to 27: road numbers in Series 3, cycle routes in 1.
        let series = if s.kind == ShieldKind::Cycle { font::WIDTH_MAX } else { font::WIDTH_MIN };
        self.text_in(series, &s.number, m, y + h * base, h * cap, w * 0.66, 0.5, Black);
        if suffix {
            self.text_in(series, &s.suffix, m, y + h * 0.896, h * 0.149, w * 0.4, 0.5, Black);
        }
        self.warnings.truncate(warned);
        self.weight = weight;
    }

    /// Imports an SVG pictogram, painted in one colour and fitted to a square.
    fn pictogram(&mut self, file: &str, x: f32, y: f32, size: f32, color: SignColor) {
        match load_pictogram(file) {
            Ok((paths, w, h)) => {
                let k = size / w.max(h);
                let (dx, dy) = (x + (size - w * k) / 2.0, y + (size - h * k) / 2.0);
                for p in paths {
                    self.add(p.transform([k, 0.0, 0.0, k, dx, dy]), color);
                }
            }
            Err(e) => self.warnings.push(Warning::Pictogram(format!("{file}: {e}"))),
        }
    }
}

/// Only filled paths are taken: strokes, gradients and clipping are ignored.
fn load_pictogram(file: &str) -> Result<(Vec<Path>, f32, f32), String> {
    let data = std::fs::read(file).map_err(|e| e.to_string())?;
    let tree = usvg::Tree::from_data(&data, &usvg::Options::default()).map_err(|e| e.to_string())?;
    fn walk(g: &usvg::Group, out: &mut Vec<Path>) {
        use usvg::tiny_skia_path::PathSegment as S;
        for node in g.children() {
            match node {
                usvg::Node::Group(g) => walk(g, out),
                usvg::Node::Path(p) if p.fill().is_some() && p.is_visible() => {
                    let segs = p.data().segments().map(|s| match s {
                        S::MoveTo(a) => Seg::Move(a.x, a.y),
                        S::LineTo(a) => Seg::Line(a.x, a.y),
                        S::QuadTo(a, b) => Seg::Quad(a.x, a.y, b.x, b.y),
                        S::CubicTo(a, b, c) => Seg::Cubic(a.x, a.y, b.x, b.y, c.x, c.y),
                        S::Close => Seg::Close,
                    });
                    let t = p.abs_transform();
                    out.push(Path(segs.collect()).transform([t.sx, t.ky, t.kx, t.sy, t.tx, t.ty]));
                }
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(tree.root(), &mut out);
    if out.is_empty() {
        return Err("no filled paths".into());
    }
    Ok((out, tree.size().width(), tree.size().height()))
}

/// Arrows in a unit square.
pub fn arrow_paths(a: Arrow) -> Vec<Path> {
    let up = Path::polygon(&[
        (0.5, 0.0), (0.95, 0.45), (0.82, 0.58), (0.59, 0.35), (0.59, 1.0),
        (0.41, 1.0), (0.41, 0.35), (0.18, 0.58), (0.05, 0.45),
    ]);
    let rotate = |deg: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        up.transform([c, s, -s, c, 0.5 - c * 0.5 + s * 0.5, 0.5 - s * 0.5 - c * 0.5])
    };
    let uturn = Path(vec![
        Seg::Move(0.66, 1.0),
        Seg::Line(0.66, 0.34),
        Seg::Cubic(0.66, 0.14, 0.38, 0.14, 0.38, 0.34),
        Seg::Line(0.38, 0.55),
        Seg::Line(0.53, 0.40),
        Seg::Line(0.64, 0.52),
        Seg::Line(0.30, 0.88),
        Seg::Line(0.0, 0.52),
        Seg::Line(0.11, 0.40),
        Seg::Line(0.22, 0.54),
        Seg::Line(0.22, 0.34),
        Seg::Cubic(0.22, -0.11, 0.84, -0.11, 0.84, 0.34),
        Seg::Line(0.84, 1.0),
        Seg::Close,
    ]);
    match a {
        Arrow::None => vec![],
        Arrow::Up => vec![up],
        Arrow::Right => vec![rotate(90.0)],
        Arrow::Left => vec![rotate(-90.0)],
        Arrow::UpRight => vec![rotate(45.0)],
        Arrow::UpLeft => vec![rotate(-45.0)],
        Arrow::UTurnLeft => vec![uturn],
        Arrow::UTurnRight => vec![uturn.transform([-1.0, 0.0, 0.0, 1.0, 1.0, 0.0])],
        Arrow::Both => vec![Path::polygon(&[
            (0.0, 0.5), (0.24, 0.26), (0.31, 0.33), (0.20, 0.44), (0.80, 0.44), (0.69, 0.33),
            (0.76, 0.26), (1.0, 0.5), (0.76, 0.74), (0.69, 0.67), (0.80, 0.56), (0.20, 0.56),
            (0.31, 0.67), (0.24, 0.74),
        ])],
    }
}

/// Arrow of informative signs (Figure III.4-35), `len` long from tip to tail,
/// with its left edge at x = 0 and centred on y = 0. Returns it with its width.
/// U-turn and two-way arrows are not in the figure and keep their own shape.
fn info_arrow(a: Arrow, len: f32) -> (Vec<Path>, f32) {
    let deg: f32 = match a {
        Arrow::Up => 0.0,
        Arrow::Right => 90.0,
        Arrow::Left => -90.0,
        Arrow::UpRight => 45.0,
        Arrow::UpLeft => -45.0,
        Arrow::None => return (vec![], 0.0),
        _ => {
            let place = |p: Path| p.transform([len, 0.0, 0.0, len, 0.0, -len / 2.0]);
            return (arrow_paths(a).into_iter().map(place).collect(), len);
        }
    };
    // Pointing up, about the centre of the diamond, in units of the length.
    const OUTLINE: [(f32, f32); 9] = [
        (0.0, -0.5), (0.5, 0.0), (0.323, 0.177), (0.097, -0.081), (0.125, 0.5),
        (-0.125, 0.5), (-0.097, -0.081), (-0.323, 0.177), (-0.5, 0.0),
    ];
    let (s, c) = deg.to_radians().sin_cos();
    let turned = OUTLINE.map(|(x, y)| (x * c - y * s, x * s + y * c));
    let extent = |v: fn(&(f32, f32)) -> f32| {
        turned.iter().map(v).fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
    };
    let (x0, x1) = extent(|p| p.0);
    let (y0, y1) = extent(|p| p.1);
    let points = turned.map(|(x, y)| ((x - x0) * len, (y - (y0 + y1) / 2.0) * len));
    (vec![Path::polygon(&points)], (x1 - x0) * len)
}

/// Down arrow over a lane (Figure III.4-35), `len` tall, centred on x = `cx`.
fn lane_arrow(cx: f32, top: f32, len: f32) -> Path {
    // Units of the length: rounded side corners, 45° tip.
    const R: f32 = 1.0 / 20.0;
    let centre = (2.0 / 3.0, 1.0 / 3.0);
    // Angle, seen from the corner circle, of the tangent from point `p`.
    let tangents = |p: (f32, f32)| {
        let (dx, dy) = (p.0 - centre.0, p.1 - centre.1);
        let (towards, half) = (dy.atan2(dx), (R / dx.hypot(dy)).acos());
        [towards - half, towards + half]
    };
    let on_circle = |a: f32| (centre.0 + R * a.cos(), centre.1 + R * a.sin());
    let notch = (0.0, 5.0 / 12.0);
    let pick = |v: [f32; 2], key: fn((f32, f32)) -> f32, f: &dyn Fn(f32) -> (f32, f32)| {
        if key(f(v[0])) >= key(f(v[1])) { v[0] } else { v[1] }
    };
    let from = pick(tangents(notch), |p| -p.1, &on_circle);
    let to = pick(tangents((0.0, 1.0)), |p| p.0, &on_circle);
    // Clockwise (on screen) round the outside of the corner.
    let sweep = (to - from).rem_euclid(std::f32::consts::TAU);
    let upper = on_circle(from);
    let shoulder = notch.1 + (upper.1 - notch.1) * (1.0 / 6.0) / upper.0;
    let k = 4.0 / 3.0 * (sweep / 8.0).tan() * R;
    let mut arc = vec![];
    for i in 0..2 {
        let (a, b) = (from + sweep * i as f32 / 2.0, from + sweep * (i + 1) as f32 / 2.0);
        let (p, q) = (on_circle(a), on_circle(b));
        arc.push([
            p,
            (p.0 - k * a.sin(), p.1 + k * a.cos()),
            (q.0 + k * b.sin(), q.1 - k * b.cos()),
            q,
        ]);
    }
    let mut segs = vec![
        Seg::Move(-1.0 / 6.0, 0.0),
        Seg::Line(1.0 / 6.0, 0.0),
        Seg::Line(1.0 / 6.0, shoulder),
        Seg::Line(upper.0, upper.1),
    ];
    for [_, a, b, q] in &arc {
        segs.push(Seg::Cubic(a.0, a.1, b.0, b.1, q.0, q.1));
    }
    segs.push(Seg::Line(0.0, 1.0));
    let lower = arc[1][3];
    segs.push(Seg::Line(-lower.0, lower.1));
    for [p, a, b, _] in arc.iter().rev() {
        segs.push(Seg::Cubic(-b.0, b.1, -a.0, a.1, -p.0, p.1));
    }
    segs.push(Seg::Line(-1.0 / 6.0, shoulder));
    segs.push(Seg::Close);
    Path(segs).transform([len, 0.0, 0.0, len, cx, top])
}

fn shield_aspect(kind: ShieldKind) -> f32 {
    match kind {
        ShieldKind::Federal | ShieldKind::State | ShieldKind::Cycle => 45.0 / 60.0,
        ShieldKind::Rural => 60.0 / 62.2,
    }
}

/// Corner radius and filete of destination boards (Tables III.4-10 and 11).
/// Letters of 26 cm or more are only used on elevated boards.
fn destination_frame(letter: f32) -> (f32, f32) {
    match letter {
        ..=16.0 => (2.0, 1.0),
        ..=20.0 => (3.0, 1.5),
        ..26.0 => (4.0, 2.0),
        _ => (8.0, 4.0),
    }
}

/// Radius and filete of square boards (Tables 13 and 27).
fn square_frame(side: f32) -> (f32, f32) {
    match side.round() as u32 {
        ..=30 => (2.0, 0.8),
        31..=45 => (3.0, 1.2),
        46..=61 => (3.5, 1.6),
        62..=71 => (4.0, 2.0),
        72..=86 => (5.0, 2.4),
        _ => (7.0, 3.2),
    }
}

fn destination(sc: &mut Scene, b: &Board, lines: &[DestinationLine], y: f32) {
    let (w, h) = (b.width, b.height);
    let (r, line) = destination_frame(b.letter);
    sc.plate(0.0, y, w, h, r, line, Green, White);
    let elevated = b.letter >= 26.0;
    let row = h / lines.len().max(1) as f32;
    let symbol = (b.letter * 1.5).min(row * 0.8);
    // B1 margin after the filete and B2 gap before the text.
    let b1 = if elevated { 8.0 } else if b.letter <= 16.0 { 2.0 } else if b.letter <= 20.0 { 3.0 } else { 4.0 };
    let (margin, gap) = (line + b1, b.letter * 0.5);
    let mut legends = vec![];
    for (i, l) in lines.iter().enumerate() {
        let cy = y + row * (i as f32 + 0.5);
        let (mut left, mut right) = (margin, w - margin);
        // The shield goes outermost, then the arrow.
        if let Some(s) = &l.shield {
            let sh = (b.letter * if elevated { 2.0 } else { 1.5 }).min(row * 0.85);
            let sw = sh * shield_aspect(s.kind);
            match s.side {
                Side::Left => {
                    sc.shield(s, left, cy - sh / 2.0, sh);
                    left += sw + gap;
                }
                Side::Right => {
                    right -= sw;
                    sc.shield(s, right, cy - sh / 2.0, sh);
                    right -= gap;
                }
            }
        }
        if l.arrow != Arrow::None {
            let (paths, aw) = info_arrow(l.arrow, symbol);
            let x = match l.arrow_side {
                Side::Left => {
                    left += aw + gap;
                    left - aw - gap
                }
                Side::Right => {
                    right -= aw + gap;
                    right + gap
                }
            };
            for p in paths {
                sc.add(p.transform([1.0, 0.0, 0.0, 1.0, x, cy]), White);
            }
        }
        legends.push((l.text.as_str(), (left + right) / 2.0, cy + b.letter / 2.0, right - left));
    }
    let rooms: Vec<_> = legends.iter().map(|&(s, _, _, room)| (s, room)).collect();
    let series = font::common_series(&rooms, b.letter, sc.weight);
    for (s, x, baseline, room) in legends {
        sc.text_in(series, s, x, baseline, b.letter, room, 0.5, White);
    }
}

/// Space between neighbouring boards on a gantry.
const LANE_GAP: f32 = 15.0;

/// Legend lines of a gantry board, given the room for a single line.
fn gantry_lines(g: &Gantry, cap: f32, room: f32, weight: f32) -> Vec<String> {
    let one = || vec![g.text.replace('|', " ")];
    let split = || split_name(&g.text).map_or_else(one, |(a, b)| vec![a, b]);
    match g.name_lines {
        NameLines::One => one(),
        _ if g.text.contains('|') => g.text.splitn(3, '|').map(|s| s.replace('|', " ").trim().to_string()).collect(),
        NameLines::Two => split(),
        NameLines::Auto if font::text(&one()[0], cap, font::WIDTH_MIN, weight).1 > room => split(),
        NameLines::Auto => one(),
    }
}

/// What one gantry board needs before the shared letter size is known.
struct Hung<'a> {
    board: &'a Board,
    g: &'a Gantry,
    x: f32,
    lines: Vec<String>,
    weight: f32,
    /// Horizontal span left for the legend.
    left: f32,
    right: f32,
}

/// Draws the boards of one gantry side by side and returns their height. The
/// Manual asks all of them to share height, letter height and series, so the
/// largest height and letter apply and the longest legend sets the series.
fn gantry_row(sc: &mut Scene, boards: &[(&Board, &Gantry)], x: f32, y: f32) -> f32 {
    let h = boards.iter().map(|(b, _)| b.height).fold(0.0, f32::max);
    let letter = boards.iter().map(|(b, _)| b.letter).fold(0.0, f32::max);
    let (r, line) = destination_frame(letter);
    let margin = line + 8.0;
    let gap = letter * 0.5;
    let shield_h = (letter * 2.0).min(h * 0.6);

    let mut hung = vec![];
    let mut at = x;
    for &(b, g) in boards {
        let w = b.width;
        let weight = if b.is_bold() { BOLD } else { REGULAR };
        sc.plate(at, y, w, h, r, line, Green, White);
        let (mut left, mut right) = (at + margin, at + w - margin);
        if let Some(s) = &g.shield {
            let sw = shield_h * shield_aspect(s.kind);
            // Advance boards keep the shield on the line of the legend.
            match s.side {
                Side::Left => left += sw + gap,
                Side::Right => right -= sw + gap,
            }
        }
        let decision = g.stage == GantryStage::Decision;
        let short = if decision { info_arrow(g.arrow, letter * 1.5).1 } else { 0.0 };
        let taken = if short > 0.0 { short + gap } else { 0.0 };
        let lines = gantry_lines(g, letter, right - left - taken, weight);
        // Two or more lines take the longer arrow.
        let len = letter * if lines.len() > 1 { 2.0 } else { 1.5 };
        if decision && g.arrow != Arrow::None {
            let aw = info_arrow(g.arrow, len).1;
            match g.arrow_side {
                Side::Left => left += aw + gap,
                Side::Right => right -= aw + gap,
            }
        }
        hung.push(Hung { board: b, g, x: at, lines, weight, left, right });
        at += w + LANE_GAP;
    }

    // One series for all, then one smaller letter only if that is not enough.
    let widest = |width: f32| {
        hung.iter()
            .flat_map(|u| u.lines.iter().map(move |s| font::text(s, letter, width, u.weight).1 / (u.right - u.left).max(1.0)))
            .fold(0.0, f32::max)
    };
    let series = font::SERIES.into_iter().find(|&w| widest(w) <= 1.0);
    let (series, cap) = match series {
        Some(w) => (w, letter),
        None => (font::WIDTH_MIN, letter / widest(font::WIDTH_MIN)),
    };

    for u in &hung {
        let (b, g, n) = (u.board, u.g, u.lines.len());
        if cap < letter {
            let longest = u.lines.iter().any(|s| font::text(s, letter, series, u.weight).1 > u.right - u.left);
            if longest {
                sc.warnings.push(Warning::TextShrunk(g.text.replace('|', " ")));
            }
        }
        // B3 of Table III.4-11 is about 0.77 of the letter.
        let spacing = cap * 1.77;
        let (first, pitch) = match g.stage {
            GantryStage::Decision => {
                let block = cap + spacing * (n - 1) as f32;
                if block > h - 2.0 * line {
                    sc.warnings.push(Warning::BoardTooLow(g.text.replace('|', " ")));
                }
                (y + (h - block) / 2.0 + cap, spacing)
            }
            GantryStage::Advance => {
                let len = letter * 1.5;
                let arrow_top = y + h - line - 4.0 - len;
                sc.add(lane_arrow(u.x + b.width / 2.0, arrow_top, len), White);
                // Accents need room above the capitals, descenders below.
                let clear = cap * 0.27;
                let top = y + line + clear;
                let room = arrow_top - top - clear;
                let pitch = if n > 1 { spacing.min((room - cap) / (n - 1) as f32) } else { 0.0 };
                let block = cap + pitch * (n - 1) as f32;
                if block > room + 0.1 || (n > 1 && pitch < cap * 1.4) {
                    sc.warnings.push(Warning::BoardTooLow(g.text.replace('|', " ")));
                }
                (top + (room - block) / 2.0 + cap, pitch)
            }
        };
        let text_w = u.lines.iter().map(|s| font::text(s, cap, series, u.weight).1).fold(0.0, f32::max);
        // On advance boards shield and legend are centred as one group.
        let (mut left, mut right) = (u.left, u.right);
        if g.stage == GantryStage::Advance && g.shield.is_some() {
            let spare = ((right - left - text_w) / 2.0).max(0.0);
            (left, right) = (left + spare, right - spare);
        }
        if let Some(s) = &g.shield {
            let sw = shield_h * shield_aspect(s.kind);
            let sx = match (g.stage, s.side) {
                (GantryStage::Decision, Side::Left) => u.x + margin,
                (GantryStage::Decision, Side::Right) => u.x + b.width - margin - sw,
                (GantryStage::Advance, Side::Left) => left - gap - sw,
                (GantryStage::Advance, Side::Right) => right + gap,
            };
            let mid = match g.stage {
                GantryStage::Decision => y + h / 2.0,
                GantryStage::Advance => first - cap / 2.0 + pitch * (n - 1) as f32 / 2.0,
            };
            sc.shield(s, sx, (mid - shield_h / 2.0).max(y + line), shield_h);
        }
        if g.stage == GantryStage::Decision {
            let (paths, aw) = info_arrow(g.arrow, letter * if n > 1 { 2.0 } else { 1.5 });
            let ax = match g.arrow_side {
                Side::Left => u.left - gap - aw,
                Side::Right => u.right + gap,
            };
            for p in paths {
                sc.add(p.transform([1.0, 0.0, 0.0, 1.0, ax, y + h / 2.0]), White);
            }
        }
        for (i, s) in u.lines.iter().enumerate() {
            let (path, w) = font::text(s, cap, series, u.weight);
            let tx = (left + right - w) / 2.0;
            sc.add(path.transform([1.0, 0.0, 0.0, 1.0, tx, first + pitch * i as f32]), White);
        }
    }
    h
}

fn row_width(boards: &[&Board]) -> f32 {
    boards.iter().map(|b| board_width(b)).sum::<f32>() + LANE_GAP * boards.len().saturating_sub(1) as f32
}

/// Width of the secondary board: 40×40, 35×35 or 35×30 (Table III.4-2).
/// Elevated arrow boards follow the proportion of Figure III.4-21.
fn panel_width(model: NomenclatureModel, h: f32) -> f32 {
    match model {
        NomenclatureModel::Post => h,
        NomenclatureModel::Wall => h * 35.0 / 30.0,
        NomenclatureModel::Elevated => h * 2.0,
    }
}

fn nomenclature(sc: &mut Scene, b: &Board, n: &Nomenclature, y: f32) {
    let (w, h) = (b.width, b.height);
    let elevated = n.model == NomenclatureModel::Elevated;
    // Low signs: 1 cm border and 1 cm filete. Elevated: 4 cm.
    let (r, line) = if elevated { (8.0, 4.0) } else { (2.0, 1.0) };
    let panel_w = n.panel.as_ref().map_or(0.0, |_| panel_width(n.model, h));
    let post_w = if n.model == NomenclatureModel::Post && n.panel.is_some() { h * 0.12 } else { 0.0 };
    let panel_left = n.panel.as_ref().is_some_and(|p| p.side == Side::Left);
    let main_x = if panel_left { panel_w + post_w } else { 0.0 };
    let main_w = w;
    if let Some(p) = &n.panel {
        let px = if panel_left { 0.0 } else { main_w + post_w };
        sc.plate(px, y, panel_w, h, r, line, Black, White);
        if elevated {
            let s = panel_w * 0.7;
            sc.arrow(p.arrow, px + (panel_w - s) / 2.0, y + (h - s) / 2.0, s, White);
        } else {
            sc.text(&p.area, px + panel_w / 2.0, y + h * 0.28, h * 0.08, panel_w * 0.8, 0.5, White);
            let arrow_y = if p.area.is_empty() { 0.1 } else { 0.30 };
            sc.arrow(p.arrow, px + panel_w * 0.1, y + h * arrow_y, panel_w * 0.8, White);
        }
        if post_w > 0.0 {
            let x = if panel_left { panel_w } else { main_w };
            sc.add(Path::rounded_rect(x, y, post_w, h * 1.25, 0.0), Gray);
        }
    }
    sc.plate(main_x, y, main_w, h, r, line, White, Black);
    let pad = line + if elevated { 4.0 } else { 1.5 };
    let inner = main_w - 2.0 * pad;
    // Type, locality and postal code: 3 cm (Table III.4-8).
    let small = if elevated { 4.0 } else { 3.0 };

    // Delegation in a corner, only without a direction panel.
    let delegation = if n.panel.is_none() { n.delegation.as_str() } else { "" };
    let top = !delegation.is_empty()
        && matches!(n.delegation_corner, Corner::TopLeft | Corner::TopRight);
    let right = matches!(n.delegation_corner, Corner::TopRight | Corner::BottomRight);
    let top_y = y + pad + small;
    let bottom_y = y + h - pad;
    let corner_x = if right { (main_x + main_w - pad, 1.0) } else { (main_x + pad, 0.0) };

    // Elevated signs hold the name in a single centred line.
    if elevated {
        let cap = b.letter.min(h - 2.0 * pad);
        let room = if delegation.is_empty() { inner } else { inner * 0.6 };
        let x = main_x + main_w / 2.0;
        sc.text(&n.name.replace('|', " "), x, y + (h + cap) / 2.0, cap, room, 0.5, Black);
        if !delegation.is_empty() {
            let at = if top { top_y } else { bottom_y };
            sc.text(delegation, corner_x.0, at, small, inner * 0.19, corner_x.1, Black);
        }
        return;
    }

    let footer = [
        n.neighborhood.clone(),
        if n.postal_code.is_empty() { String::new() } else { format!("C.P. {}", n.postal_code) },
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(", ");

    // Low signs are justified towards the post or the union of both boards.
    let towards_right = n.panel.is_some() && !panel_left;
    let (edge, anchor) = if towards_right { (main_x + main_w - pad, 1.0) } else { (main_x + pad, 0.0) };
    // The street type moves aside when the delegation takes its corner.
    let (type_x, type_anchor) = if top && !right { (main_x + main_w - pad, 1.0) } else { (edge, anchor) };
    sc.text(&n.street_type, type_x, top_y, small, inner * 0.38, type_anchor, Black);
    if top {
        sc.text(delegation, corner_x.0, top_y, small, inner * 0.6, corner_x.1, Black);
    }
    let has_bottom = !footer.is_empty() || (!delegation.is_empty() && !top);
    let rule_y = bottom_y - small - 1.5 - line;
    if has_bottom {
        sc.add(Path::rounded_rect(main_x + line, rule_y, main_w - 2.0 * line, line, 0.0), Black);
    }
    // The name is centred in the space left between type and rule.
    let floor = if has_bottom { rule_y } else { y + h - pad };
    name(sc, b, n, edge, anchor, top_y, floor - top_y, inner);
    if !delegation.is_empty() && !top {
        let (fx, fa) = if right { (main_x + pad, 0.0) } else { (main_x + main_w - pad, 1.0) };
        sc.text(delegation, corner_x.0, bottom_y, small, inner * 0.42, corner_x.1, Black);
        sc.text(&footer, fx, bottom_y, small, inner * 0.54, fa, Black);
    } else {
        sc.text(&footer, edge, bottom_y, small, inner, anchor, Black);
    }
}

/// Smallest name letter on low signs (Table III.4-8).
fn name_minimum(model: NomenclatureModel, h: f32) -> f32 {
    if model == NomenclatureModel::Post && h < 40.0 { 6.0 } else { 7.0 }
}

/// Distance between baselines of a two-line name, in letter heights.
const PITCH: f32 = 1.35;

/// Splits at `|`, or else at the space that makes the longer line shortest.
pub fn split_name(name: &str) -> Option<(String, String)> {
    let pair = |a: &str, b: &str| (a.trim().to_string(), b.trim().to_string());
    if let Some((a, b)) = name.split_once('|') {
        return Some(pair(a, &b.replace('|', " ")));
    }
    let width = |s: &str| font::text(s, 1.0, font::WIDTH_MAX, REGULAR).1;
    let longest = |(a, b): &(String, String)| width(a).max(width(b));
    let name = name.trim();
    name.match_indices(' ')
        .map(|(i, _)| pair(&name[..i], &name[i..]))
        .min_by(|a, b| longest(a).total_cmp(&longest(b)))
}

/// Draws the street name in the `space` under `top`, in one or two lines.
#[allow(clippy::too_many_arguments)]
fn name(sc: &mut Scene, b: &Board, n: &Nomenclature, x: f32, anchor: f32, top: f32, space: f32, inner: f32) {
    let one = n.name.replace('|', " ");
    let cap = b.letter.min(space * 0.62);
    // Letter height that each arrangement can reach.
    let weight = sc.weight;
    let reach = move |s: &str, cap: f32| cap.min(cap * inner / font::text(s, cap, font::WIDTH_MIN, weight).1);
    let two_cap = b.letter.min(space / 3.0);
    let pair = split_name(&n.name).filter(|(first, second)| match n.name_lines {
        NameLines::One => false,
        NameLines::Two => true,
        NameLines::Auto => reach(&one, cap) < cap && reach(first, two_cap).min(reach(second, two_cap)) > reach(&one, cap),
    });
    let warned = sc.warnings.len();
    let used = match &pair {
        None => {
            sc.text(&one, x, top + (space + cap) / 2.0, cap, inner, anchor, Black);
            reach(&one, cap)
        }
        Some((first, second)) => {
            // Both lines share the letter height of the longer one.
            let size = reach(first, two_cap).min(reach(second, two_cap));
            let base = top + (space - size * (1.0 + PITCH)) / 2.0 + size;
            let room = inner + 0.01;
            let series = font::common_series(&[(first, room), (second, room)], size, weight);
            sc.text_in(series, first, x, base, size, room, anchor, Black);
            sc.text_in(series, second, x, base + size * PITCH, size, room, anchor, Black);
            size
        }
    };
    // Warn only below the letter the Manual allows.
    sc.warnings.truncate(warned);
    if used < name_minimum(n.model, b.height).min(b.letter) - 0.01 {
        sc.warnings.push(Warning::TextShrunk(one));
    }
}

/// Additional board length (preventive) and height, Tables III.2-2 and III.5-2.
fn plate_size(side: f32) -> (f32, f32) {
    match side.round() as u32 {
        ..=30 => (42.0, 10.0),
        31..=45 => (63.0, 15.0),
        46..=61 => (85.0, 20.0),
        62..=71 => (100.0, 25.0),
        72..=86 => (122.0, 30.0),
        _ => (152.0, 40.0),
    }
}

/// Text plate under a square board (Tables 14 and 28). Returns its height.
fn additional_plate(sc: &mut Scene, text: &str, side: f32, x: f32, y: f32, width: f32, bg: SignColor, fg: SignColor) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let h = plate_size(side).1;
    let (r, line) = square_frame(side);
    sc.plate(x, y, width, h, r, line, bg, fg);
    let cap = h * 0.45;
    sc.text(text, x + width / 2.0, y + (h + cap) / 2.0, cap, width - line * 6.0, 0.5, fg);
    h
}

fn board_width(b: &Board) -> f32 {
    match &b.content {
        Content::Nomenclature(n) if n.panel.is_some() => {
            b.width + panel_width(n.model, b.height) + if n.model == NomenclatureModel::Post { b.height * 0.12 } else { 0.0 }
        }
        Content::Preventive { plate, .. } => {
            let diagonal = b.width * std::f32::consts::SQRT_2;
            if plate.is_empty() { diagonal } else { diagonal.max(plate_size(b.width).0) }
        }
        _ => b.width,
    }
}

/// Draws one board with its left edge at x = 0 and returns its height.
fn board(sc: &mut Scene, b: &Board, y: f32) -> f32 {
    sc.weight = if b.is_bold() { BOLD } else { REGULAR };
    match &b.content {
        // Gantry boards are drawn a whole row at a time.
        Content::Gantry(g) => gantry_row(sc, &[(b, g)], 0.0, y),
        Content::Destination { lines } => {
            destination(sc, b, lines, y);
            b.height
        }
        Content::Nomenclature(n) => {
            nomenclature(sc, b, n, y);
            let post = n.model == NomenclatureModel::Post && n.panel.is_some();
            b.height * if post { 1.25 } else { 1.0 }
        }
        Content::Preventive { arrow, pictogram, plate } => {
            let side = b.width;
            let d = side * std::f32::consts::SQRT_2;
            let (r, line) = square_frame(side);
            let c = std::f32::consts::FRAC_1_SQRT_2;
            let full = board_width(b);
            let turn = [c, c, -c, c, full / 2.0, y];
            sc.add(Path::rounded_rect(0.0, 0.0, side, side, r).transform(turn), Black);
            let inner = side - 2.0 * line;
            sc.add(Path::rounded_rect(line, line, inner, inner, (r - line).max(0.0)).transform(turn), Yellow);
            let s = side * 0.7;
            let (x, sy) = ((full - s) / 2.0, y + (d - s) / 2.0);
            match pictogram {
                Some(f) => sc.pictogram(f, x, sy, s, Black),
                None => sc.arrow(*arrow, x, sy, s, Black),
            }
            let extra = additional_plate(sc, plate, side, (full - plate_size(side).0) / 2.0, y + d + 2.0, plate_size(side).0, Yellow, Black);
            d + if extra > 0.0 { extra + 2.0 } else { 0.0 }
        }
        Content::Service { pictogram, arrow, plate } | Content::Tourist { pictogram, arrow, plate } => {
            let side = b.width;
            let (r, line) = square_frame(side);
            sc.plate(0.0, y, side, side, r, line, Blue, White);
            let s = side * if *arrow == Arrow::None { 0.7 } else { 0.48 };
            let py = y + if *arrow == Arrow::None { (side - s) / 2.0 } else { side * 0.1 };
            match pictogram {
                Some(f) => sc.pictogram(f, (side - s) / 2.0, py, s, White),
                None => sc.add(Path::rounded_rect((side - s) / 2.0, py, s, s, s * 0.08), White),
            }
            sc.arrow(*arrow, side * 0.36, y + side * 0.62, side * 0.28, White);
            side + additional_plate(sc, plate, side, 0.0, y + side, side, Blue, White)
        }
    }
}

/// Lays out every visible board, centred on the widest row. Consecutive
/// gantry boards of one stage share a row; every other board has its own.
pub fn layout(doc: &Document) -> Scene {
    let visible: Vec<&Board> = doc.boards.iter().filter(|b| b.visible).collect();
    let rows: Vec<&[&Board]> = visible
        .chunk_by(|a, b| a.gantry_stage().is_some() && a.gantry_stage() == b.gantry_stage())
        .collect();
    let width = rows.iter().map(|r| row_width(r)).fold(1.0, f32::max);
    let mut scene = Scene { width, ..Default::default() };
    let (mut y, mut gap) = (0.0, 0.0);
    for row in rows {
        // Separate gantries are separate structures: keep them well apart.
        gap = if row[0].gantry_stage().is_some() { doc.gap.max(40.0) } else { doc.gap };
        let dx = (width - row_width(row)) / 2.0;
        let start = scene.shapes.len();
        let h = if row[0].gantry_stage().is_some() {
            let hung: Vec<(&Board, &Gantry)> = row
                .iter()
                .filter_map(|b| match &b.content {
                    Content::Gantry(g) => Some((*b, g)),
                    _ => None,
                })
                .collect();
            gantry_row(&mut scene, &hung, 0.0, y)
        } else {
            board(&mut scene, row[0], y)
        };
        for s in &mut scene.shapes[start..] {
            s.path = s.path.transform([1.0, 0.0, 0.0, 1.0, dx, 0.0]);
        }
        y += h + gap;
    }
    scene.height = (y - gap).max(1.0);
    scene
}
