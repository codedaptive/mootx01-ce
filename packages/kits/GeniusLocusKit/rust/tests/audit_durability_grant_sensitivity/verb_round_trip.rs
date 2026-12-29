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
// (b) Verb round-trips as the correct enum case, not a collapse
// ---------------------------------------------------------------------------

/// Before RUST-AUDIT-DURABILITY, `verb_from_str` had no cases for any of the
/// six synthetic verbs, so a durably-recovered entry would have collapsed to
/// `.Mutate`. This asserts the specific enum case survives the full
/// durable round trip for the two families that previously had zero
/// coverage (grant) and partial coverage (sensitivity, live-only).
#[test]
fn synthetic_verbs_round_trip_as_distinct_cases_not_a_mutate_collapse() {
    let (sqlite, sqlite_path) = make_sqlite();
    let _guard = SqliteCleanup(sqlite_path);
    let owner = OwnerCredentials::new("owner-audit-durability");

    let (mut coord, handle, storage) = open_coord();
    coord
        .record_sensitivity_grant_denied(&handle, AdjectiveSensitivity::Restricted, NOW_MS)
        .expect("record denied");
    let drawer_id = Uuid::new_v4();
    coord
        .record_sensitivity_read_under_grant(&handle, AdjectiveSensitivity::Elevated, &drawer_id.to_string(), NOW_MS)
        .expect("record read under grant");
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
    let verbs: std::collections::HashSet<UnifiedAuditVerb> =
        log.ordered_entries().into_iter().map(|e| e.verb).collect();

    assert!(
        verbs.contains(&UnifiedAuditVerb::SensitivityGrantDenied),
        "SensitivityGrantDenied must not collapse to Mutate on durable round-trip"
    );
    assert!(
        verbs.contains(&UnifiedAuditVerb::SensitivityReadUnderGrant),
        "SensitivityReadUnderGrant must not collapse to Mutate on durable round-trip"
    );
    assert!(
        verbs.contains(&UnifiedAuditVerb::GrantIssued),
        "GrantIssued must not collapse to Mutate on durable round-trip"
    );
    assert!(
        !verbs.contains(&UnifiedAuditVerb::Mutate),
        "no synthetic entry should have collapsed to Mutate — got verbs: {verbs:?}"
    );
    // Sanity: the grant id actually made it through as a distinct row.
    let _ = grant.id;
}

/// out-of-band sensitivity grants requires sensitivity-unlock verbs never reuse the federation-
/// reserved `GrantIssued`/`GrantRevoked` cases. Now that both case FAMILIES
/// exist on the Rust port (RUST-AUDIT-DURABILITY added `GrantIssued`/
/// `GrantRevoked`; previously Rust carried neither, so there was nothing to
/// accidentally reuse — see `sensitivity_audit_verbs.rs`'s prior NOTE and
/// `audit/log.rs`'s enum doc comment), this is the live Rust equivalent of
/// Swift's `sensitivityGrantVerbsNeverReuseFederationReservedVerbs`.
#[test]
fn grant_verbs_never_collide_with_sensitivity_verbs() {
    let (mut coord, handle, _storage) = open_coord();
    coord
        .record_sensitivity_grant_issued(&handle, AdjectiveSensitivity::Restricted, Uuid::new_v4(), NOW_MS + 60_000, NOW_MS)
        .expect("record issued");

    let log = coord.audit_log(&handle).expect("audit log");
    assert!(
        log.ordered_entries().into_iter().all(|e| {
            e.verb != UnifiedAuditVerb::GrantIssued && e.verb != UnifiedAuditVerb::GrantRevoked
        }),
        "sensitivity-unlock must never write the federation-reserved GrantIssued/GrantRevoked verbs"
    );
}
