use persistence_kit::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaLedgerVersion, SchemaOperation, Storage, StorageError,
    TableDeclaration,
};

fn declaring(kit: &str, version: i32, table: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(kit, version, vec![TableDeclaration::new(
        table,
        vec![ColumnDeclaration::text("id")],
        vec!["id".into()],
    )])
}

fn frozen(kit: &str, stored_version: i32, declared_version: i32) -> Result<(), StorageError> {
    Err(StorageError::FrozenSchemaRequiresMigration { kit_id: kit.into(), stored_version, declared_version })
}

pub(crate) fn check_new_kit_creates(storage: &dyn Storage) {
    storage.open(&declaring("first", 1, "first_rows")).unwrap();
    storage.open(&declaring("second", 3, "second_rows")).unwrap();
    storage.migrate(&declaring("third", 2, "third_rows")).unwrap();
    for (kit, version, table) in [("first", 1, "first_rows"), ("second", 3, "second_rows"), ("third", 2, "third_rows")] {
        assert_eq!(storage.current_schema_version_for(kit), Ok(version), "{kit}");
        assert_eq!(storage.table_exists(table), Ok(true), "{table}");
    }
}

pub(crate) fn check_tables_without_row_refuses<T: Eq + std::fmt::Debug>(storage: &dyn Storage, snapshot: impl Fn() -> T) {
    storage.open(&declaring("first", 1, "shared_rows")).unwrap();
    let before = snapshot();
    for result in [storage.open(&declaring("second", 1, "shared_rows")), storage.migrate(&declaring("second", 1, "shared_rows"))] {
        assert_eq!(result, frozen("second", 0, 1));
        assert_eq!(snapshot(), before);
    }
    assert_eq!(storage.current_schema_version_for("second"), Ok(0));
}

pub(crate) fn check_higher_version_refuses<T: Eq + std::fmt::Debug>(storage: &dyn Storage, snapshot: impl Fn() -> T) {
    storage.open(&declaring("k", 2, "k_rows")).unwrap();
    let before = snapshot();
    for result in [storage.open(&declaring("k", 1, "k_rows")), storage.migrate(&declaring("k", 1, "k_rows"))] {
        assert_eq!(result, Err(StorageError::SchemaMismatch { expected: 1, actual: 2 }));
        assert_eq!(snapshot(), before);
    }
    assert_eq!(storage.current_schema_version_for("k"), Ok(2));
}

pub(crate) fn check_open_existing_never_creates<T: Eq + std::fmt::Debug>(storage: &dyn Storage, snapshot: impl Fn() -> T) {
    storage.open(&declaring("first", 1, "first_rows")).unwrap();
    let before = snapshot();
    assert_eq!(storage.open_existing(&declaring("second", 1, "second_rows")), frozen("second", 0, 1));
    assert_eq!(snapshot(), before);
    assert_eq!(storage.table_exists("second_rows"), Ok(false));
}

type Observed = (i32, Vec<(&'static str, SchemaLedgerVersion)>, Vec<(&'static str, bool)>);

pub(crate) fn inmemory_observed(storage: &dyn Storage) -> Observed {
    let kits = ["first", "second", "third", "k"];
    let tables = ["first_rows", "second_rows", "third_rows", "shared_rows", "k_rows"];
    (
        storage.current_schema_version().unwrap(),
        kits.map(|kit| (kit, storage.schema_ledger_version_for(kit).unwrap())).to_vec(),
        tables.map(|table| (table, storage.table_exists(table).unwrap())).to_vec(),
    )
}

pub(crate) fn check_open_runs_no_ladder<T: Eq + std::fmt::Debug>(storage: &dyn Storage, snapshot: impl Fn() -> T) {
    storage.open(&declaring("k", 1, "k_rows")).unwrap();
    let before = snapshot();
    let with_hop = declaring("k", 2, "k_rows").with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::DropTable { name: "k_rows".into() }],
    }]);
    for result in [storage.open(&with_hop), storage.migrate(&with_hop)] {
        assert_eq!(result, frozen("k", 1, 2));
        assert_eq!(snapshot(), before);
    }
    assert_eq!(storage.table_exists("k_rows"), Ok(true));
    assert_eq!(storage.current_schema_version_for("k"), Ok(1));
}
