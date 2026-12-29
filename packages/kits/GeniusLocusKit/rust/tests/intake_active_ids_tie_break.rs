// codechi:test rit
//! The intake id list (`LocusDrawerContentSource::active_content_ids`, the
//! unbounded training-order read) orders by filedAt, then content by UTF-8
//! bytes, then id compared case-insensitively, so rows equal on filedAt and
//! content still come back in one fixed order on every run and in both ports.
//!
//! Six drawers are added straight to the store. Three (C0, 0a, a0) tie on
//! filedAt and content and differ only by id; they are filed in an order that
//! is neither id order nor its reverse. The ids are spelled in both cases, as a
//! store holding Swift and Rust rows has them, so their stored-byte order (0a,
//! C0, a0) differs from their case-insensitive order (0a, a0, C0). The paged
//! read underneath walks ids in stored-byte order, so a sort with no id key
//! hands back 0a, C0, a0. A fourth drawer (ff) is filed last but carries the
//! earliest filedAt, so filedAt leads. Two more (0b NFC "caf\u{e9}", 0c NFD
//! "cafe\u{301}") tie on filedAt with Unicode-equivalent content: content
//! compares by UTF-8 bytes, so the NFD one (byte 0x65 before 0xC3) comes first
//! although its id is the larger, and both sort before "tied…". The full
//! sequence is ff, 0c, 0b, 0a, a0, C0. The bounded read
//! (`active_content_ids_limited`) must return a prefix of that sequence at
//! every limit. Twin of Swift
//! `LocusDrawerCorpusContentSourceTests.activeContentIDsTieBreak`, the same
//! bytes and the same sequence.

use std::sync::Arc;

use corpus_kit::content::CorpusContentSource;
use genius_locus_kit::intake::LocusDrawerContentSource;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

/// The parent node every fixture drawer is filed under. The id-list read does
/// not resolve nodes, so one fixed id serves.
const PARENT: &str = "70000000-0000-4000-8000-000000000000";

/// Filing order, stored exactly as written. The first three tie on filedAt and
/// content; the fourth was filed one second earlier; the fifth (NFC) and sixth
/// (NFD) tie on filedAt with Unicode-equivalent content.
const FILED: [&str; 6] = [
    "C0000000-0000-4000-8000-000000000001",
    "0a000000-0000-4000-8000-000000000002",
    "a0000000-0000-4000-8000-000000000003",
    "ff000000-0000-4000-8000-000000000004",
    "0b000000-0000-4000-8000-000000000005",
    "0c000000-0000-4000-8000-000000000006",
];
const CONTENT: [&str; 6] = [
    "tied intake row", "tied intake row", "tied intake row", "tied intake row",
    "caf\u{e9}", "cafe\u{301}",
];
/// The order the id list must return, in stored spelling.
const READ_ORDER: [&str; 6] = [FILED[3], FILED[5], FILED[4], FILED[1], FILED[2], FILED[0]];

/// Deletes the SQLite file and its WAL/SHM companions on drop.
struct TempDb(String);

impl Drop for TempDb {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{}", self.0, suffix));
        }
    }
}

#[test]
fn tied_rows_come_back_by_content_bytes_then_case_insensitive_id() {
    let db = TempDb(format!("{}/intake_tie_{}.db", env!("CARGO_TARGET_TMPDIR"), Uuid::new_v4().simple()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).expect("store"));
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).expect("estate");
    for (i, id) in FILED.iter().enumerate() {
        let filed_at = if i == 3 { NOW - 1_000 } else { NOW };
        let mut d = Drawer::new(*id, CONTENT[i], PARENT, "bilby", filed_at, "minilm-v6");
        d.udc_code = "001".to_string();
        store.add_drawer(&d, NOW).expect("add drawer");
    }

    let ids = LocusDrawerContentSource::new(estate).active_content_ids().expect("id list");
    assert_eq!(ids, READ_ORDER, "filedAt, then content bytes, then case-insensitive id");
}

/// The bounded read (`active_content_ids_limited`, LIMIT in storage) returns
/// the unbounded sequence cut at the limit. Limit 5 cuts inside the three-way
/// tie: a stored-byte id order would keep C0 there, the case-insensitive order
/// keeps a0. Twin of the bounded half of Swift
/// `LocusDrawerCorpusContentSourceTests.activeContentIDsTieBreak`.
#[test]
fn bounded_read_is_a_prefix_of_the_unbounded_read() {
    let db = TempDb(format!("{}/intake_tie_bounded_{}.db", env!("CARGO_TARGET_TMPDIR"), Uuid::new_v4().simple()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).expect("store"));
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).expect("estate");
    for (i, id) in FILED.iter().enumerate() {
        let filed_at = if i == 3 { NOW - 1_000 } else { NOW };
        let mut d = Drawer::new(*id, CONTENT[i], PARENT, "bilby", filed_at, "minilm-v6");
        d.udc_code = "001".to_string();
        store.add_drawer(&d, NOW).expect("add drawer");
    }

    let source = LocusDrawerContentSource::new(estate);
    for limit in 0..=READ_ORDER.len() + 1 {
        let bounded = source.active_content_ids_limited(limit).expect("bounded id list");
        let expected: Vec<&str> = READ_ORDER.iter().take(limit).copied().collect();
        assert_eq!(bounded, expected, "limit {limit}");
    }
}
