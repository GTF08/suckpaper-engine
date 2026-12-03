use crate::{
    editor::{SelectedAsset, Selection, inspect::Inspect}, project::Project, scene::Scene,
};

pub struct InspectorPanel;

impl InspectorPanel {
    pub fn show(
        ui: &mut egui::Ui,
        scene: &Scene,
        proj: &Project,
        selection: &mut Selection,
    ) {
        egui::Panel::right("inspector")
            .resizable(true)
            .default_size(260.0)
            .max_size(360.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Inspector");
                    ui.separator();

                    match *selection {
                        Selection::Node(node_id) => {
                            if let Some(node) = scene.find(node_id) {
                                node.borrow_mut().draw_inspector(ui, "", &proj);
                            } else {
                                *selection = Selection::None;
                            }
                        }
                        Selection::Asset(selected) => match selected {
                            SelectedAsset::Shader(id) => {
                                if let Some(asset) = proj.assets.find(id) {
                                    if ui.button("Open WGSL in Code Editor").clicked() {
                                        if let Some(rel_path) = proj.asset_rel_path(id) {
                                            let _ = open::that(proj.abs_path(rel_path));
                                        }
                                    }
                                    ui.separator();
                                    asset.borrow_mut().draw_inspector(ui, "", proj);
                                } else {
                                    *selection = Selection::None;
                                }
                            }
                            SelectedAsset::Material(id) => {
                                if let Some(asset) = proj.assets.find(id) {
                                    asset.borrow_mut().draw_inspector(ui, "", proj);
                                } else {
                                    *selection = Selection::None;
                                }
                            }
                            SelectedAsset::Texture(id) => {
                                if let Some(asset) = proj.assets.find(id) {
                                    asset.borrow_mut().draw_inspector(ui, "", proj);
                                } else {
                                    *selection = Selection::None;
                                }
                            }
                        },
                        Selection::None => {
                            ui.label("Select a node or asset");
                        }
                    }
                })
            });
    }
}
