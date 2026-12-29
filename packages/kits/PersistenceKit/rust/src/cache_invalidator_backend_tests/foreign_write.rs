// codechi:test zit
//! B-14 wiring tests: a foreign write evicts the warm entry, on tables migrated before and after `new`.

use super::support_backends::{cache_on, fixture, Backend};
use super::support_rows::{items_schema, anchor_schema};
use super::support_rounds::foreign_write_rounds;

/// B-14 (K-396 name: `r14_backend_invalidator_evicts_on_foreign_write_*`).
fn backend_invalidator_evicts_on_foreign_write(backend: Backend) {
    let fx = fixture(backend, cache_on());
    fx.storage.open(&items_schema()).expect("open items");
    foreign_write_rounds(&*fx.storage, &format!("{backend:?}"));
}

/// B-14 (K-396 name: `r14_backend_invalidator_covers_table_created_after_open_*`).
fn backend_invalidator_covers_table_created_after_open(backend: Backend) {
    let fx = fixture(backend, cache_on());
    fx.storage.open(&anchor_schema()).expect("open anchor");
    fx.storage
        .migrate(&items_schema())
        .expect("migrate items after new");
    foreign_write_rounds(&*fx.storage, &format!("{backend:?}, items migrated after new"));
}

// ─────────────────────────────────────────────────────────────────
// Foreign write (a write that bypasses the CachingRowStore) evicts the warm entry
// ─────────────────────────────────────────────────────────────────

/// B-14, SQLite: a write through the uncached base store evicts the warm
/// hot-tier entry with no sleep and no yield. Fifty rounds. Each round asserts
/// the row is hot before the write.
#[test]
fn r14_backend_invalidator_evicts_on_foreign_write_sqlite() {
    backend_invalidator_evicts_on_foreign_write(Backend::Sqlite);
}

/// B-14, InMemory: the same proof as the SQLite case.
#[test]
fn r14_backend_invalidator_evicts_on_foreign_write_inmemory() {
    backend_invalidator_evicts_on_foreign_write(Backend::InMemory);
}

/// B-14, SQLite: the invalidator covers a table migrated after `new`, so the
/// foreign write to `items` evicts its warm entry.
#[test]
fn r14_backend_invalidator_covers_table_created_after_open_sqlite() {
    backend_invalidator_covers_table_created_after_open(Backend::Sqlite);
}

/// B-14, InMemory: the invalidator covers a table migrated after `new`.
#[test]
fn r14_backend_invalidator_covers_table_created_after_open_inmemory() {
    backend_invalidator_covers_table_created_after_open(Backend::InMemory);
}
