//! Sign colours. The NOM-034 defines them as CIE x,y areas (Table 16), not as
//! sRGB values: these are screen approximations, checked against those areas by
//! the tests below. They are not a substitute for measuring the retroreflective film.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignColor {
    White,
    Black,
    Green,
    Blue,
    Yellow,
    Red,
    Gray,
}

impl SignColor {
    pub const fn rgb(self) -> u32 {
        match self {
            Self::White => 0xFFFFFF,
            Self::Black => 0x000000,
            Self::Green => 0x006B47,
            Self::Blue => 0x0050A4,
            Self::Yellow => 0xFFCD00,
            Self::Red => 0xAF1218,
            Self::Gray => 0xB8B8B8,
        }
    }

    pub fn hex(self) -> String {
        format!("#{:06X}", self.rgb())
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::White => "WHITE",
            Self::Black => "BLACK",
            Self::Green => "GREEN",
            Self::Blue => "BLUE",
            Self::Yellow => "YELLOW",
            Self::Red => "RED",
            Self::Gray => "POST",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xy(rgb: u32) -> (f64, f64) {
        let lin = |shift: u32| {
            let c = ((rgb >> shift) & 0xFF) as f64 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        let (r, g, b) = (lin(16), lin(8), lin(0));
        let x = 0.4124 * r + 0.3576 * g + 0.1805 * b;
        let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let z = 0.0193 * r + 0.1192 * g + 0.9505 * b;
        (x / (x + y + z), y / (x + y + z))
    }

    fn inside(p: (f64, f64), poly: [(f64, f64); 4]) -> bool {
        let mut odd = false;
        for i in 0..4 {
            let (a, b) = (poly[i], poly[(i + 1) % 4]);
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
                odd = !odd;
            }
        }
        odd
    }

    /// Daytime corner points of NOM-034-SCT2/SEDATU-2022, Table 16.
    #[test]
    fn inside_nom_daytime_areas() {
        let areas = [
            (SignColor::White, [(0.303, 0.300), (0.368, 0.366), (0.340, 0.393), (0.274, 0.329)]),
            (SignColor::Yellow, [(0.498, 0.412), (0.557, 0.442), (0.479, 0.520), (0.438, 0.472)]),
            (SignColor::Red, [(0.565, 0.346), (0.629, 0.281), (0.735, 0.265), (0.648, 0.351)]),
            (SignColor::Green, [(0.026, 0.399), (0.166, 0.364), (0.286, 0.446), (0.207, 0.771)]),
            (SignColor::Blue, [(0.140, 0.035), (0.244, 0.210), (0.190, 0.255), (0.065, 0.216)]),
        ];
        for (c, poly) in areas {
            assert!(inside(xy(c.rgb()), poly), "{c:?} {:?}", xy(c.rgb()));
        }
    }
}
