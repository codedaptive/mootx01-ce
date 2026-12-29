// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::coordinator::EstateKind;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::TypedValue;

use crate::scratch::ScratchDir;

use super::support::{
    assert_nothing_refused, check, db, provision_and_close, reopened, sqlite, Outcome, NOW,
};

// ---------------------------------------------------------------------------
// The stamp: B-17 under the refusal
// ---------------------------------------------------------------------------

#[test]
fn a_reopened_stamped_estate_reads_its_stamp_through_a_declaration() {
    let scratch = ScratchDir::new("reopen-stamp");
    let path = db(&scratch);
    provision_and_close(EstateKind::Glk, &path, |_, _| {});

    let (wrapper, storage) = reopened(&path);
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present(), Ok(Some(EstateFormatVersion::CURRENT)));
    assert_nothing_refused(&wrapper);

    // Fresh-instance decode, no wrapper: SQLite reads an undeclared table by
    // storage class (the timestamp comes back as text); after the stamp read
    // the table is declared, so it decodes as its declared type.
    let raw = sqlite(&path);
    EstateFormatStore::new(Arc::clone(&raw)).read_if_present().expect("stamp read");
    let rows = raw.row_store().query("glk_estate_format", None, &[], Some(1), None).expect("format row");
    assert!(matches!(rows[0].get("updated_at"), Some(TypedValue::Timestamp(_))),
        "updated_at decoded as {:?}, not a timestamp", rows[0].get("updated_at"));
}

#[test]
fn an_older_stamp_is_migration_required_and_a_newer_is_unsupported_on_a_reopened_estate() {
    let newer = EstateFormatVersion { major: 9, minor: 9 };
    for (stamp, expected) in [
        (EstateFormatVersion::V1_18, Outcome::MigrationRequired),
        (newer, Outcome::Unsupported(newer)),
    ] {
        let scratch = ScratchDir::new("reopen-stamp-other");
        let path = db(&scratch);
        EstateFormatStore::new(sqlite(&path)).stamp(stamp, NOW).expect("stamp");
        let (wrapper, storage) = reopened(&path);
        assert_eq!(check(&storage), expected);
        assert_nothing_refused(&wrapper);
    }
}

#[test]
fn a_reopened_substrate_with_no_format_table_is_migration_required() {
    let scratch = ScratchDir::new("reopen-stamp-none");
    let path = db(&scratch);
    drop(SqliteDrawerStore::from_path(&path, NOW, None, 5.0).expect("LocusKit substrate"));
    let (wrapper, storage) = reopened(&path);
    assert_eq!(check(&storage), Outcome::MigrationRequired);
    assert_nothing_refused(&wrapper);
}
