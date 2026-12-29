// coverage_mask_bit_offset.rs: `coverage_mask_bit_offset`, the model_id to coverage-mask bit offset registry.

/// Maps a provider model_id to the coverage-mask bit offset K (0–7).
/// Returns None for unregistered providers — those fall back to the
/// corpus_provider_coverage side table.
pub fn coverage_mask_bit_offset(model_id: &str) -> Option<u32> {
    match model_id {
        "corpus-ri-v1"         => Some(0), // RandomIndexing
        "corpus-ppmi-v1"       => Some(1), // PPMI — retired family; bit stays reserved
        "corpus-lsa-v1"        => Some(2), // LSA
        "corpus-nmf-v1"        => Some(3), // NMF — retired family; bit stays reserved
        "corpus-fdc-v1"        => Some(4), // FDC — retired family; bit stays reserved
        "corpus-deterministic" => Some(5), // Deterministic / FloatSimHash
        // K=6 RESERVED (never assigned)
        // K=7 RESERVED (nlEmbedding / nlContextual)
        _ => None,
    }
}
