use std::{path::PathBuf};
use serde::{Deserialize, Serialize};
use suck_engine_derive::Inspect;

use crate::{assets::{Asset, AssetKind, AssetStorage}, structs::Dirty};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Hash, Inspect)]
pub enum TextureFilter {
    #[default]
    Linear,
    Nearest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize, Inspect)]
pub enum TextureWrap {
    #[default]
    Repeat,
    Clamp,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Inspect)]
pub struct TextureParams {
    #[inspect(ext = "png,jpg,jpeg")]
    pub file_path: Option<PathBuf>,
    pub filter: TextureFilter,
    pub wrap: TextureWrap,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Inspect)]
#[inspect(transparent)]
pub struct TextureAsset {
    #[serde(flatten)]
    pub params: Dirty<TextureParams>,
}

impl TextureAsset {
    pub fn new(file_path: Option<PathBuf>) -> Self {
        Self {
            params: Dirty::new(TextureParams {
                file_path,
                filter: TextureFilter::Linear,
                wrap: TextureWrap::Repeat,
            }),
        }
    }
}

impl AssetKind for TextureAsset {
    const EXT: &'static str = "tex";
    const DEFAULT_NAME: &'static str = "texture";
    fn all(assets: &AssetStorage) -> &[Asset<Self>] { &assets.textures }
    fn all_mut(assets: &mut AssetStorage) -> &mut Vec<Asset<Self>> { &mut assets.textures }
}