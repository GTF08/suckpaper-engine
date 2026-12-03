use crate::{
    editor::Selection,
    scene::{Scene, SceneNode},
    structs::Transform,
};

pub struct SceneTreePanel;

impl SceneTreePanel {
    pub fn show(ui: &mut egui::Ui, scene: &mut Scene, selection: &mut Selection) {
        egui::Panel::left("scene_tree")
            .resizable(true)
            .default_size(220.0)
            .show(ui, |ui| {
                ui.heading("Scene");
                ui.separator();

                egui::ScrollArea::vertical().show(ui, |ui| {
                    let root = scene.root.clone();
                    Self::draw_node_tree(ui, scene, &root, true, selection);
                });
            });
    }

    fn draw_node_tree(
        ui: &mut egui::Ui,
        scene: &mut Scene,
        node: &SceneNode,
        is_root: bool,
        selection: &mut Selection,
    ) {
        let node_id = node.id();
        let is_selected = matches!(selection, Selection::Node(id) if *id == node_id);

        let (name, children) = {
            let inner = node.borrow();
            (inner.name.clone(), inner.children.clone())
        };

        let mut deleted = false;

        if children.is_empty() {
            let resp = ui.selectable_label(is_selected, &name);
            if resp.clicked() {
                *selection = Selection::Node(node_id);
            }
            resp.context_menu(|ui| {
                deleted = Self::draw_node_context_menu(ui, scene, node, is_root, selection);
            });
        } else {
            let id = ui.make_persistent_id(node_id.0);
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true)
                .show_header(ui, |ui| {
                    let resp = ui.selectable_label(is_selected, &name);
                    if resp.clicked() {
                        *selection = Selection::Node(node_id);
                    }
                    resp.context_menu(|ui| {
                        deleted = Self::draw_node_context_menu(ui, scene, node, is_root, selection);
                    });
                })
                .body(|ui| {
                    if !deleted {
                        for child in &children {
                            Self::draw_node_tree(ui, scene, child, false, selection);
                        }
                    }
                });
        }
    }

    fn draw_node_context_menu(
        ui: &mut egui::Ui,
        scene: &mut Scene,
        node: &SceneNode,
        is_root: bool,
        selection: &mut Selection,
    ) -> bool {
        let mut deleted = false;

        if ui.button("Add Child").clicked() {
            let child = SceneNode::new("Node", Transform::default(), Vec::new());
            node.add_child(&child);
            *selection = Selection::Node(child.id());

            let id = ui.make_persistent_id(node.id().0);
            let mut state =
                egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);
            state.set_open(true);
            state.store(ui.ctx());

            ui.close();
        }

        if !is_root {
            ui.separator();
            if ui.button("Delete").clicked() {
                let id = node.id();
                if matches!(selection, Selection::Node(sel_id) if *sel_id == id) {
                    *selection = Selection::None;
                }
                scene.remove_node(id);
                deleted = true;
                ui.close();
            }
        }

        deleted
    }
}