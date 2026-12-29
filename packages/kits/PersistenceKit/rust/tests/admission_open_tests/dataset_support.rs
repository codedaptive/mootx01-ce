//! Setup for the phase-check cases (B-35): the dataset and audit fixtures, the dataset estates and the writes before activate.

use super::*;

/// A dataset of one TEXT primary-key column, `name`.
pub(super) fn dataset_schema() -> DatasetSchema {
    DatasetSchema { columns: vec![ColumnDeclaration::text("name")], primary_key_column: Some("name".to_string()) }
}

/// One dataset row.
pub(super) fn dataset_row(name: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("name".to_string(), TypedValue::Text(name.into()))])
}

/// One audit event with a fresh identity.
pub(super) fn audit_event() -> AuditEvent {
    AuditEvent {
        event_id: uuid::Uuid::new_v4(),
        estate_uuid: uuid::Uuid::new_v4(),
        row_id: uuid::Uuid::new_v4(),
        hlc: HLC { physical_time: 1_700_000_000_000, logical_count: 0, node_id: 7 },
        verb: "store".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 1,
        after_operational: 2,
        after_provenance: 3,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "admission-test".into(),
        reason: None,
    }
}

/// `build_estate` plus one dataset holding one row; returns the dataset id.
/// The storage is closed and dropped, so the file has no sidecar.
pub(super) fn build_estate_with_dataset(path: &Path, backup: &InstallKeyBackup, encryption: EstateEncryptionConfig) -> uuid::Uuid {
    let id = uuid::Uuid::new_v4();
    let storage = SqliteStorage::new(config(path, backup, encryption)).expect("ordinary open builds the fixture");
    storage.open(&schema()).expect("fixture schema");
    storage.row_store().insert(ITEMS, row("seed", "seeded")).expect("fixture seed row");
    let datasets = storage.dataset_store().expect("dataset store");
    datasets.create_dataset(id, &dataset_schema(), &[]).expect("fixture dataset");
    datasets.append_rows(id, &[dataset_row("seed")]).expect("fixture dataset row");
    storage.close().expect("close fixture");
    id
}

/// A plaintext rollback-journal estate with one dataset (no sidecar).
pub(super) fn dataset_rollback_fixture(scratch: &ScratchDir) -> (PathBuf, InstallKeyBackup, uuid::Uuid) {
    let backup = backup_in(scratch);
    let path = estates_in(scratch).join("estate.sqlite");
    let id = build_estate_with_dataset(&path, &backup, EstateEncryptionConfig::plaintext());
    to_rollback_journal(&path, None);
    assert_no_sidecars(&path);
    (path, backup, id)
}

/// A WAL estate with one dataset, built under `encryption`, whose last writer
/// (a raw connection keyed with `key`) committed two `items` rows and closed
/// without a checkpoint, so the `-wal` holds frames the main file lacks.
pub(super) fn dataset_wal_fixture_with_frames(
    scratch: &ScratchDir,
    encryption: EstateEncryptionConfig,
    key: Option<&[u8]>,
) -> (PathBuf, InstallKeyBackup, uuid::Uuid) {
    let backup = backup_in(scratch);
    let path = estates_in(scratch).join("estate.sqlite");
    let id = build_estate_with_dataset(&path, &backup, encryption);
    {
        let conn = raw_conn(&path, key);
        conn.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
            .expect("the crashed writer closes without a checkpoint");
        conn.execute_batch(
            r#"INSERT INTO "items" ("id", "val") VALUES ('wal-1', 'in the wal');
               INSERT INTO "items" ("id", "val") VALUES ('wal-2', 'in the wal')"#,
        )
        .expect("commit rows into the -wal");
    }
    assert!(bytes(&sidecar(&path, "-wal")).len() > 32, "precondition: the -wal holds frames, not only its header");
    (path, backup, id)
}

/// One line per `(label, result)` that is not the not-activated refusal.
pub(super) fn not_refused(results: Vec<(&str, StorageResult<()>)>) -> Vec<String> {
    results
        .into_iter()
        .filter(|(_, result)| !is_not_activated(result))
        .map(|(label, result)| format!("{label}: {result:?}"))
        .collect()
}

/// Every write before `activate` on an admitted storage of `path` under
/// `encryption`, each labelled. The kit is registered read-only first.
pub(super) fn writes_before_activate(
    path: &Path,
    backup: &InstallKeyBackup,
    encryption: EstateEncryptionConfig,
    id: uuid::Uuid,
    full: bool,
) -> Vec<String> {
    let storage = admitted(config(path, backup, encryption));
    storage.open_existing(&schema()).expect("register the kit read-only");
    let rows = storage.row_store();
    let blobs = storage.blob_store();
    let datasets = storage.dataset_store().expect("dataset store");
    let seed = StoragePredicate::Eq(Column::new(ITEMS, "id"), TypedValue::Text("seed".into()));
    let mut results = vec![
        ("row insert", rows.insert(ITEMS, row("early", "refused")).map(|_| ())),
        ("blob put", blobs.put("early-blob", b"refused")),
        ("audit append", storage.audit_log().append(audit_event())),
        ("dataset append", datasets.append_rows(id, &[dataset_row("early")])),
    ];
    if full {
        results.extend([
            ("row upsert", rows.upsert(ITEMS, row("seed", "upserted"), &["id".to_string()]).map(|_| ())),
            ("row update", rows.update(ITEMS, row("seed", "updated"), &seed).map(|_| ())),
            ("row delete", rows.delete(ITEMS, &seed).map(|_| ())),
            ("blob delete", blobs.delete("early-blob")),
        ]);
    }
    not_refused(results)
}
