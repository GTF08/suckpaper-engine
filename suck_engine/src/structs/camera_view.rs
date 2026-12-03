use glam::{Mat4, Vec3};

#[derive(Debug, Clone, Copy)]
pub struct CameraView {
    pub world_matrix: Mat4,
    pub fov_deg: f32,
}

impl CameraView {
    pub fn world_position(&self) -> Vec3 {
        self.world_matrix.w_axis.truncate()
    }

    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        let pos = self.world_position();
        let forward = -self.world_matrix.z_axis.truncate().normalize();
        let up = self.world_matrix.y_axis.truncate().normalize();

        let fov = self.fov_deg.to_radians();
        let f = 1.0 / (fov * 0.5).tan();
        let near = 0.1_f32;
        let far = 500.0_f32;

        let proj = Mat4::from_cols_array(&[
            f / aspect.max(0.01), 0.0, 0.0, 0.0,
            0.0, f, 0.0, 0.0,
            0.0, 0.0, far / (near - far), -1.0,
            0.0, 0.0, (near * far) / (near - far), 0.0,
        ]);

        let view = glam::camera::rh::view::look_to_mat4(pos, forward, up);
        proj * view
    }
}