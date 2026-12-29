// codechi:test rit
//! `Storage::audit_table_exists` on InMemory, the trait default, and the
//! test-support wrappers that forward it. The SQLite and PostgreSQL cases are
//! in `integration/audit_table_exists_tests.rs`.

use crate::table_exists_tests::MinimalConformer;

use persistence_kit::audit_log::AuditEvent;
use persistence_kit::error::StorageError;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::Storage;
use substrate_types::hlc::HLC;
use uuid::Uuid;

fn inmemory() -> InMemoryStorage {
    InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory))
}

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "audit_exists",
        1,
        vec![TableDeclaration::new("items", vec![ColumnDeclaration::text("id")], vec!["id".into()])],
    )
}

fn event() -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::nil(),
        row_id: Uuid::new_v4(),
        hlc: HLC { physical_time: 1_790_000_000_000, logical_count: 0, node_id: 1 },
        verb: "capture".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 0,
        after_operational: 0,
        after_provenance: 0,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "test".into(),
        reason: None,
    }
}

/// An InMemory store whose audit table one append has materialized.
fn inmemory_with_audit() -> InMemoryStorage {
    let storage = inmemory();
    storage.audit_log().append(event()).expect("audit append");
    storage
}

/// The virtual audit table exists only once a non-empty append materializes it.
#[test]
fn audit_table_exists_on_in_memory() {
    let cases: [(&str, fn() -> InMemoryStorage, bool); 4] = [
        ("fresh storage", inmemory, false),
        ("after open", || {
            let storage = inmemory();
            storage.open(&schema()).expect("open schema");
            storage
        }, false),
        ("after one audit append", inmemory_with_audit, true),
        ("after an empty append_batch", || {
            let storage = inmemory();
            storage.audit_log().append_batch(Vec::new()).expect("empty batch");
            storage
        }, false),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(name, setup, expected)| {
            let got = setup().audit_table_exists();
            (got != Ok(*expected)).then(|| format!("{name}: expected Ok({expected}), got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A conformer that implements no `audit_table_exists` gets the trait default.
#[test]
fn audit_table_exists_default_is_feature_gated() {
    assert_eq!(
        MinimalConformer::new().audit_table_exists(),
        Err(StorageError::FeatureGated { feature: "auditTableExists".into() })
    );
}

/// The test-support wrappers forward to their inner store, not the default.
#[cfg(feature = "test-support")]
#[test]
fn audit_table_exists_is_forwarded_by_test_wrappers() {
    use persistence_kit::test_support::{BlockHandleOnlyStorage, FaultCell, FaultingStorage};
    use std::sync::Arc;

    let faulting = FaultingStorage::new(Arc::new(inmemory_with_audit()), FaultCell::for_table("nothing"));
    assert_eq!(faulting.audit_table_exists(), Ok(true), "FaultingStorage");
    let block_handle_only = BlockHandleOnlyStorage::new(Arc::new(inmemory_with_audit()));
    assert_eq!(block_handle_only.audit_table_exists(), Ok(true), "BlockHandleOnlyStorage");
}
