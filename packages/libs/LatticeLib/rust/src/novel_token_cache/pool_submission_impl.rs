// novel_token_cache/pool_submission_impl.rs — PoolSubmission's constructor.

use super::{PoolEntry, PoolSubmission};

impl PoolSubmission {
    pub fn new(
        table_version: impl Into<String>,
        platform: impl Into<String>,
        tagger_version: impl Into<String>,
        entries: Vec<PoolEntry>,
    ) -> Self {
        PoolSubmission {
            table_version: table_version.into(),
            platform: platform.into(),
            tagger_version: tagger_version.into(),
            entries,
        }
    }
}
