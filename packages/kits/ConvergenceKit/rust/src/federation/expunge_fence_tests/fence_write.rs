// codechi:test rit
//! The fence write contract, and ensure's refusal of a store below the fence table's version.

use super::fixtures::*;
use super::probe::*;
use super::relay::*;
use super::*;

// ----- fence write contract ----------------------------------------------------

#[test]
fn expunge_fence_empty_keys_touch_no_storage() {
    let storage = make_storage();
    let (probed_storage, probe) = probed(&storage, Probe::default());
    let fenced = fence(&*probed_storage, "items", &[]).expect("an empty fence succeeds");
    assert_eq!(fenced, 0);
    assert!(probe.operations().is_empty(), "an empty key list reaches no row operation: {:?}", probe.operations());
    assert!(side_keys(&*storage, FENCE).is_empty());
}

#[test]
fn expunge_fence_matches_either_uuid_spelling() {
    let storage = make_storage();
    let (k1, k2, k3) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    assert_eq!(fence(&*storage, "items", &[k1]).expect("fence k1"), 1);
    assert_eq!(fence(&*storage, "items", &[k1]).expect("fence k1 again"), 0, "a key already fenced is not newly fenced");
    // A row already stored in the uppercase spelling (Swift's form) counts as fenced.
    let upper = BTreeMap::from([
        ("table_name".to_string(), TypedValue::Text("items".to_string())),
        ("row_key".to_string(), TypedValue::Text(k2.to_string().to_uppercase())),
    ]);
    storage.row_store().insert_sync(FENCE, upper).expect("store the uppercase fence row");
    assert_eq!(fence(&*storage, "items", &[k2]).expect("fence k2"), 0);
    assert_eq!(fence(&*storage, "items", &[k3, k3]).expect("fence k3 twice"), 1, "a duplicate logical key is counted once");

    // Rust enqueue writes the lowercase spelling; the fence matches it against either stored spelling.
    let relay = RecordingRelay::new();
    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], LWW, None), storage.clone()).expect("enable the sender");
    for key in [k1, k2, k3] {
        sender.enqueue(queued_record("items", key, 1_000, "queued")).expect("enqueue a fenced key");
    }
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty(), "every fenced key is refused under either spelling");
    sender.disable().expect("disable the sender");
}

#[test]
fn expunge_fence_more_than_900_keys_are_chunked() {
    let storage = make_storage();
    // 450 keys are the fewest that need two fence reads: each key binds two
    // spellings, so 900 values, and a statement binds at most 899 of them
    // beside the table name (outbound_fence.rs, read_fed_outbound_fences).
    let keys: Vec<Uuid> = (0..450).map(|_| Uuid::new_v4()).collect();
    let (probed_storage, probe) = probed(&storage, Probe::default());
    assert_eq!(fence(&*probed_storage, "items", &keys).expect("fence 450 keys"), 450);
    assert_eq!(storage.row_store().count(FENCE, None).expect("count the fence"), 450);
    assert_eq!(fence(&*probed_storage, "items", &keys).expect("fence again"), 0, "a second pass finds every key fenced");
    let operations = probe.operations();
    assert_eq!(operations.iter().filter(|operation| operation.table == FENCE && operation.op == Op::InsertSync && operation.bound == 2).count(), 450,
        "every canonical fence insert is sync-tagged and binds both table name and row key");
    assert!(operations.iter().filter(|operation| operation.table == FENCE && operation.op == Op::Query).count() > 1,
        "the large fence read actually spans multiple statements");
    assert!(probe.max_bound() > 2, "the limit assertion observes real predicate bindings, not an empty probe");
    assert!(probe.max_bound() <= 900, "no statement binds more than 900 total values, the most was {}", probe.max_bound());

    let relay = RecordingRelay::new();
    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], LWW, None), storage.clone()).expect("enable the sender");
    sender.enqueue(queued_record("items", keys[449], 1_000, "queued")).expect("enqueue a key from the last chunk");
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty(), "a key from the last chunk is refused");
    sender.disable().expect("disable the sender");
}

#[test]
fn expunge_fence_rollback_restores_fence_and_outbox() {
    let storage = make_storage();
    let key = Uuid::new_v4();
    let original = plant(&*storage, queued_record("items", key, 1_000, "original"), &key.to_string());
    let result = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        fed_outbound_fence_entries(txn, "items", &[key])?;
        fed_outbox_delete_entries(txn, "items", &[key])?;
        Err(StorageError::BackendError { underlying: "caller aborts after the erasure".to_string() })
    });
    assert!(result.is_err(), "the block's error is returned");
    assert!(side_keys(&*storage, FENCE).is_empty(), "the fence rolls back with its transaction");
    assert_eq!(outbox_payloads(&*storage), vec![original], "the dropped entry is restored");

    // The key is not fenced, so a newer write replaces the restored entry.
    let relay = RecordingRelay::new();
    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], LWW, None), storage.clone()).expect("enable the sender");
    let newer = serde_json::to_vec(&queued_record("items", key, 2_000, "newer")).expect("encode the newer record");
    sender.enqueue(queued_record("items", key, 2_000, "newer")).expect("enqueue the newer write");
    assert_eq!(outbox_payloads(&*storage), vec![newer], "the newer write replaces the restored entry");
    sender.disable().expect("disable the sender");
}

#[test]
fn expunge_fence_ensure_refuses_older_store_unchanged() {
    let scratch = Scratch(std::env::temp_dir().join(format!("expunge-fence-{}", Uuid::new_v4())));
    std::fs::create_dir_all(&scratch.0).expect("create the scratch directory");
    let path = scratch.0.join("estate.sqlite").to_string_lossy().into_owned();
    let backend = BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 };
    let storage: Arc<dyn Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(), backend)).expect("open the SQLite estate"),
    );
    storage.open(&fixture_schema()).expect("open the fixture schema");
    let current = fed_sync_schema_declaration();
    let before_fence = SchemaDeclaration::new(
        current.kit_id.clone(),
        7,
        current.tables.iter().filter(|table| table.name != FENCE).cloned().collect(),
    );
    storage.migrate(&before_fence).expect("plant the v7 shape");
    let key = Uuid::new_v4();
    let payload = plant(&*storage, queued_record("items", key, 1_000, "pre-upgrade"), &key.to_string());

    let refusal = ensure_fed_sync_meta_table(&*storage);

    assert_eq!(
        refusal,
        Err(StorageError::FrozenSchemaRequiresMigration {
            kit_id: "ConvergenceKitFederation".to_string(),
            stored_version: 7,
            declared_version: 8,
        })
    );
    assert_eq!(storage.current_schema_version_for("ConvergenceKitFederation").expect("read the version"), 7);
    assert!(!storage.table_exists(FENCE).expect("check the fence table"), "no fence table is added");
    assert_eq!(outbox_payloads(&*storage), vec![payload], "the queued row is intact");
}
