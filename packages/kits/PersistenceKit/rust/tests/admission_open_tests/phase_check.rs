// codechi:test zit
//! B-35: every write before `activate` is refused by the phase check, and every write path works after it.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Every write before activate is refused by the phase check (S-285, B-35)
// ─────────────────────────────────────────────────────────────────

/// An empty `append_rows` before `activate` is refused by the phase check,
/// not answered `Ok` as a no-op; the file is byte-identical with no sidecar.
/// After `activate` the same call is `Ok`.
#[test]
fn empty_dataset_append_before_activate_is_refused() {
    let scratch = ScratchDir::new("adm_empty_append");
    let (path, backup, id) = dataset_rollback_fixture(&scratch);
    let before = bytes(&path);

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    let datasets = storage.dataset_store().expect("dataset store");
    let early = datasets.append_rows(id, &[]);
    assert!(is_not_activated(&early), "an empty append_rows before activate is refused: {early:?}");
    assert_eq!(bytes(&path), before, "the refused append left the file byte-identical");
    assert_no_sidecars(&path);

    storage.activate().expect("activate");
    assert_eq!(datasets.append_rows(id, &[]), Ok(()), "an empty append_rows after activate is Ok");
}

/// An empty audit `append_batch` before `activate` is refused by the phase
/// check; the file is byte-identical with no sidecar. After `activate` it is `Ok`.
#[test]
fn empty_audit_batch_before_activate_is_refused() {
    let scratch = ScratchDir::new("adm_empty_audit_batch");
    let (path, backup, _) = dataset_rollback_fixture(&scratch);
    let before = bytes(&path);

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    let early = storage.audit_log().append_batch(vec![]);
    assert!(is_not_activated(&early), "an empty append_batch before activate is refused: {early:?}");
    assert_eq!(bytes(&path), before, "the refused batch left the file byte-identical");
    assert_no_sidecars(&path);

    storage.activate().expect("activate");
    assert_eq!(storage.audit_log().append_batch(vec![]), Ok(()), "an empty append_batch after activate is Ok");
}

/// `create_dataset` of a dataset that already exists (`IF NOT EXISTS`) and
/// `drop_dataset` of an absent one (`IF EXISTS`) would change nothing, yet
/// both are refused before `activate`; the file is byte-identical with no sidecar.
#[test]
fn dataset_create_and_drop_before_activate_are_refused_even_when_no_op() {
    let scratch = ScratchDir::new("adm_dataset_noop_ddl");
    let (path, backup, id) = dataset_rollback_fixture(&scratch);
    let before = bytes(&path);

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    let datasets = storage.dataset_store().expect("dataset store");
    let failures = not_refused(vec![
        ("create_dataset of an existing dataset", datasets.create_dataset(id, &dataset_schema(), &[])),
        ("drop_dataset of an absent dataset", datasets.drop_dataset(uuid::Uuid::new_v4())),
    ]);
    drop(datasets);
    drop(storage);

    assert_eq!(bytes(&path), before, "the refused DDL left the file byte-identical");
    assert_no_sidecars(&path);
    assert_eq!(failures, Vec::<String>::new(), "no-op dataset DDL before activate is refused");
}

/// On a plaintext WAL estate whose `-wal` holds frames, every row, blob, audit
/// and dataset write before `activate` is refused naming the missing
/// activation, and the main file and the `-wal` are byte-identical after the
/// storage is dropped. The bytes are compared before the refusal text.
#[test]
fn row_blob_audit_and_dataset_writes_before_activate_are_refused_and_leave_main_and_wal_unchanged() {
    let scratch = ScratchDir::new("adm_writes_wal");
    let (path, backup, id) = dataset_wal_fixture_with_frames(&scratch, EstateEncryptionConfig::plaintext(), None);
    let wal_path = sidecar(&path, "-wal");
    let main_before = bytes(&path);
    let wal_before = bytes(&wal_path);

    let failures = writes_before_activate(&path, &backup, EstateEncryptionConfig::plaintext(), id, true);

    assert_eq!(bytes(&path), main_before, "the refused writes left the main file byte-identical");
    assert_eq!(bytes(&wal_path), wal_before, "the refused writes left the -wal byte-identical");
    assert_eq!(failures, Vec::<String>::new(), "every write before activate names the missing activation");
}

/// The same on a WAL estate keyed with a configured key whose `-wal` holds
/// frames: row, blob, audit and dataset writes before `activate` are refused
/// naming the missing activation, and the main file and the `-wal` are
/// byte-identical after the drop.
#[test]
fn keyed_wal_estate_writes_before_activate_leave_main_and_wal_unchanged() {
    let scratch = ScratchDir::new("adm_writes_keyed_wal");
    let key = configured_key();
    let (path, backup, id) = dataset_wal_fixture_with_frames(
        &scratch,
        EstateEncryptionConfig::full_database_with_key(key.clone()),
        Some(&key),
    );
    assert_ne!(&bytes(&path)[..16], PLAINTEXT_MAGIC, "precondition: the fixture is ciphertext");
    let wal_path = sidecar(&path, "-wal");
    let main_before = bytes(&path);
    let wal_before = bytes(&wal_path);

    let failures = writes_before_activate(&path, &backup, EstateEncryptionConfig::full_database_with_key(key), id, false);

    assert_eq!(bytes(&path), main_before, "the refused writes left the main file byte-identical");
    assert_eq!(bytes(&wal_path), wal_before, "the refused writes left the -wal byte-identical");
    assert_eq!(failures, Vec::<String>::new(), "every write before activate names the missing activation");
}

/// `transaction` before `activate` is refused naming the missing activation
/// and its callback never runs; the file is byte-identical with no sidecar.
/// After `activate` the callback runs and the transaction commits.
#[test]
fn transaction_before_activate_is_refused_and_its_callback_does_not_run() {
    let scratch = ScratchDir::new("adm_tx_before_activate");
    let (path, backup, _) = dataset_rollback_fixture(&scratch);
    let before = bytes(&path);

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    let mut ran = false;
    let early = storage.transaction(IsolationLevel::ReadCommitted, &mut |_| {
        ran = true;
        Ok(())
    });
    assert!(is_not_activated(&early), "transaction before activate is refused: {early:?}");
    assert!(!ran, "the transaction callback never ran before activate");
    assert_eq!(bytes(&path), before, "the refused transaction left the file byte-identical");
    assert_no_sidecars(&path);

    storage.activate().expect("activate");
    let mut ran_after = false;
    let late = storage.transaction(IsolationLevel::ReadCommitted, &mut |_| {
        ran_after = true;
        Ok(())
    });
    assert_eq!(late, Ok(()), "transaction after activate commits");
    assert!(ran_after, "the transaction callback runs after activate");
}

/// After `activate` every write path works: row insert, blob put, audit
/// append, empty and non-empty audit batches and dataset appends,
/// `create_dataset` and `drop_dataset`, and a transaction whose callback runs.
#[test]
fn every_write_path_works_after_activate() {
    let scratch = ScratchDir::new("adm_writes_after_activate");
    let (path, backup, id) = dataset_rollback_fixture(&scratch);

    let storage = admitted(config(&path, &backup, EstateEncryptionConfig::plaintext()));
    storage.open_existing(&schema()).expect("register the kit read-only");
    storage.activate().expect("activate");
    let datasets = storage.dataset_store().expect("dataset store");
    let created = uuid::Uuid::new_v4();
    let mut ran = false;
    let single = audit_event();
    let batch = vec![audit_event(), audit_event()];
    let mut appended_ids: Vec<uuid::Uuid> =
        std::iter::once(&single).chain(&batch).map(|e| e.event_id).collect();
    appended_ids.sort();
    let results = vec![
        ("row insert", storage.row_store().insert(ITEMS, row("late", "accepted")).map(|_| ())),
        ("blob put", storage.blob_store().put("late-blob", b"accepted")),
        ("audit append", storage.audit_log().append(single)),
        ("empty audit batch", storage.audit_log().append_batch(vec![])),
        ("audit batch", storage.audit_log().append_batch(batch)),
        ("empty dataset append", datasets.append_rows(id, &[])),
        ("dataset append", datasets.append_rows(id, &[dataset_row("late")])),
        ("create_dataset", datasets.create_dataset(created, &dataset_schema(), &[])),
        ("drop_dataset", datasets.drop_dataset(created)),
        (
            "transaction",
            storage.transaction(IsolationLevel::ReadCommitted, &mut |tx| {
                ran = true;
                tx.row_store().insert(ITEMS, row("in-tx", "committed")).map(|_| ())
            }),
        ),
    ];
    let failures: Vec<String> =
        results.into_iter().filter(|(_, r)| r.is_err()).map(|(label, r)| format!("{label}: {r:?}")).collect();

    assert_eq!(failures, Vec::<String>::new(), "every write path works after activate");
    assert!(ran, "the transaction callback ran");
    assert_eq!(val(&storage, "late").as_deref(), Some("accepted"));
    assert_eq!(val(&storage, "in-tx").as_deref(), Some("committed"));

    // The fixture's dataset holds one seeded row ("seed"); the empty append adds
    // none and the non-empty append adds "late".
    let names: Vec<TypedValue> = datasets
        .query_rows(id, None, &[], None, None, None)
        .expect("query the dataset")
        .iter()
        .filter_map(|r| r.get("name").cloned())
        .collect();
    assert_eq!(names.len(), 2, "the seeded row plus one appended row: {names:?}");
    assert!(names.contains(&TypedValue::Text("late".into())), "the appended row is readable: {names:?}");

    // The fixture writes no audit events; the single append and the two-event
    // batch add three, the empty batch none.
    assert_eq!(storage.audit_log().count().expect("audit count"), 3, "one append and a two-event batch");
    let mut logged_ids: Vec<uuid::Uuid> =
        storage.audit_log().iterate(None, None, 100).expect("iterate the audit log").iter().map(|e| e.event_id).collect();
    logged_ids.sort();
    assert_eq!(logged_ids, appended_ids, "the audit log holds exactly the appended events");
}
