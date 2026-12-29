// codechi:test zit
//! The ledger-version reads on InMemory.

use super::support::*;
use super::support_assertions::*;

// ─────────────────────────────────────────────────────────────────
// InMemory
// ─────────────────────────────────────────────────────────────────

/// G3: a never-opened InMemory store reads `Absent` and 0.
#[test]
fn inmemory_never_opened_reads_absent() {
    assert_never_opened_reads_absent(&inmemory());
}

/// G4 on InMemory.
#[test]
fn inmemory_open_records_version_and_other_kit_reads_version_zero() {
    assert_open_records_version_and_other_kit_reads_zero(&inmemory());
}

/// G5 on InMemory.
#[test]
fn inmemory_open_at_version_zero_reads_version_zero() {
    assert_open_at_version_zero_reads_version_zero(&inmemory());
}

/// G6 on InMemory.
#[test]
fn inmemory_migrate_without_open_records_version() {
    assert_migrate_without_open_records_version(&inmemory());
}

/// G7 on InMemory.
#[test]
fn inmemory_refused_open_leaves_ledger_absent() {
    assert_refused_open_leaves_ledger_absent(&inmemory());
}
