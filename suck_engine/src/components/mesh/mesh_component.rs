use serde::{Deserialize, Serialize};
use suck_engine_derive::Inspect;

use crate::{
    assets::{AssetRef, AssetStorage, MaterialAsset, MeshAsset}, 
    components::mesh::MeshRenderView
};



#[derive(Default, Serialize, Deserialize, Inspect)]
pub struct MeshComponent {
    pub mesh: AssetRef<MeshAsset>,
    pub material: AssetRef<MaterialAsset>,
}

impl MeshComponent {
    pub fn as_render_view<'a>(&'a self, assets: &'a AssetStorage) -> Option<MeshRenderView<'a>> {
        let mesh_asset = self.mesh.get(assets)?;
        // Возвращаем ссылку только если меш загружен; для простоты пока берём через borrow ниже
        None
    }
}