//! Twin of SQLiteNewOpenBusyTimeoutIntegrationTests: ordinary SqliteStorage open joins
//! a real second-process SQLite lock. The release delay is not a speed assertion.

use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    SqliteStorage, Storage, StorageError, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use uuid::Uuid;

use crate::common::ScratchDir;

#[test]
fn ordinary_new_open_succeeds_after_external_write_lock_release() {
    let Some(cli) = sqlite_cli() else {
        assert_ne!(std::env::var("SQLITE_CLI_TEST_REQUIRED").as_deref(), Ok("1"),
            "SQLite CLI required but neither /usr/bin/sqlite3 nor sqlite3 on PATH exists");
        eprintln!("Not exercised: SQLite CLI absent (PersistenceKit SPEC lock-gate policy)");
        return;
    };
    let scratch = ScratchDir::new("pk-new-open-busy");
    let path = scratch.file("new-estate.sqlite");
    assert!(!Path::new(&path).exists());
    let mut holder = FreshSqliteLockHolder::new(&cli, &path, &scratch.path().join("lock-held.txt"));
    // Create only a plaintext header, not a PersistenceKit schema. A zero-length
    // file under a writer can be refused by key classification before setup.
    // This is still SqliteStorage::new, never the separate admission path.
    assert!(std::fs::read(&path).expect("database header").starts_with(b"SQLite format 3\0"));
    let estate_id = Uuid::new_v4();
    let configuration = |timeout| EstateConfiguration::new(estate_id,
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: timeout });

    // Positive lock witness: this same constructor with no busy handler must fail.
    match SqliteStorage::new(configuration(0.0)) {
        Err(StorageError::BackendError { underlying }) => {
            assert!(underlying.contains("database is locked") || underlying.contains("database table is locked"),
                "Expected SQLite lock refusal, got {underlying}");
        }
        Err(error) => panic!("Unexpected zero-timeout refusal: {error:?}"),
        Ok(storage) => {
            storage.close().expect("close unexpected control storage");
            panic!("The zero-timeout control opened through the external exclusive lock");
        }
    }
    assert!(std::fs::read(&path).expect("still-plaintext header").starts_with(b"SQLite format 3\0"));

    let release = holder.release_after_half_second();
    let opened = SqliteStorage::new(configuration(5.0));
    // Join the release before unwrapping the open result, including on failure.
    release.join().expect("release thread").expect("release commands");
    holder.require_successful_exit();
    let storage = opened.expect("ordinary new open succeeds after lock release");
    let table = TableDeclaration::new("after_release",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("value")], vec!["id".into()]);
    storage.open(&SchemaDeclaration::new("BusyOpenProbe", 1, vec![table])).expect("usable schema");
    storage.row_store().insert("after_release", BTreeMap::from([
        ("id".into(), TypedValue::Text("ready".into())),
        ("value".into(), TypedValue::Int(7)),
    ])).expect("usable insert");
    let rows = storage.row_store().query("after_release", None, &[], None, None).expect("usable read");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("id"), Some(&TypedValue::Text("ready".into())));
    assert_eq!(rows[0].get("value"), Some(&TypedValue::Int(7)));
    storage.close().expect("close storage");
}

fn sqlite_cli() -> Option<PathBuf> {
    let system = PathBuf::from("/usr/bin/sqlite3");
    if system.is_file() { return Some(system); }
    std::env::var_os("PATH").and_then(|paths| std::env::split_paths(&paths)
        .map(|directory| directory.join(if cfg!(windows) { "sqlite3.exe" } else { "sqlite3" }))
        .find(|candidate| candidate.is_file()))
}

/// Another process avoids ordinary-open classification releasing a same-process
/// connection's POSIX file lock (SPEC ordinary-constructor lock rule).
struct FreshSqliteLockHolder {
    child: Child,
}

impl FreshSqliteLockHolder {
    fn new(cli: &Path, database: &str, ready: &Path) -> Self {
        let child = Command::new(cli).arg(database).stdin(Stdio::piped())
            .stdout(Stdio::null()).stderr(Stdio::piped()).spawn().expect("start sqlite3");
        let mut holder = Self { child };
        let output_path = ready.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!(".bail on\n.timeout 0\nPRAGMA journal_mode=DELETE;\nPRAGMA user_version=7;\nBEGIN EXCLUSIVE;\n.output \"{output_path}\"\n.print held\n.output stdout\n");
        holder.child.stdin.as_mut().expect("sqlite3 input").write_all(script.as_bytes())
            .expect("begin external lock");
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            match std::fs::read(ready) {
                Ok(bytes) if bytes == b"held\n" || bytes == b"held\r\n" => return holder,
                Ok(_) => {},
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {},
                Err(error) => panic!("Read lock readiness: {error}"),
            }
            if let Some(status) = holder.child.try_wait().expect("check sqlite3 readiness") {
                panic!("sqlite3 exited before lock readiness: {status}; {}", holder.error_output());
            }
            // Startup watchdog only; no minimum or maximum outcome duration is tested.
            assert!(Instant::now() < deadline, "sqlite3 did not acknowledge its exclusive lock");
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn release_after_half_second(&mut self) -> JoinHandle<std::io::Result<()>> {
        let mut input = self.child.stdin.take().expect("sqlite3 input");
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(500));
            input.write_all(b"COMMIT;\n.quit\n")
        })
    }

    fn require_successful_exit(&mut self) {
        let status = self.child.wait().expect("wait for sqlite3");
        assert!(status.success(), "sqlite3 lock holder failed: {}", self.error_output());
    }

    fn error_output(&mut self) -> String {
        let mut detail = String::new();
        self.child.stderr.as_mut().expect("sqlite3 errors").read_to_string(&mut detail)
            .expect("read sqlite3 errors");
        detail
    }
}

impl Drop for FreshSqliteLockHolder {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            self.child.kill().expect("stop sqlite3 lock holder");
            self.child.wait().expect("reap sqlite3 lock holder");
        }
    }
}
