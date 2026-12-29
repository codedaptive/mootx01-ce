// DEFAULT_CLAIM_BATCH_LIMIT: jobs one claim pass takes when a caller drains the whole backlog.

/// Jobs one claim pass takes when a caller drains the whole backlog by
/// repeating passes until one comes back empty (a backend's own watch loop, a
/// pump). The backlog is still fully handled, but progress lands every pass and
/// a stopped process holds at most one pass of claimed jobs.
pub const DEFAULT_CLAIM_BATCH_LIMIT: usize = 2048;
