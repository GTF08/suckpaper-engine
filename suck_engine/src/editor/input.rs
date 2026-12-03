use crate::editor::camera::{ActiveCamera, EditorCamera};

#[derive(Default)]
pub struct EditorInput {
    is_looking: bool,
}

impl EditorInput {
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        viewport_rect: egui::Rect,
        active_camera: &ActiveCamera,
        editor_camera: &mut EditorCamera,
    ) {
        if *active_camera != ActiveCamera::Editor {
            self.is_looking = false;
            return;
        }

        let mut needs_repaint = false;

        ctx.input(|i| {
            let in_viewport = i
                .pointer
                .hover_pos()
                .map_or(false, |pos| viewport_rect.contains(pos));

            if i.pointer.secondary_pressed() && in_viewport {
                self.is_looking = true;
            }
            if !i.pointer.secondary_down() {
                self.is_looking = false;
            }

            if in_viewport {
                let scroll = i.smooth_scroll_delta.y;
                if scroll.abs() > 0.0 {
                    editor_camera.move_speed =
                        (editor_camera.move_speed * (1.0 + scroll * 0.001)).clamp(0.5, 100.0);
                }
            }

            if self.is_looking {
                let delta = i.pointer.delta();
                editor_camera.rotate(delta.x, delta.y);

                let dt = i.stable_dt.min(0.1);
                let mut forward = 0.0;
                let mut right = 0.0;
                let mut up = 0.0;

                if i.key_down(egui::Key::W) { forward += 1.0; }
                if i.key_down(egui::Key::S) { forward -= 1.0; }
                if i.key_down(egui::Key::D) { right += 1.0; }
                if i.key_down(egui::Key::A) { right -= 1.0; }
                if i.key_down(egui::Key::E) { up += 1.0; }
                if i.key_down(egui::Key::Q) { up -= 1.0; }

                editor_camera.move_local(forward, right, up, dt);

                needs_repaint = true;
            }
        });

        if needs_repaint {
            ctx.request_repaint();
        }
    }
}