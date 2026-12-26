//! Regenerates the example documents and their exports in `examples/`.
use senalero_core::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let line = |text: &str, arrow, arrow_side, shield| DestinationLine {
        text: text.into(),
        arrow,
        arrow_side,
        shield,
    };
    let shield = |number: &str, suffix: &str, side| Some(Shield::new(ShieldKind::Federal, number, suffix, side));

    let mut sid = Board::new(Content::Destination {
        lines: vec![
            line("Champotón", Arrow::Up, Side::Left, shield("180", "", Side::Left)),
            line("Escárcega", Arrow::Right, Side::Right, None),
        ],
    });
    (sid.width, sid.height, sid.letter) = (305.0, 122.0, 26.0);
    let mut street = Board::nomenclature();
    (street.width, street.height, street.letter) = (215.0, 45.0, 20.0);
    if let Content::Nomenclature(n) = &mut street.content {
        n.model = NomenclatureModel::Elevated;
        n.street_type.clear();
        n.name = "Av. Solidaridad".into();
        n.neighborhood.clear();
        n.postal_code.clear();
        n.delegation.clear();
        n.panel = Some(DirectionPanel { area: String::new(), arrow: Arrow::Both, side: Side::Right });
    }
    let compound = Document { boards: vec![sid, street], gap: 2.0 };

    let one = |text, arrow, arrow_side, s| {
        let mut b = Board::new(Content::Destination { lines: vec![line(text, arrow, arrow_side, s)] });
        (b.width, b.height, b.letter) = (300.0, 40.0, 20.0);
        b
    };
    let uturn = Document {
        boards: vec![
            one("Aguascalientes", Arrow::Up, Side::Right, shield("70", "", Side::Right)),
            one("Durango", Arrow::UTurnLeft, Side::Left, shield("45", "D", Side::Left)),
            one("Zacatecas", Arrow::UTurnLeft, Side::Left, shield("45", "D", Side::Left)),
        ],
        gap: 4.0,
    };

    let nomenclature = Document { boards: vec![Board::nomenclature()], gap: 2.0 };
    let mut with_panel = nomenclature.clone();
    if let Content::Nomenclature(n) = &mut with_panel.boards[0].content {
        n.panel = Some(DirectionPanel { area: "Aguascalientes".into(), arrow: Arrow::Both, side: Side::Left });
    }
    let others = Document { boards: vec![Board::preventive(), Board::service(), Board::tourist()], gap: 5.0 };

    // Federal, state and rural shields side by side on three boards.
    let kind = |text, kind, number| {
        let mut s = Shield::new(kind, number, "", Side::Left);
        s.state = "AGS".into();
        let mut b = Board::new(Content::Destination { lines: vec![line(text, Arrow::Right, Side::Right, Some(s))] });
        (b.width, b.height, b.letter) = (300.0, 56.0, 25.0);
        b.cycle_route = kind == ShieldKind::Cycle;
        b
    };
    let shields = Document {
        boards: vec![
            kind("Zacatecas", ShieldKind::Federal, "45"),
            kind("Calvillo", ShieldKind::State, "70"),
            kind("El Salitre", ShieldKind::Rural, "12"),
            kind("Ciclovía", ShieldKind::Cycle, "3"),
        ],
        gap: 4.0,
    };

    for (name, doc) in [
        ("shields", shields),
        ("sid-street", compound),
        ("u-turn", uturn),
        ("nomenclature-ags", nomenclature),
        ("nomenclature-panel", with_panel),
        ("square-signs", others),
    ] {
        let scene = layout(&doc);
        for w in &scene.warnings {
            eprintln!("{name}: {w:?}");
        }
        std::fs::write(format!("examples/{name}.senalero"), doc.to_json())?;
        std::fs::write(format!("examples/{name}.svg"), svg::to_svg(&scene, 4.0, name))?;
        std::fs::write(format!("examples/{name}.dwg"), dwg::to_dwg(&scene)?)?;
    }
    Ok(())
}
