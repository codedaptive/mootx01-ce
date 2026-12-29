// codechi:test zit
// scope_key_vault_tests.rs — unit tests of ScopeKeyVault issue, access and revoke.

use super::*;
use crate::grants::grant::{CustodyMode, DriftRate, Grant, GrantError, GrantLifetime, GrantScope};

/// Construct a minimal grant with the given custody mode for test fixtures.
fn make_grant(mode: CustodyMode) -> Grant {
    Grant {
        id: Uuid::new_v4(),
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: mode,
        re_share_permission: super::super::grant::ReSharePermission::None,
        inference_remaining_budget: 1000.0,
        issued_at: 1_700_000_000.0,
        signature: vec![],
    }
}

#[test]
fn mode1_issue_holds_key_in_vault() {
    let identity_key = [0xABu8; 32];
    let grant = make_grant(CustodyMode::Mediated);
    let mut vault = ScopeKeyVault::new();
    let result = vault.issue(&grant, &identity_key).unwrap();
    assert!(result.is_none(), "mode 1 returns None — key is in the vault");
    assert!(vault.holds_scope_key(grant.id), "vault holds the mode-1 key");
}

#[test]
fn mode2_issue_returns_key_not_held() {
    let identity_key = [0xCDu8; 32];
    let grant = make_grant(CustodyMode::HandedOver);
    let mut vault = ScopeKeyVault::new();
    let result = vault.issue(&grant, &identity_key).unwrap();
    assert!(result.is_some(), "mode 2 returns the scope key");
    assert_eq!(result.unwrap().len(), 32, "returned key is 32 bytes");
    assert!(!vault.holds_scope_key(grant.id), "vault does not retain mode-2 key");
}

#[test]
fn mode3_without_clearance_returns_not_activated() {
    let identity_key = [0xEFu8; 32];
    let grant = make_grant(CustodyMode::DecayDerived {
        threshold: 3,
        total_shares: 6,
        drift_rate: DriftRate::Slow,
        experimental_ip_clearance_confirmed: false,
    });
    let mut vault = ScopeKeyVault::new();
    let result = vault.issue(&grant, &identity_key);
    assert_eq!(result, Err(GrantError::ExperimentalModeNotActivated));
}

#[test]
fn mode3_with_clearance_returns_32_byte_key() {
    let identity_key = [0x11u8; 32];
    let grant = make_grant(CustodyMode::DecayDerived {
        threshold: 2,
        total_shares: 4,
        drift_rate: DriftRate::Slow,
        experimental_ip_clearance_confirmed: true,
    });
    let mut vault = ScopeKeyVault::new();
    let result = vault.issue(&grant, &identity_key).unwrap();
    let key = result.expect("mode 3 with clearance returns a scope key");
    assert_eq!(key.len(), 32, "scope key is 32 bytes");
    assert!(!vault.holds_scope_key(grant.id), "vault does not retain mode-3 key");
}

#[test]
fn revoke_removes_key_and_blocks_access() {
    let identity_key = [0x22u8; 32];
    let grant = make_grant(CustodyMode::Mediated);
    let mut vault = ScopeKeyVault::new();
    vault.issue(&grant, &identity_key).unwrap();
    assert!(vault.holds_scope_key(grant.id));
    vault.revoke(grant.id);
    assert!(!vault.holds_scope_key(grant.id));
    let access_result = vault.access(&grant, grant.issued_at + 1.0);
    assert_eq!(access_result, Err(GrantError::GrantRevoked(grant.id)));
}

#[test]
fn access_mode1_derives_session_key() {
    let identity_key = [0x33u8; 32];
    let grant = make_grant(CustodyMode::Mediated);
    let mut vault = ScopeKeyVault::new();
    vault.issue(&grant, &identity_key).unwrap();
    let session = vault.access(&grant, grant.issued_at + 1.0).unwrap();
    assert_eq!(session.len(), 32, "session key is 32 bytes");
}

#[test]
fn access_expired_grant_returns_expired_error() {
    let identity_key = [0x44u8; 32];
    let grant = Grant {
        lifetime: GrantLifetime::Until(1_700_000_100.0),
        ..make_grant(CustodyMode::Mediated)
    };
    let mut vault = ScopeKeyVault::new();
    vault.issue(&grant, &identity_key).unwrap();
    // Access at t = issued_at + 200 (past the Until deadline).
    let result = vault.access(&grant, grant.issued_at + 200.0);
    assert_eq!(result, Err(GrantError::GrantExpired(grant.id)));
}
