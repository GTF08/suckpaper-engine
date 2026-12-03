pub mod camera;
pub mod light;
pub mod mesh;

use std::sync::atomic::{AtomicU64, Ordering};

pub use camera::CameraComponent;
pub use light::{LightComponent, LightKind};
pub use mesh::procedural_mesh_component::ProceduralMeshComponent;

use strum::{EnumIter, IntoStaticStr, IntoEnumIterator};
use serde::{Serialize, Deserialize};
use suck_engine_derive::Inspect;

use crate::{assets::{AssetId, MaterialAsset}, structs::MeshData};

static NEXT_COMPONENT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ComponentId(pub u64);

impl ComponentId {
    pub fn next() -> Self {
        Self(NEXT_COMPONENT_ID.fetch_add(1, Ordering::Relaxed))
    }
}

impl Default for ComponentId {
    fn default() -> Self {
        Self::next()
    }
}

#[derive(Serialize, Deserialize, EnumIter, IntoStaticStr, Inspect)]
#[inspect(transparent)]
#[strum(serialize_all = "title_case")]
pub enum ComponentKind {
    Camera(CameraComponent),
    Light(LightComponent),
    ProceduralMesh(ProceduralMeshComponent),
}

impl ComponentKind {
    pub fn as_renderable_mesh_mut(&mut self) -> Option<&mut dyn RenderableMesh> {
        match self {
            ComponentKind::ProceduralMesh(mesh) => Some(mesh),
            _ => None,
        }
    }
}

#[derive(Serialize, Deserialize, Inspect)]
#[inspect(transparent)]
pub struct Component {
    #[serde(skip)]
    #[inspect(skip)]
    pub id: ComponentId,
    pub data: ComponentKind
}

impl Component {
    pub fn new(data: ComponentKind) -> Self {
        Self {
            id: ComponentId::next(),
            data,
        }
    }

    pub fn display_name(&self) -> &'static str {
        (&self.data).into()
    }

    pub fn draw_add_menu(ui: &mut egui::Ui) -> Option<Self> {
        for variant in ComponentKind::iter() {
            let name: &'static str = (&variant).into();
            if ui.button(name).clicked() {
                ui.close();
                return Some(Self::new(variant));
            }
        }
        None
    }
}

pub trait RenderableMesh {
    fn sync(&mut self) -> bool;
    fn mesh_data(&self) -> &MeshData;
    fn material(&self) -> Option<AssetId<MaterialAsset>>;
}