// fact_vectors/retired_fact_sweep.rs — one read of the retired-fact sweep.
/// One read of the retired-fact sweep (`reclaim_retired_fact_vectors`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct RetiredFactSweep {
    /// Holders whose rows were deleted and whose bit 14 was cleared.
    pub(crate) reclaimed: usize,
    /// Holders whose delete failed; their bit stays set.
    pub(crate) failed: usize,
    /// Holders the read returned.
    pub(crate) read: usize,
    /// The last holder id the read returned; `None` when it returned none.
    pub(crate) last_id: Option<String>,
}
