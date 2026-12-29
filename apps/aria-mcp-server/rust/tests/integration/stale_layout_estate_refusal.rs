use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use persistence_kit::{
    sqlite_open_v2, BackendConfiguration, EstateConfiguration, InstallKeyBackup, SqliteStorage,
    Storage,
};

use crate::support::{optional_bytes, run_aria_mcp, Mootx01Env, Scratch};

#[test]
fn binary_refuses_a_stale_layout_estate_with_its_cause_and_writes_nothing() {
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
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open fixture storage"));
    EstateFormatStore::new(storage.clone())
        .stamp(EstateFormatVersion::CURRENT, 100)
        .expect("stamp fixture");
    drop(storage);

    let conn = sqlite_open_v2(&database, Default::default()).expect("initialize SQLite").expect("open fixture");
    let deleted = conn.execute(
        "DELETE FROM _storagekit_migrations WHERE kit_id = ?1",
        [persistence_kit::storage_layout::STORAGE_LAYOUT_KIT_ID],
    ).expect("delete layout ledger row");
    assert_eq!(deleted, 1, "layout ledger row must exist");
    let stamp_tables: i64 = conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'glk_estate_format'",
        [],
        |row| row.get(0),
    ).expect("inspect stamp table");
    assert_eq!(stamp_tables, 1, "stamp table must exist");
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
    let expected = format!("aria-mcp: cannot open SQLite estate at {:?}: estate storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade with the estate stopped", database.to_str().unwrap());
    assert!(stderr.lines().any(|line| line == expected), "stderr: {stderr}");
    assert!(!stderr.contains("ARIA_MCP fatal:"), "stderr: {stderr}");
    assert!(std::fs::read(&database).expect("read database after refusal") == before.0, "refusal changed main file bytes; stderr: {stderr}");
    assert!(optional_bytes(&wal).unwrap_or_default() == before.1.unwrap_or_default(), "refusal changed WAL bytes; stderr: {stderr}");
}
