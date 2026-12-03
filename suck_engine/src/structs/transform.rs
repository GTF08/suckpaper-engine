use glam::{EulerRot, Mat4, Quat, Vec3};
use serde::{Serialize, Deserialize};
use suck_engine_derive::Inspect;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Inspect)]
pub struct Transform {
    pub position: Vec3,
    /// Углы поворота в градусах: X = Pitch (наклон), Y = Yaw (поворот), Z = Roll (крен)
    pub rotation: Vec3,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
        }
    }
}

impl Transform {
    pub fn from_position(position: Vec3) -> Self {
        Self {
            position,
            ..Default::default()
        }
    }

    pub fn quat(&self) -> Quat {
        Quat::from_euler(
            EulerRot::YXZ,
            self.rotation.y.to_radians(),
            self.rotation.x.to_radians(),
            self.rotation.z.to_radians(),
        )
    }

    /// Вектор «вперед» (-Z в правосторонней системе координат)
    pub fn forward(&self) -> Vec3 {
        self.quat() * Vec3::NEG_Z
    }

    /// Вектор «вправо» (+X)
    pub fn right(&self) -> Vec3 {
        self.quat() * Vec3::X
    }

    /// Матрица перевода из локальных координат объекта в мировые
    pub fn model_matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.quat(), self.position)
    }
}