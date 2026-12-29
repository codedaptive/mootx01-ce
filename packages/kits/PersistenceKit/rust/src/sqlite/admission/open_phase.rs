use super::SqliteEstateFileState;

/// How a storage's connection was opened. Lives in the shared connection state
/// so `activate(&self)` can move it on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::sqlite) enum OpenPhase {
    /// `SqliteStorage::new`.
    Ordinary,
    /// `SqliteStorage::admit`, before `activate`: `query_only` is on, the close
    /// does not checkpoint, and the deferred setup has not run.
    Admitted(SqliteEstateFileState),
    /// `SqliteStorage::admit`, after `activate`: an ordinary connection that
    /// still reports the state the admission found.
    Activated(SqliteEstateFileState),
    Frozen(SqliteEstateFileState),
}
