use serde::{Deserialize, Serialize};
use persistence_kit::StorageEvent;

/// Codable mirror of PersistenceKit::StorageEvent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SyncEventKind {
    Insert,
    Update,
    Delete,
}

impl From<StorageEvent> for SyncEventKind {
    fn from(e: StorageEvent) -> Self {
        match e {
            StorageEvent::Insert => SyncEventKind::Insert,
            StorageEvent::Update => SyncEventKind::Update,
            StorageEvent::Delete => SyncEventKind::Delete,
        }
    }
}

impl From<SyncEventKind> for StorageEvent {
    fn from(e: SyncEventKind) -> Self {
        match e {
            SyncEventKind::Insert => StorageEvent::Insert,
            SyncEventKind::Update => StorageEvent::Update,
            SyncEventKind::Delete => StorageEvent::Delete,
        }
    }
}
