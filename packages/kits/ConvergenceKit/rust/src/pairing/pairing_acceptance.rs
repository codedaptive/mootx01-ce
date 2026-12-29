use serde::{Deserialize, Serialize};
use super::hyperplane_family_spec::HyperplaneFamilySpec;

/// JSON contract: camelCase field names.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingAcceptance {
    /// 32-byte Ed25519 public key.
    pub accepter_public_key: Vec<u8>,
    pub accepted_family: HyperplaneFamilySpec,
    /// Ed25519 signature over the canonical encoding of the
    /// proposal (proposer_public_key + family.seed + family.dimension + nonce).
    pub signature_of_proposal: Vec<u8>,
}
