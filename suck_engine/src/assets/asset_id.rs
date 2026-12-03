use std::{
    fmt, hash::{Hash, Hasher}, marker::PhantomData, sync::atomic::{AtomicU64, Ordering}, time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

static ID_COUNTER: AtomicU64 = AtomicU64::new(1);


/// Уникальный постоянный идентификатор ассета, привязанный к конкретному типу `T`.
///
/// Генерируется один раз при создании ассета и сохраняется в его файле на диске,
/// благодаря чему ссылки между ассетами не ломаются при переименовании или перемещении файлов.
#[derive(Serialize, Deserialize)]
#[serde(transparent, bound = "")]
pub struct AssetId<T> {
    pub raw: u64,
    #[serde(skip)]
    _marker: PhantomData<fn() -> T>,
}

impl<T> AssetId<T> {
    /// Генерирует новый уникальный идентификатор на основе текущего времени (в микросекундах)
    /// и монотонного атомарного счётчика.
    pub fn generate() -> Self {
        let time_part = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_micros() as u64)
            .unwrap_or(1);
        let seq = ID_COUNTER.fetch_add(1, Ordering::Relaxed) & 0xFFFF;
        let raw = ((time_part & 0x0000_FFFF_FFFF_FFFF) << 16) | seq;
        Self {
            raw: raw.max(1),
            _marker: PhantomData,
        }
    }
}

impl<T> Copy for AssetId<T> {}

impl<T> Clone for AssetId<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> PartialEq for AssetId<T> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl<T> Eq for AssetId<T> {}

impl<T> Hash for AssetId<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.hash(state);
    }
}

impl<T> fmt::Debug for AssetId<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("AssetId").field(&self.raw).finish()
    }
}
