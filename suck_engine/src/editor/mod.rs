pub mod ui;
pub mod camera;
pub mod viewport;
pub mod input;
pub mod inspect;

use std::{sync::Arc};
use egui_wgpu::{RendererOptions, ScreenDescriptor};
use winit::{
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

use viewport::EditorViewport;
use ui::EditorUi;
use crate::{
    app::gfx::GfxDevice, assets::{AssetId, MaterialAsset, ShaderAsset, TextureAsset}, project::Project, renderer::SceneRenderer, scene::{node::NodeId},
};

pub use camera::{ActiveCamera, EditorCamera};
use input::EditorInput;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SelectedAsset {
    Shader(AssetId<ShaderAsset>),
    Material(AssetId<MaterialAsset>),
    Texture(AssetId<TextureAsset>),
}

#[derive(Default, Clone)]
pub enum Selection {
    #[default]
    None,
    Node(NodeId),
    Asset(SelectedAsset)
}

pub struct Editor {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,

    ui: EditorUi,
    // pub assets: AssetStorage,
    pub selection: Selection,

    pub editor_camera: EditorCamera,
    pub active_camera: ActiveCamera,
    pub viewport: EditorViewport,
    input: EditorInput
}

impl Editor {
    pub fn create_window(event_loop: &ActiveEventLoop) -> Arc<Window> {
        let attrs = Window::default_attributes()
            .with_title("3D Wallpaper Studio")
            .with_inner_size(LogicalSize::new(1280.0, 720.0));
        Arc::new(event_loop.create_window(attrs).unwrap())
    }

    pub fn new(gfx: &GfxDevice, window: Arc<Window>, surface: wgpu::Surface<'static>) -> Self {
        let size = window.inner_size();
        let caps = surface.get_capabilities(&gfx.adapter);
        let format = caps
            .formats
            .iter()
            .find(|f| !f.is_srgb())
            .copied()
            .unwrap_or(caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&gfx.device, &config);

        let egui_ctx = Self::create_egui_context();
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let mut egui_renderer = egui_wgpu::Renderer::new(&gfx.device, format, RendererOptions::default());
        let viewport = EditorViewport::new(&gfx.device, &mut egui_renderer, 800, 600);

        Self {
            window,
            surface,
            config,
            egui_ctx,
            egui_state,
            egui_renderer,

            ui: EditorUi::default(),
            selection: Selection::None,

            editor_camera: EditorCamera::new(),
            active_camera: ActiveCamera::Editor,
            viewport,
            input: EditorInput::default()
        }
    }

    pub fn window_id(&self) -> WindowId {
        self.window.id()
    }

    pub fn handle_event(
        &mut self,
        gfx: &GfxDevice,
        renderer: &mut SceneRenderer,
        project: &mut Option<Project>,
        event: &WindowEvent,
    ) -> bool {
        let _ = self.egui_state.on_window_event(&self.window, event);

        match event {
            WindowEvent::CloseRequested => return true, // Сигнал на закрытие окна
            WindowEvent::Resized(size) => {
                if size.width > 0 && size.height > 0 {
                    self.config.width = size.width;
                    self.config.height = size.height;
                    self.surface.configure(&gfx.device, &self.config);
                }
            }
            WindowEvent::RedrawRequested => self.render(gfx, renderer, project),
            _ => self.window.request_redraw(),
        }
        false
    }

    fn render(&mut self, gfx: &GfxDevice, renderer: &mut SceneRenderer, project: &mut Option<Project>) {
        if let Some(proj) = project {
            proj.poll_watcher();
        }
        let full_output = self.update_ui(gfx, project);
        self.render_frame(gfx, renderer, project, full_output);
    }

    fn update_ui(&mut self, gfx: &GfxDevice, project: &mut Option<Project>) -> egui::FullOutput {
        let raw_input = self.egui_state.take_egui_input(&self.window);
        let mut viewport_rect = egui::Rect::NOTHING;

        let full_output = self.egui_ctx.run_ui(raw_input, |ui| {
            if project.is_some() {
                viewport_rect = self.ui.show(
                    ui,
                    project,
                    &mut self.editor_camera,
                    &mut self.active_camera,
                    self.viewport.egui_tex_id,
                    &mut self.selection,
                );
            } else {
                self.ui.show_welcome(ui, project, &mut self.selection);
            }
        });

        self.egui_state
            .handle_platform_output(&self.window, full_output.platform_output.clone());

        if project.is_some() {
            self.input.update(
                &self.egui_ctx,
                viewport_rect,
                &self.active_camera,
                &mut self.editor_camera,
            );

            let ppp = full_output.pixels_per_point;
            let vp_w = (viewport_rect.width() * ppp).round() as u32;
            let vp_h = (viewport_rect.height() * ppp).round() as u32;
            if vp_w > 0 && vp_h > 0 {
                self.viewport.resize(&gfx.device, &mut self.egui_renderer, vp_w, vp_h);
            }
        }

        full_output
    }

    fn render_frame(
        &mut self,
        gfx: &GfxDevice,
        renderer: &mut SceneRenderer,
        project: &mut Option<Project>,
        mut full_output: egui::FullOutput,
    ) {
        for (id, deltas) in &full_output.textures_delta.set {
            for delta in deltas {
                self.egui_renderer.update_texture(&gfx.device, &gfx.queue, *id, delta);
            }
        }

        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&gfx.device, &self.config);
                None
            }
            _ => None,
        };

        if let Some(frame) = frame {
            let mut encoder = gfx.device.create_command_encoder(&Default::default());

            if let Some(proj) = project {
                let camera_view = match self.active_camera {
                    ActiveCamera::Editor => self.editor_camera.view(),
                    ActiveCamera::Scene => proj.scene.active_camera_view().unwrap_or_else(|| {
                        self.active_camera = ActiveCamera::Editor;
                        self.editor_camera.view()
                    }),
                };

                renderer.render(
                    &gfx.device,
                    &gfx.queue,
                    &mut encoder,
                    &self.viewport.target,
                    proj,
                    &camera_view,
                );
            }

            let view = frame.texture.create_view(&Default::default());
            let ppp = full_output.pixels_per_point;
            let paint_jobs = self.egui_ctx.tessellate(std::mem::take(&mut full_output.shapes), ppp);
            let screen_desc = ScreenDescriptor {
                size_in_pixels: [self.config.width, self.config.height],
                pixels_per_point: ppp,
            };

            self.egui_renderer.update_buffers(&gfx.device, &gfx.queue, &mut encoder, &paint_jobs, &screen_desc);
            {
                let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                });
                self.egui_renderer.render(&mut pass.forget_lifetime(), &paint_jobs, &screen_desc);
            }

            gfx.queue.submit(Some(encoder.finish()));
            gfx.queue.present(frame);
        }

        for id in &full_output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }
        full_output.textures_delta.clear();
    }


    fn create_egui_context() -> egui::Context {
        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        if let Ok(font_data) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
            fonts.font_data.insert("segoe_ui".to_owned(), Arc::new(egui::FontData::from_owned(font_data)));
            fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "segoe_ui".to_owned());
            fonts.families.entry(egui::FontFamily::Monospace).or_default().push("segoe_ui".to_owned());
            ctx.set_fonts(fonts);
        }
        ctx
    }
}