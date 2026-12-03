pub mod gfx;

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::WindowId,
};

use crate::{editor::Editor, project::Project};
use crate::renderer::SceneRenderer;
use gfx::GfxDevice;

struct Runtime {
    gfx: GfxDevice,
    renderer: SceneRenderer,
    editor: Editor,
}

pub struct App {
    rt: Option<Runtime>,
    project: Option<Project>,
}

impl App {
    pub fn run() -> anyhow::Result<()> {
        let event_loop = EventLoop::new()?;
        let mut app = Self {
            rt: None,
            project: None
        };
        event_loop.run_app(&mut app)?;
        Ok(())
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.rt.is_some() {
            return;
        }
        let window = Editor::create_window(event_loop);
        let (gfx, surface) = GfxDevice::new(window.clone());
        let renderer = SceneRenderer::new(&gfx.device, &gfx.queue);
        let editor = Editor::new(&gfx, window, surface);

        self.rt = Some(Runtime {
            gfx,
            renderer,
            editor,
        });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(rt) = &mut self.rt else { return };

        if rt.editor.window_id() == id {
            if rt.editor.handle_event(&rt.gfx, &mut rt.renderer, &mut self.project, &event) {
                event_loop.exit();
            }
        }
    }
}
