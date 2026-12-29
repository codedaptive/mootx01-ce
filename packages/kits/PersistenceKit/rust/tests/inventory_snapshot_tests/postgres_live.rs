// codechi:test rit
//! PostgreSQL inventory snapshots: bounds and strict native-type reads.

use super::*;

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_snapshot_captures_both_tables_and_enforces_tightened_bounds() {
    // A database of the test's own: on PostgreSQL the database is the estate.
    let Some(url) = common::TestDatabase::from_env("postgres_snapshot_captures_both_tables_and_enforces_tightened_bounds") else { return };
    let storage = PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("construct postgres storage");
    storage
        .open(&inventory_schema("inventory-snapshot-postgres-tests"))
        .expect("open postgres estate schema");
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

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_snapshot_strictly_preserves_nullable_json_and_fingerprint_values() {
    // A database of the test's own: on PostgreSQL the database is the estate.
    let Some(url) = common::TestDatabase::from_env("postgres_snapshot_strictly_preserves_nullable_json_and_fingerprint_values") else { return };
    let estate_id = Uuid::new_v4();
    let storage = PostgresStorage::new(EstateConfiguration::new(
        estate_id,
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("construct postgres storage");
    storage
        .open(&typed_inventory_schema("inventory-snapshot-postgres-strict-values"))
        .expect("open postgres estate schema");
    let fingerprint = Fingerprint256::new(0x11, 0x22, 0x33, 0x44);
    let schema = persistence_kit::ESTATE_SCHEMA_NAME;
    let mut client = Client::connect(&url, NoTls).expect("connect raw postgres fixture client");
    client
        .batch_execute(&format!("SET search_path TO \"{schema}\", public"))
        .expect("select postgres estate schema");
    client
        .execute(
            "INSERT INTO \"drawers\" (\"id\", \"nullable_text\", \"metadata\", \"fingerprint\") \
             VALUES ($1, $2, $3::text::jsonb, $4)",
            &[
                &"typed-drawer",
                &Option::<String>::None,
                &"{\"kind\":\"inventory\"}",
                &fingerprint.wire_bytes().to_vec(),
            ],
        )
        .expect("insert typed postgres drawer");
    client
        .execute("INSERT INTO \"nodes\" (\"id\") VALUES ($1)", &[&"typed-node"])
        .expect("insert postgres node");

    let snapshot = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::production())
        .expect("capture typed postgres inventory snapshot");
    assert_eq!(snapshot.drawers.len(), 1);
    assert_eq!(snapshot.nodes.len(), 1);
    assert!(matches!(snapshot.drawers[0].values.get("nullable_text"), Some(TypedValue::Null)));
    assert!(matches!(
        snapshot.drawers[0].values.get("metadata"),
        Some(TypedValue::Json(value)) if std::str::from_utf8(value).unwrap().contains("inventory")
    ));
    assert!(matches!(
        snapshot.drawers[0].values.get("fingerprint"),
        Some(TypedValue::Fingerprint(value)) if value == &fingerprint
    ));

    client
        .execute(
            "UPDATE \"drawers\" SET \"fingerprint\" = $1 WHERE \"id\" = $2",
            &[&vec![0_u8; 31], &"typed-drawer"],
        )
        .expect("inject malformed fingerprint fixture");
    let error = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::production())
        .unwrap_err();
    assert!(matches!(
        error,
        InventorySnapshotError::Storage(StorageError::CorruptStoredValue { ref table, ref column, .. })
            if table == "drawers" && column == "fingerprint"
    ));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_snapshot_rejects_non_null_native_type_mismatch_instead_of_null() {
    // A database of the test's own: on PostgreSQL the database is the estate.
    let Some(url) = common::TestDatabase::from_env("postgres_snapshot_rejects_non_null_native_type_mismatch_instead_of_null") else { return };
    let estate_id = Uuid::new_v4();
    let storage = PostgresStorage::new(EstateConfiguration::new(
        estate_id,
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("construct postgres storage");
    storage
        .open(&inventory_schema("inventory-snapshot-postgres-native-mismatch"))
        .expect("open postgres estate schema");
    let schema = persistence_kit::ESTATE_SCHEMA_NAME;
    let mut client = Client::connect(&url, NoTls).expect("connect raw postgres fixture client");
    client
        .batch_execute(&format!(
            "SET search_path TO \"{schema}\", public; \
             ALTER TABLE \"drawers\" ALTER COLUMN \"body\" TYPE BYTEA \
             USING convert_to(\"body\", 'UTF8'); \
             INSERT INTO \"drawers\" (\"id\", \"body\") VALUES ('native-mismatch', decode('00ff', 'hex')); \
             INSERT INTO \"nodes\" (\"id\") VALUES ('native-mismatch-node');"
        ))
        .expect("replace declared text body with native bytea fixture");

    let error = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::production())
        .unwrap_err();
    assert!(matches!(
        error,
        InventorySnapshotError::Storage(StorageError::CorruptStoredValue { ref table, ref column, .. })
            if table == "drawers" && column == "body"
    ));
}
