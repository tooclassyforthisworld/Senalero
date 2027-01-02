use acadrust::{DwgReader, EntityType};
use senalero_core::*;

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
    let path = std::env::temp_dir().join(format!("senalero-test-{}.dwg", std::process::id()));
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

#[test]
fn bold_by_default_except_street_names_and_cycle_routes() {
    let mut sid = Board::destination("Calvillo");
    assert!(sid.is_bold());
    assert!(Board::preventive().is_bold());
    assert!(!Board::nomenclature().is_bold());
    sid.cycle_route = true;
    assert!(!sid.is_bold());
    sid.bold = Some(true);
    assert!(sid.is_bold());
}

#[test]
fn every_shield_draws_and_older_documents_open() {
    let mut doc = Document { boards: vec![Board::destination("Calvillo")], gap: 2.0 };
    for kind in [ShieldKind::Federal, ShieldKind::State, ShieldKind::Rural, ShieldKind::Cycle] {
        let Content::Destination { lines } = &mut doc.boards[0].content else { panic!() };
        lines[0].shield = Some(Shield::new(kind, "70", "D", Side::Left));
        assert!(layout(&doc).warnings.is_empty());
    }
    // Files written by 0.1.0 have no weight, shield kind or state.
    let mut old: serde_json::Value = serde_json::from_str(&doc.to_json()).unwrap();
    let board = old["boards"][0].as_object_mut().unwrap();
    board.remove("bold");
    board.remove("cycle_route");
    let shield = board["content"]["Destination"]["lines"][0]["shield"].as_object_mut().unwrap();
    shield.remove("kind");
    shield.remove("state");
    assert!(Document::from_json(&old.to_string()).is_ok());
}

#[test]
fn long_names_wrap_and_accept_a_manual_break() {
    use senalero_core::layout::split_name;
    let pair = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
    assert_eq!(split_name("Valentina Ramírez Avitia"), pair("Valentina", "Ramírez Avitia"));
    assert_eq!(split_name("Elvia|Carrillo Puerto"), pair("Elvia", "Carrillo Puerto"));
    assert_eq!(split_name("Madero"), None);
    // Automatic lines avoid the warning that one line raises.
    let mut doc = Document { boards: vec![Board::nomenclature()], gap: 2.0 };
    let Content::Nomenclature(n) = &mut doc.boards[0].content else { panic!() };
    n.name = "Dolores Ibárruri La Pasionaria".into();
    assert!(layout(&doc).warnings.is_empty());
    let Content::Nomenclature(n) = &mut doc.boards[0].content else { panic!() };
    n.name_lines = NameLines::One;
    assert!(!layout(&doc).warnings.is_empty());
}

#[test]
fn gantry_boards_share_a_row_and_a_size() {
    let board = |stage, text: &str| Board::gantry(stage, text);
    let mut doc = Document {
        boards: vec![
            board(GantryStage::Decision, "Celaya"),
            board(GantryStage::Decision, "Juriquilla"),
            board(GantryStage::Advance, "Celaya"),
        ],
        gap: 2.0,
    };
    assert_eq!(doc.gantry_row(1), 0..2);
    assert_eq!(doc.gantry_row(2), 2..3);
    let scene = layout(&doc);
    assert!(scene.warnings.is_empty(), "{:?}", scene.warnings);
    // Two boards side by side on top, 15 cm apart; the other gantry below.
    assert_eq!((scene.width, scene.height), (625.0, 344.0));
    // The tallest board sets the height of its gantry.
    doc.boards[0].height = 244.0;
    assert_eq!(layout(&doc).height, 436.0);
}

#[test]
fn gantry_names_in_one_or_two_lines() {
    let mut doc = Document { boards: vec![Board::gantry(GantryStage::Advance, "San Francisco|de los Romo")], gap: 2.0 };
    assert!(layout(&doc).warnings.is_empty());
    // A 122 cm board only holds one line (Table III.4-11).
    (doc.boards[0].height, doc.boards[0].letter) = (122.0, 26.0);
    assert!(matches!(layout(&doc).warnings[..], [layout::Warning::BoardTooLow(_)]));
    let Content::Gantry(g) = &mut doc.boards[0].content else { panic!() };
    g.name_lines = NameLines::One;
    assert!(!layout(&doc).warnings.iter().any(|w| matches!(w, layout::Warning::BoardTooLow(_))));
}

#[test]
fn legends_take_the_widest_series_that_fits() {
    use senalero_core::font::{fit, text, BOLD, SERIES, WIDTH_MAX, WIDTH_MIN};
    let width = |series| text("Aguascalientes", 30.0, series, BOLD).1;
    assert!(SERIES.windows(2).all(|w| width(w[0]) > width(w[1])));
    for series in SERIES {
        let (_, got, shrunk) = fit("Aguascalientes", 30.0, width(series) + 0.01, BOLD, WIDTH_MAX);
        assert_eq!((got, shrunk), (width(series), false));
    }
    assert!(fit("Aguascalientes", 30.0, width(WIDTH_MIN) - 1.0, BOLD, WIDTH_MAX).2);
}

#[test]
fn lines_of_a_board_share_one_series() {
    use senalero_core::font::{common_series, text, BOLD, WIDTH_MAX, WIDTH_MIN};
    let width = |s: &str, series| text(s, 20.0, series, BOLD).1;
    let room = width("Aguascalientes", WIDTH_MIN) + 0.01;
    assert_eq!(common_series(&[("Calvillo", room)], 20.0, BOLD), WIDTH_MAX);
    assert_eq!(common_series(&[("Calvillo", room), ("Aguascalientes", room)], 20.0, BOLD), WIDTH_MIN);
}
