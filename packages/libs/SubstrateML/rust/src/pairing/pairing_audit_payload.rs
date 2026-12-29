// pairing/pairing_audit_payload.rs
//
// `PairingAuditPayload`.

use substrate_types::hlc::HLC;

use crate::tier_contribution::FederationCase;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingAuditPayload {
    pub mutation_kind: String,            // "pair" | "unpair"
    pub peer_estate: [u8; 16],
    pub federation_case: FederationCase,
    pub shared_family_hash: u64,
    pub hlc: HLC,
}
