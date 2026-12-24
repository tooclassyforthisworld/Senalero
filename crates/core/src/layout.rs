//! Turns a document into filled shapes. All units are centimetres.
use crate::color::SignColor;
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
    Pictogram(String),
}

use SignColor::*;

impl Scene {
    fn add(&mut self, path: Path, color: SignColor) {
        if !path.0.is_empty() {
            self.shapes.push(Shape { path, color });
        }
    }

    /// Background plus border line (filete) set `inset` in from the edge.
    #[allow(clippy::too_many_arguments)]
    fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, inset: f32, line: f32, bg: SignColor, fg: SignColor) {
        self.add(Path::rounded_rect(x, y, w, h, r), bg);
        let i = inset;
        self.add(Path::rounded_rect(x + i, y + i, w - 2.0 * i, h - 2.0 * i, r - i), fg);
        let j = i + line;
        self.add(Path::rounded_rect(x + j, y + j, w - 2.0 * j, h - 2.0 * j, r - j), bg);
    }

    /// Draws text fitted to `max`; `anchor` 0 = left, 0.5 = centred, 1 = right.
    fn text(&mut self, s: &str, x: f32, baseline: f32, cap: f32, max: f32, anchor: f32, color: SignColor) {
        if s.is_empty() || max <= 0.0 {
            return;
        }
        let (p, w, shrunk) = font::fit(s, cap, max, self.weight);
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

    /// Black on white, outlines traced from Manual Figures III.4-23 to 26.
    fn shield(&mut self, s: &Shield, x: f32, y: f32, h: f32) {
        let w = h * shield_aspect(s.kind);
        let m = x + w / 2.0;
        // 2 cm of air and a 2.7 cm border on the 60 cm drawing.
        for (inset, color) in [(0.0, White), (h * 0.033, Black), (h * 0.078, White)] {
            self.add(shield_outline(s.kind, x + inset, y + inset, w - 2.0 * inset, h - 2.0 * inset), color);
        }
        // Shields always use the series of the Manual, whatever the board says.
        let weight = std::mem::replace(&mut self.weight, BOLD);
        // Fitting inside the shield is normal, not something to warn about.
        let warned = self.warnings.len();
        let title = match s.kind {
            ShieldKind::Federal => "MÉXICO",
            ShieldKind::State => &s.state,
            ShieldKind::Rural => "RURAL",
        };
        self.text(title, m, y + h * 0.275, h * 0.11, w * 0.70, 0.5, Black);
        let rule = match s.kind {
            ShieldKind::Federal => 0.84,
            ShieldKind::State => 0.87,
            ShieldKind::Rural => 0.90,
        };
        self.add(Path::rounded_rect(m - w * rule / 2.0, y + h * 0.30, w * rule, h * 0.025, 0.0), Black);
        let suffix = !s.suffix.is_empty() && s.kind != ShieldKind::Rural;
        let (base, cap) = if suffix { (0.63, 0.27) } else { (0.70, 0.31) };
        self.text(&s.number, m, y + h * base, h * cap, w * 0.68, 0.5, Black);
        if suffix {
            self.text(&s.suffix, m, y + h * 0.80, h * 0.12, w * 0.4, 0.5, Black);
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

fn shield_aspect(kind: ShieldKind) -> f32 {
    match kind {
        ShieldKind::Federal | ShieldKind::State => 45.0 / 60.0,
        ShieldKind::Rural => 60.0 / 62.2,
    }
}

/// Outline filling the box (x, y, w, h).
fn shield_outline(kind: ShieldKind, x: f32, y: f32, w: f32, h: f32) -> Path {
    use Seg::*;
    // Unit coordinates.
    let unit = match kind {
        ShieldKind::Federal => vec![
            Move(0.0, 0.085),
            Line(0.15, 0.0),
            Quad(0.23, 0.055, 0.32, 0.045),
            Quad(0.42, 0.045, 0.5, 0.0),
            Quad(0.58, 0.045, 0.68, 0.045),
            Quad(0.77, 0.055, 0.85, 0.0),
            Line(1.0, 0.085),
            Cubic(0.96, 0.17, 0.94, 0.29, 0.955, 0.36),
            Cubic(0.97, 0.43, 1.0, 0.50, 1.0, 0.60),
            Cubic(1.0, 0.84, 0.76, 1.0, 0.5, 1.0),
            Cubic(0.24, 1.0, 0.0, 0.84, 0.0, 0.60),
            Cubic(0.0, 0.50, 0.03, 0.43, 0.045, 0.36),
            Cubic(0.06, 0.29, 0.04, 0.17, 0.0, 0.085),
            Close,
        ],
        ShieldKind::State => vec![
            Move(0.0, 0.0),
            Line(1.0, 0.0),
            Line(1.0, 0.53),
            Cubic(1.0, 0.76, 0.80, 0.90, 0.5, 1.0),
            Cubic(0.20, 0.90, 0.0, 0.76, 0.0, 0.53),
            Close,
        ],
        ShieldKind::Rural => vec![
            Move(0.5, 0.0),
            Cubic(0.80, 0.0, 1.0, 0.13, 1.0, 0.32),
            Cubic(1.0, 0.50, 0.86, 0.68, 0.70, 0.84),
            Cubic(0.62, 0.94, 0.57, 1.0, 0.5, 1.0),
            Cubic(0.43, 1.0, 0.38, 0.94, 0.30, 0.84),
            Cubic(0.14, 0.68, 0.0, 0.50, 0.0, 0.32),
            Cubic(0.0, 0.13, 0.20, 0.0, 0.5, 0.0),
            Close,
        ],
    };
    Path(unit).transform([w, 0.0, 0.0, h, x, y])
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

/// Radius, border and margin of square boards (Tables 13 and 27).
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
    // Distance to the plate edge matches the filete (Appendix A5).
    sc.plate(0.0, y, w, h, r, line, line, Green, White);
    let elevated = b.letter >= 26.0;
    let row = h / lines.len().max(1) as f32;
    let symbol = (b.letter * 1.5).min(row * 0.8);
    // B1 margin after the filete and B2 gap before the text.
    let b1 = if elevated { 8.0 } else if b.letter <= 16.0 { 2.0 } else if b.letter <= 20.0 { 3.0 } else { 4.0 };
    let (margin, gap) = (line * 2.0 + b1, b.letter * 0.5);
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
            let x = match l.arrow_side {
                Side::Left => {
                    left += symbol + gap;
                    left - symbol - gap
                }
                Side::Right => {
                    right -= symbol + gap;
                    right + gap
                }
            };
            sc.arrow(l.arrow, x, cy - symbol / 2.0, symbol, White);
        }
        sc.text(&l.text, (left + right) / 2.0, cy + b.letter / 2.0, b.letter, right - left, 0.5, White);
    }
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
        sc.plate(px, y, panel_w, h, r, line, line, Black, White);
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
    sc.plate(main_x, y, main_w, h, r, line, line, White, Black);
    let pad = line * 2.0 + if elevated { 4.0 } else { 1.5 };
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
        sc.add(Path::rounded_rect(main_x + 2.0 * line, rule_y, main_w - 4.0 * line, line, 0.0), Black);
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
    let width = |s: &str| font::text(s, 1.0, font::WIDTH_NORMAL, REGULAR).1;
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
            sc.text(first, x, base, size, inner + 0.01, anchor, Black);
            sc.text(second, x, base + size * PITCH, size, inner + 0.01, anchor, Black);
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
    sc.plate(x, y, width, h, r, line / 2.0, line, bg, fg);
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
            let i = line / 2.0;
            sc.add(Path::rounded_rect(0.0, 0.0, side, side, r).transform(turn), Yellow);
            sc.add(Path::rounded_rect(i, i, side - line, side - line, r - i).transform(turn), Black);
            let j = i + line;
            sc.add(Path::rounded_rect(j, j, side - 2.0 * j, side - 2.0 * j, r - j).transform(turn), Yellow);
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
            sc.plate(0.0, y, side, side, r, line / 2.0, line, Blue, White);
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

/// Lays out every visible board, centred on the widest one.
pub fn layout(doc: &Document) -> Scene {
    let visible: Vec<&Board> = doc.boards.iter().filter(|b| b.visible).collect();
    let width = visible.iter().map(|b| board_width(b)).fold(1.0, f32::max);
    let mut scene = Scene { width, ..Default::default() };
    let mut y = 0.0;
    for b in visible {
        let start = scene.shapes.len();
        let h = board(&mut scene, b, y);
        let dx = (width - board_width(b)) / 2.0;
        for s in &mut scene.shapes[start..] {
            s.path = s.path.transform([1.0, 0.0, 0.0, 1.0, dx, 0.0]);
        }
        y += h + doc.gap;
    }
    scene.height = (y - doc.gap).max(1.0);
    scene
}
