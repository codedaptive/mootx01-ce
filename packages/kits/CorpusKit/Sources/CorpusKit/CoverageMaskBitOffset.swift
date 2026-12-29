// MARK: - Coverage-mask registry

/// Maps a provider modelID to the coverage-mask bit offset K (0–7, where
/// the actual bit position is 4 + K). Returns nil for unregistered providers —
/// those fall back to the corpus_provider_coverage side table.
///
/// The registry is stable: entries are NEVER reassigned. A new provider
/// gains the next free K value and its mapping is added here and documented
/// in BITMAP_LAYOUT.md before the provider ships.
internal func coverageMaskBitOffset(for modelID: String) -> Int? {
    // K=0  corpus-ri-v1         (RandomIndexing)
    // K=1  corpus-ppmi-v1       (PPMI — retired family; the bit stays reserved)
    // K=2  corpus-lsa-v1        (LSA)
    // K=3  corpus-nmf-v1        (NMF — retired family; the bit stays reserved)
    // K=4  corpus-fdc-v1        (FDC — retired family; the bit stays reserved)
    // K=5  corpus-deterministic (Deterministic / FloatSimHash)
    // K=6  RESERVED (never assigned)
    // K=7  RESERVED (nlEmbedding / nlContextual)
    switch modelID {
    case "corpus-ri-v1":          return 0
    case "corpus-ppmi-v1":        return 1   // retired family; bit stays reserved
    case "corpus-lsa-v1":         return 2
    case "corpus-nmf-v1":         return 3   // retired family; bit stays reserved
    case "corpus-fdc-v1":         return 4   // retired family; bit stays reserved
    case "corpus-deterministic":  return 5
    default:
        // Unregistered provider — falls back to corpus_provider_coverage.
        return nil
    }
}
