// codechi:test zit
use convergence_kit::pairing::{PairingProposal, PairingAcceptance, HyperplaneFamilySpec};

// ── Hostile hyperplane-family dimension ────────────────────────
//
// Each test is the snake_case twin of a test in the Swift
// `PairingDimensionBoundsTests` suite. A dimension outside 0..=u32::MAX
// is refused at decode. The Swift test `signingBytesNeverTraps` has no
// Rust twin on purpose: `HyperplaneFamilySpec::dimension` is a `u32`, so a
// Rust value cannot hold an out-of-range dimension for
// `proposal_signing_bytes` to be handed.

const HOSTILE_DIMENSIONS: [&str; 4] =
    ["-1", "4294967296", "-9223372036854775808", "9223372036854775807"];

#[test]
fn spec_refuses_hostile_dimension() {
    for dimension in HOSTILE_DIMENSIONS {
        let json = format!("{{\"seed\":42,\"dimension\":{dimension}}}");
        assert!(
            serde_json::from_str::<HyperplaneFamilySpec>(&json).is_err(),
            "dimension {dimension} must be refused"
        );
    }
}

#[test]
fn proposal_refuses_hostile_dimension() {
    for dimension in HOSTILE_DIMENSIONS {
        let json = format!(
            "{{\"proposerPublicKey\":[1],\"proposedFamily\":{{\"seed\":1,\"dimension\":{dimension}}},\"nonce\":[2]}}"
        );
        assert!(
            serde_json::from_str::<PairingProposal>(&json).is_err(),
            "dimension {dimension} must be refused"
        );
    }
}

#[test]
fn acceptance_refuses_hostile_dimension() {
    for dimension in HOSTILE_DIMENSIONS {
        let json = format!(
            "{{\"accepterPublicKey\":[1],\"acceptedFamily\":{{\"seed\":1,\"dimension\":{dimension}}},\"signatureOfProposal\":[3]}}"
        );
        assert!(
            serde_json::from_str::<PairingAcceptance>(&json).is_err(),
            "dimension {dimension} must be refused"
        );
    }
}

#[test]
fn spec_accepts_range_edges() {
    for dimension in [0u32, 256, u32::MAX] {
        let json = format!("{{\"seed\":42,\"dimension\":{dimension}}}");
        let spec: HyperplaneFamilySpec = serde_json::from_str(&json).unwrap();
        assert_eq!(spec.dimension, dimension);
    }
}

/// The dimension occupies bytes 40..44 of the signing bytes (32-byte key,
/// then the 8-byte LE seed), as a little-endian u32.
#[test]
fn signing_bytes_in_range_layout() {
    let proposal = PairingProposal {
        proposer_public_key: vec![7; 32],
        proposed_family: HyperplaneFamilySpec::with_dimension(42, u32::MAX),
        nonce: vec![9; 16],
    };
    let bytes = convergence_kit::proposal_signing_bytes(&proposal);
    assert_eq!(bytes.len(), 32 + 8 + 4 + 16);
    assert_eq!(&bytes[40..44], &[0xFF, 0xFF, 0xFF, 0xFF]);
}
