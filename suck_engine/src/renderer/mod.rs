pub mod grid;
pub mod opaque;
pub mod sky;
pub mod target;
pub mod frame;

pub mod gpu_storage;
// pub mod shader;

use std::time::Instant;

use crate::{
    assets::{AssetId, MaterialAsset, shader::BlendMode}, project::Project, renderer::{frame::FrameContext, gpu_storage::GpuStorage, opaque::OpaquePass, sky::SkyPass}, structs::{camera_view::CameraView},
};

use grid::GridPass;
use target::RenderTarget;

#[derive(Clone, Copy)]
pub struct DrawItem {
    pub key: crate::components::ComponentId,
    pub material: Option<AssetId<MaterialAsset>>,
}

pub struct SceneRenderer {
    frame: FrameContext,
    gpu_assets: GpuStorage,
    opaque: OpaquePass,
    sky: SkyPass,
    grid: GridPass,
    start_time: Instant,
}

impl SceneRenderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let frame = FrameContext::new(device);
        
        let model_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Model Bind Group Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let gpu_assets = GpuStorage::new(device, queue, format, &frame.layout, &model_layout);
        let opaque = OpaquePass::new(model_layout);
        let sky = SkyPass::new(device, format, &frame.layout);
        let grid = GridPass::new(device, format, &frame.layout);

        Self {
            frame,
            gpu_assets,
            opaque,
            sky,
            grid,
            start_time: Instant::now()
        }
    }

    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &RenderTarget,
        proj: &mut Project,
        camera_view: &CameraView,
    ) {
        let aspect = target.width as f32 / target.height.max(1) as f32;
        let time = self.start_time.elapsed().as_secs_f32();

        self.frame.update(queue, &proj.scene, camera_view, aspect, time);
        self.gpu_assets.prepare(device, queue, proj);

        let mut active_keys = std::collections::HashSet::new();
        let mut opaque_items = Vec::new();
        let mut translucent_items = Vec::new();

        proj.scene.traverse_mut(&mut |node, world| {
            for comp in &mut node.components {
                let Some(renderable) = comp.data.as_renderable_mesh_mut() else { continue };
                let key = comp.id;
                let material = renderable.material();

                active_keys.insert(key);
                self.opaque.sync_mesh(device, queue, key, world, material, renderable);

                let item = DrawItem { key, material };
                match self.gpu_assets.blend_mode(material) {
                    BlendMode::Opaque => opaque_items.push(item),
                    BlendMode::Translucent => translucent_items.push(item),
                }
            }
        });

        self.opaque.cleanup(&active_keys);

        self.opaque.render(
            encoder,
            &target.color_view,
            &target.depth_view,
            &self.frame.bind_group,
            &self.gpu_assets,
            &opaque_items,
        );

        self.sky.render(encoder, &target.color_view, &target.depth_view, &self.frame.bind_group);

        self.grid
            .render(encoder, &target.color_view, &target.depth_view, &self.frame.bind_group);
    }
}