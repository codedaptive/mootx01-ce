// codechi:test rit
// The probe and registration forwards: audit-table and table existence,
// encryption pending, read-only registration, the schema-ledger read and the
// no-tables fact each come back as the base's answer.

use persistence_kit::*;

use super::support::{recording, schema, unopened_recording, unopened_recording_answering};

/// The base answers `true`, reached through `&dyn Storage`; the trait default
/// would answer `FeatureGated { "auditTableExists" }`.
#[test]
fn audit_table_exists_is_the_bases_answer() {
    let (base, wrapper) = recording();
    let storage: &dyn Storage = &wrapper;
    assert_eq!(storage.audit_table_exists(), Ok(true), "the wrapper returns the base's true, not the trait default FeatureGated");
    assert_eq!(base.calls(), vec!["audit_table_exists".to_string()]);
}

/// The wrapper reports the recording base's fixed `true` encryption-pending
/// answer (R-40), not the trait default `false`; this tests forwarding, not an
/// estate's plaintext/key-file state.
#[test]
fn encryption_pending_is_the_bases_answer() {
    let (base, wrapper) = recording();
    assert!(wrapper.encryption_pending(), "the wrapper returns the base's true, not the trait default false");
    assert_eq!(base.calls(), vec!["encryption_pending".to_string()]);
}

/// The in-memory base holds `items` at the declared version, so its read-only
/// registration succeeds; the trait default would refuse with `FeatureGated`.
#[test]
fn open_existing_is_the_bases_registration() {
    let (base, wrapper) = recording();
    wrapper.open_existing(&schema())
        .unwrap_or_else(|error| panic!("the base registers the declaration, not the trait default: {error:?}"));
    assert_eq!(base.calls(), vec!["open_existing derivation-sync-storage-forwarding".to_string()]);
}

/// The base answers true for `items` and false for an absent table; the trait
/// default answers `FeatureGated` for both.
#[test]
fn table_exists_is_the_bases_answer() {
    let (base, wrapper) = recording();
    assert_eq!(wrapper.table_exists("items").ok(), Some(true), "present table: the base's true");
    assert_eq!(wrapper.table_exists("absent").ok(), Some(false), "absent table: the base's false");
    assert_eq!(base.calls(), vec!["table_exists items".to_string(), "table_exists absent".to_string()]);
}

/// A never-opened base has no ledger and answers `Absent`; an opened base
/// answers `Version(1)` for the declared kit and `Version(0)` for a kit it
/// holds no row for. The trait default answers
/// `FeatureGated { "schemaLedgerVersion" }` for all three, so each `Ok`
/// below is the base's answer.
#[test]
fn schema_ledger_version_is_the_bases_answer() {
    let (unopened, wrapper) = unopened_recording();
    assert_eq!(wrapper.schema_ledger_version_for("derivation-sync-storage-forwarding").ok(),
        Some(SchemaLedgerVersion::Absent), "never-opened base: the base's Absent");
    assert_eq!(unopened.calls(), vec!["schema_ledger_version_for derivation-sync-storage-forwarding".to_string()]);

    let (base, wrapper) = recording();
    assert_eq!(wrapper.schema_ledger_version_for("derivation-sync-storage-forwarding").ok(),
        Some(SchemaLedgerVersion::Version(1)), "declared kit: the base's Version(1)");
    assert_eq!(wrapper.schema_ledger_version_for("unknown-kit").ok(),
        Some(SchemaLedgerVersion::Version(0)), "kit with no row: the base's Version(0), not Absent");
    assert_eq!(base.calls(), vec![
        "schema_ledger_version_for derivation-sync-storage-forwarding".to_string(),
        "schema_ledger_version_for unknown-kit".to_string(),
    ]);
}

/// The base answers `true` and the wrapper returns it, reached through `&dyn
/// Storage`; the trait default would answer `FeatureGated`, so this fails
/// without the forward.
#[test]
fn has_no_tables_true_reaches_base_once() {
    let (base, wrapper) = unopened_recording_answering(Some(Ok(true)));
    let storage: &dyn Storage = &wrapper;
    assert_eq!(storage.has_no_tables(), Ok(true), "the wrapper returns the base's true, not the trait default FeatureGated");
    assert_eq!(base.calls(), vec!["has_no_tables".to_string()], "the base is called exactly once");
}

/// The base answers `false` and the wrapper returns it, reached through `&dyn
/// Storage`; the trait default would answer `FeatureGated`, so this fails
/// without the forward.
#[test]
fn has_no_tables_false_reaches_base_once() {
    let (base, wrapper) = unopened_recording_answering(Some(Ok(false)));
    let storage: &dyn Storage = &wrapper;
    assert_eq!(storage.has_no_tables(), Ok(false), "the wrapper returns the base's false, not the trait default FeatureGated");
    assert_eq!(base.calls(), vec!["has_no_tables".to_string()], "the base is called exactly once");
}

/// The base fails with a distinct typed sentinel and the wrapper propagates that
/// exact case and payload, not the trait default's `FeatureGated`, through
/// `&dyn Storage`; a missing forward fails the assertion.
#[test]
fn has_no_tables_typed_error_reaches_base_once() {
    let sentinel = StorageError::BackendError { underlying: "no-tables-forward-sentinel".into() };
    let (base, wrapper) = unopened_recording_answering(Some(Err(sentinel.clone())));
    let storage: &dyn Storage = &wrapper;
    assert_eq!(storage.has_no_tables(), Err(sentinel), "the wrapper propagates the base's BackendError sentinel unchanged");
    assert_eq!(base.calls(), vec!["has_no_tables".to_string()], "the base is called exactly once");
}
