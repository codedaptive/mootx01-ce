// codechi:test zit
use persistence_kit::schema::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration,
};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{Storage, StorageError};
use uuid::Uuid;

struct TempDb {
    path: String,
}

impl TempDb {
    fn new() -> Self {
        let name = format!("ladder_hole_{}.db", Uuid::new_v4().simple());
        TempDb { path: std::env::temp_dir().join(name).to_string_lossy().into_owned() }
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        for suffix in &["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{}", self.path, suffix));
        }
    }
}

fn open(path: &str) -> SqliteStorage {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    SqliteStorage::new(config).expect("sqlite storage")
}

fn things() -> TableDeclaration {
    TableDeclaration {
        name: "things".to_string(),
        columns: vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("name")],
        primary_key: vec!["id".to_string()],
        unique_constraints: Vec::new(),
        generated_columns: Vec::new(),
        append_only: false,
        hashable: false,
    }
}

fn kit(version: i32, hops: Vec<Migration>) -> SchemaDeclaration {
    SchemaDeclaration::new("HoleKit", version, vec![things()]).with_migrations(hops)
}

fn add_column(name: &str) -> SchemaOperation {
    SchemaOperation::AddColumn { table: "things".to_string(), column: ColumnDeclaration::text(name).nullable() }
}

fn two_hops() -> Vec<Migration> {
    vec![
        Migration { from_version: 10, to_version: 19, operations: vec![add_column("a")] },
        Migration { from_version: 19, to_version: 20, operations: vec![add_column("b")] },
    ]
}

#[test]
fn opening_at_a_hole_is_refused_and_the_ledger_is_left_where_it_was() {
    let db = TempDb::new();
    {
        let stamp = open(&db.path);
        stamp.open(&kit(12, Vec::new())).expect("stamp 12");
        assert_eq!(stamp.current_schema_version_for("HoleKit").unwrap(), 12);
        stamp.close().unwrap();
    }
    let storage = open(&db.path);
    let ladder = kit(20, two_hops());
    match crate::admitted::sqlite(&storage, &ladder) {
        Err(StorageError::MigrationFailed { version, .. }) => assert_eq!(version, 12),
        other => panic!("expected a ladder-hole refusal, got {other:?}"),
    }
    assert_eq!(storage.current_schema_version_for("HoleKit").unwrap(), 12);
}

#[test]
fn a_stored_version_below_every_hop_still_opens_by_the_base_create_convention() {
    let db = TempDb::new();
    {
        let stamp = open(&db.path);
        stamp.open(&kit(1, Vec::new())).expect("stamp 1");
        stamp.close().unwrap();
    }
    let storage = open(&db.path);
    let ladder = kit(3, vec![Migration { from_version: 2, to_version: 3, operations: vec![add_column("late")] }]);
    crate::admitted::sqlite(&storage, &ladder).expect("opens");
    assert_eq!(storage.current_schema_version_for("HoleKit").unwrap(), 3);
}
