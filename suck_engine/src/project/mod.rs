pub mod watcher;

use std::{
    collections::HashMap, fs, path::{Path, PathBuf},
};

use crate::{
    assets::{Asset, AssetId, AssetInstance, AssetKind, AssetStorage, MaterialAsset, ShaderAsset, TextureAsset}, project::watcher::{FileEvent, FileWatcher}, scene::Scene,
};

/// Корневой контейнер открытого проекта: объединяет хранилище ассетов, дерево сцены и наблюдатель ФС.
pub struct Project {
    pub root: PathBuf,
    /// AssetId to Asset Relative Path
    asset_rel_paths: HashMap<u64, PathBuf>,
    pub assets: AssetStorage,
    pub scene: Scene,
    pub watcher: Option<FileWatcher>,
    pub pending_events: Vec<FileEvent>,
}

impl Project {
    /// Открывает проект по пути `root`, запускает [`FileWatcher`] и загружает сцену с диска
    /// (либо создаёт начальный `scene.ron`, если проект открывается впервые).
    pub fn open(root: impl Into<PathBuf>) -> std::io::Result<Self> {
        let root = std::path::absolute(root.into())?;
        let watcher = FileWatcher::new(&root)
            .map_err(|e| eprintln!("[FileWatcher Error]: {e}"))
            .ok();

        let mut project = Self {
            root,
            asset_rel_paths: HashMap::new(),
            assets: AssetStorage::empty(),
            scene: Scene::new(),
            watcher,
            pending_events: Vec::new(),
        };

        if project.scene_path().exists() {
            project.reload_from_disk()?;
        } else {
            project.save()?;
        }

        Ok(project)
    }

    /// Находит относительный путь ассета по его AssetId
    pub fn asset_rel_path<T>(&self, id: AssetId<T>) -> Option<&Path> {
        self.asset_rel_paths.get(&id.raw).map(|p| p.as_path())
    }

    pub fn asset_abs_path<T>(&self, id: AssetId<T>) -> Option<PathBuf> {
        self.asset_rel_paths.get(&id.raw).map(|rel| self.abs_path(rel))
    }

    /// Преобразует относительный путь внутри проекта в полный путь на диске.
    pub fn abs_path(&self, rel_path: &Path) -> PathBuf {
        if rel_path.is_absolute() {
            rel_path.to_path_buf()
        } else {
            self.root.join(rel_path)
        }
    }

    // Проверяет, есть ли этот в пусть среди загруженные ассетов
    pub fn has_rel_path(&self, rel_path: &Path) -> bool {
        self.asset_rel_paths.values().any(|p| p == rel_path)
    }

    pub fn asset_filename<T>(&self, id: AssetId<T>) -> String {
        self.asset_rel_path(id)
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Missing".into())
    }

    /// Создаёт новую директорию со свободным именем (`New Folder`, `New Folder 1`, ...) внутри `current_rel_dir`.
    pub fn create_folder(&self, current_rel_dir: &Path) -> Result<PathBuf, String> {
        let base_dir = self.abs_path(current_rel_dir);
        let mut idx = 0;
        let dir_path = loop {
            let name = if idx == 0 {
                "New Folder".to_string()
            } else {
                format!("New Folder {idx}")
            };
            let candidate = base_dir.join(name);
            if !candidate.exists() {
                break candidate;
            }
            idx += 1;
        };
        fs::create_dir_all(&dir_path).map_err(|e| e.to_string())?;
        Ok(dir_path)
    }

    /// Создаёт новый ассет типа `T` со свободным именем в подпапке `rel_dir`,
    /// записывает его на диск и регистрирует в хранилище.
    pub fn create_asset<T: AssetKind>(&mut self, rel_dir: &Path) -> std::io::Result<Asset<T>> {
        let rel_path = self.unique_rel_path(rel_dir, T::DEFAULT_NAME, T::EXT);
        let abs_path = self.abs_path(&rel_path);
        let inst = AssetInstance::new(AssetId::generate(), T::default());
        T::create_file(&abs_path, &inst)?;
        self.asset_rel_paths.insert(inst.id.raw, rel_path);
        Ok(self.assets.insert(inst))
    }

    /// Загружает существующий ассет с диска по относительному пути `rel_path` и регистрирует его в памяти.
    pub fn load_asset<T: AssetKind>(&mut self, rel_path: &Path) -> std::io::Result<Asset<T>> {
        let abs_path = self.abs_path(rel_path);
        let inst = T::read_file(&abs_path)?;
        self.asset_rel_paths.insert(inst.id.raw, rel_path.to_path_buf());
        Ok(self.assets.insert(inst))
    }

    // Хелпер для переименовывания
    pub fn rename_entry(&mut self, old_rel: &Path, new_name: &str) -> std::io::Result<()> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Ok(());
        }
        let parent = old_rel.parent().unwrap_or(Path::new(""));
        let new_rel = if self.abs_path(old_rel).is_dir() {
            parent.join(trimmed)
        } else {
            match old_rel.extension() {
                Some(ext) => parent.join(trimmed).with_extension(ext),
                None => parent.join(trimmed),
            }
        };
        self.move_entry(old_rel, &new_rel)
    }

    /// Переименовывает или перемещает файл (с его `.meta`-спутником) или целую папку внутри проекта,
    /// обновляя `rel_path` у всех затронутых ассетов в памяти.
    pub fn move_entry(&mut self, old_rel: &Path, new_rel: &Path) -> std::io::Result<()> {
        if old_rel == new_rel {
            return Ok(());
        }
        let old_abs = self.abs_path(old_rel);
        let new_abs = self.abs_path(new_rel);

        if new_abs.exists() {
            return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "Target already exists"));
        }

        if old_abs.is_dir() {
            std::fs::rename(&old_abs, &new_abs)?;
            for path in self.asset_rel_paths.values_mut() {
                if let Ok(suffix) = path.strip_prefix(old_rel) {
                    *path = new_rel.join(suffix);
                }
            }
        } else {
            let ext = old_rel.extension().and_then(|e| e.to_str()).unwrap_or("");
            match ext {
                ShaderAsset::EXT => ShaderAsset::move_file(&old_abs, &new_abs)?,
                TextureAsset::EXT => TextureAsset::move_file(&old_abs, &new_abs)?,
                MaterialAsset::EXT => MaterialAsset::move_file(&old_abs, &new_abs)?,
                _ => std::fs::rename(&old_abs, &new_abs)?,
            }
            for path in self.asset_rel_paths.values_mut() {
                if path == old_rel {
                    *path = new_rel.to_path_buf();
                }
            }
        }
        Ok(())
    }

    pub fn delete_entry(&mut self, rel_path: &Path) -> std::io::Result<()> {
        let abs_path = self.abs_path(rel_path);
        if abs_path.is_dir() {
            std::fs::remove_dir_all(&abs_path)?;
            self.asset_rel_paths.retain(|_, p| !p.starts_with(rel_path));
        } else {
            let ext = rel_path.extension().and_then(|e| e.to_str()).unwrap_or("");
            match ext {
                ShaderAsset::EXT => ShaderAsset::delete_file(&abs_path)?,
                TextureAsset::EXT => TextureAsset::delete_file(&abs_path)?,
                MaterialAsset::EXT => MaterialAsset::delete_file(&abs_path)?,
                _ => {
                    if abs_path.exists() {
                        std::fs::remove_file(&abs_path)?;
                    }
                }
            }
            self.asset_rel_paths.retain(|_, p| p != rel_path);
        }
        self.assets.retain_by_raw_id(|id| self.asset_rel_paths.contains_key(&id));
        Ok(())
    }

    /// Копирует внешний файл с диска в директорию проекта `current_rel_dir` и регистрирует его, если это ассет.
    pub fn import_file(&mut self, current_rel_dir: &Path, src_file: &Path) -> std::io::Result<()> {
        let Some(file_name) = src_file.file_name() else {
            return Err(std::io::Error::new(std::io::ErrorKind::Other, "Invalid file name"));
        };
        let dst_rel = current_rel_dir.join(file_name);
        let dst_full = self.abs_path(&dst_rel);
        fs::copy(src_file, &dst_full)?;
        self.register_file(&dst_full);
        Ok(())
    }

    /// Регистрирует отдельный файл с диска в [`AssetStorage`], если он ещё не загружен.
    pub fn register_file(&mut self, full_path: &Path) {
        let Some(rel) = self.make_relative(full_path) else { return };
        if self.has_rel_path(&rel) { return; }
        match full_path.extension().and_then(|s| s.to_str()) {
            Some("wgsl") => {
                let _ = self.load_asset::<ShaderAsset>(&rel);
            }
            Some("tex") => {
                let _ = self.load_asset::<TextureAsset>(&rel);
            }
            Some("mat") => {
                let _ = self.load_asset::<MaterialAsset>(&rel);
            }
            _ => {}
        }
    }

    /// Опрашивает [`FileWatcher`] и синхронизирует состояние ассетов при создании, изменении или удалении файлов.
    pub fn poll_watcher(&mut self) {
        if let Some(watcher) = &self.watcher {
            watcher.poll(&mut self.pending_events);
        }
        let events = std::mem::take(&mut self.pending_events);
        for event in events {
            match event {
                FileEvent::Created(path) => {
                    if path.is_file() {
                        self.register_file(&path);
                    }
                }
                FileEvent::Modified(path) => {
                    let Some(rel) = self.make_relative(&path) else { continue };
                    for shader in &self.assets.shaders {
                        if self.asset_rel_path(shader.id()) == Some(rel.as_path()) {
                            shader.borrow_mut().data.dirty = true;
                        }
                    }
                    for texture in &self.assets.textures {
                        let is_tex_file = self.asset_rel_path(texture.id()) == Some(rel.as_path());
                        let mut inst = texture.borrow_mut();
                        if is_tex_file || inst.data.params.get().file_path.as_deref() == Some(path.as_path()) {
                            inst.data.params.mark_dirty();
                        }
                    }
                }
                FileEvent::Removed(path) => {
                    let Some(rel) = self.make_relative(&path) else { continue };
                    self.asset_rel_paths.retain(|_, p| p != rel.as_path() && !p.starts_with(rel.as_path()));

                    self.assets.retain_by_raw_id(|id| self.asset_rel_paths.contains_key(&id));
                }
            }
        }
    }

    /// Сохраняет дерево сцены (`scene.ron`) и все ассеты проекта на диск.
    pub fn save(&self) -> std::io::Result<()> {
        // Save Scene
        let scene_ron = ron::ser::to_string_pretty(&self.scene, ron::ser::PrettyConfig::default())
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        fs::write(self.scene_path(), scene_ron)?;
        
        // Save assets
        for shader in &self.assets.shaders {
            let shader = shader.borrow();
            if let Some(rel_path) = self.asset_rel_paths.get(&shader.id.raw) {
                let abs_path = self.abs_path(rel_path);
                ShaderAsset::write_file(&abs_path, &shader)?;
            }
        }
        for tex in &self.assets.textures {
            let tex = tex.borrow();
            if let Some(rel_path) = self.asset_rel_paths.get(&tex.id.raw) {
                let abs_path = self.abs_path(rel_path);
                TextureAsset::write_file(&abs_path, &tex)?;
            }
        }
        for mat in &self.assets.materials {
            let mat = mat.borrow();
            if let Some(rel_path) = self.asset_rel_paths.get(&mat.id.raw) {
                let abs_path = self.abs_path(rel_path);
                MaterialAsset::write_file(&abs_path, &mat)?;
            }
        }

        Ok(())
    }

     /// Полностью очищает кэш ассетов и заново загружает все файлы и `scene.ron` с диска.
    pub fn reload_from_disk(&mut self) -> std::io::Result<()> {
        self.assets = AssetStorage::empty();
        self.asset_rel_paths.clear();
        self.scan_dir()?;

        let scene_text = fs::read_to_string(self.scene_path())?;
        self.scene = ron::from_str(&scene_text)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        Ok(())
    }

    fn scan_dir(&mut self) -> std::io::Result<()> {
        let mut stack = vec![self.root.clone()];

        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir)?.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    self.register_file(&path);
                }
            }
        }

        Ok(())
    }

    pub fn make_relative(&self, full_path: &Path) -> Option<PathBuf> {
        full_path.strip_prefix(&self.root).ok().map(Path::to_path_buf)
    }

    pub fn scene_path(&self) -> PathBuf {
        self.root.join("scene.ron")
    }

    fn unique_rel_path(&self, rel_dir: &Path, base_name: &str, ext: &str) -> PathBuf {
        let mut idx = 0;
        loop {
            let file_name = if idx == 0 {
                format!("{base_name}.{ext}")
            } else {
                format!("{base_name}_{idx}.{ext}")
            };
            let candidate = rel_dir.join(file_name);
            if !self.abs_path(&candidate).exists() {
                return candidate;
            }
            idx += 1;
        }
    }
}