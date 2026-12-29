// tier_contribution.rs
//
// Tier contribution fingerprint per cookbook § 12.3.
//
// Each contribution is a 64-byte canonical wire payload:
//   bytes 0..15   estate UUID (16 bytes)
//   bytes 16..19  pairing case (u32 BE)
//   bytes 20..23  row count (u32 BE)
//   bytes 24..55  OR-reduced fingerprint (32 bytes)
//   bytes 56..63  HLC packed (u64 BE)
//
// This layer emits the bare 64-byte payload — it neither checksums nor signs.
// Authenticity is a federation-egress concern, not a substrate one: the signing
// and encryption of the outbound payload are the responsibility of the federation
// egress layer, not this crate.

mod federation_case;
mod federation_case_impl;
mod tier_contribution_fingerprint;
mod tier_contribution_fingerprint_impl;

pub use federation_case::FederationCase;
pub use tier_contribution_fingerprint::TierContributionFingerprint;

use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TierContribution {
    pub estate_uuid: [u8; 16],
    pub federation_case: FederationCase,
    pub row_count: u32,
    pub aggregate: Fingerprint256,
    pub hlc: HLC,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hlc(t: i64) -> HLC { HLC::new(t, 0, 1) }

    #[test]
    fn build_or_reduces_cohort() {
        let a = Fingerprint256::new(0xFF00, 0, 0, 0);
        let b = Fingerprint256::new(0x00FF, 1, 0, 0);
        let contrib = TierContributionFingerprint::build([0; 16], FederationCase::Household, &[a, b], hlc(100));
        assert_eq!(contrib.row_count, 2);
        assert_eq!(contrib.aggregate, Fingerprint256::new(a.block0 | b.block0, a.block1 | b.block1, a.block2 | b.block2, a.block3 | b.block3));
        assert_eq!(contrib.aggregate.block0, 0xFFFF);
        assert_eq!(contrib.aggregate.block1, 1);
    }

    #[test]
    fn build_empty_cohort() {
        let contrib = TierContributionFingerprint::build([0; 16], FederationCase::Fleet, &[], hlc(1));
        assert_eq!(contrib.row_count, 0);
        assert_eq!(contrib.aggregate, Fingerprint256::ZERO);
    }

    #[test]
    fn encode_is_64_bytes() {
        let contrib = TierContributionFingerprint::build([0; 16], FederationCase::Industry, &[Fingerprint256::new(1, 2, 3, 4)], hlc(7));
        assert_eq!(TierContributionFingerprint::encode(&contrib).len(), 64);
    }

    #[test]
    fn encode_decode_round_trip() {
        let original = TierContribution { estate_uuid: [0; 16], federation_case: FederationCase::Fleet, row_count: 5, aggregate: Fingerprint256::new(0xDEAD, 0xBEEF, 0xCAFE, 0xF00D), hlc: hlc(123_456) };
        let wire = TierContributionFingerprint::encode(&original);
        let decoded = TierContributionFingerprint::decode(&wire);
        assert_eq!(decoded, Some(original));
    }

    #[test]
    fn decode_rejects_wrong_length() {
        assert_eq!(TierContributionFingerprint::decode(&[0; 63]), None);
        assert_eq!(TierContributionFingerprint::decode(&[0; 65]), None);
    }

    #[test]
    fn decode_rejects_bad_case() {
        let bytes = [0; 64];
        assert_eq!(TierContributionFingerprint::decode(&bytes), None);
    }
}
