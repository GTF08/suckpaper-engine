use suck_engine_derive::Inspect;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Inspect)]
pub enum LightKind {
    Directional,
    Point {
        #[inspect(range = 0.1..=500.0)]
        range: f32,
    },
    Spot {
        #[inspect(range = 0.1..=500.0)]
        range: f32,
        #[inspect(range = 1.0..=90.0)]
        angle_deg: f32,
    },
}

impl Default for LightKind {
    fn default() -> Self {
        Self::Directional
    }
}

#[derive(Serialize, Deserialize, Inspect)]
pub struct LightComponent {
    pub kind: LightKind,
    pub color: [f32; 3],
    #[inspect(range = 0.0..=20.0)]
    pub intensity: f32,
}

impl Default for LightComponent {
    fn default() -> Self {
        Self {
            kind: LightKind::Directional,
            color: [1.0, 0.96, 0.88],
            intensity: 2.5,
        }
    }
}