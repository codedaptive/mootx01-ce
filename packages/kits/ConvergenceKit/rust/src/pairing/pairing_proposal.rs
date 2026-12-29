use serde::{Deserialize, Serialize};
use super::hyperplane_family_spec::HyperplaneFamilySpec;

/// JSON contract: camelCase field names.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingProposal {
    /// 32-byte Ed25519 public key.
    pub proposer_public_key: Vec<u8>,
    pub proposed_family: HyperplaneFamilySpec,
    pub nonce: Vec<u8>,
}
