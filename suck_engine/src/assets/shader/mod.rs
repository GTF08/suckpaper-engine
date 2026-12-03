use std::{fs, path::{Path}};
use serde::{Deserialize, Serialize};

use crate::{editor::inspect::Inspect, project::Project};
use suck_engine_derive::Inspect;

use crate::assets::{Asset, AssetInstance, AssetKind, AssetStorage};

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Inspect)]
pub enum BlendMode {
    #[default]
    Opaque,
    Translucent,
}

#[derive(Debug, Clone, Serialize, Deserialize, Inspect)]
pub enum ShaderPropValue {
    Float(f32),
    Color([f32; 3]),
}

impl Default for ShaderPropValue {
    fn default() -> Self {
        Self::Float(0.0)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Inspect)]
pub struct ShaderProperty {
    pub name: String,
    pub value: ShaderPropValue,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Inspect)]
pub struct TextureSlot {
    pub name: String,
}

impl TextureSlot {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

#[derive(Serialize, Deserialize)]
pub struct ShaderAsset {
    pub blend_mode: BlendMode,
    pub texture_slots: Vec<TextureSlot>,
    pub properties: Vec<ShaderProperty>,
    #[serde(skip, default = "default_true")]
    pub dirty: bool
}

impl ShaderAsset {
    pub const DEFAULT_WGSL: &'static str = include_str!(
        concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders/default.wgsl")
    );


    pub fn new() -> Self {
        Self {
            blend_mode: BlendMode::default(),
            texture_slots: Vec::new(),
            properties: Vec::new(),
            dirty: true,
        }
    }

    /// Собирает полный исходный код WGSL-шейдера, подставляя перед пользовательским кодом
    /// системные структуры (`FrameUniform`, `ModelUniform`, `ShaderProps`), биндинги и константы текстур.
    pub fn build_source(&self, abs_path: &Path) -> String {
        let mut header = String::from(
            r#"
struct FrameUniform {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    camera_pos: vec3<f32>,
    time: f32,
    sun_dir: vec3<f32>,
    sun_intensity: f32,
    sun_color: vec3<f32>,
    _pad: f32,
};

struct ModelUniform {
    model: mat4x4<f32>,
    normal_matrix: mat4x4<f32>,
};

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
};
"#,
        );

        header.push_str("\nstruct ShaderProps {\n");
        if self.properties.is_empty() {
            header.push_str("    _empty: vec4<f32>,\n");
        } else {
            for (i, prop) in self.properties.iter().enumerate() {
                let ident = Self::sanitize_ident(&prop.name);
                let field = if ident.is_empty() { format!("prop_{i}") } else { ident };
                match prop.value {
                    ShaderPropValue::Float(_) => header.push_str(&format!("    {field}: f32,\n")),
                    ShaderPropValue::Color(_) => header.push_str(&format!("    {field}: vec3<f32>,\n")),
                }
            }
        }
        header.push_str("};\n");

        header.push_str(
            r#"
@group(0) @binding(0) var<uniform> frame: FrameUniform;

@group(1) @binding(0) var<uniform> props: ShaderProps;
@group(1) @binding(1) var textures: texture_2d_array<f32>;
@group(1) @binding(2) var tex_sampler: sampler;

@group(2) @binding(0) var<uniform> obj: ModelUniform;

fn sample_tex(index: i32, uv: vec2<f32>) -> vec3<f32> {
    return textureSample(textures, tex_sampler, uv, index).rgb;
}
"#,
        );

        for (i, slot) in self.texture_slots.iter().enumerate() {
            let ident = Self::sanitize_ident(&slot.name).to_ascii_uppercase();
            if !ident.is_empty() {
                header.push_str(&format!("const TEX_{ident}: i32 = {i};\n"));
            }
        }

        let body = fs::read_to_string(abs_path).unwrap_or_default();
        format!("{header}\n{body}")
    }

    fn sanitize_ident(raw: &str) -> String {
        raw.trim()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect()
    }
}

impl Default for ShaderAsset {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetKind for ShaderAsset {
    const EXT: &'static str = "wgsl";
    const DEFAULT_NAME: &'static str = "shader";
    const META_EXT: Option<&'static str> = Some("shader");

    fn all(assets: &AssetStorage) -> &[Asset<Self>] { &assets.shaders }
    fn all_mut(assets: &mut AssetStorage) -> &mut Vec<Asset<Self>> { &mut assets.shaders }

    fn create_file(abs_path: &Path, inst: &AssetInstance<Self>) -> std::io::Result<()> {
        std::fs::write(abs_path, Self::DEFAULT_WGSL)?;
        Self::write_file(abs_path, inst)
    }
}

impl Inspect for ShaderAsset {
    fn draw_inspector(&mut self, ui: &mut egui::Ui, _label: &str, proj: &Project) -> bool {
        let mut changed = false;
        changed |= self.blend_mode.draw_inspector(ui, "Blend Mode", proj);
        changed |= self.texture_slots.draw_inspector(ui, "Texture Slots", proj);
        changed |= self.properties.draw_inspector(ui, "Properties", proj);
        if changed {
            self.dirty = true;
        }
        changed
    }
}