// codechi:test rit
//! SQLite inventory snapshots: bounds, preflight, exact boundaries and the writer-commit wait.

use super::*;

#[test]
fn sqlite_snapshot_captures_both_tables_and_enforces_tightened_bounds() {
    let storage = sqlite_storage();
    storage.row_store().insert("drawers", row("drawer-1")).unwrap();
    storage
        .row_store()
        .insert(
            "nodes",
            BTreeMap::from([("id".to_owned(), TypedValue::Text("node-1".to_owned()))]),
        )
        .unwrap();

    let snapshot = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::production())
        .unwrap();
    assert_eq!(snapshot.drawers.len(), 1);
    assert_eq!(snapshot.nodes.len(), 1);

    let row_limit = storage
        .capture_inventory_snapshot(
            InventorySnapshotLimits::new(0, InventorySnapshotLimits::production().max_serialized_bytes())
                .unwrap(),
        )
        .unwrap_err();
    assert!(matches!(
        row_limit,
        InventorySnapshotError::RowLimitExceeded { ref table, limit: 0 } if table == "drawers"
    ));

    let byte_limit = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::new(1, 0).unwrap())
        .unwrap_err();
    assert!(matches!(byte_limit, InventorySnapshotError::ByteLimitExceeded { limit: 0 }));
}

#[test]
fn sqlite_snapshot_preflight_rejects_an_oversized_single_body() {
    let scratch = ScratchDir::new("inventory-snapshot");
    let path = scratch.path().join("estate.sqlite");
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    ))
    .unwrap();
    storage
        .open(&SchemaDeclaration::new(
            "inventory-snapshot-preflight-order",
            1,
            vec![
                TableDeclaration::new(
                    "drawers",
                    vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("body")],
                    vec!["id".to_owned()],
                ),
                TableDeclaration::new(
                    "nodes",
                    vec![ColumnDeclaration::text("id")],
                    vec!["id".to_owned()],
                ),
            ],
        ))
        .unwrap();
    // A body scan would decode this invalid UUID first. Byte-limit failure
    // proves the stored-size preflight rejects before any body row is read.
    persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .unwrap()
        .execute(
            "INSERT INTO \"drawers\" (\"id\", \"body\") VALUES (?1, ?2)",
            rusqlite::params!["not-a-uuid", "x".repeat(256 * 1024)],
        )
        .unwrap();

    let error = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::new(1, 1).unwrap())
        .unwrap_err();
    drop(storage);
    assert!(matches!(error, InventorySnapshotError::ByteLimitExceeded { limit: 1 }));
}

#[test]
fn sqlite_snapshot_preflight_bounds_corrupt_huge_timestamp_before_decode() {
    let scratch = ScratchDir::new("inventory-snapshot-timestamp");
    let path = scratch.path().join("estate.sqlite");
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    ))
    .unwrap();
    storage
        .open(&SchemaDeclaration::new(
            "inventory-snapshot-timestamp-preflight-order",
            1,
            vec![
                TableDeclaration::new(
                    "drawers",
                    vec![ColumnDeclaration::text("id"), ColumnDeclaration::timestamp("filed_at")],
                    vec!["id".to_owned()],
                ),
                TableDeclaration::new(
                    "nodes",
                    vec![ColumnDeclaration::text("id")],
                    vec!["id".to_owned()],
                ),
            ],
        ))
        .unwrap();
    // A decode would return CorruptStoredValue for filed_at. The byte-limit
    // result proves the typeof-aware guard runs before ValueRef reads it.
    persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .unwrap()
        .execute(
            "INSERT INTO \"drawers\" (\"id\", \"filed_at\") VALUES (?1, ?2)",
            rusqlite::params!["timestamp-drawer", format!("not-a-timestamp{}", "x".repeat(256 * 1024))],
        )
        .unwrap();

    let error = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::new(1, 1).unwrap())
        .unwrap_err();
    drop(storage);
    assert!(matches!(error, InventorySnapshotError::ByteLimitExceeded { limit: 1 }));
}

#[test]
fn sqlite_snapshot_accepts_high_bit_hlc_exact_boundary_then_rejects_one_less() {
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: ":memory:".to_owned(),
            busy_timeout_secs: 5.0,
        },
    ))
    .unwrap();
    storage
        .open(&SchemaDeclaration::new(
            "inventory-snapshot-hlc-boundary",
            1,
            vec![
                TableDeclaration::new(
                    "drawers",
                    vec![ColumnDeclaration::hlc("h")],
                    vec!["h".to_owned()],
                ),
                TableDeclaration::new(
                    "nodes",
                    vec![ColumnDeclaration::hlc("h")],
                    vec!["h".to_owned()],
                ),
            ],
        ))
        .unwrap();
    storage
        .row_store()
        .insert(
            "drawers",
            BTreeMap::from([("h".to_owned(), TypedValue::Hlc(HLC::new(0, 0, 0x80)))]),
        )
        .unwrap();

    storage
        .capture_inventory_snapshot(InventorySnapshotLimits::new(1, 23).unwrap())
        .expect("exact high-bit HLC canonical boundary is accepted");
    assert!(matches!(
        storage.capture_inventory_snapshot(InventorySnapshotLimits::new(1, 22).unwrap()),
        Err(InventorySnapshotError::ByteLimitExceeded { limit: 22 })
    ));
}

#[test]
fn sqlite_row_encrypted_snapshot_accepts_its_exact_canonical_boundary() {
    let mut configuration = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: ":memory:".to_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    configuration.encryption_config = EstateEncryptionConfig::row_encryption();
    let storage = SqliteStorage::new(configuration).unwrap();
    storage
        .open(&SchemaDeclaration::new(
            "inventory-snapshot-row-encryption",
            1,
            vec![
                TableDeclaration::new(
                    "drawers",
                    vec![
                        ColumnDeclaration::text("id"),
                        ColumnDeclaration::text("content"),
                        ColumnDeclaration::text("keyID").nullable(),
                    ],
                    vec!["id".to_owned()],
                ),
                TableDeclaration::new(
                    "nodes",
                    vec![ColumnDeclaration::text("id")],
                    vec!["id".to_owned()],
                ),
            ],
        ))
        .unwrap();
    storage.row_store().insert(
        "drawers",
        BTreeMap::from([
            ("id".to_owned(), TypedValue::Text("sealed-drawer".to_owned())),
            ("content".to_owned(), TypedValue::Text("sealed exact boundary".to_owned())),
        ]),
    ).unwrap();

    let snapshot = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::production())
        .unwrap();
    let exact = snapshot.serialized_row_bytes();
    assert!(matches!(
        snapshot.drawers[0].values.get("content"),
        Some(TypedValue::Text(value)) if value == "sealed exact boundary"
    ));
    storage
        .capture_inventory_snapshot(InventorySnapshotLimits::new(1, exact).unwrap())
        .expect("exact decrypted canonical boundary is accepted");
    assert!(matches!(
        storage.capture_inventory_snapshot(InventorySnapshotLimits::new(1, exact - 1).unwrap()),
        Err(InventorySnapshotError::ByteLimitExceeded { limit }) if limit == exact - 1
    ));
}

#[cfg(feature = "test-support")]
#[test]
fn sqlite_snapshot_waits_for_writer_commit_and_never_observes_a_partial_bracket() {
    use persistence_kit::IsolationLevel;
    use std::sync::{mpsc, Arc};
    use std::thread;
    use std::time::{Duration, Instant};

    let storage = Arc::new(sqlite_storage());
    let (writer_entered_tx, writer_entered_rx) = mpsc::channel();
    let (release_writer_tx, release_writer_rx) = mpsc::channel();
    let writer_storage = storage.clone();
    let writer = thread::spawn(move || {
        writer_storage.transaction(IsolationLevel::Serializable, &mut |transaction| {
            transaction.row_store().insert("drawers", row("drawer-1"))?;
            transaction.row_store().insert(
                "nodes",
                BTreeMap::from([("id".to_owned(), TypedValue::Text("node-1".to_owned()))]),
            )?;
            writer_entered_tx.send(()).expect("writer entered signal");
            release_writer_rx.recv().expect("writer release signal");
            Ok(())
        })
    });
    writer_entered_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("writer must open its transaction before the snapshot starts");

    let (snapshot_tx, snapshot_rx) = mpsc::channel();
    let snapshot_storage = storage.clone();
    let snapshot_thread = thread::spawn(move || {
        snapshot_tx
            .send(snapshot_storage.capture_inventory_snapshot(InventorySnapshotLimits::production()))
            .expect("snapshot result receiver remains available");
    });
    let deadline = Instant::now() + Duration::from_secs(10);
    while storage.gate_waiter_count() != 1 {
        assert!(Instant::now() < deadline, "snapshot must queue on the writer's gate");
        thread::yield_now();
    }
    let premature = snapshot_rx.try_recv();
    let absent_before_commit = matches!(&premature, Err(mpsc::TryRecvError::Empty));

    release_writer_tx.send(()).expect("release writer");
    writer.join().expect("writer thread panicked").expect("writer transaction commits");
    let snapshot = match premature {
        Err(mpsc::TryRecvError::Empty) => snapshot_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("snapshot completes after writer commit"),
        Ok(result) => result,
        Err(mpsc::TryRecvError::Disconnected) => panic!("snapshot thread disconnected before commit"),
    }
    .expect("snapshot succeeds");
    snapshot_thread.join().expect("snapshot thread panicked");

    assert!(absent_before_commit);
    assert_eq!(snapshot.drawers.len(), 1);
    assert_eq!(snapshot.nodes.len(), 1);
}
