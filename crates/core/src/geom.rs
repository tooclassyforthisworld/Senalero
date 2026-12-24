//! Paths in centimetres, y pointing down.

#[derive(Clone, Copy, Debug)]
pub enum Seg {
    Move(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32),
    Close,
}

#[derive(Clone, Debug, Default)]
pub struct Path(pub Vec<Seg>);

const K: f32 = 0.552_284_8;

impl Path {
    pub fn polygon(points: &[(f32, f32)]) -> Self {
        let mut s = vec![Seg::Move(points[0].0, points[0].1)];
        s.extend(points[1..].iter().map(|p| Seg::Line(p.0, p.1)));
        s.push(Seg::Close);
        Path(s)
    }

    pub fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Self {
        let r = r.max(0.0).min(w / 2.0).min(h / 2.0);
        let c = r * (1.0 - K);
        let (x1, y1) = (x + w, y + h);
        Path(vec![
            Seg::Move(x + r, y),
            Seg::Line(x1 - r, y),
            Seg::Cubic(x1 - c, y, x1, y + c, x1, y + r),
            Seg::Line(x1, y1 - r),
            Seg::Cubic(x1, y1 - c, x1 - c, y1, x1 - r, y1),
            Seg::Line(x + r, y1),
            Seg::Cubic(x + c, y1, x, y1 - c, x, y1 - r),
            Seg::Line(x, y + r),
            Seg::Cubic(x, y + c, x + c, y, x + r, y),
            Seg::Close,
        ])
    }

    /// Applies an affine map `[a b c d e f]` (SVG order).
    pub fn transform(&self, m: [f32; 6]) -> Self {
        let p = |x: f32, y: f32| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        Path(self
            .0
            .iter()
            .map(|s| match *s {
                Seg::Move(x, y) => {
                    let a = p(x, y);
                    Seg::Move(a.0, a.1)
                }
                Seg::Line(x, y) => {
                    let a = p(x, y);
                    Seg::Line(a.0, a.1)
                }
                Seg::Quad(x1, y1, x, y) => {
                    let (a, b) = (p(x1, y1), p(x, y));
                    Seg::Quad(a.0, a.1, b.0, b.1)
                }
                Seg::Cubic(x1, y1, x2, y2, x, y) => {
                    let (a, b, c) = (p(x1, y1), p(x2, y2), p(x, y));
                    Seg::Cubic(a.0, a.1, b.0, b.1, c.0, c.1)
                }
                Seg::Close => Seg::Close,
            })
            .collect())
    }

    pub fn svg_data(&self) -> String {
        let n = |v: f32| {
            let s = format!("{v:.3}");
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        };
        let mut d = String::new();
        for s in &self.0 {
            d += &match *s {
                Seg::Move(x, y) => format!("M{} {}", n(x), n(y)),
                Seg::Line(x, y) => format!("L{} {}", n(x), n(y)),
                Seg::Quad(a, b, x, y) => format!("Q{} {} {} {}", n(a), n(b), n(x), n(y)),
                Seg::Cubic(a, b, c, e, x, y) => {
                    format!("C{} {} {} {} {} {}", n(a), n(b), n(c), n(e), n(x), n(y))
                }
                Seg::Close => "Z".into(),
            };
        }
        d
    }

    /// Closed rings, with curves split into straight segments.
    pub fn flatten(&self) -> Vec<Vec<(f32, f32)>> {
        const N: usize = 8;
        let mut rings = Vec::new();
        let mut ring: Vec<(f32, f32)> = Vec::new();
        let mut finish = |ring: &mut Vec<(f32, f32)>| {
            if ring.len() > 1 && ring.first() == ring.last() {
                ring.pop();
            }
            if ring.len() > 2 {
                rings.push(std::mem::take(ring));
            }
            ring.clear();
        };
        for s in &self.0 {
            let last = ring.last().copied().unwrap_or_default();
            match *s {
                Seg::Move(x, y) => {
                    finish(&mut ring);
                    ring.push((x, y));
                }
                Seg::Line(x, y) => ring.push((x, y)),
                Seg::Quad(a, b, x, y) => {
                    for i in 1..=N {
                        let t = i as f32 / N as f32;
                        let u = 1.0 - t;
                        ring.push((
                            u * u * last.0 + 2.0 * u * t * a + t * t * x,
                            u * u * last.1 + 2.0 * u * t * b + t * t * y,
                        ));
                    }
                }
                Seg::Cubic(a, b, c, d, x, y) => {
                    for i in 1..=N {
                        let t = i as f32 / N as f32;
                        let u = 1.0 - t;
                        let f = |p0: f32, p1: f32, p2: f32, p3: f32| {
                            u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
                        };
                        ring.push((f(last.0, a, c, x), f(last.1, b, d, y)));
                    }
                }
                Seg::Close => finish(&mut ring),
            }
        }
        finish(&mut ring);
        rings
    }
}
