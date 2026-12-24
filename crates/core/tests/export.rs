use acadrust::{DwgReader, EntityType};
use rotulo_core::*;

#[test]
fn svg_is_self_contained() {
    let out = svg::to_svg(&layout(&Document::default()), 4.0, "A < B");
    assert!(out.contains("A &lt; B"));
    for bad in ["<text", "<image", "<script", "href", "font-family"] {
        assert!(!out.contains(bad), "{bad}");
    }
    usvg::Tree::from_str(&out, &usvg::Options::default()).unwrap();
}

#[test]
fn dwg_reads_back() {
    let doc = Document { boards: vec![Board::destination("Aguascalientes"), Board::nomenclature()], gap: 2.0 };
    let scene = layout(&doc);
    let path = std::env::temp_dir().join(format!("rotulo-test-{}.dwg", std::process::id()));
    std::fs::write(&path, dwg::to_dwg(&scene).unwrap()).unwrap();
    let cad = DwgReader::from_file(&path).unwrap().read().unwrap();
    std::fs::remove_file(path).unwrap();
    let hatches = cad.entities().filter(|e| matches!(e, EntityType::Hatch(_))).count();
    assert_eq!(hatches, scene.shapes.len());
    assert!(cad.layers.get("SIGN_GREEN").is_some());
}

#[test]
fn document_round_trip_and_validation() {
    let doc = Document { boards: vec![Board::preventive(), Board::service(), Board::tourist()], gap: 2.0 };
    assert_eq!(Document::from_json(&doc.to_json()).unwrap().to_json(), doc.to_json());
    let bad = doc.to_json().replacen("\"width\": 71.0", "\"width\": -1.0", 1);
    assert!(Document::from_json(&bad).is_err());
}

#[test]
fn delegation_only_without_direction_panel() {
    let mut doc = Document { boards: vec![Board::nomenclature()], gap: 2.0 };
    let shapes = |d: &Document| layout(d).shapes.len();
    let with = shapes(&doc);
    let Content::Nomenclature(n) = &mut doc.boards[0].content else { panic!() };
    n.delegation.clear();
    assert!(shapes(&doc) < with);
    let Content::Nomenclature(n) = &mut doc.boards[0].content else { panic!() };
    n.panel = Some(DirectionPanel { area: "Ags".into(), arrow: Arrow::Both, side: Side::Left });
    let without_text = shapes(&doc);
    let Content::Nomenclature(n) = &mut doc.boards[0].content else { panic!() };
    n.delegation = "Delegación Morelos".into();
    assert_eq!(shapes(&doc), without_text);
}
