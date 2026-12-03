use glam::{Vec3};

use crate::structs::Transform;
use crate::structs::camera_view::CameraView;

#[derive(PartialEq, Eq, Default)]
pub enum ActiveCamera {
    #[default]
    Editor,
    Scene
}

pub struct EditorCamera {
    pub transform: Transform,
    pub fov_deg: f32,
    pub move_speed: f32,
    pub sensitivity: f32,
}

impl EditorCamera {
    pub fn new() -> Self {
        Self {
            transform: Transform {
                position: Vec3::new(0.0, 4.0, 10.0),
                rotation: Vec3::new(-20.0, 0.0, 0.0),
                scale: Vec3::ONE,
            },
            fov_deg: 60.0,
            move_speed: 8.0,
            sensitivity: 0.15,
        }
    }

    pub fn view(&self) -> CameraView {
        CameraView { world_matrix: self.transform.model_matrix(), fov_deg: self.fov_deg }
    }

    pub fn rotate(&mut self, delta_x: f32, delta_y: f32) {
        self.transform.rotation.y -= delta_x * self.sensitivity;
        self.transform.rotation.x =
            (self.transform.rotation.x - delta_y * self.sensitivity).clamp(-89.0, 89.0);
    }

    /// Движение: forward_input (-1..1), right_input (-1..1), up_input (-1..1)
    pub fn move_local(&mut self, forward_in: f32, right_in: f32, up_in: f32, dt: f32) {
        let dir = self.transform.forward() * forward_in
            + self.transform.right() * right_in
            + Vec3::Y * up_in;

        if dir.length_squared() > 0.0 {
            self.transform.position += dir.normalize() * self.move_speed * dt;
        }
    }

    // /// Итоговая матрица View-Projection для передачи в шейдер
    // pub fn view_proj(&self, aspect: f32) -> Mat4 {
    //     let fov = self.fov_deg.to_radians();
    //     let f = 1.0 / (fov * 0.5).tan();
    //     let near = 0.1_f32;
    //     let far = 500.0_f32;

    //     let proj = Mat4::from_cols_array(&[
    //         f / aspect.max(0.01), 0.0, 0.0, 0.0,
    //         0.0, f, 0.0, 0.0,
    //         0.0, 0.0, far / (near - far), -1.0,
    //         0.0, 0.0, (near * far) / (near - far), 0.0,
    //     ]);

    //     let view = view::look_to_mat4(
    //         self.transform.position,
    //         self.transform.forward(),
    //         Vec3::Y,
    //     );
    //     proj * view
    // }
}