// codechi:test zut
//! Every forwarded call reaches the base; `table_exists` and
//! `schema_ledger_version_for` give the base's answer.

use std::sync::Arc;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::*;
use uuid::Uuid;
use super::support::{COPY_ITEMS, schema, wrappers, recording};

/// Each wrapper hands a merge and the bulk-write, deferred-checkpoint and
/// index-drop brackets to its base, and runs each block once.
#[test]
fn every_forwarded_call_reaches_the_base() {
    for name in ["InboundSyncStorage", "SensitivityFilteredStorage"] {
        let base = recording(false, None);
        let as_storage: Arc<dyn Storage> = base.clone();
        let (_, wrapper) = wrappers(&as_storage).into_iter().find(|(n, _)| *n == name).unwrap();
        // InMemory has no file to attach: the base's own refusal comes back.
        match wrapper.merge_shard("/nonexistent/shard.sqlite", &[COPY_ITEMS.to_string()]) {
            Err(StorageError::FeatureGated { feature }) => assert_eq!(feature, "mergeShard", "{name}"),
            other => panic!("{name}: expected the base's FeatureGated, got {other:?}"),
        }
        // The outcomes are ignored; the recorded calls below are what is checked.
        let _ = wrapper.table_exists("items");
        let _ = wrapper.open_existing(&schema());
        let mut runs = 0;
        wrapper.with_bulk_writes(&mut || { runs += 1; Ok(()) }).unwrap();
        wrapper.with_deferred_checkpoints(4096, &mut || { runs += 1; Ok(()) }).unwrap();
        wrapper.with_indices_dropped(&["idx_a", "idx_b"], &mut || { runs += 1; Ok(()) }).unwrap();
        assert_eq!(runs, 3, "{name}: each block ran once");
        assert_eq!(base.calls(), vec![
            "merge_shard /nonexistent/shard.sqlite".to_string(),
            "table_exists items".to_string(),
            "open_existing".to_string(),
            "with_bulk_writes".to_string(),
            "with_deferred_checkpoints 4096".to_string(),
            "with_indices_dropped idx_a,idx_b".to_string(),
        ], "{name}: every call reached the base");
    }
}

/// Each wrapper over a real storage answers `table_exists` with the base's
/// answer: true for an opened table, false for an absent one. The trait default
/// answers `FeatureGated`, which would hide the table from R-7's ledger probe
/// through a stacked wrapper.
#[test]
fn table_exists_is_the_bases_answer() {
    for name in ["InboundSyncStorage", "SensitivityFilteredStorage"] {
        let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
        base.open(&schema()).unwrap();
        let (_, wrapper) = wrappers(&base).into_iter().find(|(n, _)| *n == name).unwrap();
        assert_eq!(wrapper.table_exists("items"), Ok(true), "{name}: the opened table exists");
        assert_eq!(wrapper.table_exists("absent"), Ok(false), "{name}: an absent table does not");
    }
}

/// Each wrapper over a real storage answers `schema_ledger_version_for` with
/// the base's ledger: `Absent` before any open, the opened kit's version after,
/// and `Version(0)` for a kit with no row. The trait default answers
/// `FeatureGated`, so a caller holding the seam could not tell an absent ledger
/// from a ledger with no row for the kit.
#[test]
fn schema_ledger_version_is_the_bases_answer() {
    for name in ["InboundSyncStorage", "SensitivityFilteredStorage"] {
        let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
        let (_, wrapper) = wrappers(&base).into_iter().find(|(n, _)| *n == name).unwrap();
        assert_eq!(wrapper.schema_ledger_version_for("k"), Ok(SchemaLedgerVersion::Absent),
            "{name}: a never-opened base has no ledger");
        base.open(&schema()).unwrap();
        assert_eq!(wrapper.schema_ledger_version_for(&schema().kit_id), Ok(SchemaLedgerVersion::Version(schema().version)),
            "{name}: the opened kit's row records its version");
        assert_eq!(wrapper.schema_ledger_version_for("k"), Ok(SchemaLedgerVersion::Version(0)),
            "{name}: a kit with no row reads 0 once the ledger exists");
    }
}
