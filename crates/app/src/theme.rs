//! Interface palette, after the libadwaita colours of the GNOME HIG.
use gpui::{Hsla, WindowAppearance, rgb, rgba};

#[derive(Clone, Copy)]
pub struct Theme {
    pub window: Hsla,
    /// Behind the sign: dark enough for a white filete at the sheet edge.
    pub canvas: Hsla,
    pub bar: Hsla,
    pub sidebar: Hsla,
    pub field: Hsla,
    pub button: Hsla,
    pub hover: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub dim: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub warning: Hsla,
}

impl Theme {
    pub fn of(appearance: WindowAppearance) -> Self {
        let dark = matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark);
        let c = |light: u32, d: u32| Hsla::from(rgb(if dark { d } else { light }));
        let a = |light: u32, d: u32| Hsla::from(rgba(if dark { d } else { light }));
        Theme {
            window: c(0xfafafb, 0x222226),
            canvas: c(0xdeddda, 0x222226),
            bar: c(0xffffff, 0x2e2e32),
            sidebar: c(0xebebed, 0x2e2e32),
            field: c(0xffffff, 0x1d1d20),
            button: a(0x00000614, 0xffffff1a),
            hover: a(0x00000626, 0xffffff2e),
            border: a(0x00000626, 0x00000073),
            text: a(0x000006cc, 0xffffffff),
            dim: a(0x00000680, 0xffffff8c),
            accent: c(0x3584e4, 0x3584e4),
            on_accent: c(0xffffff, 0xffffff),
            warning: c(0x905400, 0xffc252),
        }
    }
}
