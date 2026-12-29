// novel_token_cache/pool_submission.rs — PoolSubmission, the pool submission wire format.

use super::PoolEntry;
use serde::{Deserialize, Serialize};

/// The pool submission wire format (cookbook §2.3). The server validates
/// `table_version` against the current shipping table and discards submissions
/// made against a stale table version. Its JSON keys are snake_case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolSubmission {
    pub table_version: String,
    pub platform: String,
    pub tagger_version: String,
    pub entries: Vec<PoolEntry>,
}
