// codechi:test zit
// lagrange_tests.rs — unit tests of GF(p) reconstruction and the decay threshold.

use super::*;
use super::super::grant::{DriftRate, GrantError};

// Round-trip: any K-of-N subset reconstructs the planted secret.
#[test]
fn gf_p_reconstruction_round_trip() {
    let created_at = 1_700_000_000.0f64; // Unix epoch seconds
    let provider = ReferenceDecayShareProvider::new(
        3, 6, DriftRate::Slow, created_at,
        b"enc02-roundtrip-seed"
    );
    let points = provider.share_points();
    assert_eq!(points.len(), 6);

    // Several 3-subsets must all recover the same secret.
    let subsets: &[&[usize]] = &[
        &[0, 1, 2], &[3, 4, 5], &[0, 2, 4], &[1, 3, 5],
    ];
    for indices in subsets {
        let subset: Vec<DecaySharePoint> = indices.iter().map(|&i| points[i]).collect();
        let recovered = LagrangeDecayKey::interpolate_constant_term(&subset);
        assert_eq!(
            recovered, provider.secret,
            "subset {:?} must reconstruct the planted secret", indices
        );
    }
}

// Below-threshold reconstruction must return KeyDecayed.
#[test]
fn below_threshold_returns_key_decayed() {
    let created_at = 1_700_000_000.0f64;
    let provider = ReferenceDecayShareProvider::new(
        2, 3, DriftRate::Fast, created_at,
        b"enc02-decay-seed"
    );
    // After 1 day with Fast drift, far more than (N-K)=1 share is gone.
    let decayed_now = created_at + 86_400.0;
    assert!(
        provider.valid_share_count(decayed_now) < 2,
        "fast drift leaves fewer than K valid shares after a day"
    );
    let result = LagrangeDecayKey::reconstruct(2, &provider, decayed_now);
    assert_eq!(result, Err(GrantError::KeyDecayed));
}

// Fixed (seed, threshold, N): reconstruction equals the hash of the
// planted secret.
#[test]
fn cross_port_conformance_vector() {
    let created_at = 1_700_000_000.0f64;
    let provider = ReferenceDecayShareProvider::new(
        3, 6, DriftRate::Slow, created_at,
        b"enc02-roundtrip-seed"
    );
    let key = LagrangeDecayKey::reconstruct(3, &provider, created_at).unwrap();
    // The expected 32 bytes are the SHA-256 of the Lagrange-reconstructed
    // GF(p) secret for this seed.
    let expected_key = LagrangeDecayKey::key_from_secret(&provider.secret);
    assert_eq!(key, expected_key, "reconstruction must equal key_from_secret(secret)");
    assert_eq!(key.len(), 32, "scope key is 32 bytes");
}
