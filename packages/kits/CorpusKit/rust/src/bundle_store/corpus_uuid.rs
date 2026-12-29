// corpus_uuid.rs: the deterministic corpus root and per-corpus UUIDs of the Merkle containment chain.

use substrate_kernel::sha256;
use uuid::Uuid;

/// Fixed UUID representing the corpus-level root node (grandparent
/// in the chunk → corpus → root containment chain). Deterministic across ports: SHA-256
/// of a fixed seed, first 16 bytes.
pub(super) fn corpus_root_uuid() -> Uuid {
    let digest = sha256::hash(b"CorpusKit.corpusRoot");
    Uuid::from_bytes([
        digest[0], digest[1], digest[2], digest[3],
        digest[4], digest[5], digest[6], digest[7],
        digest[8], digest[9], digest[10], digest[11],
        digest[12], digest[13], digest[14], digest[15],
    ])
}

/// Derives a deterministic UUID for a corpus from its source_id.
/// SHA-256 of a fixed namespace prefix + source_id, first 16 bytes.
/// Both ports must derive the same UUID so that the Merkle containment chains are byte-identical.
pub(super) fn corpus_uuid(source_id: &str) -> Uuid {
    let mut input = b"CorpusKit.corpusNamespace:".to_vec();
    input.extend_from_slice(source_id.as_bytes());
    let digest = sha256::hash(&input);
    Uuid::from_bytes([
        digest[0], digest[1], digest[2], digest[3],
        digest[4], digest[5], digest[6], digest[7],
        digest[8], digest[9], digest[10], digest[11],
        digest[12], digest[13], digest[14], digest[15],
    ])
}
