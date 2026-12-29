//! `EstateStorageBackend`: the backend an estate runs on.

/// Which persistence backend the registry's default estate runs on, as the
/// admin surface reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateStorageBackend {
    Sqlite,
    Postgresql,
    InMemory,
}
