// partial_recall/fingerprint_block.rs
//
// The `FingerprintBlock` enum.

/// One of the four 64-bit fingerprint families in the 256-bit drawer
/// fingerprint. The raw value is the block index (0–3).
///
/// Layout specified in GENIUSLOCUS_ENGINEERING_COOKBOOK §3.1. The match/differ
/// score is GENIUSLOCUS_ENGINEERING_COOKBOOK §8.8, as built in
/// SUBSTRATEML_SPEC §5.12.
/// Use `as_block_index()` to convert to the `u8` block index consumed by
/// `partial_recall`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FingerprintBlock {
    /// Block 0: Bitmap-LSH, SimHash over the 192-bit adjective, operational and
    /// provenance bitmap triple (§3.2). The code names this block `Structure`.
    Structure = 0,
    /// Block 1: Lattice-LSH, SimHash over the UDC code prefix, Q-ID hash and
    /// Q-ID subclass closure (§3.3).
    Concept = 1,
    /// Block 2: lineage and temporal, SimHash over the lineage-UUID hash,
    /// capture-week bucket, defer-pattern hash, completion bucket and
    /// behavioral-recency vector (§3.4).
    Temporal = 2,
    /// Block 3: channel and source, SimHash over the provenance channel,
    /// source type, capture channel, sensitivity, estate-UUID hash and
    /// stream-source bitset (§3.5).
    Channel = 3,
}
