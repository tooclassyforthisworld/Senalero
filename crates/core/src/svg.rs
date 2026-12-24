//! Plain SVG 1.1 for Wikimedia Commons: only paths, no fonts, scripts,
//! external references or editor metadata.
use crate::layout::Scene;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `px_per_cm` sets the nominal size; the viewBox stays in centimetres.
pub fn to_svg(scene: &Scene, px_per_cm: f32, title: &str) -> String {
    let (w, h) = (scene.width, scene.height);
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"{:.0}\" height=\"{:.0}\" viewBox=\"0 0 {w:.3} {h:.3}\">\n<title>{}</title>\n",
        w * px_per_cm,
        h * px_per_cm,
        escape(title)
    );
    for s in &scene.shapes {
        out += &format!("<path fill=\"{}\" d=\"{}\"/>\n", s.color.hex(), s.path.svg_data());
    }
    out + "</svg>\n"
}
