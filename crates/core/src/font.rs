//! Tipografía México as outlines, so that exported files do not depend on
//! installed fonts.
use crate::geom::{Path, Seg};
use ttf_parser::{Face, OutlineBuilder, Tag};

const DATA: &[u8] = include_bytes!("../../../assets/fonts/Mexico-VF.ttf");
/// Cap height in font units; letter heights in the norm are cap heights.
const CAP: f32 = 718.0;
/// `wdth` of Series 1, 1.5, 2, 2.5 and 3 (Series 4PA to 4PE in regular), from
/// the widest to the most condensed.
pub const SERIES: [f32; 5] = [109.1, 104.6, 100.0, 95.4, 90.8];
/// Series 1, which the Manual prefers (p. 292).
pub const WIDTH_MAX: f32 = SERIES[0];
pub const WIDTH_MIN: f32 = SERIES[4];
/// Weight of Series 1 to 3.
pub const BOLD: f32 = 700.0;
/// Weight of Series 4.
pub const REGULAR: f32 = 400.0;

struct Pen {
    path: Path,
    x: f32,
    baseline: f32,
    scale: f32,
}

impl Pen {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.scale, self.baseline - y * self.scale)
    }
}

impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        let a = self.p(x, y);
        self.path.0.push(Seg::Move(a.0, a.1));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let a = self.p(x, y);
        self.path.0.push(Seg::Line(a.0, a.1));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, b) = (self.p(x1, y1), self.p(x, y));
        self.path.0.push(Seg::Quad(a.0, a.1, b.0, b.1));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, c) = (self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        self.path.0.push(Seg::Cubic(a.0, a.1, b.0, b.1, c.0, c.1));
    }
    fn close(&mut self) {
        self.path.0.push(Seg::Close);
    }
}

fn face(width: f32, weight: f32) -> Face<'static> {
    let mut f = Face::parse(DATA, 0).expect("bundled font is valid");
    f.set_variation(Tag::from_bytes(b"wdth"), width);
    f.set_variation(Tag::from_bytes(b"wght"), weight);
    f
}

/// Text outline with its left edge at `x` = 0; returns the path and advance width.
pub fn text(s: &str, cap_height: f32, width: f32, weight: f32) -> (Path, f32) {
    let face = face(width, weight);
    let scale = cap_height / CAP;
    let mut pen = Pen { path: Path::default(), x: 0.0, baseline: 0.0, scale };
    for ch in s.chars() {
        let glyph = face
            .glyph_index(ch)
            .or_else(|| face.glyph_index('?'))
            .unwrap_or_default();
        face.outline_glyph(glyph, &mut pen);
        pen.x += face.glyph_hor_advance(glyph).unwrap_or(0) as f32 * scale;
    }
    (pen.path, pen.x)
}

/// Widest series in which every `(legend, room)` fits, so that the lines of a
/// board do not differ in series; the most condensed one if none does.
pub fn common_series(legends: &[(&str, f32)], cap_height: f32, weight: f32) -> f32 {
    let fits = |width: f32| legends.iter().all(|&(s, max)| text(s, cap_height, width, weight).1 <= max);
    SERIES.into_iter().find(|&w| fits(w)).unwrap_or(WIDTH_MIN)
}

/// Fits `s` in `max` centimetres, starting at the `widest` series allowed:
/// first a narrower series (down to the most condensed), and only then a
/// smaller letter. Returns (path, width, shrunk).
pub fn fit(s: &str, cap_height: f32, max: f32, weight: f32, widest: f32) -> (Path, f32, bool) {
    for width in SERIES.into_iter().filter(|&w| w <= widest) {
        let (p, w) = text(s, cap_height, width, weight);
        if w <= max {
            return (p, w, false);
        }
    }
    let (_, w) = text(s, cap_height, WIDTH_MIN, weight);
    let (p, w) = text(s, cap_height * (max / w), WIDTH_MIN, weight);
    (p, w, true)
}
