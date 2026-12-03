use suck_engine_derive::Inspect;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Inspect)]
pub struct CameraComponent {
    #[inspect(range = 20.0..=110.0)]
    pub fov: f32,
}


impl Default for CameraComponent {
    fn default() -> Self {
        Self { fov: 60.0 }
    }
}
