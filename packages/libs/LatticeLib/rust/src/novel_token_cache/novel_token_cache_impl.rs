// novel_token_cache/novel_token_cache_impl.rs — NovelTokenCache's constructors, record and count.

use super::{pool_tag, NovelTokenCache, PoolEntry, PoolSubmission, Submitter, POOL_SUBMIT_THRESHOLD};
use crate::word_class::WordClass;
use std::sync::Mutex;

impl NovelTokenCache {
    /// Creates a cache that builds submissions stamped with the given
    /// table version, platform (`"other"` from `init_shared_cache`), and tagger version.
    ///
    /// The `submitter` is invoked with the drained submission when the cache
    /// reaches the threshold. `new_noop` builds a cache whose submitter discards
    /// them (cookbook §2.2). The process-wide cache stamps the tagger version
    /// `HMM_VITERBI_VERSION` (`"hmm-viterbi-3"`) on every target.
    pub fn new(
        table_version: impl Into<String>,
        platform: impl Into<String>,
        tagger_version: impl Into<String>,
        submitter: Submitter,
    ) -> Self {
        NovelTokenCache {
            pending: Mutex::new(Vec::new()),
            table_version: table_version.into(),
            platform: platform.into(),
            tagger_version: tagger_version.into(),
            submitter,
        }
    }

    /// Creates a cache with a no-op submitter.
    pub fn new_noop(
        table_version: impl Into<String>,
        platform: impl Into<String>,
        tagger_version: impl Into<String>,
    ) -> Self {
        Self::new(table_version, platform, tagger_version, Box::new(|_| {}))
    }

    /// Records a tagged novel token. When the count reaches
    /// `POOL_SUBMIT_THRESHOLD` (50), the cache builds the §2.3 wire payload,
    /// drains, and hands the payload to the injected submitter — exactly at 50,
    /// not before. Submit happens outside the lock (fire-and-forget).
    pub fn record(&self, token: &str, word_class: WordClass) {
        let submission = {
            let mut pending = self.pending.lock().unwrap();
            pending.push(PoolEntry::new(token, pool_tag(word_class)));
            if pending.len() >= POOL_SUBMIT_THRESHOLD {
                let entries = std::mem::replace(&mut *pending, Vec::new());
                Some(PoolSubmission::new(
                    &self.table_version,
                    &self.platform,
                    &self.tagger_version,
                    entries,
                ))
            } else {
                None
            }
        };
        // Submit outside the lock: fire-and-forget, off the caller's critical
        // section.
        if let Some(s) = submission {
            (self.submitter)(s);
        }
    }

    /// The number of entries currently held below the threshold.
    pub fn count(&self) -> usize {
        self.pending.lock().unwrap().len()
    }
}
