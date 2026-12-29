use super::MerkleVectorInput;

/// Build the canonical leaf payload bytes.
///
/// Shared between `leaf` (domain tag 0x00) and
/// `keyed_commitment::commit` (domain tag 0x03) — one encoding,
/// two uses. Vector identity (model_id + vector_index) is written into
/// the preimage before the float payload, binding each vector's provenance
/// to the hash. Without that binding, swapping same-dimension vectors from
/// another model or slot would leave the leaf hash unchanged.
///
/// Per-vector layout:
///   u32 BE model_id-length | model_id UTF-8 bytes | u32 BE vector_index |
///   u32 BE float-count | IEEE-754 LE floats
pub(crate) fn canonical_leaf_bytes(
    drawer_id: &[u8; 16],
    content: &[u8],
    vectors: &[MerkleVectorInput],
    domain_tag: u8,
) -> Vec<u8> {
    let mut bytes = vec![domain_tag];

    // Drawer id: 16 bytes big-endian UUID.
    bytes.extend_from_slice(drawer_id);

    // Content: u64 BE length prefix + raw bytes.
    bytes.extend_from_slice(&(content.len() as u64).to_be_bytes());
    bytes.extend_from_slice(content);

    // Vectors: sorted by (model_id ascending by UTF-8 bytes, vector_index ascending).
    // String::cmp compares UTF-8 bytes, matching Swift's byte-wise comparison
    // and the model_id bytes in the preimage. Model IDs are not NFC-normalised.
    let mut sorted: Vec<_> = vectors.to_vec();
    sorted.sort_by(|a, b| {
        a.model_id.cmp(&b.model_id)
            .then(a.vector_index.cmp(&b.vector_index))
    });

    // u32 BE count prefix: number of vectors.
    bytes.extend_from_slice(&(sorted.len() as u32).to_be_bytes());

    for v in &sorted {
        // Identity is written BEFORE the floats so that substituting a
        // different model's embedding changes the hash.
        // model_id: u32 BE length prefix + UTF-8 bytes.
        let model_id_bytes = v.model_id.as_bytes();
        bytes.extend_from_slice(&(model_id_bytes.len() as u32).to_be_bytes());
        bytes.extend_from_slice(model_id_bytes);
        // vector_index: u32 BE (multi-vector slot; 0 for single-vector models).
        bytes.extend_from_slice(&v.vector_index.to_be_bytes());
        // Float payload: u32 BE float count, then IEEE-754 LE floats.
        bytes.extend_from_slice(&(v.floats.len() as u32).to_be_bytes());
        for &f in &v.floats {
            // IEEE-754 single-precision bit pattern, written little-endian on
            // every host (`to_le_bytes` fixes the byte order before append).
            bytes.extend_from_slice(&f.to_le_bytes());
        }
    }

    bytes
}
