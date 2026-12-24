//! Regenerates the example documents and their exports in `examples/`.
use rotulo_core::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let line = |text: &str, arrow, arrow_side, shield| DestinationLine {
        text: text.into(),
        arrow,
        arrow_side,
        shield,
    };
    let shield = |number: &str, suffix: &str, side| Some(Shield { number: number.into(), suffix: suffix.into(), side });

    let mut sid = Board::new(Content::Destination {
        lines: vec![
            line("Champotón", Arrow::Up, Side::Left, shield("180", "", Side::Left)),
            line("Escárcega", Arrow::Right, Side::Right, None),
        ],
    });
    (sid.width, sid.height) = (244.0, 72.0);
    let mut street = Board::nomenclature();
    (street.width, street.height, street.letter) = (200.0, 30.0, 16.0);
    if let Content::Nomenclature(n) = &mut street.content {
        n.model = NomenclatureModel::Wall;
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
        (b.width, b.height, b.letter) = (244.0, 40.0, 20.0);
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

    for (name, doc) in [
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
        std::fs::write(format!("examples/{name}.rotulo"), doc.to_json())?;
        std::fs::write(format!("examples/{name}.svg"), svg::to_svg(&scene, 4.0, name))?;
        std::fs::write(format!("examples/{name}.dwg"), dwg::to_dwg(&scene)?)?;
    }
    Ok(())
}
