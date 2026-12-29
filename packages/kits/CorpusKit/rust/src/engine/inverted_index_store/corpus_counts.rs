use super::InvertedIndexStore;
use crate::engine::KeywordCorpusCounts;
use persistence_kit::{StorageResult, TypedValue};
use std::sync::{MutexGuard, PoisonError};

impl InvertedIndexStore {
    pub(super) fn lock_counts(&self) -> MutexGuard<'_, Option<KeywordCorpusCounts>> {
        self.counts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[cfg(any(test, feature = "test-seams"))]
    pub fn corpus_counts(&self) -> Option<KeywordCorpusCounts> {
        *self.lock_counts()
    }

    pub(super) fn live_counts(&self) -> StorageResult<KeywordCorpusCounts> {
        let finished = {
            let sessions = self.sessions.lock().unwrap_or_else(PoisonError::into_inner);
            (sessions.open == 0).then_some(sessions.finished)
        };
        if let Some(counts) = *self.lock_counts() { return Ok(counts); }
        let rows = self.storage.row_store();
        let mut counts = KeywordCorpusCounts {
            documents: i64::try_from(self.document_count()?).unwrap_or(i64::MAX),
            postings: i64::try_from(rows.count("iix_termfreqs", None)?).unwrap_or(i64::MAX),
            ..KeywordCorpusCounts::ZERO
        };
        Self::walk_pages(rows.as_ref(), &mut || true, "iix_doclens", &["item_id"], &["item_id", "length"], |row| {
            if let Some(TypedValue::Int(length)) = row.get("length") {
                counts.total_length += length;
            }
        })?;
        let mut last = None;
        Self::walk_pages(rows.as_ref(), &mut || true, "iix_termfreqs", &["term", "item_id"], &["term", "item_id"], |row| {
            if let Some(TypedValue::Text(term)) = row.get("term") {
                if last.as_ref() != Some(term) {
                    counts.distinct_terms += 1;
                    last = Some(term.clone());
                }
            }
        })?;
        let mut cached = self.lock_counts();
        let sessions = self.sessions.lock().unwrap_or_else(PoisonError::into_inner);
        if sessions.open == 0 && finished == Some(sessions.finished) {
            *cached = Some(counts);
        }
        Ok(counts)
    }
}
