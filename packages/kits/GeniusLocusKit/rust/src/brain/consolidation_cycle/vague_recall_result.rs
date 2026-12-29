// brain/consolidation_cycle/vague_recall_result.rs — the result of the
// two-hop vague recall.

/// Result of the two-hop vague recall (§4.4).
#[derive(Debug, Clone)]
pub struct VagueRecallResult {
    /// Hop-1 hits: Cluster A vague items (states 0, 1, 2, 3) in lane-proximity order.
    pub vague_hits: Vec<locus_kit::drawer::Drawer>,
    /// Hop-1 primary candidates excluded by the default elevated sensitivity
    /// ceiling. Hydrated constituents never contribute to this count.
    pub withheld_by_sensitivity: usize,
    /// Hop-2 answer set: hydrated constituents, bounded by K per hit and M
    /// total (D12).
    pub constituents: Vec<locus_kit::drawer::Drawer>,
}
