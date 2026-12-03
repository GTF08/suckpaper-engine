use std::{
    cell::{Ref, RefCell, RefMut},
    rc::{Rc, Weak},
    sync::atomic::{AtomicU64, Ordering},
};

use glam::Mat4;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    components::Component, editor::inspect::Inspect, project::Project, structs::Transform,
};

static NEXT_NODE_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u64);

impl NodeId {
    fn next() -> Self {
        Self(NEXT_NODE_ID.fetch_add(1, Ordering::Relaxed))
    }
}

#[derive(Serialize, Deserialize)]
pub struct SceneNodeInner {
    pub id: NodeId,
    pub name: String,
    transform: Transform,
    #[serde(skip)]
    pub world_matrix: Mat4,
    #[serde(skip)]
    parent: Weak<RefCell<SceneNodeInner>>,
    pub children: Vec<SceneNode>,
    pub components: Vec<Component>
}

impl SceneNodeInner {
    fn propagate_transform(&mut self) {
        let parent_world = self
            .parent
            .upgrade()
            .map(|p| p.borrow().world_matrix)
            .unwrap_or(Mat4::IDENTITY);
        self.propagate_from(parent_world);
    }

    fn propagate_from(&mut self, parent_world: Mat4) {
        self.world_matrix = parent_world * self.transform.model_matrix();
        for child in &self.children {
            child.0.borrow_mut().propagate_from(self.world_matrix);
        }
    }
}

impl Inspect for SceneNodeInner {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, _label: &str, proj: &Project) -> bool {
        let mut changed = self.name.draw_inspector(ui, "Name", proj);
        if self.transform.draw_inspector(ui, "Transform", proj) {
            self.propagate_transform();
            changed = true;
        }

        let mut remove_idx = None;
        for (i, comp) in self.components.iter_mut().enumerate() {
            ui.separator();
            ui.push_id(i, |ui| {
                let header_id = ui.make_persistent_id(("node_comp", self.id.0, i));
                egui::collapsing_header::CollapsingState::load_with_default_open(
                    ui.ctx(),
                    header_id,
                    true,
                )
                .show_header(ui, |ui| {
                    ui.strong(comp.display_name());
                    if ui.button("X").clicked() {
                        remove_idx = Some(i);
                    }
                })
                .body(|ui| {
                    changed |= comp.draw_inspector(ui, "", proj);
                });
            });
        }

        if let Some(idx) = remove_idx {
            self.components.remove(idx);
            changed = true;
        }

        ui.separator();
        ui.menu_button("+ Add Component", |ui| {
            if let Some(comp) = Component::draw_add_menu(ui) {
                self.components.push(comp);
                changed = true;
            }
        });

        changed
    }
}

#[derive(Clone)]
pub struct SceneNode(Rc<RefCell<SceneNodeInner>>);

impl SceneNode {
    pub fn new(name: impl Into<String>, transform: Transform, components: Vec<Component>) -> Self {
        let world_matrix = transform.model_matrix();
        Self(Rc::new(RefCell::new(SceneNodeInner {
            id: NodeId::next(),
            name: name.into(),
            transform,
            world_matrix,
            parent: Weak::new(),
            children: Vec::new(),
            components
        })))
    }

    pub fn borrow(&self) -> Ref<'_, SceneNodeInner> {
        self.0.borrow()
    }

    pub fn borrow_mut(&self) -> RefMut<'_, SceneNodeInner> {
        self.0.borrow_mut()
    }

    pub fn id(&self) -> NodeId {
        self.0.borrow().id
    }

    pub fn name(&self) -> String {
        self.0.borrow().name.clone()
    }

    pub fn transform(&self) -> Transform {
        self.0.borrow().transform
    }

    pub fn modify_transform(&self, f: impl FnOnce(&mut Transform)) {
        let mut inner = self.0.borrow_mut();
        f(&mut inner.transform);
        inner.propagate_transform();
    }

    pub fn world_matrix(&self) -> Mat4 {
        self.0.borrow().world_matrix
    }

    pub fn parent(&self) -> Option<SceneNode> {
        self.0.borrow().parent.upgrade().map(SceneNode)
    }

    pub fn add_child(&self, child: &SceneNode) {
        {
            let parent_world = self.0.borrow().world_matrix;
            let mut ch = child.0.borrow_mut();
            ch.parent = Rc::downgrade(&self.0);
            ch.propagate_from(parent_world);
        }
        self.0.borrow_mut().children.push(child.clone());
    }

    pub fn find(&self, id: NodeId) -> Option<SceneNode> {
        if self.0.borrow().id == id {
            return Some(self.clone());
        }
        for child in &self.0.borrow().children {
            if let Some(found) = child.find(id) {
                return Some(found);
            }
        }
        None
    }

    /// После десериализации восстанавливает `parent` и `world_matrix` по всему поддереву
    fn fixup_links(&self, parent: Weak<RefCell<SceneNodeInner>>, parent_world: Mat4) {
        let (world, children) = {
            let mut inner = self.0.borrow_mut();
            NEXT_NODE_ID.fetch_max(inner.id.0 + 1, Ordering::Relaxed);
            inner.parent = parent;
            inner.world_matrix = parent_world * inner.transform.model_matrix();
            (inner.world_matrix, inner.children.clone())
        };
        for child in &children {
            child.fixup_links(Rc::downgrade(&self.0), world);
        }
    }
}

impl Serialize for SceneNode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.borrow().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SceneNode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let inner = SceneNodeInner::deserialize(deserializer)?;
        let node = SceneNode(Rc::new(RefCell::new(inner)));
        node.fixup_links(Weak::new(), Mat4::IDENTITY);
        Ok(node)
    }
}