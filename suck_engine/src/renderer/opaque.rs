use std::collections::{HashMap, HashSet};
use glam::Mat4;
use wgpu::util::DeviceExt;

use crate::{
    assets::{AssetId, MaterialAsset},
    components::{ComponentId, RenderableMesh},
    renderer::{DrawItem, gpu_storage::GpuStorage},
    structs::mesh_data::MeshData,
};

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct ModelUniform {
    model: [[f32; 4]; 4],
    normal_matrix: [[f32; 4]; 4],
}

struct GpuMesh {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
    model_buffer: wgpu::Buffer,
    model_bind_group: wgpu::BindGroup,
    material_key: Option<AssetId<MaterialAsset>>,
}

pub struct OpaquePass {
    model_layout: wgpu::BindGroupLayout,
    meshes: HashMap<ComponentId, GpuMesh>,
}

impl OpaquePass {
    pub fn new(model_layout: wgpu::BindGroupLayout) -> Self {
        Self {
            model_layout,
            meshes: HashMap::new(),
        }
    }

    pub fn sync_mesh(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        key: ComponentId,
        world: Mat4,
        material_key: Option<AssetId<MaterialAsset>>,
        renderable: &mut dyn RenderableMesh,
    ) {
        let model_data = ModelUniform {
            model: world.to_cols_array_2d(),
            normal_matrix: world.inverse().transpose().to_cols_array_2d(),
        };

        let dirty = renderable.sync();

        if dirty || !self.meshes.contains_key(&key) {
            let gpu_mesh = self.create_gpu_mesh(device, renderable.mesh_data(), &model_data, material_key);
            self.meshes.insert(key, gpu_mesh);
        } else if let Some(gpu_mesh) = self.meshes.get_mut(&key) {
            gpu_mesh.material_key = material_key;
            queue.write_buffer(&gpu_mesh.model_buffer, 0, bytemuck::bytes_of(&model_data));
        }
    }

    pub fn cleanup(&mut self, active_keys: &HashSet<ComponentId>) {
        self.meshes.retain(|k, _| active_keys.contains(k));
    }

    fn create_gpu_mesh(
        &self,
        device: &wgpu::Device,
        mesh_data: &MeshData,
        model_data: &ModelUniform,
        material_key: Option<AssetId<MaterialAsset>>,
    ) -> GpuMesh {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Terrain VB"),
            contents: bytemuck::cast_slice(&mesh_data.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Terrain IB"),
            contents: bytemuck::cast_slice(&mesh_data.indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let model_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Terrain Model UB"),
            contents: bytemuck::bytes_of(model_data),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let model_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Terrain Model BG"),
            layout: &self.model_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: model_buffer.as_entire_binding(),
            }],
        });

        GpuMesh {
            vertex_buffer,
            index_buffer,
            index_count: mesh_data.indices.len() as u32,
            model_buffer,
            model_bind_group,
            material_key,
        }
    }

    pub fn render(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        color_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        frame_bind_group: &wgpu::BindGroup,
        gpu_assets: &GpuStorage,
        items: &[DrawItem],
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Terrain Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: color_view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.08,
                        g: 0.09,
                        b: 0.11,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });

        pass.set_bind_group(0, frame_bind_group, &[]);

        for item in items {
            let Some(mesh) = self.meshes.get(&item.key) else { continue };
            if mesh.index_count == 0 {
                continue;
            }
            let (pipeline, material_bg) = gpu_assets.resolve(mesh.material_key);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(1, material_bg, &[]);
            pass.set_bind_group(2, &mesh.model_bind_group, &[]);
            pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
            pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..mesh.index_count, 0, 0..1);
        }
    }
}
