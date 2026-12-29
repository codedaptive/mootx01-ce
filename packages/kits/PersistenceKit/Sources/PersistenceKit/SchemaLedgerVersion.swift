// SchemaLedgerVersion.swift
//
// The answer of `Storage.schemaLedgerVersion(for:)`: whether the schema-version
// ledger exists at all, and when it does, the version it records for one kit.

/// What a backend's schema-version ledger says about one kit.
///
/// `currentSchemaVersion(for:)` folds both "no ledger" and "no row" into 0;
/// this type keeps "no ledger" apart, so a caller can tell an estate that never
/// ran a ledger DDL from one whose ledger simply has no row for the kit.
public enum SchemaLedgerVersion: Sendable, Equatable, Hashable {
    /// The ledger table does not exist on the backend (SQLite
    /// `_storagekit_migrations`, PostgreSQL `_storagekit_meta`; on InMemory,
    /// no `open` or `migrate` has passed identifier validation on this instance
    /// outside a transaction that was later rolled back).
    case absent
    /// The ledger exists. The associated value is the version recorded for the
    /// kit, and 0 when the ledger holds no row for it.
    case version(Int)
}
