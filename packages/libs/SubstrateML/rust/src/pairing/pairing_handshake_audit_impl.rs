// pairing/pairing_handshake_audit_impl.rs
//
// Inherent impl of `PairingHandshake`: the pair and unpair audit events.

use substrate_types::hlc::HLC;
use substrate_types::hyperplane::HyperplaneFamily;

use crate::tier_contribution::FederationCase;

use super::combined_family_hash::combined_family_hash;
use super::{PairingAuditPayload, PairingHandshake};

impl PairingHandshake {
    pub fn build_pair_event(peer_estate: [u8; 16],
                            federation_case: FederationCase,
                            families: &[HyperplaneFamily; 4],
                            hlc: HLC) -> PairingAuditPayload {
        PairingAuditPayload {
            mutation_kind: "pair".to_string(),
            peer_estate,
            federation_case,
            shared_family_hash: combined_family_hash(families),
            hlc,
        }
    }

    pub fn build_unpair_event(peer_estate: [u8; 16],
                              federation_case: FederationCase,
                              families: &[HyperplaneFamily; 4],
                              hlc: HLC) -> PairingAuditPayload {
        PairingAuditPayload {
            mutation_kind: "unpair".to_string(),
            peer_estate,
            federation_case,
            shared_family_hash: combined_family_hash(families),
            hlc,
        }
    }
}
