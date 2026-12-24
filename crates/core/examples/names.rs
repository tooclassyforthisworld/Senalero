//! Street name signs with women's names, in one and two lines: the sheets of
//! the help pages (`help/img/`) and `examples/women.senalero`.
use senalero_core::color::SignColor;
use senalero_core::geom::Path;
use senalero_core::layout::Shape;
use senalero_core::*;

const NAMES: [&str; 29] = [
    "Rita Guerrero", "Adela Salazar", "Benita Galeana", "Elvia|Carrillo Puerto", "Remedios Varo",
    "Rosario Castellanos", "Adela Velarde", "Valentina Ramírez Avitia", "Matilde Montoya",
    "Elena Garro", "Margarita Magón", "Leonora Carrington", "Rosa Luxemburgo", "Chavela Vargas",
    "Pita Amor", "Roberta Avendaño", "Gertrudis Bocanegra", "Amparo Ochoa", "Leona Vicario",
    "Josefa Ortiz", "Emma Goldman", "Margarita Neri", "Mercedes Sosa", "Ana María Rico Galán",
    "Nina Simone", "Clara Zetkin", "Aretha Franklin", "Dolores Ibárruri La Pasionaria",
    "Federica Montseny",
];

fn sign(name: &str, lines: NameLines) -> Document {
    let mut board = Board::nomenclature();
    if let Content::Nomenclature(n) = &mut board.content {
        n.street_type = "Calle".into();
        n.name = name.into();
        n.name_lines = lines;
    }
    Document { boards: vec![board], gap: 2.0 }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const GAP: f32 = 4.0;
    for (page, names) in NAMES.chunks(10).enumerate() {
        let mut sheet = Scene::default();
        (sheet.width, sheet.height) = (2.0 * 90.0 + 3.0 * GAP, names.len() as f32 * (40.0 + GAP) + GAP);
        sheet.shapes.push(Shape {
            path: Path::rounded_rect(0.0, 0.0, sheet.width, sheet.height, 0.0),
            color: SignColor::Gray,
        });
        for (row, name) in names.iter().enumerate() {
            for (column, lines) in [NameLines::One, NameLines::Two].into_iter().enumerate() {
                let scene = layout(&sign(name, lines));
                let (x, y) = (GAP + column as f32 * (90.0 + GAP), GAP + row as f32 * (40.0 + GAP));
                sheet.shapes.extend(scene.shapes.into_iter().map(|s| Shape {
                    path: s.path.transform([1.0, 0.0, 0.0, 1.0, x, y]),
                    color: s.color,
                }));
                let warn = if scene.warnings.is_empty() { "ok" } else { "below minimum" };
                println!("{name}\t{lines:?}\t{warn}");
            }
        }
        let title = format!("Street name signs {}", page + 1);
        std::fs::write(format!("help/img/names-{}.svg", page + 1), svg::to_svg(&sheet, 4.0, &title))?;
    }
    let boards = NAMES.iter().flat_map(|n| sign(n, NameLines::Auto).boards).collect();
    std::fs::write("examples/women.senalero", Document { boards, gap: 4.0 }.to_json())?;
    Ok(())
}
