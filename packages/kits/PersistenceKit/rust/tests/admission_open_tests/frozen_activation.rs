use super::*;

#[test]
fn frozen_rollback_journal_estate_keeps_its_main_file() {
    for keyed in [false, true] {
        let scratch = ScratchDir::new("frozen_rollback");
        let (path, backup) = if keyed {
            let (_, path, backup) = install_key_rollback_fixture(&scratch);
            (path, backup)
        } else {
            plaintext_rollback_fixture(&scratch)
        };
        let before = bytes(&path);
        let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
        storage.activate_frozen().unwrap();
        storage.activate_frozen().unwrap();
        let mut reads = Vec::new();
        storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            reads.push(tx.row_store().count(ITEMS, None)?);
            Ok(())
        }).unwrap();
        assert_eq!(val(&storage, "seed").as_deref(), Some("seeded"));
        storage.read_snapshot(&mut |tx| {
            reads.push(tx.row_store().count(ITEMS, None)?);
            Ok(())
        }).unwrap();
        drop(storage);

        assert_eq!(reads, [1, 1]);
        if !keyed {
            assert_eq!(header_18_19(&path), [1, 1]);
        }
        assert_eq!(bytes(&path), before, "keyed={keyed}");
        assert_no_sidecars(&path);
    }
}

#[test]
fn frozen_wal_estate_stays_wal() {
    let scratch = ScratchDir::new("frozen_wal");
    let (path, backup) = crashed_writer_wal_fixture(&scratch);
    let before = bytes(&path);
    let wal_path = sidecar(&path, "-wal");
    let wal_before = bytes(&wal_path);
    assert_eq!(header_18_19(&path), [2, 2]);
    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    storage.activate_frozen().unwrap();
    assert_eq!(val(&storage, "wal-1").as_deref(), Some("in the wal"));
    drop(storage);
    assert_eq!(header_18_19(&path), [2, 2]);
    assert_eq!(bytes(&path), before);
    assert_eq!(bytes(&wal_path), wal_before);
}

#[test]
fn frozen_storage_refuses_writes() {
    let scratch = ScratchDir::new("frozen_writes");
    let (path, backup) = plaintext_rollback_fixture(&scratch);
    let before = bytes(&path);
    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    storage.activate_frozen().unwrap();
    let direct = storage.row_store().insert(ITEMS, row("direct", "refused")).map(|_| ());
    let mut entered = false;
    let nested = storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        entered = true;
        tx.row_store().insert(ITEMS, row("transaction", "refused")).map(|_| ())
    });
    assert!(entered);
    for result in [direct, nested] {
        assert!(matches!(&result, Err(StorageError::BackendError { underlying })
            if underlying.contains("frozen storage refuses writes")), "{result:?}");
    }
    drop(storage);
    assert_eq!(bytes(&path), before);
}

#[test]
fn frozen_activation_phase_refusals() {
    for frozen in [true, false] {
        let scratch = ScratchDir::new("frozen_phases");
        let (path, backup) = plaintext_rollback_fixture(&scratch);
        let cfg = config(&path, &backup, EstateEncryptionConfig::plaintext());
        let (result, expected) = if frozen {
            let storage = admitted(cfg);
            storage.activate_frozen().unwrap();
            let before = bytes(&path);
            let result = storage.activate();
            drop(storage);
            assert_eq!(bytes(&path), before);
            (result, "a frozen storage stays read-only")
        } else {
            (SqliteStorage::new(cfg).unwrap().activate_frozen(), "needs an admitted storage")
        };
        assert!(matches!(&result, Err(StorageError::BackendError { underlying })
            if underlying.contains(expected)), "frozen={frozen}: {result:?}");
    }
}
