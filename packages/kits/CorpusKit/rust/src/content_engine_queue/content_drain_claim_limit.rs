// content_drain_claim_limit.rs: `CONTENT_DRAIN_CLAIM_LIMIT`, the production bound
// on the jobs one drain pass claims. The per-thread test seam that lowers it is
// `crate::with_content_drain_claim_limit_on_this_thread`; `crate::content_drain_claim_limit`
// reads the limit in force.

/// Most jobs one drain pass claims. The worker repeats passes while work
/// remains, so the whole backlog is still handled, but each pass commits its
/// index batch before the next claim: progress becomes visible every pass, a
/// stopped process loses at most this many in-flight jobs (they are reclaimed
/// and re-indexed idempotently), and memory holds one pass of jobs rather than
/// the whole backlog (a 1.2M-drawer import queues 700k+ jobs at once). 2,048
/// keeps the per-pass fixed cost (batch commit, resident-index handling) small
/// against the per-job work. Tests lower it per thread through the
/// `with_content_drain_claim_limit_on_this_thread` seam.
pub const CONTENT_DRAIN_CLAIM_LIMIT: usize = 2048;
