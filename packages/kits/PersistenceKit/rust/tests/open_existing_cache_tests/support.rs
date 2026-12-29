//! Shared fixtures for the open_existing cache tests: kit names, the row values, the declarations.

use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::types::{Column, StorageRow, TypedValue};
use persistence_kit::{EstateCacheConfig, RowStore, StoragePredicate};
use uuid::Uuid;

/// The kit whose declaration `open_existing` registers; its ledger row is
/// stamped at version 3.
pub(super) const KIT: &str = "legacy";

/// The kit that creates `legacy` with raw SQL.
const SETUP_KIT: &str = "setup";

/// The `made` text the SQLite seed writes: 2026-03-04T05:06:07Z.
pub(super) const MADE_TEXT: &str = "2026-03-04T05:06:07.000Z";

/// `MADE_TEXT` as epoch milliseconds.
const MADE_MS: i64 = 1_772_600_767_000;

/// One day after `MADE_MS`: the value the foreign SQLite write stores.
pub(super) const REWRITTEN_MS: i64 = MADE_MS + 86_400_000;

/// The `n` the PostgreSQL seed writes, and the value the foreign write stores.
pub(super) const SEEDED_N: i64 = 7;

pub(super) const REWRITTEN_N: i64 = 8;

/// A cache that admits every row in these tables (no `provenance` column, so the
/// sensitivity gate does not apply).
pub(super) fn cache_on() -> EstateCacheConfig {
    EstateCacheConfig::new(true, 10_000_000, 2)
}

/// Kit `legacy` stamped at version 3 with no declared table.
pub(super) fn stamp_legacy() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 3, vec![])
}

pub(super) fn id_predicate(id: Uuid) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("legacy", "id"), TypedValue::Uuid(id))
}

/// Row `id` of `legacy` as read through `rows`. Panics unless exactly one row answers.
pub(super) fn read_row(rows: &dyn RowStore, id: Uuid) -> StorageRow {
    let mut found = rows
        .query("legacy", Some(&id_predicate(id)), &[], None, None)
        .expect("query by id");
    assert_eq!(found.len(), 1, "row {id} is present exactly once");
    found.remove(0)
}
