use std::path::PathBuf;

use glam::Vec3;

pub fn draw_path_picker(ui: &mut egui::Ui, label: &str, path: &mut Option<PathBuf>, exts: &[&str]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        if !label.is_empty() {
            ui.label(label);
        }
        let file_label = path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("None");

        let btn_width = (ui.available_width() - 36.0).max(40.0);
        let btn = egui::Button::new(file_label).truncate();
        if ui.add_sized([btn_width, 20.0], btn).on_hover_text(file_label).clicked() {
            let mut dialog = rfd::FileDialog::new();
            if !exts.is_empty() {
                dialog = dialog.add_filter("Files", exts);
            }
            if let Some(picked) = dialog.pick_file() {
                *path = Some(picked);
                changed = true;
            }
        }
    });
    changed
}

pub trait Inspect {
    /// Рисует поле в инспекторе и возвращает true, если значение изменилось
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str,  proj: &crate::project::Project) -> bool;
}

pub trait InspectInline {
    fn draw_inline(&mut self, ui: &mut egui::Ui, label: &str, proj: &crate::project::Project) -> bool;
}

pub trait InspectRange<Idx> {
    fn draw_inspector_range(
        &mut self,
        ui: &mut egui::Ui,
        label: &str,
        range: std::ops::RangeInclusive<Idx>,
    ) -> bool;
}

impl<T: egui::emath::Numeric> InspectRange<T> for T {
    fn draw_inspector_range(
        &mut self,
        ui: &mut egui::Ui,
        label: &str,
        range: std::ops::RangeInclusive<T>,
    ) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(label);
            changed = ui.add(egui::Slider::new(self, range)).changed();
        });
        changed
    }
}

impl Inspect for f32 {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, _project: &crate::project::Project) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(label);
            changed = ui.add(egui::DragValue::new(self).speed(0.05)).changed();
        });
        changed
    }
}

impl Inspect for u32 {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, _project: &crate::project::Project) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(label);
            changed = ui.add(egui::DragValue::new(self)).changed();
        });
        changed
    }
}

impl Inspect for bool {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, _project: &crate::project::Project) -> bool {
        ui.checkbox(self, label).changed()
    }
}

impl Inspect for String {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, _project: &crate::project::Project) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(label);
            changed = ui.text_edit_singleline(self).changed();
        });
        changed
    }
}

impl Inspect for Vec3 {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, _project: &crate::project::Project) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(label);
            changed |= ui.add(egui::DragValue::new(&mut self.x).speed(0.1).prefix("X: ")).changed();
            changed |= ui.add(egui::DragValue::new(&mut self.y).speed(0.1).prefix("Y: ")).changed();
            changed |= ui.add(egui::DragValue::new(&mut self.z).speed(0.1).prefix("Z: ")).changed();
        });
        changed
    }
}

impl Inspect for [f32; 3] {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, _project: &crate::project::Project) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(label);
            changed |= ui.color_edit_button_rgb(self).changed();
        });
        changed
    }
}

impl Inspect for Option<PathBuf> {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, _project: &crate::project::Project) -> bool {
        draw_path_picker(ui, label, self, &[])
    }
}

impl<T: Inspect + Default> Inspect for Vec<T> {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, proj: &crate::project::Project) -> bool {
        let mut changed = false;
        let id = ui.make_persistent_id(("vec_inspect", label, self as *const _ as usize));
        let header_text = format!("{label} ({})", self.len());

        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true)
            .show_header(ui, |ui| {
                ui.strong(header_text);
                if ui.button("+").clicked() {
                    self.push(T::default());
                    changed = true;
                }
            })
            .body(|ui| {
                if self.is_empty() {
                    ui.weak("Empty");
                    return;
                }

                let mut remove_idx = None;
                for (i, item) in self.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        let item_id = ui.make_persistent_id(("vec_item", i));
                        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), item_id, false)
                            .show_header(ui, |ui| {
                                ui.label(format!("Element {i}"));
                                if ui.button("-").clicked() {
                                    remove_idx = Some(i);
                                }
                            })
                            .body(|ui| {
                                changed |= item.draw_inspector(ui, "", proj);
                            });
                    });
                }

                if let Some(idx) = remove_idx {
                    self.remove(idx);
                    changed = true;
                }
            });

        changed
    }
}