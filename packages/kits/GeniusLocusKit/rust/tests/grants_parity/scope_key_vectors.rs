// codechi:test zit
// Past 150 lines: its four GRT-04 tests carry their Swift-pinned bytes inline, 33 to 42 lines each,
// moved whole.

use genius_locus_kit::{CustodyMode, DriftRate, Grant, GrantLifetime, GrantScope, ReSharePermission, ScopeKeyVault};
use uuid::Uuid;

// ---------------------------------------------------------------------------
// GRT-04 — Swift-pinned cross-port vectors
//
// These tests pin Rust's derived bytes to SWIFT-COMPUTED expected values.
// They fail against the OLD buggy Rust code (wrong info-string format, wrong
// mode-3 seed) and pass only after the BLOCKING-1 / BLOCKING-2 fixes.
//
// Fixed inputs:
//   IKM:           [0xABu8; 32]
//   Grant UUID:    12345678-1234-1234-1234-123456789ABC
//   Grantee UUID:  ABCDEF01-2345-6789-ABCD-EF0123456789
//
// How to re-derive expected values if needed:
//   python3 -c "import hmac, hashlib;..."  (see the current engineering specification for
//   the full script), or run SubstrateKernel HKDFTests.grantDomainVector.
// ---------------------------------------------------------------------------

/// GRT-04a — Mode-1 (mediated) scope key: info = "scope|{grant_id}".
///
/// Swift: ScopeKeyVault.info(grantID: grant.id, grantee: nil)
/// → "scope|12345678-1234-1234-1234-123456789ABC"
///
/// This vector is also verified in SubstrateKernel HKDFTests.grantDomainScopeKeyVector
/// (the existing cross-port HKDF test). Both must produce the same bytes.
#[test]
fn grt04a_mode1_scope_key_matches_swift_vector() {
    let identity_key = [0xABu8; 32];
    let grant_id = Uuid::parse_str("12345678-1234-1234-1234-123456789ABC").unwrap();
    let grantee_id = Uuid::parse_str("ABCDEF01-2345-6789-ABCD-EF0123456789").unwrap();

    let grant = Grant {
        id: grant_id,
        grantee_estate_id: grantee_id,
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::Mediated,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 0.0,
        issued_at: 0.0,
        signature: vec![],
    };

    let mut vault = ScopeKeyVault::new();
    let result = vault.issue(&grant, &identity_key).expect("mode-1 issue must succeed");
    assert!(result.is_none(), "mode-1 returns None (key is in the vault)");

    // Derive a session key so we can verify the stored scope key indirectly.
    // The session key derivation uses the scope key as IKM, so if the scope
    // key is wrong the session key will be wrong.
    let session = vault.access(&grant, 1.0).expect("access must succeed");

    // Expected session key computed by: HKDF(ikm=mode1_scope_key, salt=GRANT_SALT,
    // info="session|12345678-1234-1234-1234-123456789ABC")
    // where mode1_scope_key = hkdf(ikm=[0xAB;32], "mootx01.grant.scope-key.v1",
    //                              "scope|12345678-1234-1234-1234-123456789ABC")
    // = fd23318310153a0ce2d588d1d226a612b45eec75e50d71515472eb333075d8e8
    let expected_session = hex_decode(
        "23d5883ce49e29115fd6ab209aeb1253d2863d8beff92308dce93952b4317d94"
    );
    assert_eq!(
        session, expected_session,
        "GRT-04a: mode-1 session key must match Swift-computed vector"
    );
    assert_eq!(session.len(), 32, "session key is 32 bytes");
}

/// GRT-04b — Mode-2 (handed-over) scope key: info = "scope|{grant_id}|{grantee_id}".
///
/// Swift: ScopeKeyVault.info(grantID: grant.id, grantee: grant.granteeEstateID)
/// → "scope|12345678-1234-1234-1234-123456789ABC|ABCDEF01-2345-6789-ABCD-EF0123456789"
#[test]
fn grt04b_mode2_scope_key_matches_swift_vector() {
    let identity_key = [0xABu8; 32];
    let grant_id = Uuid::parse_str("12345678-1234-1234-1234-123456789ABC").unwrap();
    let grantee_id = Uuid::parse_str("ABCDEF01-2345-6789-ABCD-EF0123456789").unwrap();

    let grant = Grant {
        id: grant_id,
        grantee_estate_id: grantee_id,
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::HandedOver,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 0.0,
        issued_at: 0.0,
        signature: vec![],
    };

    let mut vault = ScopeKeyVault::new();
    let result = vault.issue(&grant, &identity_key).expect("mode-2 issue must succeed");
    let key = result.expect("mode-2 returns the scope key");

    // Expected: HKDF(ikm=[0xAB;32], salt="mootx01.grant.scope-key.v1",
    //                info="scope|12345678-1234-1234-1234-123456789ABC|ABCDEF01-2345-6789-ABCD-EF0123456789")
    let expected = hex_decode(
        "59daa03098c8d321ce970692bc4039c79f760a087c4c3746baac70bf098f4b8a"
    );
    assert_eq!(
        key, expected,
        "GRT-04b: mode-2 scope key must match Swift-computed vector"
    );
    assert_eq!(key.len(), 32, "scope key is 32 bytes");
}

/// GRT-04c — Mode-3 (decay-derived) scope key: seed = identity_key_raw ++ grant_id.uuidString.utf8.
///
/// Swift: let seed = Data(identityKeyRawBytes) + Data(grant.id.uuidString.utf8)
/// The seed is passed directly to ReferenceDecayShareProvider (NO SHA-256 wrapping).
/// The provider derives coef[0] = SHA256(seed ++ "decay-coef-0"), which is the secret.
/// The scope key = SHA256(secret_big_endian) via key_from_secret.
#[test]
fn grt04c_mode3_scope_key_matches_swift_vector() {
    let identity_key = [0xABu8; 32];
    let grant_id = Uuid::parse_str("12345678-1234-1234-1234-123456789ABC").unwrap();
    let grantee_id = Uuid::parse_str("ABCDEF01-2345-6789-ABCD-EF0123456789").unwrap();

    let grant = Grant {
        id: grant_id,
        grantee_estate_id: grantee_id,
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::DecayDerived {
            threshold: 2,
            total_shares: 4,
            drift_rate: DriftRate::Slow,
            experimental_ip_clearance_confirmed: true,
        },
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 0.0,
        issued_at: 0.0,
        signature: vec![],
    };

    let mut vault = ScopeKeyVault::new();
    let result = vault.issue(&grant, &identity_key).expect("mode-3 issue must succeed");
    let key = result.expect("mode-3 returns the scope key");

    // Expected: seed = [0xABu8;32] ++ b"12345678-1234-1234-1234-123456789ABC" (68 bytes)
    // coef[0] = SHA256(seed ++ b"decay-coef-0")
    // scope key = SHA256(coef[0] big-endian) via LagrangeDecayKey::key_from_secret
    let expected = hex_decode(
        "910badf250681ddcd0be0c4e07126ad611d0658417f8b6ff2e1799552a1cc62b"
    );
    assert_eq!(
        key, expected,
        "GRT-04c: mode-3 scope key must match Swift-computed vector \
         (seed = raw_key ++ UUID_string, NO SHA-256 wrapping)"
    );
    assert_eq!(key.len(), 32, "scope key is 32 bytes");
}

/// GRT-04d — Session key: info = "session|{grant_id}" (NO grantee, NO timestamp).
///
/// Swift: [UInt8]("session|\(grant.id.uuidString)".utf8)
/// The session key IKM is the mode-1 scope key (held in the vault).
/// This test exercises the full access() path and pins the session key bytes.
#[test]
fn grt04d_session_key_matches_swift_vector() {
    let identity_key = [0xABu8; 32];
    let grant_id = Uuid::parse_str("12345678-1234-1234-1234-123456789ABC").unwrap();
    let grantee_id = Uuid::parse_str("ABCDEF01-2345-6789-ABCD-EF0123456789").unwrap();

    let grant = Grant {
        id: grant_id,
        grantee_estate_id: grantee_id,
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::Mediated,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 0.0,
        issued_at: 0.0,
        signature: vec![],
    };

    let mut vault = ScopeKeyVault::new();
    vault.issue(&grant, &identity_key).expect("mode-1 issue must succeed");

    // `now` is only used for expiry checking; it does NOT appear in the HKDF info.
    // Varying `now` (while still active) must produce the SAME session key —
    // this verifies the session key is not timestamp-bound.
    let session_at_t1 = vault.access(&grant, 1.0).expect("access at t=1");
    let session_at_t2 = vault.access(&grant, 100.0).expect("access at t=100");
    assert_eq!(
        session_at_t1, session_at_t2,
        "GRT-04d: session key must be identical at different 'now' values \
         (now must NOT appear in the HKDF info string)"
    );

    // Pin the exact expected bytes.
    let expected = hex_decode(
        "23d5883ce49e29115fd6ab209aeb1253d2863d8beff92308dce93952b4317d94"
    );
    assert_eq!(
        session_at_t1, expected,
        "GRT-04d: session key must match Swift-computed vector"
    );
    assert_eq!(session_at_t1.len(), 32, "session key is 32 bytes");
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn hex_decode(hex: &str) -> Vec<u8> {
    assert!(hex.len() % 2 == 0, "hex string must have even length");
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("valid hex"))
        .collect()
}
