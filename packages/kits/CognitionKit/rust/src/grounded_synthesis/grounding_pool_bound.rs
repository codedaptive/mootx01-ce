/// Upper bound on each grounding lane's pool. The cue predicate (lane A) and
/// the scored search (lane B) already scope hard, so this bound only guards
/// pathological matches. 200 measured tolerable end to end (0.1 s rerank). The
/// caller's `cap` bounds what feeds synthesis, not this.
pub const GROUNDING_POOL_BOUND: usize = 200;
