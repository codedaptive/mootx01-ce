// pairing/pairing_record.rs
//
// `PairingRecord`.

use substrate_types::hlc::HLC;

use crate::tier_contribution::FederationCase;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingRecord {
    pub peer_estate: [u8; 16],
    pub federation_case: FederationCase,
    /// H_shared_<case>_<peer_uuid_short>, with lowercase hex of the peer UUID's first 4 bytes.
    pub shared_family_key: String,
    pub paired_at: HLC,
    pub dissolved_at: Option<HLC>,
    pub last_sync_at: HLC,
}
