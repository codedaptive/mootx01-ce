//! The shared ledger-version assertions every backend runs.

use persistence_kit::{SchemaLedgerVersion, Storage};
use super::support::*;

// ─────────────────────────────────────────────────────────────────
// Shared case bodies, run against any backend
// ─────────────────────────────────────────────────────────────────

/// G3 and the read half of G1 and G2: a store whose ledger was never created
/// reads `Absent`, `current_schema_version_for` reads 0, and a second read is
/// still `Absent` (the reads created nothing).
pub(super) fn assert_never_opened_reads_absent(storage: &dyn Storage) {
    assert_eq!(storage.current_schema_version_for(KIT), Ok(0), "Absent reads as version 0");
    assert_eq!(
        storage.schema_ledger_version_for(KIT),
        Ok(SchemaLedgerVersion::Absent),
        "a store whose ledger was never created reads Absent"
    );
    assert_eq!(
        storage.schema_ledger_version_for(KIT),
        Ok(SchemaLedgerVersion::Absent),
        "the reads create no ledger"
    );
}

/// G4: after kit `k` opens at version 1, `k` reads `Version(1)` and a kit with
/// no row reads `Version(0)`, not `Absent`.
pub(super) fn assert_open_records_version_and_other_kit_reads_zero(storage: &dyn Storage) {
    storage.open(&schema_with_t(1)).expect("kit k opens at version 1");
    assert_eq!(storage.schema_ledger_version_for(KIT), Ok(SchemaLedgerVersion::Version(1)));
    assert_eq!(storage.current_schema_version_for(KIT), Ok(1));
    assert_eq!(
        storage.schema_ledger_version_for(OTHER_KIT),
        Ok(SchemaLedgerVersion::Version(0)),
        "a present ledger with no row for the kit is Version(0), never Absent"
    );
    assert_eq!(storage.current_schema_version_for(OTHER_KIT), Ok(0));
}

/// G5: an open at version 0 writes no ledger row, but the ledger exists, so the
/// kit reads `Version(0)`, not `Absent`.
pub(super) fn assert_open_at_version_zero_reads_version_zero(storage: &dyn Storage) {
    storage.open(&schema_with_t(0)).expect("kit k opens at version 0 with one table");
    assert_eq!(
        storage.schema_ledger_version_for(KIT),
        Ok(SchemaLedgerVersion::Version(0)),
        "an open at version 0 creates the ledger: Version(0), not Absent"
    );
    assert_eq!(storage.current_schema_version_for(KIT), Ok(0));
}

/// G6: `migrate` on a fresh store, with no `open`, creates the ledger and
/// records the version.
pub(super) fn assert_migrate_without_open_records_version(storage: &dyn Storage) {
    storage.migrate(&schema_with_t(1)).expect("kit k migrates to version 1");
    assert_eq!(storage.schema_ledger_version_for(KIT), Ok(SchemaLedgerVersion::Version(1)));
    assert_eq!(storage.current_schema_version_for(KIT), Ok(1));
}

/// G7: an open refused by an invalid table name creates no ledger.
pub(super) fn assert_refused_open_leaves_ledger_absent(storage: &dyn Storage) {
    assert!(storage.open(&invalid_schema()).is_err(), "control: the invalid table name is refused");
    assert_eq!(storage.current_schema_version_for(KIT), Ok(0), "Absent reads as version 0");
    assert_eq!(
        storage.schema_ledger_version_for(KIT),
        Ok(SchemaLedgerVersion::Absent),
        "an open refused by identifier validation leaves the ledger absent"
    );
}
