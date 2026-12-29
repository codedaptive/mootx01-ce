//! `write_obsidian_sidecar`: the file it leaves, its direct-write fallback
//! and a write that fails both ways.
//!
//! Integration group: it writes sidecar files, and a directory in the temp
//! file's place, in a temporary directory.

use mootx01_cli::test_support::community::obsidian::write_obsidian_sidecar;
use serde_json::{json, Value};
use std::fs;

fn read(path: &std::path::Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn replaces_the_file_and_leaves_no_temp() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("obsidian-state.json");
    fs::write(&path, b"old").unwrap();
    write_obsidian_sidecar(&path, &json!({"enabled": true}));
    assert_eq!(read(&path), json!({"enabled": true}));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn writes_directly_when_the_temp_file_cannot_be_written() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("obsidian-state.json");
    fs::create_dir(dir.path().join("obsidian-state.json.tmp")).unwrap();
    write_obsidian_sidecar(&path, &json!({"enabled": false}));
    assert_eq!(read(&path), json!({"enabled": false}));
}

#[test]
fn a_write_that_fails_both_ways_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing").join("obsidian-state.json");
    write_obsidian_sidecar(&path, &json!({"enabled": false}));
    assert!(!path.exists());
}
