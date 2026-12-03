use std::path::{Path, PathBuf};

use crate::{
    assets::{MaterialAsset, ShaderAsset, TextureAsset}, editor::{SelectedAsset, Selection}, project::Project,
};

#[derive(Default)]
pub struct ContentBrowserPanel {
    pub current_dir: PathBuf,
    pub renaming: Option<(PathBuf, String)>,
    focus_rename: bool,
}

impl ContentBrowserPanel {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        proj: &mut Project,
        selection: &mut Selection,
    ) {
        let mut pending_move: Option<(PathBuf, PathBuf)> = None;

        egui::Panel::bottom("assets_panel")
            .resizable(true)
            .default_size(160.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Content");
                    if !self.current_dir.as_os_str().is_empty() {
                        let up_resp = ui.button("<- Up");
                        if up_resp.clicked() {
                            self.current_dir.pop();
                            self.renaming = None;
                        }
                        if up_resp.hovered() && ui.input(|i| i.pointer.any_released()) {
                            if let Some(dragged) = egui::DragAndDrop::take_payload::<PathBuf>(ui.ctx()) {
                                if let (Some(parent), Some(name)) =
                                    (self.current_dir.parent(), dragged.file_name())
                                {
                                    pending_move = Some(((*dragged).clone(), parent.join(name)));
                                }
                            }
                        }
                    }
                    
                    ui.label(format!("/{}", self.current_dir.display()));
                    ui.separator();

                    ui.menu_button("+ New", |ui| {
                        if ui.button("Folder").clicked() {
                            let _ = proj.create_folder(&self.current_dir);
                            ui.close();
                        }
                        if ui.button("Shader").clicked() {
                            if let Ok(asset) = proj.create_asset::<ShaderAsset>(&self.current_dir) {
                                *selection = Selection::Asset(SelectedAsset::Shader(asset.id()));
                                // let _ = open::that(proj.assets.resolve(&asset.path()));
                            }
                            ui.close();
                        }
                        if ui.button("Material").clicked() {
                            if let Ok(asset) = proj.create_asset::<MaterialAsset>(&self.current_dir) {
                                *selection = Selection::Asset(SelectedAsset::Material(asset.id()));
                            }
                            ui.close();
                        }
                        if ui.button("Texture").clicked() {
                            if let Ok(asset) = proj.create_asset::<TextureAsset>(&self.current_dir) {
                                *selection = Selection::Asset(SelectedAsset::Texture(asset.id()));
                            }
                            ui.close();
                        }
                    });

                    if ui.button("Import...").clicked() {
                        if let Some(file) = rfd::FileDialog::new().pick_file() {
                            let _ = proj.import_file(&self.current_dir, &file);
                        }
                    }
                });
                ui.separator();

                let abs_dir = proj.abs_path(&self.current_dir);
                let Ok(entries) = std::fs::read_dir(&abs_dir) else { return };

                let mut dirs = Vec::new();
                let mut files = Vec::new();
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        dirs.push(path);
                    } else {
                        files.push(path);
                    }
                }
                dirs.sort();
                files.sort();

                ui.horizontal_wrapped(|ui| {
                    for dir in dirs {
                        let Some(rel) = proj.make_relative(&dir) else { continue };
                        let name = dir.file_name().and_then(|s| s.to_str()).unwrap();
                        
                        if self.draw_rename_input(ui, proj, &rel) {
                            continue;
                        }

                        // let drag_id = ui.make_persistent_id(("cb_dir", &rel));
                        let resp = ui.add(
                            egui::Button::new(format!("[DIR] {name}"))
                                .sense(egui::Sense::click_and_drag()),
                        );

                        if resp.drag_started() {
                            egui::DragAndDrop::set_payload(ui.ctx(), rel.clone());
                        }
                        if resp.double_clicked() {
                            self.current_dir = rel.clone();
                            self.renaming = None;
                        }
                        if resp.hovered() && ui.input(|i| i.pointer.any_released()) {
                            if let Some(dragged) = egui::DragAndDrop::take_payload::<PathBuf>(ui.ctx()) {
                                if *dragged != rel {
                                    if let Some(file_name) = dragged.file_name() {
                                        pending_move = Some(((*dragged).clone(), rel.join(file_name)));
                                    }
                                }
                            }
                        }
                        self.draw_entry_context_menu(&resp, proj, &rel, name, true, selection);
                    }

                    for file in files {
                        let Some(rel) = proj.make_relative(&file) else { continue };
                        let name = file.file_name().and_then(|s| s.to_str()).unwrap_or("file");

                        let asset_item = match file.extension().and_then(|s| s.to_str()) {
                            Some("wgsl") => proj
                                .assets
                                .shaders
                                .iter()
                                .find(|rc| proj.asset_rel_path(rc.id()) == Some(rel.as_path()))
                                .map(|rc| SelectedAsset::Shader(rc.borrow().id)),
                            Some("mat") => proj
                                .assets
                                .materials
                                .iter()
                                .find(|rc| proj.asset_rel_path(rc.id()) == Some(rel.as_path()))
                                .map(|rc| SelectedAsset::Material(rc.borrow().id)),
                            Some("tex") => proj
                                .assets
                                .textures
                                .iter()
                                .find(|rc| proj.asset_rel_path(rc.id()) == Some(rel.as_path()))
                                .map(|rc| SelectedAsset::Texture(rc.borrow().id)),
                            _ => None,
                        };

                        let Some(item) = asset_item else { continue };
                        let is_selected = matches!(selection, Selection::Asset(s) if *s == item);

                        let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or(name);

                        if is_selected && self.renaming.is_none() {
                            if ui.input(|i| i.key_pressed(egui::Key::F2)) {
                                self.start_rename(&rel, stem);
                            } else if ui.input(|i| i.key_pressed(egui::Key::Delete)) {
                                if proj.delete_entry(&rel).is_ok() {
                                    *selection = Selection::None;
                                }
                                continue;
                            }
                        }

                        if self.draw_rename_input(ui, proj, &rel) {
                            continue;
                        }

                        // let drag_id = ui.make_persistent_id(("cb_file", &rel));
                        let resp = ui.add(
                            egui::Button::new(name)
                                .selected(is_selected)
                                .sense(egui::Sense::click_and_drag()),
                        );

                        if resp.drag_started() {
                            egui::DragAndDrop::set_payload(ui.ctx(), rel.clone());
                        }
                        if resp.clicked() {
                            *selection = Selection::Asset(item);
                        }
                        if resp.double_clicked() {
                            if let SelectedAsset::Shader(id) = item {
                                if let Some(rel_path) = proj.asset_rel_path(id) {
                                    let _ = open::that(proj.abs_path(rel_path));
                                }
                            }
                        }
                        self.draw_entry_context_menu(&resp, proj, &rel, stem, false, selection);
                    }
                });
            });

        if let Some((old_rel, new_rel)) = pending_move {
            let _ = proj.move_entry(&old_rel, &new_rel);
        }
    }

    fn start_rename(&mut self, rel: &Path, initial_name: &str) {
        self.renaming = Some((rel.to_path_buf(), initial_name.to_string()));
        self.focus_rename = true;
    }

    fn draw_rename_input(&mut self, ui: &mut egui::Ui, proj: &mut Project, rel: &Path) -> bool {
        let Some((target_rel, draft)) = &mut self.renaming else { return false };
        if target_rel != rel {
            return false;
        }

        let resp = ui.add(egui::TextEdit::singleline(draft).desired_width(120.0));
        if self.focus_rename {
            resp.request_focus();
            if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), resp.id) {
                let ccursor = egui::text::CCursor::new(draft.chars().count());
                state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(0),
                        ccursor)));
                state.store(ui.ctx(), resp.id);
            }
            self.focus_rename = false;
        }

        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));

        if enter {
            let old_rel = target_rel.clone();
            let new_name = draft.clone();
            self.renaming = None;
            let _ = proj.rename_entry(&old_rel, &new_name);
        } else if esc || resp.lost_focus() {
            self.renaming = None;
        }

        true
    }

    fn draw_entry_context_menu(
        &mut self,
        resp: &egui::Response,
        proj: &mut Project,
        rel: &Path,
        stem_name: &str,
        is_dir: bool,
        selection: &mut Selection,
    ) {
        resp.context_menu(|ui| {
            if ui.button("Rename").clicked() {
                self.start_rename(rel, stem_name);
                ui.close();
            }
            if ui.button("Delete").clicked() {
                if proj.delete_entry(rel).is_ok() && !is_dir {
                    *selection = Selection::None;
                }
                ui.close();
            }
        });
    }
}
