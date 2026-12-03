use std::{
    collections::{HashMap, HashSet}
};

use crate::{
    assets::{AssetId, ShaderAsset, shader::BlendMode}, project::Project, structs::vertex::Vertex,
};

pub struct GpuShader {
    pub pipeline: Option<wgpu::RenderPipeline>,
    pub revision: u64,
    pub blend_mode: BlendMode
}

impl GpuShader {
    pub fn build_pipeline(
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        pipeline_layout: &wgpu::PipelineLayout,
        shader_module: &wgpu::ShaderModule,
        blend_mode: BlendMode
    ) -> Option<wgpu::RenderPipeline> {
        let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);

        let (blend_state, depth_write) = match blend_mode {
            BlendMode::Opaque => (wgpu::BlendState::REPLACE, true),
            BlendMode::Translucent => (wgpu::BlendState::ALPHA_BLENDING, false),
        };

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Material Pipeline"),
            layout: Some(pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader_module,
                entry_point: Some("vs_main"),
                buffers: &[Some(Vertex::desc())],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: shader_module,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: Some(blend_state),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: Some(wgpu::Face::Back),
                front_face: wgpu::FrontFace::Ccw,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(depth_write),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });

        if let Some(err) = pollster::block_on(error_scope.pop()) {
            eprintln!("[Shader Compile Error]:\n{err}");
            return None;
        }

        Some(pipeline)
    }

    pub fn prepare_all(
        cache: &mut HashMap<AssetId<ShaderAsset>, GpuShader>,
        device: &wgpu::Device,
        color_format: wgpu::TextureFormat,
        pipeline_layout: &wgpu::PipelineLayout,
        proj: &Project,
    ) {
        let mut active_keys = HashSet::new();

        for shader in &proj.assets.shaders {
            let mut inst = shader.borrow_mut();
            let key = inst.id;

            let Some(abs_path) = proj.asset_abs_path(key) else { continue };
            let inst_name = proj.asset_filename(key);
            
            active_keys.insert(key);

            let shader = &mut inst.data;
            let cached = cache.get(&key);

            if shader.dirty || !cache.contains_key(&key) {
                let src = shader.build_source(&abs_path);
                let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
                let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some(&inst_name),
                    source: wgpu::ShaderSource::Wgsl(src.into()),
                });

                let pipeline = if let Some(err) = pollster::block_on(scope.pop()) {
                    eprintln!("[Shader Compile Error in {inst_name}]:\n{err}");
                    None
                } else {
                    Self::build_pipeline(device, color_format, pipeline_layout, &module, shader.blend_mode)
                };

                let revision = cached.map_or(1, |c| c.revision + 1);
                cache.insert(
                    key,
                    GpuShader {
                        pipeline,
                        revision,
                        blend_mode: shader.blend_mode
                    },
                );
                shader.dirty = false;
            }
        }

        cache.retain(|k, _| active_keys.contains(k));
    }
}