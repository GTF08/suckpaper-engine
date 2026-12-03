mod scene_tree;
mod inspector_panel;
mod content_browser;
mod viewport_panel;

use content_browser::ContentBrowserPanel;
use inspector_panel::InspectorPanel;
use scene_tree::SceneTreePanel;
use viewport_panel::ViewportPanel;

use crate::{
    editor::{ActiveCamera, EditorCamera, Selection},
    project::Project,
};

#[derive(Default)]
pub struct EditorUi {
    pub content_browser: ContentBrowserPanel,
}

impl EditorUi {
    pub fn show_welcome(
        &self,
        ui: &mut egui::Ui,
        project: &mut Option<Project>,
        selection: &mut Selection,
    ) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.35);
                ui.heading("3D Wallpaper Studio");
                ui.add_space(12.0);
                if ui.button("Open / Create Project Folder...").clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        match Project::open(dir) {
                            Ok(proj) => {
                                *project = Some(proj);
                                *selection = Selection::None;
                            }
                            Err(err) => eprintln!("[Project Open Error]: {err}"),
                        }
                    }
                }
            });
        });
    }
    /// Рисует интерфейс и возвращает область центрального 3D-вьюпорта
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        project_slot: &mut Option<Project>,
        editor_camera: &mut EditorCamera,
        active_camera: &mut ActiveCamera,
        viewport_tex_id: egui::TextureId,
        selection: &mut Selection,
    ) -> egui::Rect {
        let Some(proj) = project_slot.as_mut() else {
            return egui::Rect::NOTHING;
        };

        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            if let Err(err) = proj.save() {
                eprintln!("[Project Save Error]: {err}");
            }
        }

        SceneTreePanel::show(ui, &mut proj.scene, selection);
        InspectorPanel::show(ui, &proj.scene, &proj, selection);
        self.content_browser.show(ui, proj, selection);
        // ContentBrowserPanel::show(ui, proj, current_dir, selection);

        let (viewport_rect, switch_dir) =
            ViewportPanel::show(ui, proj, editor_camera, active_camera, viewport_tex_id);

        if let Some(dir) = switch_dir {
            match Project::open(dir) {
                Ok(new_proj) => {
                    *project_slot = Some(new_proj);
                    *selection = Selection::None;
                }
                Err(err) => eprintln!("[Project Open Error]: {err}"),
            }
        }

        viewport_rect
    }
}