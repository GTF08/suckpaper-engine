use serde::{Deserialize, Serialize};

use crate::{
    assets::{AssetId}, editor::inspect::Inspect, project::Project,
};

/// Экземпляр загруженного в память ассета с его постоянным ID, относительным путём и данными.
///
/// Поле `path` не сериализуется в файл, так как всегда определяется актуальным расположением файла на диске.
#[derive(Serialize, Deserialize)]
pub struct AssetInstance<T> {
    pub id: AssetId<T>,
    // pub dirty: bool,
    pub data: T,
}

impl<T> AssetInstance<T> {
    pub fn new(id: AssetId<T>, data: T) -> Self {
        Self {
            id,
            // dirty: true,
            data,
        }
    }
}

impl<T: Inspect> Inspect for AssetInstance<T> {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, proj: &Project) -> bool {
        self.data.draw_inspector(ui, label, proj)
    }
}