//! `SelectedConflictProposal`: One selected candidate passed down from the typed ARIA custody
//! cache.

/// One selected candidate passed down from the typed ARIA custody cache. This
/// contains no memory body; the LocusKit transaction recomputes and compares
/// its source/evidence digests from fresh rows before it can write.
#[derive(Debug, Clone)]
pub struct SelectedConflictProposal {
    pub source_drawer_id: String,
    pub target_drawer_id: String,
    /// The hunt's lowercased, sorted pair spelling
    /// (`tiered_contradiction_search::tiered_pair_key`); the lower filer refuses
    /// the proposal as stale when it no longer names these two drawers.
    pub pair_key: String,
    pub tier: u8,
    pub renewal_identity: String,
    pub label: String,
    pub replay_identity: String,
    pub source_digest: String,
    pub evidence_digest: String,
}
