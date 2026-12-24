//! DWG (AutoCAD 2010) export. Drawing units are centimetres. Each shape is a
//! solid hatch with its outlines, on one layer per sign colour.
use crate::color::SignColor;
use crate::layout::Scene;
use acadrust::entities::{BoundaryEdge, BoundaryPath, Hatch, LwPolyline, PolylineEdge};
use acadrust::tables::Layer;
use acadrust::types::{Color, DxfVersion, Vector2, Vector3};
use acadrust::{CadDocument, DwgWriter, EntityType, TableEntry};

fn color(c: SignColor) -> Color {
    let v = c.rgb();
    Color::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub fn document(scene: &Scene) -> Result<CadDocument, String> {
    let e = |e: acadrust::DxfError| e.to_string();
    let mut doc = CadDocument::with_version(DxfVersion::AC1024);
    let mut layers: Vec<SignColor> = Vec::new();
    for shape in &scene.shapes {
        let name = format!("SIGN_{}", shape.color.name());
        if !layers.contains(&shape.color) {
            let mut layer = Layer::new(&name);
            layer.color = color(shape.color);
            layer.set_handle(doc.allocate_handle());
            doc.layers.add(layer).map_err(|e| e.to_string())?;
            layers.push(shape.color);
        }
        let rings = shape.path.flatten();
        // CAD y grows upwards.
        let flip = |p: &(f32, f32)| (p.0 as f64, (scene.height - p.1) as f64);
        let mut hatch = Hatch::solid();
        hatch.common.layer = name.clone();
        hatch.common.color = color(shape.color);
        hatch.normal = Vector3::new(0.0, 0.0, 1.0);
        for ring in &rings {
            let vertices = ring.iter().map(|p| {
                let (x, y) = flip(p);
                Vector3::new(x, y, 0.0)
            });
            let mut boundary = BoundaryPath::new();
            boundary.add_edge(BoundaryEdge::Polyline(PolylineEdge {
                vertices: vertices.collect(),
                is_closed: true,
            }));
            hatch.paths.push(boundary);
        }
        if !hatch.paths.is_empty() {
            doc.add_entity(EntityType::Hatch(Box::new(hatch))).map_err(e)?;
        }
        for ring in &rings {
            let mut line = LwPolyline::new();
            line.common.layer = name.clone();
            for p in ring {
                let (x, y) = flip(p);
                line.add_point(Vector2::new(x, y));
            }
            line.close();
            doc.add_entity(EntityType::LwPolyline(line)).map_err(e)?;
        }
    }
    Ok(doc)
}

pub fn to_dwg(scene: &Scene) -> Result<Vec<u8>, String> {
    DwgWriter::write_to_vec(&document(scene)?).map_err(|e| e.to_string())
}
