// codechi:test zit
//! The InMemory cases, in their `inmemory` module.

use super::*;

// ─────────────────────────────────────────────────────────────────
// InMemory. Mirrors HasNoTablesInMemoryTests.
// ─────────────────────────────────────────────────────────────────

mod inmemory {
    use super::*;

    /// A never-opened store holds no ledger, table, blob or audit event, so it has no
    /// tables.
    #[test]
    fn fresh_storage_has_no_tables() {
        let storage = new_inmemory();
        assert_eq!(
            storage.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "a never-opened store has no ledger"
        );
        assert_eq!(storage.has_no_tables(), Ok(true));
    }

    /// An open whose schema declares no table still writes the ledger, and the ledger is
    /// held state, so the store has tables.
    #[test]
    fn ledger_only_storage_has_tables() {
        let storage = new_inmemory();
        storage.open(&schema(1, vec![])).expect("a kit with no tables opens");
        assert_ne!(
            storage.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "the open must have written the ledger for the check to mean anything"
        );
        assert_eq!(storage.has_no_tables(), Ok(false));
    }

    /// A dataset table with no row counts, and adding rows changes nothing. The table has
    /// no ledger beside it, so the answer comes from the table alone.
    #[test]
    fn ordinary_table_presence_is_independent_of_rows() {
        let storage = new_inmemory();
        let id = Uuid::new_v4();
        let datasets = storage.dataset_store().expect("the InMemory dataset store");
        datasets.create_dataset(id, &dataset_schema("v"), &[]).expect("create the dataset");
        assert_eq!(
            storage.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "no ledger may be present for this to isolate the table"
        );
        assert_eq!(storage.has_no_tables(), Ok(false), "a table with no rows counts");
        let rows = vec![BTreeMap::from([("v".to_string(), TypedValue::Text("a".to_string()))])];
        datasets.append_rows(id, &rows).expect("append a row");
        assert_eq!(storage.has_no_tables(), Ok(false), "rows make no difference");
    }

    /// A dataset table counts while it exists and stops counting when it is dropped.
    #[test]
    fn dataset_presence_tracks_create_and_drop() {
        let storage = new_inmemory();
        let id = Uuid::new_v4();
        assert_eq!(storage.has_no_tables(), Ok(true));
        let datasets = storage.dataset_store().expect("the InMemory dataset store");
        datasets.create_dataset(id, &dataset_schema("v"), &[]).expect("create the dataset");
        assert_eq!(storage.has_no_tables(), Ok(false), "a dataset table counts");
        datasets.drop_dataset(id).expect("drop the dataset");
        assert_eq!(storage.has_no_tables(), Ok(true), "a dropped dataset table is gone");
    }

    /// A dataset whose column name is invalid is refused before any state changes, so no
    /// table is held afterwards.
    #[test]
    fn rejected_dataset_creation_does_not_materialize() {
        let storage = new_inmemory();
        let datasets = storage.dataset_store().expect("the InMemory dataset store");
        assert_eq!(
            datasets.create_dataset(Uuid::new_v4(), &dataset_schema("bad name"), &[]),
            Err(StorageError::InvalidIdentifier { name: "bad name".to_string() })
        );
        assert_eq!(storage.has_no_tables(), Ok(true), "a refused dataset creates no table");
    }

    /// Reads of an absent blob and a delete of an absent blob hold nothing, so the blob
    /// table is not materialized.
    #[test]
    fn blob_reads_and_absent_delete_do_not_materialize() {
        let storage = new_inmemory();
        let blobs = storage.blob_store();
        assert_eq!(blobs.get("missing"), Ok(None));
        assert_eq!(blobs.exists("missing"), Ok(false));
        assert_eq!(blobs.size("missing"), Ok(None));
        assert_eq!(blobs.list_keys(), Ok(Vec::new()));
        assert_eq!(blobs.delete("missing"), Ok(()));
        assert_eq!(storage.has_no_tables(), Ok(true), "reads and an absent delete materialize nothing");
    }

    /// A zero-byte blob put materializes the blob table, and that put alone writes no
    /// ledger. A put inside a block that rolls back leaves no table behind.
    #[test]
    fn zero_byte_blob_put_materializes_until_rollback() {
        let committed = new_inmemory();
        committed.blob_store().put("empty", &[]).expect("a zero-byte put");
        assert_eq!(committed.blob_store().exists("empty"), Ok(true));
        assert_eq!(committed.has_no_tables(), Ok(false));
        assert_eq!(
            committed.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "a blob put writes no ledger"
        );

        let rolled_back_store = new_inmemory();
        let rolled = rolled_back_store.transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.blob_store().put("empty", &[])?;
            Err(rolled_back())
        });
        assert!(rolled.is_err(), "the block's error rolls the transaction back");
        assert_eq!(rolled_back_store.blob_store().exists("empty"), Ok(false));
        assert_eq!(
            rolled_back_store.has_no_tables(),
            Ok(true),
            "the rolled-back put leaves no blob table"
        );
    }

    /// Once a blob has materialized the table, removing its last value leaves the table
    /// in place.
    #[test]
    fn deleting_last_blob_retains_table_presence() {
        let storage = new_inmemory();
        storage.blob_store().put("k", &[1u8, 2u8]).expect("put");
        assert_eq!(storage.has_no_tables(), Ok(false));
        storage.blob_store().delete("k").expect("delete");
        assert_eq!(storage.blob_store().exists("k"), Ok(false));
        assert_eq!(storage.has_no_tables(), Ok(false), "the blob table outlives its last value");
    }

    /// An empty audit batch and the audit reads hold nothing.
    #[test]
    fn empty_audit_batch_and_reads_do_not_materialize() {
        let storage = new_inmemory();
        storage.audit_log().append_batch(Vec::new()).expect("an empty batch");
        assert_eq!(storage.audit_log().count(), Ok(0));
        assert!(storage.audit_log().iterate(None, None, 10).expect("iterate").is_empty());
        assert!(storage.audit_log().events_for_row(Uuid::new_v4()).expect("events").is_empty());
        assert_eq!(storage.has_no_tables(), Ok(true), "an empty batch and reads materialize nothing");
    }

    /// One non-empty audit append materializes the audit table.
    #[test]
    fn single_audit_append_materializes() {
        let storage = new_inmemory();
        storage.audit_log().append(event(0)).expect("append");
        assert_eq!(storage.audit_log().count(), Ok(1), "the append must have landed");
        assert_eq!(storage.has_no_tables(), Ok(false), "a non-empty append materializes the audit table");
    }

    /// A non-empty batch materializes the audit table. A block that appends a batch and
    /// then rolls back leaves no audit table behind.
    #[test]
    fn nonempty_audit_batch_materializes_until_rollback() {
        let committed = new_inmemory();
        committed
            .audit_log()
            .append_batch(vec![event(0), event(1)])
            .expect("a committed batch");
        assert_eq!(committed.audit_log().count(), Ok(2));
        assert_eq!(committed.has_no_tables(), Ok(false));

        let rolled_back_store = new_inmemory();
        let rolled = rolled_back_store.transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.audit_log().append_batch(vec![event(0)])?;
            Err(rolled_back())
        });
        assert!(rolled.is_err(), "the block's error rolls the transaction back");
        assert_eq!(rolled_back_store.audit_log().count(), Ok(0));
        assert_eq!(
            rolled_back_store.has_no_tables(),
            Ok(true),
            "the rolled-back batch leaves no audit table"
        );
    }

    /// A table materialized by a commit survives a later block that rolls back. The
    /// rolled-back write is gone, so the rollback did run. The blob and the audit table
    /// are each checked.
    #[test]
    fn committed_virtual_table_presence_survives_later_rollback() {
        let blobs = new_inmemory();
        blobs.blob_store().put("kept", &[1u8]).expect("committed put");
        let rolled = blobs.transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.blob_store().put("dropped", &[2u8])?;
            Err(rolled_back())
        });
        assert!(rolled.is_err(), "the block's error rolls the transaction back");
        assert_eq!(blobs.blob_store().exists("dropped"), Ok(false), "the rollback must have run");
        assert_eq!(
            blobs.has_no_tables(),
            Ok(false),
            "the committed blob table survives the rollback"
        );

        let audit = new_inmemory();
        audit.audit_log().append(event(0)).expect("committed append");
        let rolled = audit.transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.audit_log().append(event(1))?;
            Err(rolled_back())
        });
        assert!(rolled.is_err(), "the block's error rolls the transaction back");
        assert_eq!(audit.audit_log().count(), Ok(1), "the rollback must have run");
        assert_eq!(
            audit.has_no_tables(),
            Ok(false),
            "the committed audit table survives the rollback"
        );
    }

    /// A row write the engine refuses materializes nothing, alone or inside a block that
    /// also writes a blob and an audit event. When the block fails, its whole write set
    /// rolls back.
    #[test]
    fn rejected_mutation_does_not_materialize() {
        let storage = new_inmemory();
        let refused = storage
            .row_store()
            .insert("missing", BTreeMap::new())
            .err();
        assert_eq!(
            refused,
            Some(StorageError::InvalidQuery { detail: "insert: table missing not found".to_string() })
        );
        assert_eq!(storage.has_no_tables(), Ok(true));

        let block = new_inmemory();
        let block_error = block
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                txn.blob_store().put("k", &[1u8])?;
                txn.audit_log().append(event(0))?;
                txn.row_store().insert("missing", BTreeMap::new())?;
                Ok(())
            })
            .err();
        assert_eq!(
            block_error,
            Some(StorageError::InvalidQuery { detail: "insert: table missing not found".to_string() })
        );
        assert_eq!(block.blob_store().exists("k"), Ok(false));
        assert_eq!(block.has_no_tables(), Ok(true), "the failed block's blob and audit writes roll back");
    }

    /// The fact writes nothing. A second call gives the same answer, and no ledger, blob
    /// or audit entry appears.
    #[test]
    fn fact_does_not_write() {
        let storage = new_inmemory();
        assert_eq!(storage.has_no_tables(), Ok(true));
        assert_eq!(storage.has_no_tables(), Ok(true), "a second call must not materialize anything");
        assert_eq!(storage.schema_ledger_version_for(KIT), Ok(SchemaLedgerVersion::Absent));
        assert_eq!(storage.blob_store().list_keys(), Ok(Vec::new()));
        assert_eq!(storage.audit_log().count(), Ok(0));
    }
}
