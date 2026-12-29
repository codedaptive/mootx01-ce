//! Offline 1.17 → 1.18, the tombstone shared-rows hop: marks every CorpusKit
//! tombstone that does not yet carry bit 16 (`shared_rows_retained`), then
//! stamps 1.18 last, so an interrupted run retries the same idempotent pass.
//!
//! Why: a removal now records bit 16 when it left vector rows in a
//! representation family another consumer claims, and CorpusKit's release
//! sweep (run by `reconcile_configured_providers` on every open) deletes those
//! rows once the last foreign claim is gone. A tombstone written before
//! CorpusKit recorded the bit cannot say whether its removal kept rows, so this
//! hop marks every such tombstone as one that may have. The sweep then deletes
//! whatever rows the tombstone's exact keys still name in each family no longer
//! shared, and clears the bit once no shared family remains; a tombstone whose
//! rows were all deleted at removal costs one exact-key delete that matches
//! nothing. Until the sweep runs, recall in both kits drops tombstoned content
//! ids, so a kept row is never served.
//!
//! The bit is CorpusKit's: the hop sets it through
//! `CorpusIndexStateStore::soft_remove(id, now, true)`, the call CorpusKit's
//! own remove path makes, which leaves the row a tombstone with bit 16 and its
//! applied cursor kept. Rows that are not tombstones, and tombstones that
//! already carry the bit, are not written.

mod migrate_tombstone_shared_rows;
mod tombstone_shared_rows_migration_error;
mod tombstone_shared_rows_migration_report;

pub use migrate_tombstone_shared_rows::migrate_tombstone_shared_rows;
pub use tombstone_shared_rows_migration_error::TombstoneSharedRowsMigrationError;
pub use tombstone_shared_rows_migration_report::TombstoneSharedRowsMigrationReport;
