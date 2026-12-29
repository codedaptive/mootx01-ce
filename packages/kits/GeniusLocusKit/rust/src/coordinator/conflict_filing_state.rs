//! `ConflictFilingState`: Mutable dedup state threaded through one `propose_conflict_tunnels` pass.

/// Mutable dedup state threaded through one `propose_conflict_tunnels`
/// pass.
pub(super) struct ConflictFilingState {
    /// Pairs with a live (active/proposed) claim — pre-existing OR
    /// filed earlier in THIS pass.
    pub(super) live_pairs: std::collections::HashSet<String>,
    /// Withdrawn history per pair within the matrix label families.
    pub(super) withdrawn_by_pair: std::collections::HashMap<String, Vec<(Option<u8>, String)>>,
    /// Live-pair + decline-matrix suppressions, all tiers.
    pub(super) suppressed: usize,
}
