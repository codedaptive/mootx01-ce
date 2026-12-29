use super::existing_store_kits_support::*;
use super::storage_layout_ledger_support::file_bytes;
use crate::common::{sqlite_at::sqlite_at, ScratchDir};

#[test]
fn new_kit_creates() {
    let dir = ScratchDir::new("sqlite_new_kit_creates");
    check_new_kit_creates(&sqlite_at(&dir.file("estate.sqlite")));
}

#[test]
fn tables_without_row_refuses() {
    let dir = ScratchDir::new("sqlite_tables_without_row");
    let path = dir.file("estate.sqlite");
    check_tables_without_row_refuses(&sqlite_at(&path), || file_bytes(&path));
}

#[test]
fn higher_version_refuses() {
    let dir = ScratchDir::new("sqlite_higher_version");
    let path = dir.file("estate.sqlite");
    check_higher_version_refuses(&sqlite_at(&path), || file_bytes(&path));
}

#[test]
fn open_existing_never_creates() {
    let dir = ScratchDir::new("sqlite_open_existing_never_creates");
    let path = dir.file("estate.sqlite");
    check_open_existing_never_creates(&sqlite_at(&path), || file_bytes(&path));
}
