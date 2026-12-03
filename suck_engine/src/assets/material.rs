use serde::{Deserialize, Serialize};
use suck_engine_derive::Inspect;

use crate::{
    assets::{
        Asset, AssetKind, AssetRef, AssetStorage, ShaderAsset, ShaderPropValue,
        ShaderProperty, TextureAsset,
    }, editor::inspect::Inspect, project::Project, structs::Dirty
};

#[derive(Clone, Default, Serialize, Deserialize, Inspect)]
pub struct MaterialTextureSlot {
    pub name: String,
    pub texture: AssetRef<TextureAsset>,
}

#[derive(Serialize, Deserialize, Default)]
pub struct MaterialAsset {
    pub shader: Dirty<AssetRef<ShaderAsset>>,
    pub textures: Dirty<Vec<MaterialTextureSlot>>,
    pub properties: Dirty<Vec<ShaderProperty>>,
}

impl MaterialAsset {
    pub fn new(shader: AssetRef<ShaderAsset>) -> Self {
        Self {
            shader:     Dirty::new(shader),
            textures:   Dirty::new(Vec::new()),
            properties: Dirty::new(Vec::new()),
        }
    }

    /// Приводит списки текстурных слотов и uniform-свойств материала в соответствие со схемой
    /// выбранного шейдера, сохраняя уже заданные значения для совпадающих имён.
    pub fn sync_with_shader(&mut self, assets: &AssetStorage) -> bool {
        let Some(shader_asset) = self.shader.get().get(assets) else {
            let had_data = !self.textures.get().is_empty() || !self.properties.get().is_empty();
            if had_data {
                self.textures.modify(|t| t.clear());
                self.properties.modify(|p| p.clear());
            }
            return had_data;
        };

        let shader_inst = shader_asset.borrow();
        let shader = &shader_inst.data;

        let mut new_textures = Vec::with_capacity(shader.texture_slots.len());
        for slot in &shader.texture_slots {
            let existing = self
                .textures
                .get()
                .iter()
                .find(|t| t.name == slot.name)
                .map(|t| t.texture.clone())
                .unwrap_or_default();
            new_textures.push(MaterialTextureSlot {
                name: slot.name.clone(),
                texture: existing,
            });
        }

        let mut new_props = Vec::with_capacity(shader.properties.len());
        for prop in &shader.properties {
            let existing_val = self
                .properties
                .get()
                .iter()
                .find(|p| {
                    p.name == prop.name
                        && std::mem::discriminant(&p.value) == std::mem::discriminant(&prop.value)
                })
                .map(|p| p.value.clone())
                .unwrap_or_else(|| prop.value.clone());
            new_props.push(ShaderProperty {
                name: prop.name.clone(),
                value: existing_val,
            });
        }

        let tex_changed = new_textures.len() != self.textures.get().len()
            || new_textures
                .iter()
                .zip(self.textures.get().iter())
                .any(|(a, b)| a.name != b.name);
        let props_changed = new_props.len() != self.properties.get().len()
            || new_props
                .iter()
                .zip(self.properties.get().iter())
                .any(|(a, b)| {
                    a.name != b.name
                        || std::mem::discriminant(&a.value) != std::mem::discriminant(&b.value)
                });

        if tex_changed {
            self.textures.modify(|t| *t = new_textures);
        }
        if props_changed {
            self.properties.modify(|p| *p = new_props);
        }

        tex_changed | props_changed
    }

    /// Упаковывает значения uniform-свойств в байтовый буфер с учётом выравнивания `vec3`/`vec4` по правилам WGSL.
    pub fn pack_properties(&self) -> Vec<u8> {
        let mut floats = Vec::new();
        for prop in self.properties.get() {
            match prop.value {
                ShaderPropValue::Float(v) => floats.push(v),
                ShaderPropValue::Color(c) => {
                    while floats.len() % 4 != 0 {
                        floats.push(0.0);
                    }
                    floats.extend_from_slice(&c);
                }
            }
        }
        while floats.len() < 4 || floats.len() % 4 != 0 {
            floats.push(0.0);
        }
        bytemuck::cast_slice(&floats).to_vec()
    }
}

impl Inspect for MaterialAsset {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, label: &str, proj: &Project) -> bool {
        let mut changed = false;
        if !label.is_empty() {
            ui.strong(label);
        }

        changed |= self.shader.draw_inspector(ui, "Shader", proj);
        changed |= self.sync_with_shader(&proj.assets);

        if !self.textures.get().is_empty() {
            ui.separator();
            egui::CollapsingHeader::new("Textures")
                .default_open(true)
                .show(ui, |ui| {
                    let mut tex_changed = false;
                    self.textures.modify(|slots| {
                        for slot in slots {
                            tex_changed |= slot.texture.draw_inspector(ui, &slot.name, proj);
                        }
                    });
                    changed |= tex_changed;
                });
        }

        if !self.properties.get().is_empty() {
            ui.separator();
            egui::CollapsingHeader::new("Properties")
                .default_open(true)
                .show(ui, |ui| {
                    let mut props_changed = false;
                    self.properties.modify(|props| {
                        for prop in props {
                            ui.push_id(&prop.name, |ui| {
                                let c = match &mut prop.value {
                                    ShaderPropValue::Float(v) => v.draw_inspector(ui, &prop.name, proj),
                                    ShaderPropValue::Color(c) => c.draw_inspector(ui, &prop.name, proj),
                                };
                                props_changed |= c;
                            });
                        }
                    });
                    changed |= props_changed;
                });
        }

        changed
    }
}

impl AssetKind for MaterialAsset {
    const EXT: &'static str = "mat";
    const DEFAULT_NAME: &'static str = "material";
    fn all(assets: &AssetStorage) -> &[Asset<Self>] { &assets.materials }
    fn all_mut(assets: &mut AssetStorage) -> &mut Vec<Asset<Self>> { &mut assets.materials }
}