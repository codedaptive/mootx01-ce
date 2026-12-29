/// Policy-neutral request for one selected contradiction proposal. The caller
/// supplies the existing decline-matrix function; this lower layer owns the
/// transactional fresh reads, evidence comparison, sensitivity inheritance,
/// and tunnel insertion.
pub struct AtomicConflictProposalRequest {
    pub source_drawer_id: String,
    pub target_drawer_id: String,
    /// The hunt's canonical pair spelling: both ids lowercased, sorted, joined
    /// by a double bar (GeniusLocusKit `conflict_projection_sweep` and the Swift
    /// `TieredContradictionCore.pairKey`). The filer
    /// recomputes it from the fresh rows and answers `Stale` when the request's
    /// pair does not name these two drawers.
    pub pair_key: String,
    pub tier: u8,
    /// Non-empty finding identity, bound into the evidence digest.
    pub renewal_identity: String,
    /// Display label; the filer appends the versioned, hex-encoded replay field.
    pub label: String,
    /// Non-empty opaque selection identity, compared by exact parsed equality.
    pub replay_identity: String,
    pub source_digest: String,
    pub evidence_digest: String,
    /// Every withdrawn or superseded contradiction on the canonical pair, including
    /// tombstones and unknown-prefix labels (`None`), ordered by filed time then id bytes.
    pub decline_suppresses: fn(u8, &str, &[(Option<u8>, String)]) -> bool,
}
