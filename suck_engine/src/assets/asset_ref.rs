use serde::{Deserialize, Serialize};

use crate::{
    assets::{Asset, AssetId, AssetKind, AssetStorage}, editor::inspect::{Inspect, InspectInline}, project::Project,
};

/// Сериализуемая ссылка на ассет типа `T` по его постоянному [`AssetId`].
///
/// В памяти хранит только `Option<AssetId<T>>` (является `Copy`), а при отрисовке в Инспекторе
/// автоматически очищается в `None`, если целевой ассет был удалён из [`AssetStorage`].
#[derive(Serialize, Deserialize, Default, Clone, Copy, PartialEq, Eq)]
#[serde(transparent, bound = "")]
pub struct AssetRef<T: AssetKind> {
    pub id: Option<AssetId<T>>,
}

impl<T: AssetKind> AssetRef<T> {
    /// Создаёт ссылку на существующий экземпляр ассета.
    pub fn from_asset(asset: &Asset<T>) -> Self {
        Self { id: Some(asset.id()) }
    }

    /// Возвращает ссылку на ассет из хранилища, если он существует.
    pub fn get<'a>(&self, assets: &'a AssetStorage) -> Option<&'a Asset<T>> {
        let id = self.id?;
        T::all(assets).iter().find(|rc| rc.borrow().id == id)
    }

    /// Возвращает ассет из хранилища, а если он был удалён — сбрасывает ссылку в `None`.
    pub fn get_or_clear<'a>(&mut self, assets: &'a AssetStorage) -> Option<&'a Asset<T>> {
        let id = self.id?;
        if let Some(asset) = T::all(assets).iter().find(|a| a.id() == id) {
            Some(asset)
        } else {
            self.clear();
            None
        }
    }

    /// Сбрасывает ссылку в пустое состояние (`None`).
    pub fn clear(&mut self) {
        self.id = None;
    }
}

impl<T: AssetKind> Inspect for AssetRef<T> {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, proj: &Project) -> bool {
        let mut changed = false;

        let had_id = self.id.is_some();
        let current_name = self
            .get_or_clear(&proj.assets)
            .map(|a| proj.asset_filename(a.id()))
            .unwrap_or_else(|| "None".to_string());
        if had_id && self.id.is_none() {
            changed = true;
        }

        ui.horizontal(|ui| {
            if !label.is_empty() {
                ui.label(label);
            }

            egui::ComboBox::from_id_salt(ui.next_auto_id())
                .selected_text(&current_name)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(self.id.is_none(), "None").clicked() && self.id.is_some() {
                        self.clear();
                        changed = true;
                    }

                    for asset in T::all(&proj.assets) {
                        let id = asset.id();
                        let selected = self.id == Some(id);
                        if ui.selectable_label(selected, proj.asset_filename(id)).clicked() && !selected {
                            self.id = Some(id);
                            changed = true;
                        }
                    }
                });

            if self.id.is_some() && ui.button("X").clicked() {
                self.clear();
                changed = true;
            }
        });

        changed
    }
}

impl<T: AssetKind> InspectInline for AssetRef<T> {
    fn draw_inline(&mut self, ui: &mut egui::Ui, label: &str, proj: &Project) -> bool {
        let mut changed = self.draw_inspector(ui, label, proj);
        if let Some(asset) = self.get_or_clear(&proj.assets) {
            ui.separator();
            changed |= asset.borrow_mut().draw_inspector(ui, "", proj);
        }
        changed
    }
}
