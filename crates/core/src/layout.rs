//! Turns a document into filled shapes. All units are centimetres.
use crate::color::SignColor;
use crate::font;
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

    /// Background plus inset border line (filete).
    fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, line: f32, bg: SignColor, fg: SignColor) {
        self.add(Path::rounded_rect(x, y, w, h, r), bg);
        let i = line / 2.0;
        self.add(Path::rounded_rect(x + i, y + i, w - 2.0 * i, h - 2.0 * i, r - i), fg);
        let j = i + line;
        self.add(Path::rounded_rect(x + j, y + j, w - 2.0 * j, h - 2.0 * j, r - j), bg);
    }

    /// Draws text fitted to `max`; `anchor` 0 = left, 0.5 = centred, 1 = right.
    fn text(&mut self, s: &str, x: f32, baseline: f32, cap: f32, max: f32, anchor: f32, color: SignColor) {
        if s.is_empty() || max <= 0.0 {
            return;
        }
        let (p, w, shrunk) = font::fit(s, cap, max, 400.0);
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

    fn shield(&mut self, s: &Shield, x: f32, y: f32, h: f32) {
        let w = h * 0.8;
        let outline = |inset: f32| {
            let (x0, y0, x1, y1) = (x + inset, y + inset, x + w - inset, y + h - inset);
            let m = x + w / 2.0;
            Path(vec![
                Seg::Move(x0 + w * 0.08, y0),
                Seg::Quad(x + w * 0.3, y0 + h * 0.07, m, y0),
                Seg::Quad(x + w * 0.7, y0 + h * 0.07, x1 - w * 0.08, y0),
                Seg::Quad(x1, y0 + h * 0.08, x1, y0 + h * 0.2),
                Seg::Cubic(x1 - w * 0.08, y0 + h * 0.4, x1, y0 + h * 0.5, x1, y0 + h * 0.62),
                Seg::Cubic(x1, y0 + h * 0.86, x + w * 0.66, y1 - h * 0.1, m, y1),
                Seg::Cubic(x + w * 0.34, y1 - h * 0.1, x0, y0 + h * 0.86, x0, y0 + h * 0.62),
                Seg::Cubic(x0, y0 + h * 0.5, x0 + w * 0.08, y0 + h * 0.4, x0, y0 + h * 0.2),
                Seg::Quad(x0, y0 + h * 0.08, x0 + w * 0.08, y0),
                Seg::Close,
            ])
        };
        self.add(outline(0.0), White);
        self.add(outline(h * 0.025), Black);
        self.add(outline(h * 0.055), White);
        let m = x + w / 2.0;
        self.text("MÉXICO", m, y + h * 0.26, h * 0.13, w * 0.76, 0.5, Black);
        self.add(Path::rounded_rect(x + w * 0.07, y + h * 0.3, w * 0.86, h * 0.022, 0.0), Black);
        let suffix = !s.suffix.is_empty();
        let (base, cap) = if suffix { (0.65, 0.28) } else { (0.73, 0.34) };
        self.text(&s.number, m, y + h * base, h * cap, w * 0.72, 0.5, Black);
        if suffix {
            self.text(&s.suffix, m, y + h * 0.84, h * 0.13, w * 0.5, 0.5, Black);
        }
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

/// Corner radius and border width for destination boards (Table 22).
fn destination_frame(letter: f32) -> (f32, f32) {
    if letter <= 16.0 { (2.0, 1.0) } else if letter <= 20.0 { (3.0, 1.5) } else { (4.0, 2.0) }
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
    sc.plate(0.0, y, w, h, r, line, Green, White);
    let row = h / lines.len().max(1) as f32;
    let symbol = (b.letter * 1.5).min(row * 0.8);
    let (margin, gap) = (line * 2.0 + b.letter * 0.15, b.letter * 0.5);
    for (i, l) in lines.iter().enumerate() {
        let cy = y + row * (i as f32 + 0.5);
        let (mut left, mut right) = (margin, w - margin);
        // The shield goes outermost, then the arrow.
        if let Some(s) = &l.shield {
            let sh = (row * 0.82).min(b.letter * 1.7);
            match s.side {
                Side::Left => {
                    sc.shield(s, left, cy - sh / 2.0, sh);
                    left += sh * 0.8 + gap;
                }
                Side::Right => {
                    right -= sh * 0.8;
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

fn nomenclature(sc: &mut Scene, b: &Board, n: &Nomenclature, y: f32) {
    let (w, h) = (b.width, b.height);
    let elevated = n.model == NomenclatureModel::Elevated;
    let (r, line) = if elevated { (8.0, 2.0) } else { (2.0, h * 0.025) };
    let panel_w = n.panel.as_ref().map_or(0.0, |_| h);
    let post_w = if n.model == NomenclatureModel::Post && n.panel.is_some() { h * 0.12 } else { 0.0 };
    let panel_left = n.panel.as_ref().is_some_and(|p| p.side == Side::Left);
    let main_x = if panel_left { panel_w + post_w } else { 0.0 };
    let main_w = w;
    if let Some(p) = &n.panel {
        let px = if panel_left { 0.0 } else { main_w + post_w };
        sc.plate(px, y, panel_w, h, r, line, Black, White);
        sc.text(&p.area, px + panel_w / 2.0, y + h * 0.28, h * 0.11, panel_w * 0.85, 0.5, White);
        let arrow_y = if p.area.is_empty() { 0.1 } else { 0.30 };
        sc.arrow(p.arrow, px + panel_w * 0.1, y + h * arrow_y, panel_w * 0.8, White);
        if post_w > 0.0 {
            let x = if panel_left { panel_w } else { main_w };
            sc.add(Path::rounded_rect(x, y, post_w, h * 1.25, 0.0), Gray);
        }
    }
    sc.plate(main_x, y, main_w, h, r, line, White, Black);
    let pad = line * 2.0 + h * 0.05;
    let inner = main_w - 2.0 * pad;
    let small = h * 0.11;
    let footer = [
        n.neighborhood.clone(),
        if n.postal_code.is_empty() { String::new() } else { format!("C.P. {}", n.postal_code) },
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(", ");

    // Delegation in a corner, only without a direction panel.
    let delegation = if n.panel.is_none() { n.delegation.as_str() } else { "" };
    let top = !delegation.is_empty()
        && matches!(n.delegation_corner, Corner::TopLeft | Corner::TopRight);
    let right = matches!(n.delegation_corner, Corner::TopRight | Corner::BottomRight);
    let top_y = y + pad + small;
    let bottom_y = y + h - pad;
    // The street type moves aside when the delegation takes the top left corner.
    let (type_x, type_anchor) = if top && !right { (main_x + main_w - pad, 1.0) } else { (main_x + pad, 0.0) };
    sc.text(&n.street_type, type_x, top_y, small, inner * 0.38, type_anchor, Black);
    if top {
        let (x, a) = if right { (main_x + main_w - pad, 1.0) } else { (main_x + pad, 0.0) };
        sc.text(delegation, x, top_y, small, inner * 0.6, a, Black);
    }
    let rule_y = y + h * 0.75;
    let has_bottom = !footer.is_empty() || (!delegation.is_empty() && !top);
    if has_bottom {
        sc.add(Path::rounded_rect(main_x + line, rule_y, main_w - 2.0 * line, line, 0.0), Black);
    }
    let cap = b.letter.min(h * 0.32);
    let name_base = y + h * if has_bottom { 0.49 } else { 0.55 } + cap / 2.0;
    sc.text(&n.name, main_x + main_w / 2.0, name_base, cap, inner, 0.5, Black);
    if !delegation.is_empty() && !top {
        let (dx, fx, da, fa) = if right {
            (main_x + main_w - pad, main_x + pad, 1.0, 0.0)
        } else {
            (main_x + pad, main_x + main_w - pad, 0.0, 1.0)
        };
        sc.text(delegation, dx, bottom_y, small, inner * 0.42, da, Black);
        sc.text(&footer, fx, bottom_y, small, inner * 0.54, fa, Black);
    } else {
        sc.text(&footer, main_x + main_w / 2.0, bottom_y, small, inner, 0.5, Black);
    }
}

/// Text plate under a square board (Tables 14 and 28). Returns its height.
fn additional_plate(sc: &mut Scene, text: &str, side: f32, y: f32, width: f32, bg: SignColor, fg: SignColor) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let h = side / 3.0;
    let (r, line) = square_frame(side);
    sc.plate(0.0, y, width, h, r, line, bg, fg);
    let cap = h * 0.45;
    sc.text(text, width / 2.0, y + (h + cap) / 2.0, cap, width - line * 6.0, 0.5, fg);
    h
}

fn board_width(b: &Board) -> f32 {
    match &b.content {
        Content::Nomenclature(n) if n.panel.is_some() => {
            b.width + b.height + if n.model == NomenclatureModel::Post { b.height * 0.12 } else { 0.0 }
        }
        Content::Preventive { .. } => b.width * std::f32::consts::SQRT_2,
        _ => b.width,
    }
}

/// Draws one board with its left edge at x = 0 and returns its height.
fn board(sc: &mut Scene, b: &Board, y: f32) -> f32 {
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
            let turn = [c, c, -c, c, d / 2.0, y];
            let i = line / 2.0;
            sc.add(Path::rounded_rect(0.0, 0.0, side, side, r).transform(turn), Yellow);
            sc.add(Path::rounded_rect(i, i, side - line, side - line, r - i).transform(turn), Black);
            let j = i + line;
            sc.add(Path::rounded_rect(j, j, side - 2.0 * j, side - 2.0 * j, r - j).transform(turn), Yellow);
            let s = side * 0.7;
            let (x, sy) = ((d - s) / 2.0, y + (d - s) / 2.0);
            match pictogram {
                Some(f) => sc.pictogram(f, x, sy, s, Black),
                None => sc.arrow(*arrow, x, sy, s, Black),
            }
            let extra = additional_plate(sc, plate, side, y + d + 2.0, d, Yellow, Black);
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
            side + additional_plate(sc, plate, side, y + side, side, Blue, White)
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
