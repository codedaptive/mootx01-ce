//! StorageEvent: the row mutation kinds an observer subscribes to.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StorageEvent {
    Insert,
    Update,
    Delete,
}
