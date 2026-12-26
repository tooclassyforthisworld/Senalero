//! Core of Señalero: sign model, layout in centimetres and SVG/DWG export.
pub mod color;
pub mod dwg;
pub mod font;
pub mod geom;
pub mod i18n;
pub mod layout;
pub mod model;
mod shields;
pub mod svg;

pub use layout::{Scene, layout};
pub use model::*;
