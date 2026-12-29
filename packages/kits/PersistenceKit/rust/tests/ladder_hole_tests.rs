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
fn a_hole_is_a_nonzero_stored_version_inside_the_ladder_with_no_hop() {
    let ladder = kit(20, two_hops());
    assert!(!ladder.ladder_has_hole(0), "fresh is never a hole");
    assert!(!ladder.ladder_has_hole(10));
    assert!(!ladder.ladder_has_hole(19));
    assert!(!ladder.ladder_has_hole(20), "current is never a hole");
    assert!(!ladder.ladder_has_hole(21), "newer than declared is not a hole");
    for inside in 11..=18 {
        assert!(ladder.ladder_has_hole(inside), "{inside} has no hop");
    }
    assert!(!ladder.ladder_has_hole(3), "below every hop is the base-CREATE convention");
    assert!(!kit(4, Vec::new()).ladder_has_hole(2), "no ladder, no hole");
}

#[test]
fn a_ladder_ends_at_its_declared_version() {
    let hops = |pairs: &[(i32, i32)]| -> Vec<Migration> {
        pairs.iter().map(|&(from_version, to_version)| Migration { from_version, to_version, operations: vec![] }).collect()
    };
    assert!(kit(4, vec![]).ladder_ends_at_declared_version(), "no ladder");
    assert!(kit(4, hops(&[(1, 2), (2, 4)])).ladder_ends_at_declared_version(), "a jump that lands on the version");
    assert!(kit(4, hops(&[(2, 4), (1, 2)])).ladder_ends_at_declared_version(), "hop order does not matter");
    assert!(!kit(4, hops(&[(1, 2), (2, 3)])).ladder_ends_at_declared_version(), "stops below");
    assert!(!kit(4, hops(&[(1, 2), (2, 5)])).ladder_ends_at_declared_version(), "overshoots");
}
