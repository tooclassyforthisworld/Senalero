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

/// Route shield family (SII-7 federal, SII-9 state, SII-10 rural road,
/// SII-16 independent cycle route).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShieldKind {
    #[default]
    Federal,
    State,
    Rural,
    Cycle,
}

/// State abbreviations, Manual Table III.4-9.
pub const STATES: [&str; 32] = [
    "AGS", "BC", "BCS", "CAM", "COAH", "COL", "CHIS", "CHIH", "DGO", "CDMX", "GTO", "GRO", "HGO",
    "JAL", "MEX", "MICH", "MOR", "NAY", "NL", "OAX", "PUE", "QRO", "QROO", "SLP", "SIN", "SON",
    "TAB", "TAM", "TLAX", "VER", "YUC", "ZAC",
];

fn default_state() -> String {
    STATES[0].into()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shield {
    #[serde(default)]
    pub kind: ShieldKind,
    /// Abbreviation shown on state shields.
    #[serde(default = "default_state")]
    pub state: String,
    pub number: String,
    /// Small letter under the number, e.g. "D" for toll roads.
    pub suffix: String,
    pub side: Side,
}

impl Shield {
    pub fn new(kind: ShieldKind, number: &str, suffix: &str, side: Side) -> Self {
        Shield { kind, state: default_state(), number: number.into(), suffix: suffix.into(), side }
    }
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

/// Lines of the street name on low signs. A `|` in the name sets the break.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NameLines {
    /// Two lines only when that gives a larger letter.
    #[default]
    Auto,
    One,
    Two,
}

/// SID-15 "puente": the two signs of a lane assignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GantryStage {
    /// Previa elevada: at least 200 m ahead, a down arrow over the lane.
    Advance,
    /// Decisiva elevada: at the fork, straight or turning arrows.
    Decision,
}

/// One board of a gantry sign, hung over one lane. Consecutive boards of the
/// same stage hang side by side, in list order from left to right.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Gantry {
    pub stage: GantryStage,
    /// Destination; `|` sets the line breaks (up to three lines).
    pub text: String,
    #[serde(default)]
    pub name_lines: NameLines,
    /// Direction on decision boards; advance boards always point down.
    pub arrow: Arrow,
    pub arrow_side: Side,
    pub shield: Option<Shield>,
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
    #[serde(default)]
    pub name_lines: NameLines,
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
    /// SID-15 Puente previo and decisivo
    Gantry(Gantry),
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
    /// Sign for a cycle route: defaults to the regular weight.
    #[serde(default)]
    pub cycle_route: bool,
    /// Explicit weight choice; `None` follows the kind of sign.
    #[serde(default)]
    pub bold: Option<bool>,
    pub content: Content,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    pub boards: Vec<Board>,
    /// Vertical gap between boards, cm.
    pub gap: f32,
}

/// Standard sizes (width, height, letter height) from the Manual: Tables
/// III.2-1, III.4-2, III.4-8, III.4-10, III.4-11 and III.5-1.
pub fn presets(content: &Content) -> Vec<(f32, f32, f32)> {
    match content {
        Content::Destination { lines } => {
            let n = lines.len().max(1) as f32;
            // Low boards are one per line; elevated sizes are whole boards.
            let low = [(147.0, 30.0, 16.0), (178.0, 30.0, 16.0), (178.0, 40.0, 20.0), (239.0, 40.0, 20.0), (239.0, 56.0, 25.0), (300.0, 56.0, 25.0)];
            low.iter()
                .map(|&(w, h, l)| (w, h * n, l))
                .chain([(244.0, 122.0, 26.0), (366.0, 152.0, 30.0), (488.0, 244.0, 35.0)])
                .collect()
        }
        // Heights of Table III.4-11; lengths of Table III.4-11.1.
        Content::Gantry(_) => vec![
            (244.0, 122.0, 26.0),
            (305.0, 122.0, 26.0),
            (366.0, 122.0, 26.0),
            (244.0, 152.0, 30.0),
            (305.0, 152.0, 30.0),
            (366.0, 152.0, 30.0),
            (488.0, 152.0, 30.0),
            (366.0, 244.0, 35.0),
            (488.0, 244.0, 35.0),
        ],
        Content::Nomenclature(n) => match n.model {
            NomenclatureModel::Post => vec![(90.0, 40.0, 10.0), (80.0, 35.0, 8.0)],
            NomenclatureModel::Wall => vec![(70.0, 30.0, 7.0)],
            NomenclatureModel::Elevated => vec![(300.0, 45.0, 20.0), (360.0, 45.0, 20.0)],
        },
        _ => [30.0, 45.0, 61.0, 71.0, 86.0, 117.0].map(|s| (s, s, s / 8.0)).to_vec(),
    }
}

impl Board {
    pub fn new(content: Content) -> Self {
        let all = presets(&content);
        let pick = match content {
            Content::Destination { .. } => 3,
            Content::Gantry(_) => 4,
            Content::Nomenclature(_) => 0,
            _ => 3,
        };
        let (width, height, letter) = all[pick.min(all.len() - 1)];
        Board { width, height, letter, visible: true, cycle_route: false, bold: None, content }
    }

    /// Series 1 to 3 (bold) for every sign except street names and cycle
    /// routes, which use Series 4 unless the person says otherwise.
    pub fn is_bold(&self) -> bool {
        let regular = self.cycle_route || matches!(self.content, Content::Nomenclature(_));
        self.bold.unwrap_or(!regular)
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

    /// Down arrows on advance boards; straight ahead on decision boards.
    pub fn gantry(stage: GantryStage, text: &str) -> Self {
        Self::new(Content::Gantry(Gantry {
            stage,
            text: text.into(),
            name_lines: NameLines::Auto,
            arrow: Arrow::Up,
            arrow_side: Side::Left,
            shield: None,
        }))
    }

    pub fn gantry_stage(&self) -> Option<GantryStage> {
        match &self.content {
            Content::Gantry(g) => Some(g.stage),
            _ => None,
        }
    }

    pub fn nomenclature() -> Self {
        Self::new(Content::Nomenclature(Nomenclature {
            model: NomenclatureModel::Post,
            street_type: "Avenida".into(),
            name: "Madero".into(),
            name_lines: NameLines::Auto,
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
    /// The boards that hang from the same gantry as board `i`: its run of
    /// consecutive gantry boards of the same stage.
    pub fn gantry_row(&self, i: usize) -> std::ops::Range<usize> {
        let Some(stage) = self.boards.get(i).and_then(Board::gantry_stage) else { return i..i };
        let same = |b: &&Board| b.gantry_stage() == Some(stage);
        let start = i - self.boards[..i].iter().rev().take_while(same).count();
        let end = i + self.boards[i..].iter().take_while(same).count();
        start..end
    }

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
