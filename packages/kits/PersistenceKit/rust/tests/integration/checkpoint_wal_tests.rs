use crate::checkpoint_wal_support::{admitted, config, open_storage, row};
use crate::common::ScratchDir;
use persistence_kit::{IsolationLevel, SqliteStorage, Storage, StorageError, TypedValue, WalCheckpointMode};

#[test]
fn checkpoint_wal_modes_report_the_wal() {
    let scratch = ScratchDir::new("pk-checkpoint-modes");
    let storage = open_storage(&scratch);
    for id in ["one", "two", "three"] {
        storage.row_store().insert("items", row(id)).unwrap();
    }
    let passive = storage.checkpoint_wal(WalCheckpointMode::Passive).unwrap();
    assert!(!passive.busy);
    assert!(passive.log > 0, "{passive:?}");
    assert_eq!(passive.checkpointed, passive.log);

    storage.row_store().insert("items", row("four")).unwrap();
    let truncate = storage.checkpoint_wal(WalCheckpointMode::Truncate).unwrap();
    assert!(!truncate.busy);
    assert_eq!(truncate.log, 0);
    assert_eq!(truncate.checkpointed, 0);
    assert_eq!(std::fs::metadata(format!("{}-wal", scratch.file("estate.sqlite"))).unwrap().len(), 0);
}

#[test]
fn checkpoint_wal_refuses_admitted_not_activated() {
    let scratch = ScratchDir::new("pk-checkpoint-admitted");
    let storage = admitted(&scratch);
    for mode in [WalCheckpointMode::Passive, WalCheckpointMode::Truncate] {
        let result = storage.checkpoint_wal(mode);
        assert!(matches!(&result, Err(StorageError::BackendError { underlying })
            if underlying.contains("checkpoint_wal") && underlying.contains("admitted storage is not activated")),
            "{mode:?}: {result:?}");
    }
}

#[cfg(feature = "test-support")]
#[test]
fn checkpoint_wal_inside_deferred_bracket_keeps_threshold() {
    let scratch = ScratchDir::new("pk-checkpoint-deferred");
    let storage = open_storage(&scratch);
    storage.with_deferred_checkpoints(5000, &mut || {
        assert_eq!(storage.pragma_i64("wal_autocheckpoint")?, 5000);
        storage.checkpoint_wal(WalCheckpointMode::Passive)?;
        assert_eq!(storage.pragma_i64("wal_autocheckpoint")?, 5000);
        Ok(())
    }).unwrap();
    assert_eq!(storage.pragma_i64("wal_autocheckpoint").unwrap(), 1000);
}

#[cfg(feature = "test-support")]
#[test]
fn checkpoint_wal_inside_bulk_bracket_keeps_threshold() {
    let scratch = ScratchDir::new("pk-checkpoint-bulk");
    let storage = open_storage(&scratch);
    storage.with_deferred_checkpoints(5000, &mut || {
        storage.with_bulk_writes(&mut || {
            assert_eq!(storage.pragma_i64("wal_autocheckpoint")?, 5000);
            storage.checkpoint_wal(WalCheckpointMode::Passive)?;
            assert_eq!(storage.pragma_i64("wal_autocheckpoint")?, 5000);
            Ok(())
        })?;
        assert_eq!(storage.pragma_i64("wal_autocheckpoint")?, 5000);
        Ok(())
    }).unwrap();
    assert_eq!(storage.pragma_i64("wal_autocheckpoint").unwrap(), 1000);
}

#[test]
fn checkpoint_wal_inside_transaction_is_refused() {
    let scratch = ScratchDir::new("pk-checkpoint-transaction");
    let storage = open_storage(&scratch);
    storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        tx.row_store().insert("items", row("in-tx"))?;
        for mode in [WalCheckpointMode::Passive, WalCheckpointMode::Truncate] {
            let result = storage.checkpoint_wal(mode);
            assert!(matches!(&result, Err(StorageError::BackendError { underlying })
                if underlying == "checkpoint_wal: a transaction is open on this storage"),
                "{mode:?}: {result:?}");
        }
        Ok(())
    }).unwrap();
    let rows = storage.row_store().query("items", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("id"), Some(&TypedValue::Text("in-tx".into())));
}

#[test]
fn checkpoint_wal_passive_from_second_storage_does_not_block_writer() {
    let scratch = ScratchDir::new("pk-checkpoint-second");
    let first = open_storage(&scratch);
    let second = SqliteStorage::new(config(&scratch)).expect("second storage opens the same estate");
    first.row_store().insert("items", row("committed-before")).unwrap();
    first.transaction(IsolationLevel::Serializable, &mut |tx| {
        tx.row_store().insert("items", row("writer"))?;
        let result = second.checkpoint_wal(WalCheckpointMode::Passive)?;
        assert!(result.log > 0, "{result:?}");
        assert_eq!(result.checkpointed, result.log, "{result:?}");
        Ok(())
    }).unwrap();
    let rows = first.row_store().query("items", None, &[], None, None).unwrap();
    let mut ids: Vec<_> = rows.iter().map(|r| r.get("id").cloned()).collect();
    ids.sort_by_key(|id| format!("{id:?}"));
    assert_eq!(ids, vec![
        Some(TypedValue::Text("committed-before".into())),
        Some(TypedValue::Text("writer".into())),
    ]);
}

#[test]
fn checkpoint_wal_from_another_thread_inside_read_snapshot_is_refused() {
    let scratch = ScratchDir::new("pk-checkpoint-read-snapshot");
    let storage = open_storage(&scratch);
    storage.row_store().insert("items", row("seed")).unwrap();
    storage.read_snapshot(&mut |_| {
        for mode in [WalCheckpointMode::Passive, WalCheckpointMode::Truncate] {
            let result = std::thread::scope(|s| s.spawn(|| storage.checkpoint_wal(mode)).join().unwrap());
            assert!(matches!(&result, Err(StorageError::BackendError { underlying })
                if underlying == "checkpoint_wal: a transaction is open on this storage"),
                "{mode:?}: {result:?}");
        }
        Ok(())
    }).unwrap();
}
