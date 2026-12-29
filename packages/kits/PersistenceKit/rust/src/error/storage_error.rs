//! `StorageError`: every error the storage surface returns.

use crate::types::ColumnType;

#[derive(Debug, Clone, PartialEq)]
pub enum StorageError {
    BackendUnavailable {
        reason: String,
    },
    NotAPersistenceKitStore {
        location: String,
    },
    SchemaMismatch {
        expected: i32,
        actual: i32,
    },
    MigrationFailed {
        version: i32,
        reason: String,
    },
    ConstraintViolation {
        detail: String,
    },
    PoolExhausted {
        timeout_secs: f64,
    },
    TransactionConflict {
        detail: String,
    },
    /// The open transaction ended underneath its block after a failed
    /// statement: SQLite rolled the whole transaction back by itself (a full
    /// disk or an I/O error), or a PostgreSQL statement failed and the server
    /// aborted the transaction. The block fails with this error; no operation
    /// the block makes after the error, and no COMMIT, reaches the database
    /// (PERSISTENCEKIT_SPEC B-2c).
    TransactionEnded {
        detail: String,
    },
    TypeMismatch {
        column: String,
        expected: ColumnType,
        actual: String,
    },
    RowNotFound {
        table: String,
        key: String,
    },
    DuplicateKey {
        table: String,
        key: String,
    },
    InvalidQuery {
        detail: String,
    },
    AppendOnlyViolation {
        table: String,
    },
    BackendError {
        underlying: String,
    },
    /// A stored value could not be parsed back to its declared type. The
    /// `stored_text` field carries the raw string from SQLite for diagnosis.
    /// Thrown instead of silently substituting a default (e.g. Uuid::nil()
    /// or timestamp 0) so callers know their data is corrupt.
    CorruptStoredValue {
        table: String,
        column: String,
        stored_text: String,
    },
    /// The supplied `EstateConfiguration` contains a value that is invalid for
    /// the current platform or runtime. For example, selecting `NlTagger` on
    /// a non-Apple platform (where `NaturalLanguage` is unavailable) produces
    /// this error at configuration validation time. A PostgreSQL connection
    /// string the parser refuses raises it at open, with the reason `invalid
    /// connection string: <reason>` and never the string, which carries the
    /// password (PERSISTENCEKIT_SPEC I-9a). Fail-closed: an invalid
    /// configuration is rejected before any storage is opened.
    InvalidConfiguration {
        reason: String,
    },
    /// A storage surface exists but is gated off until its prerequisites land. The
    /// `feature` string names the gate so the caller knows which capability is
    /// unavailable and why.
    ///
    /// The as-of query gate stays closed until lineage-wide expunge and the erasure
    /// overlay both land, preventing the governance defect where an as-of read
    /// resurfaces un-erased payload from a superseded lineage version.
    FeatureGated {
        feature: String,
    },
    /// A caller-supplied SQL identifier (column name, table name) contains
    /// characters outside the safe set `[A-Za-z_][A-Za-z0-9_]*`. Allowing
    /// arbitrary identifiers into a dynamically-constructed SELECT list is a
    /// SQL-injection vector even when the name is double-quoted, because a
    /// name containing `"` can break out of the quoting and alter the query.
    InvalidIdentifier {
        name: String,
    },
    UndeclaredColumn {
        table: String,
        column: String,
    },
    /// SQLite initialization failed in this process (R-272). Every later open
    /// routed through `sqlite_open_v2` is refused until the process restarts;
    /// nothing was opened. `rc` is the recorded SQLite initialization result.
    /// The pinned Display text names `sqliteOpenV2` in both ports to remain
    /// byte-equal to EstateEncryption's text.
    SqliteInitializeFailed {
        rc: i32,
    },
    StorageLayoutRequiresMigration {
        stored_version: i32,
        current_version: i32,
    },
    FrozenSchemaRequiresMigration {
        kit_id: String,
        stored_version: i32,
        declared_version: i32,
    },
}
