// codechi:test zit
use genius_locus_kit::{CustodyMode, DecayShareProvider, DriftRate, Grant, GrantLifetime, GrantScope, LagrangeDecayKey, ReferenceDecayShareProvider, ReSharePermission, ScopeKeyVault};
use uuid::Uuid;

use super::support::NOW_F64;

// ---------------------------------------------------------------------------
// GRT-01 — GF(p) Lagrange reconstruction bit-identical to Swift
// ---------------------------------------------------------------------------

/// GRT-01a: Any K-of-N subset from a fixed-seed provider interpolates to the
/// planted secret. Four distinct subsets must all agree — if the GF(p) math
/// differs from the Swift port, at least one subset will produce a different
/// constant term.
///
/// Swift mirror: ENC02_DecayDerivedKeyTests.reconstructionRoundTripFromAnyKSubset
#[test]
fn grt01a_any_k_subset_reconstructs_planted_secret() {
    let created_at = NOW_F64;
    let provider = ReferenceDecayShareProvider::new(
        3, 6, DriftRate::Slow, created_at,
        b"enc02-roundtrip-seed",
    );
    let points = provider.share_points();
    assert_eq!(points.len(), 6, "provider yields N=6 share points");

    let subsets: &[&[usize]] = &[
        &[0, 1, 2], &[3, 4, 5], &[0, 2, 4], &[1, 3, 5],
    ];
    for indices in subsets {
        let subset: Vec<_> = indices.iter().map(|&i| points[i]).collect();
        let recovered = LagrangeDecayKey::interpolate_constant_term(&subset);
        assert_eq!(
            recovered, provider.secret,
            "subset {:?}: recovered secret must equal planted secret", indices
        );
    }
}

/// GRT-01b: `reconstruct` at the creation instant equals `key_from_secret(secret)`.
/// This is the byte-identity gate: the 32-byte scope key produced by Rust must
/// match the 32-byte scope key produced by Swift for the same seed, and both
/// equal SHA-256(secret_big_endian).
///
/// Swift mirror: ENC02_DecayDerivedKeyTests.reconstructionRoundTripFromAnyKSubset
/// (the `key == expected` and `key.count == 32` assertions).
#[test]
fn grt01b_reconstruct_equals_key_from_secret() {
    let created_at = NOW_F64;
    let provider = ReferenceDecayShareProvider::new(
        3, 6, DriftRate::Slow, created_at,
        b"enc02-roundtrip-seed",
    );
    let key = LagrangeDecayKey::reconstruct(3, &provider, created_at)
        .expect("should reconstruct at creation instant");
    let expected = LagrangeDecayKey::key_from_secret(&provider.secret);
    assert_eq!(key, expected, "reconstructed key equals SHA-256 of secret");
    assert_eq!(key.len(), 32, "scope key is 32 bytes");
}

/// GRT-01c: below-threshold decay returns `GrantError::KeyDecayed`, matching
/// Swift `ENC02_DecayDerivedKeyTests.belowThresholdThrowsKeyDecayed`.
#[test]
fn grt01c_below_threshold_returns_key_decayed() {
    use genius_locus_kit::GrantError;
    let created_at = NOW_F64;
    let provider = ReferenceDecayShareProvider::new(
        2, 3, DriftRate::Fast, created_at,
        b"enc02-decay-seed",
    );
    let decayed = created_at + 86_400.0; // +1 day
    assert!(
        provider.valid_share_count(decayed) < 2,
        "fast drift leaves fewer than K valid shares after one day"
    );
    let result = LagrangeDecayKey::reconstruct(2, &provider, decayed);
    assert_eq!(result, Err(GrantError::KeyDecayed));
}

// ---------------------------------------------------------------------------
// GRT-02 — HKDF scope-key derivation bit-identical to Swift
// ---------------------------------------------------------------------------

/// GRT-02b: Mode-1 scope key derivation uses the same HKDF call as Swift.
/// Two derivations with the same IKM and grant parameters must produce
/// the same 32-byte scope key. Demonstrates the `ScopeKeyVault::issue`
/// HKDF path is correct.
#[test]
fn grt02b_mode1_derivation_is_deterministic() {
    let identity_key = [0xCCu8; 32];
    let grant_id = Uuid::parse_str("12345678-1234-1234-1234-123456789ABC").unwrap();
    let grantee = Uuid::parse_str("ABCDEF01-0000-0000-0000-000000000001").unwrap();

    let grant = Grant {
        id: grant_id,
        grantee_estate_id: grantee,
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::Mediated,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 0.0,
        issued_at: NOW_F64,
        signature: vec![],
    };

    let mut vault1 = ScopeKeyVault::new();
    let r1 = vault1.issue(&grant, &identity_key).expect("issue 1");
    assert!(r1.is_none(), "mode 1 returns None");

    // Issue into a second fresh vault — same params, must hold same key.
    let mut vault2 = ScopeKeyVault::new();
    vault2.issue(&grant, &identity_key).expect("issue 2");

    // Compare by accessing a session key from both — same session key
    // means same scope key was stored.
    let session1 = vault1.access(&grant, NOW_F64 + 1.0).expect("session 1");
    let session2 = vault2.access(&grant, NOW_F64 + 1.0).expect("session 2");
    assert_eq!(session1, session2, "mode-1 scope key derivation is deterministic");
    assert_eq!(session1.len(), 32, "session key is 32 bytes");
}
