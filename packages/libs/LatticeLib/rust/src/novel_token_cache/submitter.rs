// novel_token_cache/submitter.rs — Submitter, the fire-and-forget pool submitter type.

use super::PoolSubmission;

// ─── Submitter type alias ─────────────────────────────────────────────────────

/// A pool submitter. Fire-and-forget; no retry obligation.
pub type Submitter = Box<dyn Fn(PoolSubmission) + Send + Sync>;
