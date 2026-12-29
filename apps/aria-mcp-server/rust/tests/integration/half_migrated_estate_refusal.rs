use persistence_kit::{
    sqlite_open_v2, BackendConfiguration, EstateConfiguration, InstallKeyBackup,
    SchemaDeclaration, SqliteStorage, Storage,
};
use crate::support::{optional_bytes, run_aria_mcp, Mootx01Env, Scratch};

#[test]
fn binary_refuses_a_half_migrated_estate_with_its_line_and_writes_nothing() {
    let scratch = Scratch::new();
    let estate = scratch.0.join("estate");
    let database = estate.join("estate.sqlite");
    let wal = estate.join("estate.sqlite-wal");
    let config = EstateConfiguration::new(
        Default::default(),
        BackendConfiguration::Sqlite {
            path: database.to_str().expect("UTF-8 database path").to_owned(),
            busy_timeout_secs: 5.0,
        },
    ).with_install_key_backup(InstallKeyBackup::Directory(scratch.0.join("backup")));
    let storage = SqliteStorage::new(config).expect("open fixture storage");
    storage
        .migrate(&SchemaDeclaration::new("HalfMigratedFixture", 1, vec![]))
        .expect("create fixture estate");
    drop(storage);

    let conn = sqlite_open_v2(&database, Default::default()).expect("initialize SQLite").expect("open fixture");
    let ledger_rows: i64 = conn
        .query_row(
            "SELECT count(*) FROM _storagekit_migrations WHERE kit_id != ?1",
            [persistence_kit::storage_layout::STORAGE_LAYOUT_KIT_ID],
            |row| row.get(0),
        )
        .expect("ledger exists");
    let audit_tables: i64 = conn.query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = '_storagekit_audit'", [], |row| row.get(0)).expect("inspect audit table");
    let stamp_tables: i64 = conn.query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'glk_estate_format'", [], |row| row.get(0)).expect("inspect stamp table");
    assert_eq!(ledger_rows, 1, "ledger must hold only the fixture kit's row beside the layout row");
    assert_eq!(audit_tables, 1, "audit table must exist");
    assert_eq!(stamp_tables, 0, "stamp table must be absent");
    drop(conn);

    let before = (std::fs::read(&database).expect("read database"), optional_bytes(&wal));
    let output = run_aria_mcp(
        &scratch,
        &["--db", estate.to_str().expect("UTF-8 estate path")],
        Mootx01Env::Cleared,
        &[],
    );
    let stderr = String::from_utf8(output.stderr).expect("UTF-8 stderr");
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    let expected = format!("aria-mcp: cannot open SQLite estate at {:?}: estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped", database.to_str().expect("UTF-8 database path"));
    assert!(stderr.lines().any(|line| line == expected), "stderr: {stderr}");
    assert!(std::fs::read(&database).expect("read database after refusal") == before.0, "refusal changed main file bytes; stderr: {stderr}");
    // A missing WAL and an empty one both hold no bytes: an open may leave an empty -wal behind.
    assert!(optional_bytes(&wal).unwrap_or_default() == before.1.unwrap_or_default(), "refusal changed WAL bytes; stderr: {stderr}");
}
