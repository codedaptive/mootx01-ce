// codechi:test zit
use genius_locus_kit::{CustodyMode, DriftRate, GrantLifetime, GrantOptions, GrantScope, IssueGrantResult, ReSharePermission};
use uuid::Uuid;

use super::support::{NOW_F64, open_coord};

// ---------------------------------------------------------------------------
// GRT-03 — Coordinator grant surface integration
// ---------------------------------------------------------------------------

/// GRT-03a: mode-1 grant issue returns None scope key, vault holds the key.
#[test]
fn grt03a_coordinator_mode1_issue_holds_key_in_vault() {
    let (mut coord, h) = open_coord();
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::Mediated,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, scope_key } =
        coord.issue_grant(&h, opts, NOW_F64).expect("issue");
    assert!(scope_key.is_none(), "mode 1 returns None scope key");
    let vault = coord.scope_vault(&h).expect("vault present");
    assert!(vault.holds_scope_key(grant.id), "vault holds mode-1 key");
}

/// GRT-03b: mode-2 grant issue returns scope key, vault does not hold it.
#[test]
fn grt03b_coordinator_mode2_issue_returns_key() {
    let (mut coord, h) = open_coord();
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::HandedOver,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, scope_key } =
        coord.issue_grant(&h, opts, NOW_F64).expect("issue");
    let key = scope_key.expect("mode 2 returns scope key");
    assert_eq!(key.len(), 32, "scope key is 32 bytes");
    let vault = coord.scope_vault(&h).expect("vault present");
    assert!(!vault.holds_scope_key(grant.id), "vault does not retain mode-2 key");
}

/// GRT-03c: mode-3 grant without clearance returns ExperimentalModeNotActivated.
#[test]
fn grt03c_coordinator_mode3_without_clearance_rejected() {
    use genius_locus_kit::GrantError;
    let (mut coord, h) = open_coord();
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::DecayDerived {
            threshold: 3,
            total_shares: 6,
            drift_rate: DriftRate::Slow,
            experimental_ip_clearance_confirmed: false,
        },
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let err = coord.issue_grant(&h, opts, NOW_F64).unwrap_err();
    assert_eq!(err, GrantError::ExperimentalModeNotActivated);
}

/// GRT-03d: mode-3 grant with clearance returns a 32-byte scope key, vault
/// does not retain it (no-vault posture per Appendix B.3).
#[test]
fn grt03d_coordinator_mode3_with_clearance_returns_key() {
    let (mut coord, h) = open_coord();
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::DecayDerived {
            threshold: 2,
            total_shares: 4,
            drift_rate: DriftRate::Slow,
            experimental_ip_clearance_confirmed: true,
        },
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, scope_key } =
        coord.issue_grant(&h, opts, NOW_F64).expect("issue");
    let key = scope_key.expect("mode 3 with clearance returns scope key");
    assert_eq!(key.len(), 32, "scope key is 32 bytes");
    let vault = coord.scope_vault(&h).expect("vault present");
    assert!(!vault.holds_scope_key(grant.id), "mode 3 vault holds nothing (B.3 no-vault)");
}

/// GRT-03e: revoke removes the grant from the store and vault.
#[test]
fn grt03e_coordinator_revoke_removes_key() {
    let (mut coord, h) = open_coord();
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::Mediated,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } =
        coord.issue_grant(&h, opts, NOW_F64).expect("issue");
    let vault_before = coord.scope_vault(&h).expect("vault");
    assert!(vault_before.holds_scope_key(grant.id), "vault holds key before revoke");

    coord.revoke_grant(&h, grant.id, NOW_F64 + 1.0).expect("revoke");

    let vault_after = coord.scope_vault(&h).expect("vault");
    assert!(!vault_after.holds_scope_key(grant.id), "vault no longer holds key after revoke");
}

/// GRT-03f: grant store is populated after issue; active count matches.
#[test]
fn grt03f_grant_store_populated_after_issue() {
    let (mut coord, h) = open_coord();
    let opts = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::Wing("study".to_string()),
        custody_mode: CustodyMode::HandedOver,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let IssueGrantResult { grant, .. } =
        coord.issue_grant(&h, opts, NOW_F64).expect("issue");

    let store = coord.grant_store(&h).expect("store present");
    let active = store.active(NOW_F64 + 1.0).expect("active");
    assert_eq!(active.len(), 1, "one active grant after issue");
    assert_eq!(active[0].grant.id, grant.id, "grant id matches");
}
