use std::collections::{HashMap, HashSet};
use wgpu::util::DeviceExt;

use crate::{
    assets::{AssetId, AssetStorage, MaterialAsset, ShaderAsset, TextureAsset, TextureFilter, TextureWrap},
    renderer::gpu_storage::{
        shader::GpuShader,
        texture::{GpuTexture, TEX_SIZE},
    },
};

pub struct GpuMaterial {
    pub shader_key: Option<AssetId<ShaderAsset>>,
    pub shader_revision: u64,
    pub tex_keys: Vec<Option<AssetId<TextureAsset>>>,
    pub props_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
}

impl GpuMaterial {
    pub fn prepare_all(
        cache: &mut HashMap<AssetId<MaterialAsset>, GpuMaterial>,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        material_layout: &wgpu::BindGroupLayout,
        samplers: &HashMap<(TextureFilter, TextureWrap), wgpu::Sampler>,
        shaders: &HashMap<AssetId<ShaderAsset>, GpuShader>,
        textures: &HashMap<AssetId<TextureAsset>, GpuTexture>,
        dirty_textures: &HashSet<AssetId<TextureAsset>>,
        assets: &mut AssetStorage,
    ) {
        let mut active_keys = HashSet::new();

        for asset in &assets.materials {
            let mut inst = asset.borrow_mut();
            let key = inst.id;
            active_keys.insert(key);

            let mat = &mut inst.data;
            mat.sync_with_shader(assets);

            let mut bind_group_dirty = false;
            mat.shader.sync(|_| bind_group_dirty = true);
            mat.textures.sync(|_| bind_group_dirty = true);

            let mut props_dirty = false;
            mat.properties.sync(|_| props_dirty = true);

            let shader_key = mat.shader.get().id;
            let shader_rev = shader_key
                .and_then(|k| shaders.get(&k))
                .map_or(0, |s| s.revision);
            let tex_keys: Vec<Option<AssetId<TextureAsset>>> =
                mat.textures.get().iter().map(|slot| slot.texture.id).collect();

            let any_tex_dirty = tex_keys
                .iter()
                .flatten()
                .any(|tk| dirty_textures.contains(tk));

            let needs_rebuild = match cache.get(&key) {
                None => true,
                Some(cached) => {
                    bind_group_dirty
                        || any_tex_dirty
                        || cached.shader_key != shader_key
                        || cached.shader_revision != shader_rev
                        || cached.tex_keys != tex_keys
                }
            };

            if needs_rebuild {
                let props_bytes = mat.pack_properties();
                let props_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Material Props UB"),
                    contents: &props_bytes,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                });

                let layers: Vec<Option<&[u8]>> = if tex_keys.is_empty() {
                    vec![None]
                } else {
                    tex_keys
                        .iter()
                        .map(|tk| tk.and_then(|k| textures.get(&k)).map(|t| t.pixels.as_slice()))
                        .collect()
                };
                let tex_view = Self::build_texture_array(device, queue, &layers);

                let (filter, wrap) = tex_keys
                    .iter()
                    .flatten()
                    .find_map(|k| textures.get(k))
                    .map(|t| (t.filter, t.wrap))
                    .unwrap_or((TextureFilter::Linear, TextureWrap::Repeat));

                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Material BG"),
                    layout: material_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: props_buffer.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(&tex_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&samplers[&(filter, wrap)]),
                        },
                    ],
                });

                cache.insert(
                    key,
                    GpuMaterial {
                        shader_key,
                        shader_revision: shader_rev,
                        tex_keys,
                        props_buffer,
                        bind_group,
                    },
                );
            } else if props_dirty {
                if let Some(gpu_mat) = cache.get(&key) {
                    queue.write_buffer(&gpu_mat.props_buffer, 0, &mat.pack_properties());
                }
            }
        }

        cache.retain(|k, _| active_keys.contains(k));
    }

    pub fn build_texture_array(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layers: &[Option<&[u8]>],
    ) -> wgpu::TextureView {
        let count = layers.len() as u32;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Material Texture Array"),
            size: wgpu::Extent3d {
                width: TEX_SIZE,
                height: TEX_SIZE,
                depth_or_array_layers: count,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        let mut fallback: Option<Vec<u8>> = None;

        for (i, layer) in layers.iter().enumerate() {
            let pixels: &[u8] = match layer {
                Some(data) => data,
                None => fallback.get_or_insert_with(GpuTexture::magenta_pixels),
            };

            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: 0, y: 0, z: i as u32 },
                    aspect: wgpu::TextureAspect::All,
                },
                pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * TEX_SIZE),
                    rows_per_image: Some(TEX_SIZE),
                },
                wgpu::Extent3d {
                    width: TEX_SIZE,
                    height: TEX_SIZE,
                    depth_or_array_layers: 1,
                },
            );
        }

        texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        })
    }
}