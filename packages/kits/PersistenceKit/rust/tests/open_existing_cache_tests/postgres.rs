// codechi:test zit
//! `open_existing` evicts the present-read cache on PostgreSQL, on success and on refusal.

use crate::common::TestDatabase;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::types::TypedValue;
use persistence_kit::Storage;

use super::support::*;
use super::support_pg::*;

// ─────────────────────────────────────────────────────────────────
// PostgreSQL
// ─────────────────────────────────────────────────────────────────

/// PostgreSQL. A successful `open_existing` that re-declares `n` as a bitmap evicts
/// the warm row: the next read is read from the database and decodes `n` as a
/// `Bitmap`.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn open_existing_evicts_cached_row_postgres() {
    let Some(db) = TestDatabase::from_env("open_existing_evicts_cached_row_postgres") else {
        return;
    };
    let fixture = pg_warm_with_foreign_rewrite(&db);

    fixture
        .warm
        .open_existing(&pg_legacy_at(3, ColumnDeclaration::bitmap("n")))
        .expect("open_existing registers n as a bitmap");

    let after = read_row(&*fixture.warm.row_store(), fixture.id);
    assert_eq!(
        after.values.get("n"),
        Some(&TypedValue::Bitmap(REWRITTEN_N)),
        "after registration n reads from the database as its declared bitmap: {:?}",
        after.values
    );
    fixture.foreign.close().expect("close the foreign instance");
    fixture.warm.close().expect("close the warm instance");
}

/// PostgreSQL. A refused `open_existing` (the stored ledger version differs from the
/// declared one) evicts the warm row as well: the next read is read from the
/// database, still under the first registration, so `n` is the foreign write's integer.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn refused_open_existing_evicts_cached_row_postgres() {
    let Some(db) = TestDatabase::from_env("refused_open_existing_evicts_cached_row_postgres") else {
        return;
    };
    let fixture = pg_warm_with_foreign_rewrite(&db);

    let refused = fixture.warm.open_existing(&pg_legacy_at(4, ColumnDeclaration::bitmap("n")));
    assert!(refused.is_err(), "a declaration at version 4 against a ledger at 3 is refused: {refused:?}");

    let after = read_row(&*fixture.warm.row_store(), fixture.id);
    assert_eq!(
        after.values.get("n"),
        Some(&TypedValue::Int(REWRITTEN_N)),
        "the read after a refused open_existing comes from the database, not the hot tier: {:?}",
        after.values
    );
    fixture.foreign.close().expect("close the foreign instance");
    fixture.warm.close().expect("close the warm instance");
}
