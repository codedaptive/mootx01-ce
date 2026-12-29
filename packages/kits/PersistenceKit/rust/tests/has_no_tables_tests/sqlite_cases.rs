// codechi:test zit
//! The SQLite cases, in their `sqlite` module.

use super::*;

// ─────────────────────────────────────────────────────────────────
// SQLite. Mirrors HasNoTablesSQLiteTests and HasNoTablesWrapperTests.
// ─────────────────────────────────────────────────────────────────

mod sqlite {
    use super::*;

    /// A file no one has written is new: the store holds no table and the fact is true.
    /// The fact writes no catalog row, and a zero-length file is new too.
    #[test]
    fn fresh_storage_has_no_tables() {
        let dir = ScratchDir::new("hnt_sqlite_fresh");
        let path = dir.file("estate.sqlite");
        let storage = sqlite_at(&path);
        assert_eq!(storage.has_no_tables(), Ok(true), "a file no one has written holds no table");
        storage.close().expect("close");
        assert!(sqlite_catalog(&path).is_empty(), "the fact writes no catalog row");

        let zero_dir = ScratchDir::new("hnt_sqlite_fresh_zero");
        let zero_path = zero_dir.file("estate.sqlite");
        std::fs::File::create(&zero_path).expect("create a zero-length file");
        let zero = sqlite_at(&zero_path);
        assert_eq!(zero.has_no_tables(), Ok(true), "a zero-length file holds no table");
        zero.close().expect("close");
    }

    /// An open whose schema declares no table still writes the ledger tables, which are
    /// tables of `main`, so the store has tables.
    #[test]
    fn ledger_only_storage_has_tables() {
        let dir = ScratchDir::new("hnt_sqlite_ledger_only");
        let storage = sqlite_at(&dir.file("estate.sqlite"));
        storage.open(&schema(1, vec![])).expect("a kit with no tables opens");
        assert_ne!(
            storage.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "the open must have written the ledger for the check to mean anything"
        );
        assert_eq!(storage.has_no_tables(), Ok(false), "the ledger is a table of main");
        storage.close().expect("close");
    }

    /// A table with no row counts, and no PersistenceKit ledger is present beside it.
    #[test]
    fn ordinary_table_presence_is_independent_of_rows() {
        let dir = ScratchDir::new("hnt_sqlite_ordinary");
        let path = dir.file("estate.sqlite");
        raw_sqlite(&path)
            .execute_batch("CREATE TABLE raw_empty (id INTEGER PRIMARY KEY);")
            .expect("raw DDL");
        let count: i64 = raw_sqlite(&path)
            .query_row("SELECT count(*) FROM raw_empty", [], |row| row.get(0))
            .expect("count the raw table");
        assert_eq!(count, 0, "control: the raw table holds no rows");
        let storage = sqlite_at(&path);
        assert_eq!(
            storage.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "no ledger may be present for this to isolate the table"
        );
        assert_eq!(storage.has_no_tables(), Ok(false), "a table with no rows counts");
        storage.close().expect("close");
    }

    /// A foreign database holds a populated table and no ledger. It is not empty, so the
    /// fact is false, and nothing is written to it.
    #[test]
    fn foreign_table_without_ledger_has_tables() {
        let dir = ScratchDir::new("hnt_sqlite_foreign");
        let path = dir.file("estate.sqlite");
        raw_sqlite(&path)
            .execute_batch("CREATE TABLE legacy (id INTEGER PRIMARY KEY, v TEXT); INSERT INTO legacy (v) VALUES ('x');")
            .expect("raw DDL");
        let storage = sqlite_at(&path);
        assert_eq!(storage.schema_ledger_version_for(KIT), Ok(SchemaLedgerVersion::Absent));
        assert_eq!(storage.has_no_tables(), Ok(false));
        storage.close().expect("close");
    }

    /// A dataset table counts while it exists and stops counting when it is dropped. The
    /// store is never opened, so the dataset table is the only table there is.
    #[test]
    fn dataset_presence_tracks_create_and_drop() {
        let dir = ScratchDir::new("hnt_sqlite_dataset");
        let storage = sqlite_at(&dir.file("estate.sqlite"));
        let id = Uuid::new_v4();
        assert_eq!(storage.has_no_tables(), Ok(true));
        let datasets = storage.dataset_store().expect("the SQLite dataset store");
        datasets.create_dataset(id, &dataset_schema("v"), &[]).expect("create the dataset");
        assert_eq!(storage.has_no_tables(), Ok(false), "a dataset table counts");
        datasets.drop_dataset(id).expect("drop the dataset");
        assert_eq!(storage.has_no_tables(), Ok(true), "a dropped dataset table is gone");
        storage.close().expect("close");
    }

    /// A dataset whose column name is invalid is refused before any DDL, so the file
    /// holds no table afterwards.
    #[test]
    fn rejected_dataset_creation_does_not_materialize() {
        let dir = ScratchDir::new("hnt_sqlite_rejected_dataset");
        let storage = sqlite_at(&dir.file("estate.sqlite"));
        let datasets = storage.dataset_store().expect("the SQLite dataset store");
        assert_eq!(
            datasets.create_dataset(Uuid::new_v4(), &dataset_schema("bad name"), &[]),
            Err(StorageError::InvalidIdentifier { name: "bad name".to_string() })
        );
        assert_eq!(storage.has_no_tables(), Ok(true), "a refused dataset creates no table");
        storage.close().expect("close");
    }

    /// An open refused by identifier validation writes nothing: no table and no ledger.
    #[test]
    fn rejected_open_does_not_materialize() {
        let dir = ScratchDir::new("hnt_sqlite_rejected_open");
        let storage = sqlite_at(&dir.file("estate.sqlite"));
        let refused = storage.open(&schema(1, vec![table("a.b")])).err();
        assert!(
            matches!(refused, Some(StorageError::InvalidIdentifier { .. })),
            "an invalid table name refuses the open: {refused:?}"
        );
        assert_eq!(storage.has_no_tables(), Ok(true), "a refused open materializes nothing");
        assert_eq!(
            storage.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "a refused open writes no ledger"
        );
        storage.close().expect("close");
    }

    /// SQLite keeps `sqlite_sequence` after the last AUTOINCREMENT table is dropped, and
    /// that generated table is a `type='table'` row of `main`, so the file has tables.
    #[test]
    fn sqlite_generated_table_counts() {
        let dir = ScratchDir::new("hnt_sqlite_generated");
        let path = dir.file("estate.sqlite");
        raw_sqlite(&path)
            .execute_batch(
                "CREATE TABLE gen (id INTEGER PRIMARY KEY AUTOINCREMENT, v TEXT); DROP TABLE gen;",
            )
            .expect("raw DDL");
        assert_eq!(
            sqlite_catalog(&path),
            vec!["table:sqlite_sequence".to_string()],
            "the generated table must be all that is left for the check to mean anything"
        );
        let storage = sqlite_at(&path);
        assert_eq!(storage.has_no_tables(), Ok(false), "a SQLite-generated table counts");
        storage.close().expect("close");
    }

    /// A view is not a table, so a file holding only a view has no tables. Temp and
    /// attached catalogs are not exercised here: see the module note.
    #[test]
    fn sqlite_views_do_not_count() {
        let dir = ScratchDir::new("hnt_sqlite_view");
        let path = dir.file("estate.sqlite");
        raw_sqlite(&path)
            .execute_batch("CREATE VIEW v AS SELECT 1 AS x;")
            .expect("raw DDL");
        assert_eq!(
            sqlite_catalog(&path),
            vec!["view:v".to_string()],
            "the view must exist for the check to mean anything"
        );
        let storage = sqlite_at(&path);
        assert_eq!(storage.has_no_tables(), Ok(true), "a view is not a table");
        storage.close().expect("close");
    }

    /// The fact writes no catalog row. A foreign file keeps exactly the rows it had, and a
    /// fresh file stays without rows.
    #[test]
    fn fact_does_not_write() {
        let dir = ScratchDir::new("hnt_sqlite_fact");
        let foreign = dir.file("foreign.sqlite");
        raw_sqlite(&foreign)
            .execute_batch("CREATE TABLE legacy (id INTEGER PRIMARY KEY);")
            .expect("raw DDL");
        let before = sqlite_catalog(&foreign);
        let storage = sqlite_at(&foreign);
        assert_eq!(storage.has_no_tables(), Ok(false));
        storage.close().expect("close");
        assert_eq!(sqlite_catalog(&foreign), before, "the fact writes no catalog row");

        let fresh = dir.file("fresh.sqlite");
        let empty = sqlite_at(&fresh);
        assert_eq!(empty.has_no_tables(), Ok(true));
        empty.close().expect("close");
        assert!(sqlite_catalog(&fresh).is_empty(), "the fact writes no catalog row");
    }

    /// A failed catalog read is an error, never `false` or `true`. The seam fails one
    /// read, so the next read answers from the populated store. The Swift case closes the
    /// store, but SQLite `close()` leaves reads working here, so the failure comes from
    /// the existing test seam (as in `table_exists_tests`).
    #[cfg(feature = "test-support")]
    #[test]
    fn catalog_failure_propagates() {
        let dir = ScratchDir::new("hnt_sqlite_catalog_fail");
        let storage = sqlite_at(&dir.file("estate.sqlite"));
        storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
        storage.fail_next_catalog_read_for_test();
        let failed = storage.has_no_tables();
        assert!(
            matches!(failed, Err(StorageError::BackendError { .. })),
            "a failed catalog read must be BackendError, not a fact: {failed:?}"
        );
        assert_eq!(storage.has_no_tables(), Ok(false), "the seam fails one read; the next read answers");
        storage.close().expect("close");
    }
}
