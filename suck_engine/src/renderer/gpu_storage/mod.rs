pub mod texture;
pub mod shader;
pub mod material;

use std::collections::HashMap;
use wgpu::util::DeviceExt;

use crate::{
    assets::{AssetId, AssetStorage, MaterialAsset, ShaderAsset, TextureAsset, TextureFilter, TextureWrap, shader::BlendMode}, project::Project, renderer::gpu_storage::{material::GpuMaterial, shader::GpuShader, texture::GpuTexture},
};

const ERROR_WGSL: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders/error.wgsl"));

pub struct GpuStorage {
    pub material_layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    color_format: wgpu::TextureFormat,
    samplers: HashMap<(TextureFilter, TextureWrap), wgpu::Sampler>,
    error_pipeline: wgpu::RenderPipeline,
    error_bind_group: wgpu::BindGroup,
    textures: HashMap<AssetId<TextureAsset>, GpuTexture>,
    shaders: HashMap<AssetId<ShaderAsset>, GpuShader>,
    materials: HashMap<AssetId<MaterialAsset>, GpuMaterial>,
}

impl GpuStorage {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        color_format: wgpu::TextureFormat,
        frame_layout: &wgpu::BindGroupLayout,
        model_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let material_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Material Bind Group Layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Standard Pipeline Layout"),
            bind_group_layouts: &[Some(frame_layout), Some(&material_layout), Some(model_layout)],
            immediate_size: 0,
        });

        let mut samplers = HashMap::new();
        for filter in [TextureFilter::Linear, TextureFilter::Nearest] {
            for wrap in [TextureWrap::Repeat, TextureWrap::Clamp] {
                let wgpu_filter = match filter {
                    TextureFilter::Linear => wgpu::FilterMode::Linear,
                    TextureFilter::Nearest => wgpu::FilterMode::Nearest,
                };
                let wgpu_wrap = match wrap {
                    TextureWrap::Repeat => wgpu::AddressMode::Repeat,
                    TextureWrap::Clamp => wgpu::AddressMode::ClampToEdge,
                };
                let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
                    label: Some("Material Sampler"),
                    address_mode_u: wgpu_wrap,
                    address_mode_v: wgpu_wrap,
                    mag_filter: wgpu_filter,
                    min_filter: wgpu_filter,
                    ..Default::default()
                });
                samplers.insert((filter, wrap), sampler);
            }
        }

        let error_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("error.wgsl"),
            source: wgpu::ShaderSource::Wgsl(ERROR_WGSL.into()),
        });
        let error_pipeline =
            GpuShader::build_pipeline(device, color_format, &pipeline_layout, &error_module, BlendMode::Opaque).unwrap();

        let error_props = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Error Props UB"),
            contents: &[0u8; 16],
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let error_tex_view = GpuMaterial::build_texture_array(device, queue, &[None]);
        let error_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Error Material BG"),
            layout: &material_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: error_props.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&error_tex_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(
                        &samplers[&(TextureFilter::Linear, TextureWrap::Repeat)],
                    ),
                },
            ],
        });

        Self {
            material_layout,
            pipeline_layout,
            color_format,
            samplers,
            error_pipeline,
            error_bind_group,
            textures: HashMap::new(),
            shaders: HashMap::new(),
            materials: HashMap::new(),
        }
    }

    pub fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, proj: &mut Project) {
        let dirty_textures = GpuTexture::prepare_all(&mut self.textures, &mut proj.assets);
        GpuShader::prepare_all(
            &mut self.shaders,
            device,
            self.color_format,
            &self.pipeline_layout,
            proj,
        );
        GpuMaterial::prepare_all(
            &mut self.materials,
            device,
            queue,
            &self.material_layout,
            &self.samplers,
            &self.shaders,
            &self.textures,
            &dirty_textures,
            &mut proj.assets,
        );
    }

    /// Возвращает `(pipeline, bind_group)` для материала или встроенный `ErrorMaterial`
     pub fn resolve(
        &self,
        material_key: Option<AssetId<MaterialAsset>>,
    ) -> (&wgpu::RenderPipeline, &wgpu::BindGroup) {
        if let Some(mat) = material_key.and_then(|k| self.materials.get(&k)) {
            if let Some(pipeline) = mat
                .shader_key
                .and_then(|k| self.shaders.get(&k))
                .and_then(|s| s.pipeline.as_ref())
            {
                return (pipeline, &mat.bind_group);
            }
        }
        (&self.error_pipeline, &self.error_bind_group)
    }

    pub fn blend_mode(&self, material_key: Option<AssetId<MaterialAsset>>) -> BlendMode {
        material_key
            .and_then(|mk| self.materials.get(&mk))
            .and_then(|m| m.shader_key)
            .and_then(|sk| self.shaders.get(&sk))
            .map_or(BlendMode::Opaque, |s| s.blend_mode)
    }
}