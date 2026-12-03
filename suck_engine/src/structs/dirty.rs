use serde::{Deserialize, Deserializer, Serialize, Serializer};
use crate::{editor::inspect::{Inspect, InspectRange}, project::Project};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dirty<T> {
    value: T,
    dirty: bool,
}

impl<T> Dirty<T> {
    pub fn new(value: T) -> Self {
        Self { value, dirty: true }
    }

    pub fn get(&self) -> &T {
        &self.value
    }

    pub fn modify(&mut self, f: impl FnOnce(&mut T)) {
        f(&mut self.value);
        self.dirty = true;
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn sync(&mut self, on_change: impl FnOnce(&T)) -> &T {
        if std::mem::replace(&mut self.dirty, false) {
            on_change(&self.value);
        }
        &self.value
    }
}

impl<T: Default> Default for Dirty<T> {
    fn default() -> Self { Self::new(T::default()) }
}

impl<T: Inspect> Inspect for Dirty<T> {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, proj: &Project) -> bool {
        let changed = self.value.draw_inspector(ui, label, proj);
        self.dirty |= changed;
        changed
    }
}

impl<Idx, T: InspectRange<Idx>> InspectRange<Idx> for Dirty<T> {
    fn draw_inspector_range(&mut self, ui: &mut egui::Ui, label: &str, range: std::ops::RangeInclusive<Idx>) -> bool {
        let changed = self.value.draw_inspector_range(ui, label, range);
        self.dirty |= changed;
        changed
    }
}

impl<T: Serialize> Serialize for Dirty<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value.serialize(serializer)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Dirty<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self::new(T::deserialize(deserializer)?))
    }
}