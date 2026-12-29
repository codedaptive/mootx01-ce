#![cfg(feature = "test-support")]

use crate::bulk_write_unwind_support::{open_storage, row};
use persistence_kit::{sqlite_open_v2, BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use rusqlite::{config::DbConfig, Connection, OpenFlags};
use std::{fs, panic::{catch_unwind, AssertUnwindSafe}, path::Path};
use uuid::Uuid;

pub(crate) enum Outcome {
    Green, Refused,
    Partial { moved: Vec<&'static str>, unmoved: Vec<&'static str>, snapshots: Vec<(String, Option<Identity>)> },
}
pub(crate) fn report_outcomes<T: Copy>(cases: &[(&str, T)], run: impl Fn(&str, T) -> Outcome) {
    let results: Vec<_> = cases.iter().map(|&(name, case)| (name, catch_unwind(AssertUnwindSafe(|| run(name, case))))).collect();
    let mut failed = Vec::new();
    for (name, result) in results {
        match result {
            Ok(Outcome::Green) => eprintln!("outcome {name}: green"),
            Ok(Outcome::Refused) => eprintln!("outcome {name}: refused"),
            Ok(Outcome::Partial { moved, unmoved, .. }) => eprintln!("outcome {name}: partial[ moved: {}; unmoved: {}]", moved.join(", "), unmoved.join(", ")),
            Err(_) => { eprintln!("outcome {name}: FAILED"); failed.push(name); }
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
pub(crate) fn active_storage(path: &str, data: bool) -> SqliteStorage {
    if data {
        let initial = open_storage(path); initial.close().unwrap(); drop(initial);
    } else { fs::File::create(path).unwrap(); }
    let storage = SqliteStorage::admit(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::Sqlite { path: path.into(), busy_timeout_secs: 5.0 },
    )).unwrap().unwrap();
    storage.activate().unwrap();
    if data {
        for id in ["a-one", "a-two"] { storage.row_store().insert("bulk", row(id)).unwrap(); }
        assert_eq!(storage.row_store().count("bulk", None).unwrap(), 2);
    }
    storage
}
pub(crate) fn read_only(path: &str) -> Connection {
    let conn = sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap().unwrap();
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true).unwrap();
    conn
}
pub(crate) fn rows(conn: &Connection, query: &str) -> Vec<String> {
    conn.prepare(query).unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
}
type Identity = (u64, Option<u64>, Option<u64>);
type FileStates = Vec<(String, Result<Option<Identity>, String>)>;
fn snapshot(path: &str) -> Result<Option<Identity>, String> {
    let metadata = match fs::metadata(path) {
        Ok(value) => value,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None), Err(e) => return Err(e.to_string()),
    };
    #[cfg(unix)]
    let (dev, ino) = { use std::os::unix::fs::MetadataExt; (Some(metadata.dev()), Some(metadata.ino())) };
    #[cfg(not(unix))]
    let (dev, ino) = (None, None);
    Ok(Some((metadata.len(), dev, ino)))
}
pub(crate) struct Replacement { p: String, q: String }
impl Replacement {
    pub(crate) fn build(p: &str, q: &str, name: &str) -> Self {
        let builder = sqlite_open_v2(q, OpenFlags::default()).unwrap().unwrap();
        builder.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true).unwrap();
        builder.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE b_rows(id TEXT PRIMARY KEY); INSERT INTO b_rows VALUES ('b-one'), ('b-two'), ('b-three');").unwrap();
        builder.close().unwrap();
        assert!(fs::metadata(format!("{q}-wal")).unwrap().len() > 32, "{name}: B WAL frames");
        Self { p: p.into(), q: q.into() }
    }
    fn states(&self) -> FileStates {
        [&self.p, &self.q].into_iter().flat_map(|path| ["", "-wal", "-shm"].map(|suffix| {
            let file = format!("{path}{suffix}"); (file.clone(), snapshot(&file))
        })).collect()
    }
    fn failure(&self, error: std::io::Error, step: &str, name: &str, before: &FileStates, changed: [bool; 6], started: bool) -> Outcome {
        let after = self.states();
        if cfg!(windows) && (error.kind() == std::io::ErrorKind::PermissionDenied || matches!(error.raw_os_error(), Some(32) | Some(5))) {
            if !started {
                assert_eq!(&after, before, "{name}: refused replacement changed files");
                return Outcome::Refused;
            }
            assert!(after.iter().all(|(_, state)| state.is_ok()), "{name}: stat after partial replacement: {after:?}");
            let (mut moved, mut unmoved, mut snapshots) = (Vec::new(), Vec::new(), Vec::new());
            for (i, label) in ["P", "P-wal", "P-shm", "Q", "Q-wal", "Q-shm"].into_iter().enumerate() {
                if changed[i] || before[i].1 != after[i].1 {
                    moved.push(label);
                    snapshots.push((after[i].0.clone(), after[i].1.clone().unwrap()));
                } else { unmoved.push(label); }
            }
            return Outcome::Partial { moved, unmoved, snapshots };
        }
        panic!("{name}: replacement step {step} failed: {error}; files: {after:?}");
    }
    pub(crate) fn replace(&self, delete: bool, name: &str) -> Outcome {
        let before = self.states();
        assert!(before.iter().all(|(_, state)| state.is_ok()), "{name}: stat before replacement: {before:?}");
        let mut changed = [false; 6];
        let first = if delete { fs::remove_file(&self.p) } else { fs::rename(&self.q, &self.p) };
        if let Err(e) = first { return self.failure(e, "main", name, &before, changed, false); }
        changed[0] = true; changed[3] = !delete;
        if delete {
            for (i, suffix) in ["-wal", "-shm"].into_iter().enumerate() {
                match fs::remove_file(format!("{}{suffix}", self.p)) {
                    Ok(()) => changed[i + 1] = true,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                    Err(e) => return self.failure(e, suffix, name, &before, changed, true),
                }
            }
        }
        for (i, suffix) in ["", "-wal", "-shm"].into_iter().enumerate() {
            if (!delete && i == 0) || (i > 0 && before[i + 3].1 == Ok(None)) { continue; }
            if let Err(e) = fs::rename(format!("{}{suffix}", self.q), format!("{}{suffix}", self.p)) {
                return self.failure(e, suffix, name, &before, changed, true);
            }
            changed[i] = true; changed[i + 3] = true;
        }
        Outcome::Green
    }
    pub(crate) fn verify_partial(&self, outcome: &Outcome, name: &str) {
        if let Outcome::Partial { snapshots, .. } = outcome {
            for (path, before) in snapshots {
                assert_eq!(&snapshot(path).unwrap_or_else(|e| panic!("{name}: stat {path}: {e}")), before, "{name}: partial close changed {path}");
            }
        }
    }
    pub(crate) fn hold(&self, held: bool, name: &str) -> (Option<Connection>, u64) {
        let holder = held.then(|| { let conn = sqlite_open_v2(&self.p, OpenFlags::default()).unwrap().unwrap(); self.read_b(&conn, name); conn });
        let len = fs::metadata(format!("{}-wal", self.p)).unwrap().len();
        assert!(len > 32, "{name}: B WAL before close");
        (holder, len)
    }
    fn read_b(&self, conn: &Connection, name: &str) {
        assert_eq!(rows(conn, "SELECT id FROM b_rows ORDER BY id"), ["b-one", "b-three", "b-two"], "{name}: B rows");
    }
    pub(crate) fn verify(&self, holder: Option<Connection>, wal_len: u64, name: &str) {
        assert_eq!(fs::metadata(format!("{}-wal", self.p)).unwrap().len(), wal_len, "{name}: B WAL length");
        assert!(Path::new(&format!("{}-shm", self.p)).exists(), "{name}: B SHM");
        let fresh = sqlite_open_v2(&self.p, OpenFlags::default()).unwrap().unwrap();
        self.read_b(&fresh, name);
        let integrity: String = fresh.query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap();
        assert_eq!(integrity, "ok", "{name}: B integrity");
        let a_tables: i64 = fresh.query_row("SELECT count(*) FROM sqlite_schema WHERE name IN ('bulk', 'a_rows')", [], |r| r.get(0)).unwrap();
        assert_eq!(a_tables, 0, "{name}: A table absent");
        drop(fresh); drop(holder);
        self.read_b(&sqlite_open_v2(&self.p, OpenFlags::default()).unwrap().unwrap(), name);
    }
}
