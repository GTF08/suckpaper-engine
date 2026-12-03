use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use suck_engine_derive::Inspect;

use crate::{
    assets::{Asset, AssetKind, AssetStorage},
    structs::{Dirty, MeshData},
};

#[derive(Default, Serialize, Deserialize, Inspect)]
pub struct MeshAsset {
    #[inspect(ext = "obj")]
    pub file_path: Dirty<Option<PathBuf>>,
    #[serde(skip)]
    #[inspect(skip)]
    pub data: MeshData,
}

impl AssetKind for MeshAsset {
    fn all(assets: &AssetStorage) -> &[Asset<Self>] {
        &assets.meshes
    }
}