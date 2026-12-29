use substrate_kernel::sha256;
use substrate_types::content_hash::ContentHash;
use substrate_types::merkle_domain::MerkleDomain;

/// Hash a tombstoned drawer into a ContentHash.
///
/// Canonical format: MerkleDomain::TOMBSTONE (0x02) + drawer id 16B BE.
/// No content, no vectors — they are destroyed by expunge.
pub fn tombstone(drawer_id: &[u8; 16]) -> ContentHash {
    let mut payload = vec![MerkleDomain::TOMBSTONE];
    payload.extend_from_slice(drawer_id);
    ContentHash::new(sha256::hash(&payload))
}
