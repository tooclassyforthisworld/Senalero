//! Gantry signs (SID-15 "puente"): Figure III.4-31 of the Manual, and the same
//! structures with two-line destinations and turning arrows.
use senalero_core::*;

fn board(stage: GantryStage, text: &str, (w, h, l): (f32, f32, f32), arrow: Arrow, side: Side, shield: Option<Side>) -> Board {
    let mut b = Board::gantry(stage, text);
    (b.width, b.height, b.letter) = (w, h, l);
    if let Content::Gantry(g) = &mut b.content {
        g.arrow = arrow;
        g.arrow_side = side;
        g.shield = shield.map(|s| Shield::new(ShieldKind::Federal, "45", "", s));
    }
    b
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use Arrow::{Left, Up, UpRight};
    use GantryStage::*;
    use Side::{Left as L, Right as R};
    let (s, m, w) = ((305.0, 152.0, 30.0), (366.0, 152.0, 30.0), (488.0, 152.0, 30.0));
    let figure = Document {
        boards: vec![
            board(Decision, "Juriquilla", m, Up, L, None),
            board(Decision, "B. Quintana Nte.", w, Up, L, None),
            board(Decision, "Celaya", s, UpRight, R, Some(R)),
            board(Advance, "Juriquilla", s, Up, L, None),
            board(Advance, "B. Quintana Nte.", m, Up, L, None),
            board(Advance, "Celaya", s, Up, L, Some(L)),
        ],
        gap: 2.0,
    };
    let two_lines = Document {
        boards: vec![
            board(Decision, "San Francisco|de los Romo", m, Left, L, None),
            board(Decision, "Aguascalientes", w, Up, L, None),
            board(Decision, "Jesús María", m, UpRight, R, Some(R)),
            board(Advance, "San Francisco|de los Romo", m, Up, L, None),
            board(Advance, "Aguascalientes", w, Up, L, None),
            board(Advance, "Jesús|María", m, Up, L, Some(L)),
        ],
        gap: 2.0,
    };
    std::fs::create_dir_all("examples")?;
    std::fs::create_dir_all("help/img")?;
    for (name, help, doc) in [("gantry", "gantry-1", figure), ("gantry-two-lines", "gantry-2", two_lines)] {
        let scene = layout(&doc);
        std::fs::write(format!("help/img/{help}.svg"), svg::to_svg(&scene, 1.0, name))?;
        for w in &scene.warnings {
            println!("{name}: {w:?}");
        }
        std::fs::write(format!("examples/{name}.senalero"), doc.to_json())?;
        std::fs::write(format!("examples/{name}.svg"), svg::to_svg(&scene, 2.0, name))?;
        std::fs::write(format!("examples/{name}.dwg"), dwg::to_dwg(&scene)?)?;
    }
    Ok(())
}
