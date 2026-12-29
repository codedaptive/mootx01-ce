// `TierLaneCounts`: per-lane bookkeeping of a tiered search.

/// Per-lane bookkeeping. `fetched` is what the lane kept after its
/// fetch cap (K / 2K / 3K); `returned` is the section length;
/// `promoted_away` counts fetched findings removed because the same
/// pair exists at a higher tier; `backfilled` counts returned findings
/// that sat beyond the lane's first `top_k` ranks and moved up because
/// earlier findings promoted away.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TierLaneCounts {
    pub fetched: usize,
    pub returned: usize,
    pub promoted_away: usize,
    pub backfilled: usize,
}
