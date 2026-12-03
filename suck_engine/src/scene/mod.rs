pub mod node;

use glam::{Mat4};
use serde::{Serialize, Deserialize};

use crate::{components::{CameraComponent, Component, ComponentKind, LightComponent}, structs::{Transform, camera_view::CameraView}};

pub use node::{NodeId, SceneNode, SceneNodeInner};

#[derive(Serialize, Deserialize)]
pub struct Scene {
    pub root: SceneNode,
    pub active_camera: Option<NodeId>,  
}

impl Scene {
    pub fn new() -> Self {
        let root = SceneNode::new("Root", Transform::default(), Vec::new());
        let cam_node = SceneNode::new(
            "Main Camera",
            Transform::from_position(glam::Vec3::new(0.0, 12.0, 22.0)),
            vec![Component::new(ComponentKind::Camera(CameraComponent::default()))],
        );
        let active_camera = Some(cam_node.id());
        root.add_child(&cam_node);

        let sun_node = SceneNode::new(
            "Sun",
            Transform::default(),
            vec![Component::new(ComponentKind::Light(LightComponent::default()))],
        );
        root.add_child(&sun_node);

        Self { root, active_camera }
    }

    pub fn remove_node(&mut self, id: NodeId) {
        if self.root.id() == id {
            return;
        }
        if self.active_camera == Some(id) {
            self.active_camera = None;
        }
        Self::remove_from_children(&self.root, id);
    }

    fn remove_from_children(parent: &SceneNode, id: NodeId) -> bool {
        let mut inner = parent.borrow_mut();
        if let Some(pos) = inner.children.iter().position(|c| c.id() == id) {
            inner.children.remove(pos);
            return true;
        }
        for child in &inner.children {
            if Self::remove_from_children(child, id) {
                return true;
            }
        }
        false
    }

    pub fn find(&self, id: NodeId) -> Option<SceneNode> {
        SceneNode::find(&self.root, id)
    }

    pub fn active_camera_view(&self) -> Option<CameraView> {
        let cam_id = self.active_camera?;
        let node_handle = self.find(cam_id)?;
        let node = node_handle.borrow();

        let cam = node.components.iter().find_map(|c| match &c.data {
            ComponentKind::Camera(cam) => Some(cam),
            _ => None,
        })?;

        Some(CameraView {
            world_matrix: node.world_matrix,
            fov_deg: cam.fov,
        })
    }

    fn traverse_node_ref<F: FnMut(&SceneNodeInner, Mat4)>(node: &SceneNode, f: &mut F) {
        let children = {
            let node = node.borrow();
            f(&node, node.world_matrix);
            node.children.clone()
        };
        for child in &children {
            Self::traverse_node_ref(child, f);
        }
    }

    pub fn traverse<F: FnMut(&SceneNodeInner, Mat4)>(&self, mut f: F) {
        Self::traverse_node_ref(&self.root, &mut f);
    }

    fn traverse_node_mut<F: FnMut(&mut SceneNodeInner, Mat4)>(node: &SceneNode, f: &mut F) {
        let children = {
            let mut node = node.borrow_mut();
            let world = node.world_matrix;
            f(&mut node, world);
            node.children.clone()
        };
        for child in &children {
            Self::traverse_node_mut(child, f);
        }
    }

    pub fn traverse_mut<F: FnMut(&mut SceneNodeInner, Mat4)>(&mut self, f: &mut F) {
        Self::traverse_node_mut(&self.root, f);
    }

    fn collect_cameras(node: &SceneNode, out: &mut Vec<(NodeId, String)>) {
        let node = node.borrow();
        if node.components.iter().any(|c| matches!(c.data, ComponentKind::Camera(_))) {
            out.push((node.id, node.name.clone()));
        }
        for child in &node.children {
            Self::collect_cameras(child, out);
        }
    }

    pub fn cameras(&self) -> Vec<(NodeId, String)> {
        let mut list = Vec::new();
        Self::collect_cameras(&self.root, &mut list);
        list
    }
}