use std::collections::{HashMap, HashSet};
use image::imageops::FilterType;

use crate::assets::{AssetId, AssetStorage, TextureAsset, TextureFilter, TextureWrap};

pub const TEX_SIZE: u32 = 512;

pub struct GpuTexture {
    pub pixels: Vec<u8>,
    pub filter: TextureFilter,
    pub wrap: TextureWrap,
}

impl GpuTexture {
    pub fn magenta_pixels() -> Vec<u8> {
        [255u8, 0, 255, 255].repeat((TEX_SIZE * TEX_SIZE) as usize)
    }

    pub fn prepare_all(
        cache: &mut HashMap<AssetId<TextureAsset>, GpuTexture>,
        assets: &mut AssetStorage,
    ) -> HashSet<AssetId<TextureAsset>> {
        let mut active_keys = HashSet::new();
        let mut dirty_keys = HashSet::new();

        for asset in &assets.textures {
            let mut inst = asset.borrow_mut();
            let key = inst.id;
            active_keys.insert(key);

            if !cache.contains_key(&key) {
                inst.data.params.mark_dirty();
            }

            inst.data.params.sync(|params| {
                let pixels = params
                    .file_path
                    .as_ref()
                    .and_then(|p| image::open(p).ok())
                    .map(|img| {
                        img.resize_exact(TEX_SIZE, TEX_SIZE, FilterType::Triangle)
                            .to_rgba8()
                            .into_raw()
                    })
                    .unwrap_or_else(Self::magenta_pixels);

                cache.insert(
                    key,
                    GpuTexture {
                        pixels,
                        filter: params.filter,
                        wrap: params.wrap,
                    },
                );
                dirty_keys.insert(key);
            });
        }

        cache.retain(|k, _| active_keys.contains(k));
        dirty_keys
    }
}