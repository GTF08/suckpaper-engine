use crate::renderer::target::RenderTarget;

pub struct EditorViewport {
    pub target: RenderTarget,
    pub egui_tex_id: egui::TextureId,
}

impl EditorViewport {
    pub fn new(device: &wgpu::Device, egui_renderer: &mut egui_wgpu::Renderer, w: u32, h: u32) -> Self {
        let target = RenderTarget::new(device, w, h);
        let egui_tex_id = egui_renderer.register_native_texture(
            device,
            &target.color_view,
            wgpu::FilterMode::Linear,
        );
        Self { target, egui_tex_id }
    }

    pub fn resize(&mut self, device: &wgpu::Device, egui_renderer: &mut egui_wgpu::Renderer, w: u32, h: u32) {
        let w = w.max(1);
        let h = h.max(1);
        if self.target.width == w && self.target.height == h {
            return;
        }
        self.target = RenderTarget::new(device, w, h);
        egui_renderer.update_egui_texture_from_wgpu_texture(
            device,
            &self.target.color_view,
            wgpu::FilterMode::Linear,
            self.egui_tex_id,
        );
    }
}