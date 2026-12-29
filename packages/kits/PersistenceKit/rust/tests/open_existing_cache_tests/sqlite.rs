// codechi:test zit
//! `open_existing` evicts the present-read cache on SQLite, on success and on refusal.

use persistence_kit::types::TypedValue;
use persistence_kit::Storage;

use super::support::*;
use super::support_sqlite::*;

// ─────────────────────────────────────────────────────────────────
// SQLite
// ─────────────────────────────────────────────────────────────────

/// SQLite. A successful `open_existing` evicts the warm row: the next read is read
/// from the file and decodes `made` as the declared timestamp.
#[test]
fn open_existing_evicts_cached_row_sqlite() {
    let fixture = sqlite_warm_with_foreign_rewrite("open_existing_cache_ok");

    fixture.warm.open_existing(&sqlite_legacy_at(3)).expect("open_existing registers legacy");

    let after = read_row(&*fixture.warm.row_store(), fixture.id);
    assert_eq!(
        after.values.get("made"),
        Some(&TypedValue::Timestamp(REWRITTEN_MS)),
        "after registration made reads from the file as its declared timestamp: {:?}",
        after.values
    );
    assert_eq!(after.values.get("id"), Some(&TypedValue::Uuid(fixture.id)));
    fixture.foreign.close().expect("close the foreign instance");
}

/// SQLite. A refused `open_existing` (the stored ledger version differs from the
/// declared one) evicts the warm row as well: the next read is read from the file,
/// still undeclared, so `made` is the foreign write's text.
#[test]
fn refused_open_existing_evicts_cached_row_sqlite() {
    let fixture = sqlite_warm_with_foreign_rewrite("open_existing_cache_refused");

    let refused = fixture.warm.open_existing(&sqlite_legacy_at(4));
    assert!(refused.is_err(), "a declaration at version 4 against a ledger at 3 is refused: {refused:?}");

    let after = read_row(&*fixture.warm.row_store(), fixture.id);
    match after.values.get("made") {
        Some(TypedValue::Text(text)) => assert!(
            text.starts_with("2026-03-05T05:06:07"),
            "the read after a refused open_existing comes from the file, not the hot tier: {text}"
        ),
        other => panic!("made reads as the foreign write's text, got {other:?}"),
    }
    fixture.foreign.close().expect("close the foreign instance");
}
