//! A document is a vertical assembly of boards, which covers compound signs.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Arrow {
    None,
    Up,
    Left,
    Right,
    UpLeft,
    UpRight,
    UTurnLeft,
    UTurnRight,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shield {
    pub number: String,
    /// Small letter under the number, e.g. "D" for toll roads.
    pub suffix: String,
    pub side: Side,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DestinationLine {
    pub text: String,
    pub arrow: Arrow,
    pub arrow_side: Side,
    pub shield: Option<Shield>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NomenclatureModel {
    /// Low sign on its own post.
    Post,
    /// Low sign fixed to a building.
    Wall,
    /// Elevated sign on a traffic signal pole or mast.
    Elevated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Black panel with borough and traffic direction.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DirectionPanel {
    pub area: String,
    pub arrow: Arrow,
    pub side: Side,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Nomenclature {
    pub model: NomenclatureModel,
    pub street_type: String,
    pub name: String,
    pub neighborhood: String,
    pub postal_code: String,
    /// Aguascalientes: shown in a corner only when there is no direction panel.
    pub delegation: String,
    pub delegation_corner: Corner,
    pub panel: Option<DirectionPanel>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Content {
    /// SID
    Destination { lines: Vec<DestinationLine> },
    /// SII street name sign
    Nomenclature(Nomenclature),
    /// SP: diamond, with an optional additional plate.
    Preventive { arrow: Arrow, pictogram: Option<String>, plate: String },
    /// SIS / SII services
    Service { pictogram: Option<String>, arrow: Arrow, plate: String },
    /// SIT
    Tourist { pictogram: Option<String>, arrow: Arrow, plate: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Board {
    /// Width and height in cm. Square signs use the width as their side.
    pub width: f32,
    pub height: f32,
    /// Capital letter height in cm.
    pub letter: f32,
    pub visible: bool,
    pub content: Content,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    pub boards: Vec<Board>,
    /// Vertical gap between boards, cm.
    pub gap: f32,
}

/// Standard sizes (width, height, letter height) from NOM-034 Tables 21 to 28.
pub fn presets(content: &Content) -> Vec<(f32, f32, f32)> {
    match content {
        Content::Destination { lines } => {
            let n = lines.len().max(1) as f32;
            // Table 22 gives the height of one line; widths are free.
            vec![(178.0, 30.0 * n, 16.0), (239.0, 40.0 * n, 20.0), (300.0, 56.0 * n, 25.0)]
        }
        Content::Nomenclature(n) => match n.model {
            NomenclatureModel::Post => vec![(90.0, 40.0, 8.0), (80.0, 35.0, 7.0)],
            NomenclatureModel::Wall => vec![(70.0, 30.0, 7.5)],
            NomenclatureModel::Elevated => vec![(300.0, 45.0, 20.0), (360.0, 45.0, 20.0)],
        },
        _ => [30.0, 45.0, 61.0, 71.0, 86.0, 117.0].map(|s| (s, s, s / 8.0)).to_vec(),
    }
}

impl Board {
    pub fn new(content: Content) -> Self {
        let all = presets(&content);
        let pick = match content {
            Content::Destination { .. } => 1,
            Content::Nomenclature(_) => 0,
            _ => 3,
        };
        let (width, height, letter) = all[pick.min(all.len() - 1)];
        Board { width, height, letter, visible: true, content }
    }

    pub fn destination(text: &str) -> Self {
        Self::new(Content::Destination {
            lines: vec![DestinationLine {
                text: text.into(),
                arrow: Arrow::Up,
                arrow_side: Side::Right,
                shield: None,
            }],
        })
    }

    pub fn nomenclature() -> Self {
        Self::new(Content::Nomenclature(Nomenclature {
            model: NomenclatureModel::Post,
            street_type: "Avenida".into(),
            name: "Francisco I. Madero".into(),
            neighborhood: "Zona Centro".into(),
            postal_code: "20000".into(),
            delegation: "Delegación Morelos".into(),
            delegation_corner: Corner::TopRight,
            panel: None,
        }))
    }

    pub fn preventive() -> Self {
        Self::new(Content::Preventive { arrow: Arrow::UTurnLeft, pictogram: None, plate: String::new() })
    }

    pub fn service() -> Self {
        Self::new(Content::Service { pictogram: None, arrow: Arrow::None, plate: "1 km".into() })
    }

    pub fn tourist() -> Self {
        Self::new(Content::Tourist { pictogram: None, arrow: Arrow::Right, plate: String::new() })
    }
}

impl Default for Document {
    fn default() -> Self {
        Document { boards: vec![Board::destination("Aguascalientes")], gap: 2.0 }
    }
}

impl Document {
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("plain data serializes")
    }

    pub fn from_json(s: &str) -> Result<Self, String> {
        let d: Self = serde_json::from_str(s).map_err(|e| e.to_string())?;
        let ok = |v: f32| v.is_finite() && v > 0.0 && v <= 2000.0;
        if d.boards.iter().any(|b| !ok(b.width) || !ok(b.height) || !ok(b.letter)) {
            return Err("invalid dimensions".into());
        }
        Ok(d)
    }
}
