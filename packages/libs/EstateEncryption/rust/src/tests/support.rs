//! Helpers the `tests` pieces share: scratch directories, the test key, the plaintext
//! estates without `recall_trace` and with chosen tables, the reporting-swap layout and
//! the recording daemon.

use crate::*;
use std::path::{Path, PathBuf};

/// A plaintext estate with `drawers`, `kg_facts` and `tunnels` but no `recall_trace`.
/// Export and the layered comparison in verification both pass on it, because the
/// source and the copy hold the same three tables. The failure comes from the
/// headline count of `recall_trace`, which is read after those layers.
pub(super) fn make_estate_without_recall_trace(dir: &Path) -> PathBuf {
    let path = dir.join("estate.sqlite");
    let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    conn.execute_batch(
        "CREATE TABLE drawers (id TEXT PRIMARY KEY, adjectiveBitmap INTEGER);
         CREATE TABLE kg_facts (id TEXT PRIMARY KEY);
         CREATE TABLE tunnels (id TEXT PRIMARY KEY);",
    )
    .unwrap();
    for i in 0..3 {
        conn.execute(
            "INSERT INTO drawers VALUES (?1, ?2);",
            rusqlite::params![format!("drawer-{i}"), i as i64],
        )
        .unwrap();
    }
    conn.execute("INSERT INTO kg_facts VALUES (?1);", ["fact-0"]).unwrap();
    conn.execute("INSERT INTO tunnels VALUES (?1);", ["tunnel-0"]).unwrap();
    path
}

pub(super) fn tmp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("estate-migration-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub(super) struct TestDirectory(pub(super) PathBuf);

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) const KEY: [u8; 32] = [7u8; 32];

/// Marker bytes of the plaintext original in the reporting tests. Distinct from
/// `COPY_BYTES`, so a test can tell which file is at which path after a swap.
pub(super) const ORIGINAL_BYTES: &[u8] = b"plaintext original A";
/// Marker bytes of the encrypted copy in the reporting tests.
pub(super) const COPY_BYTES: &[u8] = b"encrypted copy B";

/// Writes the reporting-test layout. `estate.sqlite` holds `ORIGINAL_BYTES`, the
/// encrypted copy holds `COPY_BYTES`, and each suffix in `siblings` (`-wal` or
/// `-shm`) names a file `estate.sqlite<suffix>` beside the original that holds
/// `sibling<suffix>`. Plain files stand in for databases: the swap never opens
/// them.
pub(super) fn reporting_fixture(dir: &Path, siblings: &[&str]) -> (PathBuf, PathBuf) {
    let original = dir.join("estate.sqlite");
    let copy = dir.join("estate.sqlite.encrypting");
    std::fs::write(&original, ORIGINAL_BYTES).unwrap();
    std::fs::write(&copy, COPY_BYTES).unwrap();
    for suffix in siblings {
        std::fs::write(dir.join(format!("estate.sqlite{suffix}")), format!("sibling{suffix}"))
            .unwrap();
    }
    (original, copy)
}

/// Where a sibling of the original sits once the swap has set it aside: the
/// `-wal` or `-shm` suffix appended to the aside name `estate.sqlite.pre-encryption`.
pub(super) fn sidelined(dir: &Path, suffix: &str) -> PathBuf {
    dir.join(format!("estate.sqlite.pre-encryption{suffix}"))
}

/// A DaemonControl that records what was asked of it.
pub(super) fn recording_daemon(
    running: bool,
    stop_succeeds: bool,
) -> (DaemonControl, std::sync::Arc<std::sync::Mutex<Vec<&'static str>>>) {
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let l1 = log.clone();
    let l2 = log.clone();
    let l3 = log.clone();
    let d = DaemonControl::new(
        Box::new(move || {
            l1.lock().unwrap().push("is_running");
            running
        }),
        Box::new(move || {
            l2.lock().unwrap().push("stop");
            stop_succeeds
        }),
        Box::new(move || {
            l3.lock().unwrap().push("start");
            true
        }),
    );
    (d, log)
}

/// A plaintext database holding `tables` (name, row count). Each name is
/// quoted by hand in the DDL (an identifier cannot be bound), so the setup
/// does not depend on the quoter under test.
pub(super) fn db_with_tables(tag: &str, tables: &[(&str, usize)]) -> PathBuf {
    let path = tmp_dir(tag).join("names.sqlite");
    let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    for (name, rows) in tables {
        let quoted = format!("\"{}\"", name.replace('"', "\"\""));
        conn.execute_batch(&format!("CREATE TABLE {quoted} (v INTEGER);")).unwrap();
        for i in 0..*rows {
            conn.execute(&format!("INSERT INTO {quoted} VALUES (?1);"), [i as i64]).unwrap();
        }
    }
    path
}

/// Removes a scratch tree on drop, so the test leaves nothing behind whether it
/// passed, returned early or panicked. A directory the test locked is first
/// restored to 0o755, a mode that lets the removal enter it and delete its
/// entries.
#[cfg(unix)]
pub(super) struct ScratchTree {
    pub(super) root: PathBuf,
    pub(super) locked: Option<PathBuf>,
}

#[cfg(unix)]
impl Drop for ScratchTree {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt as _;
        if let Some(locked) = &self.locked {
            let _ = std::fs::set_permissions(locked, std::fs::Permissions::from_mode(0o755));
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
