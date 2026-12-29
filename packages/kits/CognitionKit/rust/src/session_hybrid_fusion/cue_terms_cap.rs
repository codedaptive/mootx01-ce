//! The cap on cue terms derived from a query.

// The cue-term cap reuses GROUNDING_POOL_BOUND from grounded_synthesis. The
// rerank loop costs O(|cue_terms| × |candidate_pool|), and the candidate pool is
// already bounded, so an uncapped query would be a DoS vector. See
// `query_to_cue_terms`.
use crate::grounded_synthesis::GROUNDING_POOL_BOUND;

/// Cap on cue terms derived from the query string. Set to `GROUNDING_POOL_BOUND`
/// (200), the same value that bounds each grounding lane's candidate pool. The
/// rerank loop costs O(|cue_terms| × |candidate_pool|), so an uncapped query
/// would be a DoS vector. Capping the cue terms at the pool bound keeps the worst
/// case at GROUNDING_POOL_BOUND² = 40,000, linear in pool size.
pub const CUE_TERMS_CAP: usize = GROUNDING_POOL_BOUND;
