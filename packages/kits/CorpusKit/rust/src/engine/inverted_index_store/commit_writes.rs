use super::InvertedIndexStore;
use crate::{BM25ResidentIndex, KeywordPostingsChange};
use crate::engine::KeywordCorpusCounts;

impl InvertedIndexStore {
    pub fn commit_writes(&self, changes: &[KeywordPostingsChange]) {
        let schedule = {
            let mut resident = self.lock_resident();
            self.append_to_aside(changes, resident.is_some());
            let schedule = self.apply_changes(&mut resident, changes);
            self.finish_writes();
            schedule
        };
        if schedule { self.schedule_rebuild(); }
    }

    fn apply_changes(&self, resident: &mut Option<BM25ResidentIndex>, changes: &[KeywordPostingsChange]) -> bool {
        let mut counts = self.lock_counts();
        let Some(index) = resident.as_mut() else {
            *counts = counts.and_then(|current| Self::apply_deltas(current, changes));
            return false;
        };
        if !self.reserve(index.held_footprint_after(changes)) {
            *counts = Some(index.corpus_counts_after(changes));
            return self.drop_resident(resident, true);
        }
        for (offset, change) in changes.iter().enumerate() {
            if !index.apply(change) {
                *counts = Some(index.corpus_counts_after(&changes[offset..]));
                return self.drop_resident(resident, false);
            }
        }
        *counts = Some(index.corpus_counts());
        index.passes_rebuild_bound()
    }

    fn apply_deltas(mut counts: KeywordCorpusCounts, changes: &[KeywordPostingsChange]) -> Option<KeywordCorpusCounts> {
        for change in changes { counts.add(change.counts_delta?); }
        Some(counts)
    }
}
