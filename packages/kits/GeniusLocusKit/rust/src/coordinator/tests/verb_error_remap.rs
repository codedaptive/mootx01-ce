// codechi:test zut
//! How `remap` turns a LocusKit error into a typed `VerbError`.

#[test]
fn remap_storage_failure_keeps_class() {
    use persistence_kit::error::{StorageError as E, StorageErrorClass as C};
    use persistence_kit::types::ColumnType;
    let rows = vec![
        (E::NotAPersistenceKitStore { location: "db".into() }, C::NotAPersistenceKitStore, "not a PersistenceKit store: db holds tables but no PersistenceKit schema ledger and no _storagekit_audit table; nothing was written"),
        (E::BackendUnavailable { reason: "disk".into() }, C::BackendUnavailable, "backend unavailable: disk"),
        (E::SchemaMismatch { expected: 1, actual: 2 }, C::SchemaMismatch, "schema mismatch: expected v1, got v2"),
        (E::MigrationFailed { version: 2, reason: "disk".into() }, C::MigrationFailed, "migration to v2 failed: disk"),
        (E::StorageLayoutRequiresMigration { stored_version: 1, current_version: 2 }, C::StorageLayoutRequiresMigration, "storage layout requires migration: persistence-kit-layout at 1, current 2; run mootx01 upgrade"),
        (E::FrozenSchemaRequiresMigration { kit_id: "kit".into(), stored_version: 1, declared_version: 2 }, C::FrozenSchemaRequiresMigration, "frozen schema requires migration: kit; run mootx01 upgrade"),
        (E::ConstraintViolation { detail: "bad".into() }, C::ConstraintViolation, "constraint violation: bad"),
        (E::PoolExhausted { timeout_secs: 2.0 }, C::PoolExhausted, "connection pool exhausted after 2s"),
        (E::TransactionConflict { detail: "busy".into() }, C::TransactionConflict, "transaction conflict: busy"),
        (E::TransactionEnded { detail: "ended".into() }, C::TransactionEnded, "transaction ended: ended"),
        (E::TypeMismatch { column: "c".into(), expected: ColumnType::Text, actual: "a".into() }, C::TypeMismatch, "type mismatch on column c: expected text, got a"),
        (E::RowNotFound { table: "t".into(), key: "k".into() }, C::RowNotFound, "row not found: t.k"),
        (E::DuplicateKey { table: "t".into(), key: "k".into() }, C::DuplicateKey, "duplicate key in t: k"),
        (E::InvalidQuery { detail: "bad".into() }, C::InvalidQuery, "invalid query: bad"),
        (E::AppendOnlyViolation { table: "t".into() }, C::AppendOnlyViolation, "table t is append-only"),
        (E::BackendError { underlying: "io".into() }, C::BackendError, "backend error: io"),
        (E::CorruptStoredValue { table: "t".into(), column: "c".into(), stored_text: "bad".into() }, C::CorruptStoredValue, "corrupt stored value in t.c: cannot parse \"bad\""),
        (E::InvalidConfiguration { reason: "bad".into() }, C::InvalidConfiguration, "invalid estate configuration: bad"),
        (E::FeatureGated { feature: "f".into() }, C::FeatureGated, "feature gated: f is not yet enabled"),
        (E::InvalidIdentifier { name: "bad".into() }, C::InvalidIdentifier, "invalid SQL identifier: \"bad\" — only [A-Za-z_][A-Za-z0-9_]* is allowed"),
        (E::UndeclaredColumn { table: "t".into(), column: "c".into() }, C::UndeclaredColumn, "projected read refused: table t does not declare column c"),
        (E::SqliteInitializeFailed { rc: 5 }, C::SqliteInitializeFailed, "SQLite failed to initialise in this process (rc=5); every open routed through sqliteOpenV2 is refused until the process restarts, and nothing was opened"),
    ];
    let mut failures = Vec::new();
    for (error, class, reason) in rows {
        let actual = super::remap("capture", "", locus_kit::error::LocusKitError::Storage(error));
        let expected = super::VerbError::UnderlyingStorageFailure { verb: "capture".into(), class, reason: reason.into() };
        if actual != expected { failures.push(format!("{class:?}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn remap_discipline_violation_yields_typed_case() {
    assert_eq!(
        super::remap("mutate", "", locus_kit::error::LocusKitError::DisciplineViolation {
            from: 1, to: 3, reason: "illegal belief transition".to_string(),
        }),
        super::VerbError::DisciplineViolation {
            verb: "mutate".to_string(), from: 1, to: 3,
            reason: "illegal belief transition".to_string(),
        }
    );
}

#[test]
fn remap_discipline_violation_keeps_raw_states() {
    assert_eq!(
        super::remap("supersede", "", locus_kit::error::LocusKitError::DisciplineViolation {
            from: 0, to: 7, reason: "x".to_string(),
        }),
        super::VerbError::DisciplineViolation {
            verb: "supersede".to_string(), from: 0, to: 7, reason: "x".to_string(),
        }
    );
}

#[test]
fn remap_s3_constant_still_yields_ever_accepted_refused() {
    assert_eq!(
        super::remap("expunge", "", locus_kit::error::LocusKitError::DisciplineViolation {
            from: 3, to: 33,
            reason: locus_kit::drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL.to_string(),
        }),
        super::VerbError::EverAcceptedRefused { verb: "expunge".to_string() }
    );
}
