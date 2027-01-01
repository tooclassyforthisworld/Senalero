//! Signs of the website tutorial: the layouts of Figures III.4-45 and III.4-46
//! of the national Manual, with destinations of the Bajío.
use senalero_core::*;

const DIR: &str = "docs/tutoriales/senales-en-puente";

/// One lane: destination and the arrow of the decision board.
type Lane = (&'static str, Arrow);

fn gantry(stage: GantryStage, lanes: [Lane; 3]) -> Vec<Board> {
    lanes
        .into_iter()
        .map(|(name, arrow)| {
            let mut b = Board::gantry(stage, name);
            (b.width, b.height, b.letter) = (366.0, 152.0, 30.0);
            if let Content::Gantry(g) = &mut b.content {
                g.arrow = arrow;
                if matches!(arrow, Arrow::Right | Arrow::UpRight) {
                    g.arrow_side = Side::Right;
                }
            }
            b
        })
        .collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use Arrow::{Left as L, Right as R, Up as U, UpRight as X};
    use GantryStage::{Advance, Decision};

    // Figure III.4-45: westward from Querétaro, every exit on the right.
    let (cel, sal, ira, sil) = ("Celaya", "Salamanca", "Irapuato", "Silao");
    let (leo, lag, ags) = ("León", "Lagos de Moreno", "Aguascalientes");
    let highway = [
        (Decision, [(ira, U), (sal, U), (cel, X)]),
        (Advance, [(sil, U), (ira, U), (sal, U)]),
        (Decision, [(sil, U), (ira, U), (sal, X)]),
        (Advance, [(leo, U), (sil, U), (ira, U)]),
        (Decision, [(leo, U), (sil, U), (ira, X)]),
        (Advance, [(lag, U), (leo, U), (sil, U)]),
        (Decision, [(lag, U), (leo, U), (sil, X)]),
        (Advance, [(ags, U), (lag, U), (leo, U)]),
    ];
    // Figure III.4-46: northward from Aguascalientes, turns to both sides.
    let (jm, asi, sjg, tep) = ("Jesús María", "Asientos", "San José de Gracia", "Tepezalá");
    let (rin, cos, zac) = ("Rincón de Romos", "Cosío", "Zacatecas");
    let turns = [
        (Decision, [(jm, L), (sjg, U), (asi, U)]),
        (Advance, [(sjg, U), (tep, U), (asi, U)]),
        (Decision, [(sjg, U), (tep, U), (asi, R)]),
        (Advance, [(sjg, U), (rin, U), (tep, U)]),
        (Decision, [(sjg, L), (rin, U), (tep, U)]),
        (Advance, [(rin, U), (cos, U), (tep, U)]),
        (Decision, [(rin, U), (cos, U), (tep, R)]),
        (Advance, [(rin, U), (zac, U), (cos, U)]),
    ];
    for (name, gantries) in [("autopista", highway), ("giros", turns)] {
        let mut all = vec![];
        // Travel order, numbered from the first gantry the driver meets.
        for (i, (stage, lanes)) in gantries.into_iter().enumerate() {
            let boards = gantry(stage, lanes);
            let scene = layout(&Document { boards: boards.clone(), gap: 2.0 });
            for w in &scene.warnings {
                println!("{name} {}: {w:?}", i + 1);
            }
            std::fs::write(format!("{DIR}/img/{name}-{}.svg", i + 1), svg::to_svg(&scene, 1.0, name))?;
            all.extend(boards);
        }
        // The list is shown top to bottom: the last gantry goes first.
        let rows: Vec<Board> = all.chunks(3).rev().flatten().cloned().collect();
        let doc = Document { boards: rows, gap: 2.0 };
        std::fs::write(format!("{DIR}/archivos/{name}.senalero"), doc.to_json())?;
        std::fs::write(format!("{DIR}/archivos/{name}.dwg"), dwg::to_dwg(&layout(&doc))?)?;
    }
    shields()?;
    Ok(())
}

/// The figures of the section on route shields.
fn shields() -> Result<(), Box<dyn std::error::Error>> {
    use GantryStage::{Advance, Decision};
    use ShieldKind::{Federal, Rural, State};
    let row = |stage, lanes: [Lane; 3], marks: [(ShieldKind, &str, &str, Side); 3]| {
        let mut boards = gantry(stage, lanes);
        for (b, (kind, number, suffix, side)) in boards.iter_mut().zip(marks) {
            if let Content::Gantry(g) = &mut b.content {
                let mut shield = Shield::new(kind, number, suffix, side);
                shield.state = "AGS".into();
                g.shield = Some(shield);
            }
        }
        boards
    };
    let lanes = [("Irapuato", Arrow::Up), ("Salamanca", Arrow::Up), ("Celaya", Arrow::UpRight)];
    let toll = (Federal, "45", "D", Side::Left);
    let mut corridor = row(Decision, lanes, [toll, toll, (Federal, "45", "", Side::Right)]);
    corridor.extend(row(Advance, lanes, [toll, toll, (Federal, "45", "", Side::Left)]));
    // Sample numbers: they only show the shape of each shield.
    let kinds = row(
        Advance,
        [("Federal", Arrow::Up), ("Estatal", Arrow::Up), ("Rural", Arrow::Up)],
        [(Federal, "45", "", Side::Left), (State, "70", "", Side::Left), (Rural, "12", "", Side::Left)],
    );
    for (name, boards) in [("escudos", corridor), ("tipos-de-escudo", kinds)] {
        let scene = layout(&Document { boards, gap: 2.0 });
        for w in &scene.warnings {
            println!("{name}: {w:?}");
        }
        std::fs::write(format!("{DIR}/img/{name}.svg"), svg::to_svg(&scene, 1.0, name))?;
    }
    Ok(())
}
