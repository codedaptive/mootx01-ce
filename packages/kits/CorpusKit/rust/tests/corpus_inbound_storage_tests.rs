// codechi:test rit
//! Past 150 lines: forwarding tests share the same wrapper and recorder setup.

use super::forward_recording_storage::ForwardRecordingStorage;
use corpus_kit::CorpusInboundSyncStorage;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, BulkWriteOptions, Column, ColumnDeclaration, EstateConfiguration, GroupKey,
    RowGroupCount, SchemaDeclaration, Storage, StorageError, StoragePredicate, TableDeclaration, TypedValue,
    WalCheckpointMode, WalCheckpointResult,
};
use std::sync::Arc;
use uuid::Uuid;

/// The inbound storage forwards the base's table-presence answer unchanged.
#[test]
fn inbound_storage_forwards_has_no_tables() {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::nil(),
        BackendConfiguration::InMemory,
    )));
    let wrapper = CorpusInboundSyncStorage::new(Arc::clone(&base));

    assert_eq!(base.has_no_tables(), Ok(true));
    assert_eq!(wrapper.has_no_tables(), Ok(true));

    base.open(&SchemaDeclaration::new("tx", 1, vec![])).unwrap();
    assert_eq!(base.has_no_tables(), Ok(false));
    assert_eq!(wrapper.has_no_tables(), Ok(false));
}

#[test]
fn inbound_storage_forwards_count_grouped() {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::nil(),
        BackendConfiguration::InMemory,
    )));
    let wrapper = CorpusInboundSyncStorage::new(Arc::clone(&base));
    base.open(&SchemaDeclaration::new("sample", 1, vec![
        TableDeclaration::new("items", vec![ColumnDeclaration::text("label")], vec!["label".into()]),
    ])).unwrap();
    for label in ["A", "a", "b"] {
        base.row_store().insert("items", [("label".into(), TypedValue::Text(label.into()))].into()).unwrap();
    }
    assert_eq!(
        wrapper.row_store().count_grouped(
            "items",
            &GroupKey::AsciiLowercased("label".into()),
            Some(&StoragePredicate::Neq(Column::new("items", "label"), TypedValue::Text("b".into()))),
        ),
        Ok(vec![RowGroupCount { key: Some("a".into()), count: 2 }])
    );
}

#[test]
fn inbound_storage_forwards_bulk_write_options() {
    for (name, row) in [
        ("DURABLE", BulkWriteOptions::DURABLE),
        ("RELAXED_DURABILITY", BulkWriteOptions::RELAXED_DURABILITY),
    ] {
        let recorder = Arc::new(ForwardRecordingStorage::new());
        let base: Arc<dyn Storage> = recorder.clone();
        let wrapper = CorpusInboundSyncStorage::new(base);
        let mut ran = 0;

        let result = wrapper.with_bulk_writes_options(row, &mut || {
            ran += 1;
            Ok(())
        });
        assert!(result.is_ok(), "{name}: {result:?}");
        assert_eq!(ran, 1, "{name}: block runs once");
        let recorded = recorder.recorded();
        assert_eq!(recorded, vec![row], "{name}: options reach the base");
    }
}

#[test]
fn inbound_storage_forwards_indices_dropped() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let base: Arc<dyn Storage> = recorder.clone();
    let wrapper = CorpusInboundSyncStorage::new(base);
    let mut ran = 0;

    let result = wrapper.with_indices_dropped(&["idx_b", "idx_a"], &mut || {
        ran += 1;
        Ok(())
    });
    assert_eq!(result, Ok(()));
    assert_eq!(ran, 1);
    assert_eq!(
        recorder.recorded_index_names(),
        vec![vec!["idx_b".to_string(), "idx_a".to_string()]]
    );
}

#[test]
fn inbound_storage_forwards_audit_table_exists() {
    for row in [true, false] {
        let recorder = Arc::new(ForwardRecordingStorage::with_audit_answer(row));
        let base: Arc<dyn Storage> = recorder.clone();
        let wrapper = CorpusInboundSyncStorage::new(base);

        assert_eq!(wrapper.audit_table_exists(), Ok(row), "answer {row}");
        assert_eq!(recorder.audit_calls(), 1, "answer {row}");
    }
}

#[test]
fn inbound_storage_forwards_encryption_pending() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    assert!(wrapper.encryption_pending());
    assert_eq!(*recorder.calls.lock().unwrap(), ["encryption_pending"]);
}

#[test]
fn inbound_storage_forwards_open_existing() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    assert_eq!(wrapper.open_existing(&SchemaDeclaration::new("sample", 7, vec![])), Ok(()));
    assert_eq!(*recorder.calls.lock().unwrap(), ["open_existing:sample:7:0"]);
}

#[test]
fn inbound_storage_forwards_table_exists() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    assert_eq!(wrapper.table_exists("items"), Ok(true));
    assert_eq!(*recorder.calls.lock().unwrap(), ["table_exists:items"]);
}

#[test]
fn inbound_storage_forwards_schema_ledger_version() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    assert_eq!(wrapper.schema_ledger_version_for("sample"), Ok(persistence_kit::SchemaLedgerVersion::Version(17)));
    assert_eq!(*recorder.calls.lock().unwrap(), ["schema_ledger_version_for:sample"]);
}

#[test]
fn inbound_storage_forwards_bulk_writes() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    let mut ran = 0;
    assert_eq!(wrapper.with_bulk_writes(&mut || { ran += 1; Ok(()) }), Ok(()));
    assert_eq!(ran, 1);
    assert_eq!(*recorder.calls.lock().unwrap(), ["with_bulk_writes"]);
}

#[test]
fn inbound_storage_forwards_checkpoint_wal() {
    let mut failed = Vec::new();
    for (name, mode, answer, call) in [
        ("passive success", WalCheckpointMode::Passive, Ok(WalCheckpointResult { busy: true, log: 11, checkpointed: 7 }), "checkpoint_wal:Passive"),
        ("truncate success", WalCheckpointMode::Truncate, Ok(WalCheckpointResult { busy: true, log: 11, checkpointed: 7 }), "checkpoint_wal:Truncate"),
        ("truncate error", WalCheckpointMode::Truncate, Err(StorageError::BackendError { underlying: "sentinel checkpoint".into() }), "checkpoint_wal:Truncate"),
    ] {
        let recorder = Arc::new(ForwardRecordingStorage::with_checkpoint_answer(answer.clone()));
        let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
        let result = wrapper.checkpoint_wal(mode);
        if std::panic::catch_unwind(|| assert_eq!(result, answer, "{name}: answer")).is_err() {
            failed.push(name);
        }
        let calls = recorder.calls.lock().unwrap().clone();
        if std::panic::catch_unwind(|| assert_eq!(calls, [call], "{name}: calls")).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn inbound_storage_forwards_deferred_checkpoints() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    let mut ran = 0;
    assert_eq!(wrapper.with_deferred_checkpoints(1234, &mut || { ran += 1; Ok(()) }), Ok(()));
    assert_eq!(ran, 1);
    assert_eq!(*recorder.calls.lock().unwrap(), ["with_deferred_checkpoints:1234"]);
}

#[test]
fn inbound_storage_forwards_capture_inventory_snapshot() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    let result = wrapper.capture_inventory_snapshot(persistence_kit::InventorySnapshotLimits::new(12, 345).unwrap());
    assert!(matches!(result, Err(persistence_kit::InventorySnapshotError::RowLimitExceeded { table, limit: 7 }) if table == "sentinel"));
    assert_eq!(*recorder.calls.lock().unwrap(), ["capture_inventory_snapshot:12:345"]);
}

#[test]
fn inbound_storage_forwards_dataset_store() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    assert!(wrapper.dataset_store().is_ok());
    assert_eq!(*recorder.calls.lock().unwrap(), ["dataset_store"]);
}

#[test]
fn inbound_storage_forwards_merge_shard() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    assert_eq!(wrapper.merge_shard("shard.db", &["COPY one".into(), "COPY two".into()]), Ok(()));
    assert_eq!(*recorder.calls.lock().unwrap(), ["merge_shard:shard.db:[\"COPY one\", \"COPY two\"]"]);
}

#[test]
fn inbound_storage_forwards_current_schema_version_for() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    assert_eq!(wrapper.current_schema_version(), Ok(0));
    assert_eq!(wrapper.current_schema_version_for("sample"), Ok(17));
    assert_eq!(*recorder.calls.lock().unwrap(), ["current_schema_version_for:sample"]);
}

#[test]
fn inbound_storage_forwards_estimated_reclaimable_bytes() {
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    assert_eq!(wrapper.estimated_reclaimable_bytes(), Ok(1234));
    assert_eq!(*recorder.calls.lock().unwrap(), ["estimated_reclaimable_bytes"]);
}

#[test]
fn inbound_storage_forwards_perform_maintenance() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let recorder = Arc::new(ForwardRecordingStorage::new());
    let wrapper = CorpusInboundSyncStorage::new(recorder.clone());
    let progress = AtomicUsize::new(0);
    let cancelled = AtomicUsize::new(0);
    let report = wrapper.perform_maintenance(
        Some(&|event| { assert_eq!(event.total_phases, 1); progress.fetch_add(1, Ordering::SeqCst); }),
        Some(&|| { cancelled.fetch_add(1, Ordering::SeqCst); false }),
    ).unwrap();
    assert_eq!(report.backend, "sentinel");
    assert_eq!(report.note.as_deref(), Some("recorded"));
    assert_eq!(progress.load(Ordering::SeqCst), 1);
    assert_eq!(cancelled.load(Ordering::SeqCst), 1);
    assert_eq!(*recorder.calls.lock().unwrap(), ["perform_maintenance:true:true"]);
}
