// `EstateBackendKind`: the backend an admin client requests. Its raw values are
// estate_backend_kind_raw.rs.

/// The storage backend an admin client requests for a new estate. PostgreSQL is
/// intentionally absent: it needs Keychain-held credentials, which this host does
/// not read. MOOT_MGR_SPEC §16, Backends lists only InMemory and SQLite.
///
/// The raw strings (`"InMemory"` / `"SQLite"`) are the wire values and must not
/// change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateBackendKind {
    /// Volatile in-memory backend — data is lost on process exit.
    InMemory,
    /// Durable SQLite file backend.
    Sqlite,
}
