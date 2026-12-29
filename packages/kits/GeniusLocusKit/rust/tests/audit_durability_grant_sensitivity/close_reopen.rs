// codechi:test rit
use std::sync::Arc;
use uuid::Uuid;

use genius_locus_kit::audit::UnifiedAuditVerb;
use genius_locus_kit::{glk_flush, EstateCoordinator, IssueGrantResult};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;

use super::support::{grant_options, make_sqlite, open_coord, SqliteCleanup, NOW, NOW_F64, NOW_MS};

// ---------------------------------------------------------------------------
// (a) Survive close/reopen
// ---------------------------------------------------------------------------

/// A sensitivity-unlock grant-issued entry, written on a live estate, is
/// still readable — under the correct verb — after the estate's storage is
/// flushed to SQLite and a fresh coordinator hydrates from it.
#[test]
fn sensitivity_grant_issued_survives_close_reopen() {
    let (sqlite, sqlite_path) = make_sqlite();
    let _guard = SqliteCleanup(sqlite_path);
    let owner = OwnerCredentials::new("owner-audit-durability");

    let (mut coord, handle, storage) = open_coord();
    let grant_id = Uuid::new_v4();
    let expires_at_ms = NOW_MS + 30 * 60 * 1000;
    coord
        .record_sensitivity_grant_issued(&handle, AdjectiveSensitivity::Secret, grant_id, expires_at_ms, NOW_MS)
        .expect("record issued");

    // "Close": flush the live estate's storage to the durable backend.
    glk_flush(storage.as_ref(), &sqlite).expect("flush to sqlite");

    // "Reopen": fresh coordinator, fresh in-memory backend, hydrate from sqlite.
    let fresh_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let mut reopened = EstateCoordinator::new();
    let (reopened_handle, _log, _tier) = reopened
        .open_hydrating(fresh_storage, &sqlite, owner, 0, 100, NOW)
        .expect("open_hydrating");

    let log = reopened.audit_log(&reopened_handle).expect("audit log after reopen");
    let entries: Vec<_> = log
        .ordered_entries()
        .into_iter()
        .filter(|e| e.verb == UnifiedAuditVerb::SensitivityGrantIssued)
        .collect();
    assert_eq!(
        entries.len(), 1,
        "sensitivity grant-issued entry must survive close/reopen, not be silently dropped"
    );
    assert_eq!(entries[0].field_path, "secret");
    assert_eq!(
        entries[0].row_id,
        genius_locus_kit::audit::EntryUUID(grant_id.as_u128().to_be_bytes()),
        "row_id (grant id) must round-trip exactly"
    );
}

/// A grant-lifecycle issued entry (the federation-reserved `GrantIssued`
/// verb, previously never written at all) survives close/reopen the same
/// way the sensitivity-unlock verbs do.
#[test]
fn grant_issued_survives_close_reopen() {
    let (sqlite, sqlite_path) = make_sqlite();
    let _guard = SqliteCleanup(sqlite_path);
    let owner = OwnerCredentials::new("owner-audit-durability");

    let (mut coord, handle, storage) = open_coord();
    let IssueGrantResult { grant, .. } = coord
        .issue_grant(&handle, grant_options(), NOW_F64)
        .expect("issue_grant");

    glk_flush(storage.as_ref(), &sqlite).expect("flush to sqlite");

    let fresh_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let mut reopened = EstateCoordinator::new();
    let (reopened_handle, _log, _tier) = reopened
        .open_hydrating(fresh_storage, &sqlite, owner, 0, 100, NOW)
        .expect("open_hydrating");

    let log = reopened.audit_log(&reopened_handle).expect("audit log after reopen");
    let entries: Vec<_> = log
        .ordered_entries()
        .into_iter()
        .filter(|e| e.verb == UnifiedAuditVerb::GrantIssued)
        .collect();
    assert_eq!(
        entries.len(), 1,
        "grant-issued entry must survive close/reopen — this verb had NO writer at all before RUST-AUDIT-DURABILITY"
    );
    assert_eq!(entries[0].field_path, "handedOver");
    assert_eq!(
        entries[0].row_id,
        genius_locus_kit::audit::EntryUUID(grant.id.as_u128().to_be_bytes())
    );
}

/// Both a grant-issued and a grant-revoked entry survive close/reopen and
/// correlate by row_id (the same contract `record_sensitivity_grant_revoked`
/// already proves for sensitivity-unlock in `sensitivity_audit_verbs.rs`).
#[test]
fn grant_issued_and_revoked_both_survive_close_reopen_and_correlate() {
    let (sqlite, sqlite_path) = make_sqlite();
    let _guard = SqliteCleanup(sqlite_path);
    let owner = OwnerCredentials::new("owner-audit-durability");

    let (mut coord, handle, storage) = open_coord();
    let IssueGrantResult { grant, .. } = coord
        .issue_grant(&handle, grant_options(), NOW_F64)
        .expect("issue_grant");
    coord
        .revoke_grant(&handle, grant.id, NOW_F64 + 1.0)
        .expect("revoke_grant");

    glk_flush(storage.as_ref(), &sqlite).expect("flush to sqlite");

    let fresh_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let mut reopened = EstateCoordinator::new();
    let (reopened_handle, _log, _tier) = reopened
        .open_hydrating(fresh_storage, &sqlite, owner, 0, 100, NOW)
        .expect("open_hydrating");

    let log = reopened.audit_log(&reopened_handle).expect("audit log after reopen");
    let all = log.ordered_entries();
    let issued = all.iter().find(|e| e.verb == UnifiedAuditVerb::GrantIssued)
        .expect("grant-issued entry must survive close/reopen");
    let revoked = all.iter().find(|e| e.verb == UnifiedAuditVerb::GrantRevoked)
        .expect("grant-revoked entry must survive close/reopen");
    assert_eq!(
        issued.row_id, revoked.row_id,
        "revoked entry must correlate with issued entry by row_id after reopen"
    );
}
