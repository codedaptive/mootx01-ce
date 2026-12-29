//! SqliteTempStore: where a SQLite connection keeps temporary data.

/// Where each SQLite connection an `EstateConfiguration` opens keeps its
/// temporary tables and indexes (`EstateConfiguration::sqlite_temp_store`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SqliteTempStore {
    /// Issues no PRAGMA: the connection keeps the engine's compiled default.
    /// Both engines are built with `SQLITE_TEMP_STORE=2`
    /// (packages/libs/SQLCipher/rust/build.rs), so temporary data is already
    /// kept in memory.
    #[default]
    SqliteDefault,
    /// Issues `PRAGMA temp_store = MEMORY` on each connection.
    Memory,
}
