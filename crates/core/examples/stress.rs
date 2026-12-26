//! Street name stress test of `docs/prueba-de-estres.md`.
use senalero_core::*;

const FULL: &str = "Misión de Santa María de Jesús Sacramentado Venegas de la Torre";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use NomenclatureModel::{Elevated, Post, Wall};
    let long = ("Circuito", "Fraccionamiento Misión de Santa Lucía", "Delegación Mujeres Ilustres");
    let fracc = ("Circuito", "Fracc. Misión de Santa Lucía", "Delegación Mujeres Ilustres");
    let short = ("Cto.", "Fracc. Misión de Sta. Lucía", "Del. Mujeres Ilustres");
    let cases = [
        ("1-sin-cambios", Post, (90.0, 40.0, 10.0), long, FULL),
        ("2-poste-90x40", Post, (90.0, 40.0, 10.0), fracc, "Misión Santa María|de Jesús Venegas"),
        ("3-poste-80x35", Post, (80.0, 35.0, 8.0), fracc, "Misión Santa María|de Jesús Venegas"),
        ("4-muro-70x30", Wall, (70.0, 30.0, 7.0), short, "Misión Santa|María Venegas"),
        ("5-elevada-360x45", Elevated, (360.0, 45.0, 20.0), ("", "", ""), "Misión Santa María Venegas"),
    ];
    let mut boards = Vec::new();
    for (file, model, (width, height, letter), (kind, neighborhood, delegation), name) in cases {
        let mut board = Board::nomenclature();
        (board.width, board.height, board.letter) = (width, height, letter);
        if let Content::Nomenclature(n) = &mut board.content {
            n.model = model;
            n.street_type = kind.into();
            n.name = name.into();
            n.neighborhood = neighborhood.into();
            n.postal_code = if neighborhood.is_empty() { String::new() } else { "20299".into() };
            n.delegation = delegation.into();
        }
        let scene = layout(&Document { boards: vec![board.clone()], gap: 2.0 });
        println!("{file}: {} warnings", scene.warnings.len());
        std::fs::write(format!("docs/img/{file}.svg"), svg::to_svg(&scene, 10.0, file))?;
        boards.push(board);
    }
    std::fs::write("examples/stress.senalero", Document { boards, gap: 4.0 }.to_json())?;
    Ok(())
}
