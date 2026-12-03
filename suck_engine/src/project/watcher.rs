use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

#[derive(Debug, Clone)]
pub enum FileEvent {
    Modified(PathBuf),
    Created(PathBuf),
    Removed(PathBuf),
}

pub struct FileWatcher {
    _watcher: RecommendedWatcher,
    rx: Receiver<notify::Result<notify::Event>>,
}

impl FileWatcher {
    pub fn new(root: &Path) -> notify::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(tx)?;
        watcher.watch(root, RecursiveMode::Recursive)?;
        Ok(Self {
            _watcher: watcher,
            rx,
        })
    }

    /// Забирает все накопившиеся события с прошлого кадра без блокировки
    pub fn poll(&self, out: &mut Vec<FileEvent>) {
        out.clear();
        while let Ok(res) = self.rx.try_recv() {
            let Ok(event) = res else { continue };
            for path in event.paths {
                match event.kind {
                    EventKind::Create(_) => out.push(FileEvent::Created(path)),
                    EventKind::Modify(_) => out.push(FileEvent::Modified(path)),
                    EventKind::Remove(_) => out.push(FileEvent::Removed(path)),
                    _ => {}
                }
            }
        }
    }
}