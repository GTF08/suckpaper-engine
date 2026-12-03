use std::path::PathBuf;

use crate::{
    editor::{ActiveCamera, EditorCamera},
    project::Project,
    scene::Scene,
};

pub struct ViewportPanel;

impl ViewportPanel {
    pub fn show(
        ui: &mut egui::Ui,
        proj: &mut Project,
        editor_camera: &mut EditorCamera,
        active_camera: &mut ActiveCamera,
        viewport_tex_id: egui::TextureId,
    ) -> (egui::Rect, Option<PathBuf>) {
        let mut viewport_rect = egui::Rect::NOTHING;
        let mut switch_project_dir = None;

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                egui::Frame::new()
                    .fill(ui.visuals().panel_fill)
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui.button("Save").clicked() {
                                if let Err(err) = proj.save() {
                                    eprintln!("[Project Save Error]: {err}");
                                }
                            }
                            if ui.button("Open...").clicked() {
                                switch_project_dir = rfd::FileDialog::new().pick_folder();
                            }
                            ui.separator();

                            ui.label("Camera:");
                            Self::draw_camera_selector(ui, &mut proj.scene, active_camera);

                            if *active_camera == ActiveCamera::Editor {
                                ui.menu_button("View Settings", |ui| {
                                    ui.set_min_width(210.0);
                                    ui.add(egui::Slider::new(&mut editor_camera.fov_deg, 20.0..=110.0).text("FOV"));
                                    ui.add(egui::Slider::new(&mut editor_camera.move_speed, 0.5..=100.0).logarithmic(true).text("Speed"));
                                    ui.add(egui::Slider::new(&mut editor_camera.sensitivity, 0.02..=1.0).text("Sensitivity"));
                                });
                            }

                            // FPS COUNTER
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let dt = ui.input(|i| i.stable_dt);
                                let fps = if dt > 0.0 { 1.0 / dt } else { 0.0 };
                                ui.monospace(format!("{fps:.0} FPS ({:.1} ms)", dt * 1000.0));
                            });
                        });
                    });

                let avail = ui.available_size();
                let img = egui::Image::new(egui::load::SizedTexture::new(viewport_tex_id, avail))
                    .sense(egui::Sense::click_and_drag());
                viewport_rect = ui.add(img).rect;
            });

        (viewport_rect, switch_project_dir)
    }

    fn draw_camera_selector(
        ui: &mut egui::Ui,
        scene: &mut Scene,
        active_camera: &mut ActiveCamera,
    ) {
        let cameras = scene.cameras();

        let current_label = match *active_camera {
            ActiveCamera::Editor => "Editor Camera".to_string(),
            ActiveCamera::Scene => cameras
                .iter()
                .find(|(id, _)| scene.active_camera == Some(*id))
                .map(|(_, name)| name.clone())
                .unwrap_or_else(|| {
                    *active_camera = ActiveCamera::Editor;
                    scene.active_camera = None;
                    "Editor Camera".to_string()
                }),
        };

        egui::ComboBox::from_id_salt("viewport_camera_selector")
            .selected_text(current_label)
            .show_ui(ui, |ui| {
                if ui.selectable_label(*active_camera == ActiveCamera::Editor, "Editor Camera").clicked() {
                    *active_camera = ActiveCamera::Editor;
                }
                if !cameras.is_empty() {
                    ui.separator();
                    for (cam_id, name) in cameras {
                        let is_selected =
                            *active_camera == ActiveCamera::Scene && scene.active_camera == Some(cam_id);
                        if ui.selectable_label(is_selected, name).clicked() {
                            *active_camera = ActiveCamera::Scene;
                            scene.active_camera = Some(cam_id);
                        }
                    }
                }
            });
    }
}
