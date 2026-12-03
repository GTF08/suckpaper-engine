use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

use crate::{
    components::{ComponentKind, LightComponent, LightKind}, scene::Scene, structs::camera_view::CameraView,
};

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FrameUniform {
    pub view_proj: [[f32; 4]; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 3],
    pub time: f32,
    pub sun_dir: [f32; 3],
    pub sun_intensity: f32,
    pub sun_color: [f32; 3],
    pub _pad: f32,
}

pub struct FrameContext {
    pub layout: wgpu::BindGroupLayout,
    pub bind_group: wgpu::BindGroup,
    buffer: wgpu::Buffer,
}

impl FrameContext {
    pub fn new(device: &wgpu::Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Frame Bind Group Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let initial = FrameUniform {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            inv_view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            camera_pos: [0.0; 3],
            time: 0.0,
            sun_dir: [0.4, 0.8, 0.4],
            sun_intensity: 1.5,
            sun_color: [1.0, 0.95, 0.85],
            _pad: 0.0,
        };

        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Frame Uniform Buffer"),
            contents: bytemuck::bytes_of(&initial),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Frame Bind Group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        Self { layout, bind_group, buffer }
    }

    pub fn update(&self, queue: &wgpu::Queue, scene: &Scene, camera: &CameraView, aspect: f32, time: f32) {
        let view_proj = camera.view_proj(aspect);
        let (sun_dir, sun_intensity, sun_color) = Self::find_sun(scene);

        let data = FrameUniform {
            view_proj: view_proj.to_cols_array_2d(),
            inv_view_proj: view_proj.inverse().to_cols_array_2d(),
            camera_pos: camera.world_position().to_array(),
            time,
            sun_dir: sun_dir.to_array(),
            sun_intensity,
            sun_color,
            _pad: 0.0,
        };
        queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(&data));
    }

    fn find_sun(scene: &Scene) -> (Vec3, f32, [f32; 3]) {
        let mut result = None;
        scene.traverse(|node, world| {
            if result.is_none() {
                for comp in &node.components {
                    if let ComponentKind::Light(light) = &comp.data {
                        if matches!(light.kind, LightKind::Directional) {
                            let dir = world.z_axis.truncate().normalize_or_zero();
                            let dir = if dir.length_squared() > 0.0 { dir } else { Vec3::new(0.4, 0.8, 0.4).normalize() };
                            result = Some((dir, light.intensity, light.color));
                            break;
                        }
                    }
                }
            }
        });
        result.unwrap_or_else(|| {
          let def = LightComponent::default();
          (Vec3::new(0.4, 0.8, 0.4).normalize(), def.intensity, def.color)
      })
    }
}