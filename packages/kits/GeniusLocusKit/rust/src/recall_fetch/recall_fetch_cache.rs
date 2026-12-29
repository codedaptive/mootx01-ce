// recall_fetch/recall_fetch_cache.rs — the per-handle fetch cache.

use crate::recall_plan::RecallFetchKey;
use super::RecallFetched;
/// The per-handle fetch cache: capacity 2, most recent
/// first; an entry serves a later call whose key matches while the estate's
/// mutation generation is unchanged and within `WINDOW_MILLIS` of the entry's
/// `now`.
#[derive(Debug, Clone, Default)]
pub struct RecallFetchCache {
    entries: Vec<(RecallFetchKey, RecallFetched, u64, i64)>,
}

impl RecallFetchCache {
    /// Two entries: the general call and the routed door call of one question.
    pub const CAPACITY: usize = 2;
    /// Thirty seconds (in epoch milliseconds, the unit of `now`): spans a
    /// routed second call of one question and no human edit cycle.
    pub const WINDOW_MILLIS: i64 = 30_000;

    /// The record for `key` at `generation`, within the window of `now`.
    pub fn lookup(&self, key: &RecallFetchKey, generation: u64, now: i64) -> Option<&RecallFetched> {
        let (_, fetched, entry_generation, at) = self.entries.iter().find(|(k, ..)| k == key)?;
        let age = now - *at;
        (*entry_generation == generation && (0..=Self::WINDOW_MILLIS).contains(&age)).then_some(fetched)
    }

    /// Store `fetched` under `key`, most recent first, evicting beyond capacity.
    pub fn store(&mut self, key: RecallFetchKey, fetched: RecallFetched, generation: u64, now: i64) {
        self.entries.retain(|(k, ..)| *k != key);
        self.entries.insert(0, (key, fetched, generation, now));
        self.entries.truncate(Self::CAPACITY);
    }
}
