macro_rules! cases {
    ($test:ident { $( $name:ident: ($($arg:expr),*) ),+ $(,)? }) => {
        $(#[test] fn $name() { $test($($arg),*); })+
    };
}

mod upgrade_stats_store_tests;

use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_PATH: AtomicUsize = AtomicUsize::new(0);

struct TempDb(String);

impl TempDb {
    fn new() -> Self {
        let n = NEXT_PATH.fetch_add(1, Ordering::Relaxed);
        Self(std::env::temp_dir().join(format!("observer-upgrade-{}-{n}.sqlite", std::process::id())).to_string_lossy().into_owned())
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", self.0));
        }
    }
}

fn connection(path: &str) -> rusqlite::Connection {
    persistence_kit::encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization")
        .expect("open SQLite")
}

fn seed_database(path: &str, version: i32) {
    let conn = connection(path);
    conn.execute_batch(&format!(r#"
        PRAGMA journal_mode=WAL;
        CREATE TABLE _storagekit_migrations (kit_id TEXT NOT NULL PRIMARY KEY, version INTEGER NOT NULL, applied_at TEXT NOT NULL);
        INSERT INTO _storagekit_migrations VALUES ('ObserverSink', {version}, '2026-01-01T00:00:00Z');
        CREATE TABLE metric_samples (row_id TEXT NOT NULL PRIMARY KEY, name TEXT NOT NULL, value REAL NOT NULL, tags TEXT NOT NULL, ts TEXT NOT NULL, dropbox_id TEXT NOT NULL);
        CREATE TABLE event_samples (row_id TEXT NOT NULL PRIMARY KEY, kind TEXT NOT NULL, noun_type INTEGER NOT NULL, estate_row_id TEXT NOT NULL, estate TEXT NOT NULL, ts TEXT NOT NULL, dropbox_id TEXT NOT NULL);
        CREATE TABLE control (key TEXT NOT NULL PRIMARY KEY, value TEXT NOT NULL);
        CREATE TABLE topology_snapshots (estate TEXT NOT NULL PRIMARY KEY, generated_at TEXT NOT NULL, payload TEXT NOT NULL, topology_fingerprint TEXT);
        CREATE INDEX idx_metric_samples_ts ON metric_samples (ts);
        CREATE INDEX idx_event_samples_ts ON event_samples (ts);
    "#)).expect("seed schema");
    if version == 4 {
        conn.execute_batch("CREATE INDEX idx_metric_samples_dropbox_id ON metric_samples (dropbox_id)").unwrap();
    }
    if version >= 5 {
        conn.execute_batch("CREATE INDEX idx_metric_samples_dropbox_name_ts ON metric_samples (dropbox_id, name, ts)").unwrap();
    }
    if version >= 6 {
        conn.execute_batch("CREATE INDEX idx_metric_samples_name_ts ON metric_samples (name, ts)").unwrap();
    }
}

fn seed_control(path: &str, monitoring: Option<&str>, source: Option<&str>) {
    let conn = connection(path);
    for (key, value) in [("monitoring", monitoring), ("monitoring_source", source)] {
        if let Some(value) = value {
            conn.execute("INSERT INTO control (key, value) VALUES (?1, ?2)", [key, value]).unwrap();
        }
    }
}

fn control(path: &str, key: &str) -> Option<String> {
    use rusqlite::OptionalExtension;
    connection(path).query_row("SELECT value FROM control WHERE key = ?1", [key], |row| row.get(0)).optional().unwrap()
}

fn ledger(path: &str) -> i32 {
    connection(path).query_row("SELECT version FROM _storagekit_migrations WHERE kit_id = 'ObserverSink'", [], |row| row.get(0)).unwrap()
}

fn ledger_by_kit(path: &str, kit_id: &str) -> Option<i32> {
    use rusqlite::OptionalExtension;
    connection(path).query_row("SELECT version FROM _storagekit_migrations WHERE kit_id = ?1", [kit_id], |row| row.get(0)).optional().unwrap()
}

fn indices(path: &str) -> Vec<String> {
    let conn = connection(path);
    let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = 'metric_samples' AND name NOT GLOB 'sqlite_autoindex_*' ORDER BY name").unwrap();
    stmt.query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect()
}
