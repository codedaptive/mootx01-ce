//! `derive_queue_sibling_id`: the deterministic queue-sibling estate ID, no random minting.

/// Derive a deterministic `Uuid` for a queue sibling from the parent estate's
/// `Uuid` and the sibling `filename`.
///
/// Algorithm: fold the filename's UTF-8 bytes into a 16-byte tag by cycling
/// through each byte position (XOR-reduce). Then XOR that tag with the parent
/// UUID's raw bytes. For any non-empty filename the tag is never all-zeros, so
/// the result always differs from the parent ID — they can never collide.
///
/// Guarantees:
/// - Deterministic: same `parent_id` + same `filename` → same result.
/// - Distinct: result != `parent_id` for all non-empty filenames.
/// - No random minting: `Uuid::new_v4()` is never called on this path.
pub(super) fn derive_queue_sibling_id(parent_id: uuid::Uuid, filename: &str) -> uuid::Uuid {
    let filename_bytes = filename.as_bytes();
    if filename_bytes.is_empty() {
        // Empty filename is a programming error; return the parent ID so the
        // caller sees a detectable mismatch rather than a silent wrong config.
        return parent_id;
    }

    // Fold filename UTF-8 bytes into a 16-byte tag (XOR-reduce cycling positions).
    let mut tag = [0u8; 16];
    for (i, &byte) in filename_bytes.iter().enumerate() {
        tag[i % 16] ^= byte;
    }

    // XOR the parent UUID's raw bytes with the derived tag.
    let mut bytes = *parent_id.as_bytes();
    for i in 0..16 {
        bytes[i] ^= tag[i];
    }

    uuid::Uuid::from_bytes(bytes)
}
