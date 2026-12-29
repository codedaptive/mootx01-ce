//! `SchemaLedgerVersion`: the answer of `Storage::schema_ledger_version_for`.

/// The answer of `Storage::schema_ledger_version_for`: whether the schema
/// ledger exists, and if it does, the version it records for one kit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SchemaLedgerVersion {
    /// The ledger base table does not exist: SQLite's `_storagekit_migrations`,
    /// PostgreSQL's `_storagekit_meta`, or on InMemory no `open` or `migrate`
    /// has passed identifier validation on this instance outside a transaction
    /// that was later rolled back.
    Absent,
    /// The ledger exists. The value is the version recorded for the kit, and
    /// 0 when the ledger holds no row for it.
    Version(i32),
}
