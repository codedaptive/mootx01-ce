// pairing/pairing_handshake_impl.rs
//
// Inherent impl of `PairingHandshake`.

use substrate_types::hyperplane::HyperplaneFamily;

use crate::tier_contribution::FederationCase;

use super::{PairingHandshake, PairingNonce};

impl PairingHandshake {
    /// Generate the shared 4-block hyperplane family set
    /// deterministically from the pairing nonce. Cookbook § 12.2:
    /// both estates derive identical families from the same nonce
    /// and estate-uuid pair, so federation OR-reductions across the
    /// pair are bit-comparable.
    pub fn generate_shared_family(nonce: &PairingNonce,
                                  estate_a: [u8; 16],
                                  estate_b: [u8; 16],
                                  density: f64) -> [HyperplaneFamily; 4] {
        // Both estates derive the same base from the nonce and the
        // estate-UUID pair, then the canonical block_families routine
        // diversifies it per block and applies the canonical widths
        // [192, 64, 64, 64]. The same routine builds the estate-local
        // families, so the shared and local constructions cannot drift.
        let base = HyperplaneFamily::expand_seed_64(nonce.seed_with(estate_a, estate_b));
        HyperplaneFamily::block_families(&base, density)
    }

    /// Compute the canonical key naming a shared hyperplane family.
    /// Format: H_shared_<case>_<peer_uuid_short>.
    /// PairingRecord carries the key; storing the family is the caller's responsibility.
    pub fn shared_family_key(federation_case: FederationCase, peer_estate: &[u8; 16]) -> String {
        let case_name = match federation_case {
            FederationCase::Household => "household",
            FederationCase::Fleet     => "fleet",
            FederationCase::Industry  => "industry",
        };
        let short = format!("{:02x}{:02x}{:02x}{:02x}",
                            peer_estate[0], peer_estate[1], peer_estate[2], peer_estate[3]);
        format!("H_shared_{}_{}", case_name, short)
    }
}
