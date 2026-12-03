pub mod asset_id;
pub mod shader;
pub mod texture;
pub mod asset_ref;
pub mod instance;
pub mod material;

use std::{
    cell::{Ref, RefCell, RefMut}, io, path::{Path}, rc::Rc,
};
use crate::editor::inspect::Inspect;

pub use asset_id::AssetId;
use serde::{Serialize, de::DeserializeOwned};
pub use shader::{ShaderAsset, ShaderPropValue, ShaderProperty};
pub use texture::{TextureAsset, TextureFilter, TextureWrap};
pub use material::{MaterialAsset};
pub use instance::AssetInstance;
pub use asset_ref::AssetRef;

pub struct Asset<T>(pub(crate) Rc<RefCell<AssetInstance<T>>>);

impl<T> Clone for Asset<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Asset<T> {
    pub fn new(id: AssetId<T>, data: T) -> Self {
        Self(Rc::new(RefCell::new(AssetInstance::new(id, data))))
    }

    pub fn borrow(&self) -> Ref<'_, AssetInstance<T>> {
        self.0.borrow()
    }

    pub fn borrow_mut(&self) -> RefMut<'_, AssetInstance<T>> {
        self.0.borrow_mut()
    }

    pub fn id(&self) -> AssetId<T> {
        self.0.borrow().id
    }
}

/// Общий контракт для любого типа ассетов, поддерживаемого движком (`ShaderAsset`, `MaterialAsset`, `TextureAsset`).
///
/// Определяет расширение файла, базовое имя при создании, доступ к соответствующему списку
/// в [`AssetStorage`], а также правила чтения и записи на диск.
pub trait AssetKind: Default + Serialize + DeserializeOwned + Inspect + Sized + 'static {
    /// Расширение основного файла ассета без точки (например, `"wgsl"`, `"mat"`, `"tex"`).
    const EXT: &'static str;
    /// Базовое имя файла при создании нового ассета (например, `"shader"`).
    const DEFAULT_NAME: &'static str;
    /// Расширения файла метаданных (напримет, для шейдера его код будет .shader)
    const META_EXT: Option<&'static str> = None;
    
    /// Возвращает срез всех загруженных ассетов данного типа.
    fn all(assets: &AssetStorage) -> &[Asset<Self>];
    /// Возвращает изменяемый вектор всех загруженных ассетов данного типа.
    fn all_mut(assets: &mut AssetStorage) -> &mut Vec<Asset<Self>>;

    /// Создаёт файлы нового ассета на диске. По умолчанию совпадает с [`AssetKind::write_file`].
    fn create_file(abs_path: &Path, inst: &AssetInstance<Self>) -> io::Result<()> {
        Self::write_file(abs_path, inst)
    }

    /// Читает ассет с диска и восстанавливает его [`AssetInstance`] с привязкой к `rel_path`.
    fn read_file(abs_path: &Path) -> io::Result<AssetInstance<Self>> {
        if let Some(meta_ext) = Self::META_EXT {
            let meta_file = abs_path.with_extension(meta_ext);
            let inst = std::fs::read_to_string(&meta_file)
                .ok()
                .and_then(|s| ron::from_str::<AssetInstance<Self>>(&s).ok())
                .unwrap_or_else(|| AssetInstance::new(AssetId::generate(), Self::default()));
            Ok(inst)
        } else {
            let text = std::fs::read_to_string(abs_path)?;
            let inst: AssetInstance<Self> = ron::from_str(&text).map_err(io::Error::other)?;
            Ok(inst)
        }
    }

    /// Записывает текущее состояние [`AssetInstance`] на диск.
    fn write_file(abs_path: &Path, inst: &AssetInstance<Self>) -> io::Result<()> {
        let target = match Self::META_EXT {
            Some(meta_ext) => abs_path.with_extension(meta_ext),
            None => abs_path.to_path_buf(),
        };
        let text = ron::ser::to_string_pretty(inst, ron::ser::PrettyConfig::default())
            .map_err(io::Error::other)?;
        std::fs::write(target, text)
    }

    /// Перемещает или переименовывает файлы ассета на диске.
    fn move_file(old_abs: &Path, new_abs: &Path) -> io::Result<()> {
        std::fs::rename(old_abs, new_abs)?;
        
        if let Some(meta_ext) = Self::META_EXT {
            let old_meta = old_abs.with_extension(meta_ext);
            if old_meta.exists() {
                let new_meta = new_abs.with_extension(meta_ext);
                std::fs::rename(old_meta, new_meta)?;
            }
        }
        Ok(())
    }

    /// Удаляет файлы ассета с диска.
    fn delete_file(abs_path: &Path) -> io::Result<()> {
        if abs_path.exists() {
            std::fs::remove_file(abs_path)?;
        }
        if let Some(meta_ext) = Self::META_EXT {
            let meta_file = abs_path.with_extension(meta_ext);
            if meta_file.exists() {
                std::fs::remove_file(meta_file)?;
            }
        }
        Ok(())
    }
}

/// Центральное хранилище всех ассетов проекта в памяти и менеджер их файловых операций.
pub struct AssetStorage {

    pub shaders: Vec<Asset<ShaderAsset>>,
    pub textures: Vec<Asset<TextureAsset>>,
    pub materials: Vec<Asset<MaterialAsset>>,
}

impl AssetStorage {
    /// Создаёт пустое хранилище, привязанное к корневой директории проекта `root`.
    pub fn empty() -> Self {
        Self { 
            shaders: Vec::new(), 
            textures: Vec::new(), 
            materials: Vec::new() 
        }
    }

    pub fn insert<T: AssetKind>(&mut self, instance: AssetInstance<T>) -> Asset<T> {
        let asset = Asset(Rc::new(RefCell::new(instance)));
        T::all_mut(self).push(asset.clone());
        asset
    }

    /// Находит ассет любого поддерживаемого типа по его [`AssetId`].
    pub fn find<T: AssetKind>(&self, id: AssetId<T>) -> Option<&Asset<T>> {
        T::all(self).iter().find(|asset| asset.id() == id)
    }

    pub fn retain_by_raw_id<F>(&mut self, mut keep: F)
    where
        F: FnMut(u64) -> bool,
    {
        self.shaders.retain(|a| keep(a.id().raw));
        self.textures.retain(|a| keep(a.id().raw));
        self.materials.retain(|a| keep(a.id().raw));
    }
}
