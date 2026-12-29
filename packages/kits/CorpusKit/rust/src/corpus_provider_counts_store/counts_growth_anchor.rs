// counts_growth_anchor.rs: the `CountsGrowthAnchor` doc/vocab anchor pair.

/// The growth anchors for a provider key — read without deserializing the blob.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CountsGrowthAnchor {
    pub document_count: usize,
    pub vocab_size: usize,
}
