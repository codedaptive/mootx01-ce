use std::collections::BTreeMap;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::EstateRecord;
use rusqlite::{types::Value, OpenFlags};

use crate::scratch::ScratchDir;
use super::add_page_reserve::add_page_reserve;
use super::support::*;
use super::support_opens::*;

#[cfg(unix)]
fn reserve12_estate(path: &str) {
    current_estate(path);
    add_page_reserve(path, 12);
    assert_eq!(std::fs::read(path).unwrap()[20], 12);
}

fn live_open(record: &EstateRecord, mount: bool) {
    if mount {
        let registry = EstateRegistry::new_inmemory_bare();
        let opened = expect_mount(&registry, record);
        close_mount(&registry, &opened);
    } else {
        let registry = expect_serve_open(&path_text(record));
        close_mount(&registry, &registry.default);
    }
}

fn database_snapshot(path: &str) -> (BTreeMap<String, i64>, Vec<Value>) {
    let conn = persistence_kit::sqlite_open_v2(Path::new(path), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap().unwrap();
    let mut stmt = conn.prepare("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name").unwrap();
    let names = stmt.query_map([], |row| row.get::<_, String>(0)).unwrap()
        .collect::<Result<Vec<_>, _>>().unwrap();
    let counts = names.into_iter().map(|name| {
        let query = format!("SELECT COUNT(*) FROM \"{}\"", name.replace('"', "\"\""));
        let count = conn.query_row(&query, [], |row| row.get(0)).unwrap();
        (name, count)
    }).collect();
    let stamp = conn.query_row("SELECT id, major, minor, updated_at FROM glk_estate_format", [], |row| {
        (0..4).map(|i| row.get(i)).collect::<rusqlite::Result<Vec<Value>>>()
    }).unwrap();
    (counts, stamp)
}

#[cfg(unix)]
#[test]
fn live_open_keeps_current_estate_geometry() {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("live-current-geometry");
    setup(&scratch);
    let mut differences = Vec::new();
    for (name, mount) in [("serve", false), ("mount", true)] {
        let record = record_in(&scratch, name);
        std::fs::create_dir_all(&record.directory).unwrap();
        let path = path_text(&record);
        reserve12_estate(&path);
        let inode = std::fs::metadata(&path).unwrap().ino();
        live_open(&record, mount);
        let reserve = std::fs::read(&path).unwrap()[20];
        let after_inode = std::fs::metadata(&path).unwrap().ino();
        let stem = record.database_path().file_stem().unwrap().to_string_lossy().into_owned();
        let sibling = record.directory.join(format!("{stem}.geo_normalize_tmp.sqlite3"));
        if reserve != 12 || inode != after_inode || sibling.exists() {
            differences.push(format!("{name}: reserve={reserve}, inode {inode}->{after_inode}, sibling={}", sibling.exists()));
        }
    }
    assert!(differences.is_empty(), "live open changed geometry: {differences:?}");
}

#[test]
fn live_reopen_keeps_all_row_counts_and_stamp() {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("live-current-rows");
    setup(&scratch);
    for (name, mount) in [("serve", false), ("mount", true)] {
        let record = record_in(&scratch, name);
        std::fs::create_dir_all(&record.directory).unwrap();
        let path = path_text(&record);
        let registry = expect_serve_open(&path);
        close_mount(&registry, &registry.default);
        drop(registry);
        let before = database_snapshot(&path);
        live_open(&record, mount);
        let after = database_snapshot(&path);
        assert_eq!(before, after, "{name} reopening changed table counts or the stamp row");
    }
}
