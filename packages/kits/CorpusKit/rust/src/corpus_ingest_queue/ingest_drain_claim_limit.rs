// ingest_drain_claim_limit.rs: `INGEST_DRAIN_CLAIM_LIMIT`, the bound on the jobs one ingest or
// import drain pass claims.

/// Most jobs one ingest or import drain pass claims. The drain loop repeats
/// passes while work remains, so the backlog is still fully drained, but each
/// pass lands its batch before the next claim: progress is visible every pass,
/// a stopped process loses at most one pass of claimed jobs (reclaimed on
/// restart), and memory holds one pass rather than a whole import queue. Same production
/// bound as `CONTENT_DRAIN_CLAIM_LIMIT`; its test seam
/// (`with_content_drain_claim_limit_on_this_thread`) does not lower this one.
pub(super) const INGEST_DRAIN_CLAIM_LIMIT: usize = 2048;
