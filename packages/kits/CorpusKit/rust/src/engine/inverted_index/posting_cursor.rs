// posting_cursor.rs: `PostingCursor`, the cursor over one posting list, and its navigation (`seek`, `advance`).

use super::item_ordinal::{ItemOrdinal, OrdinalPosting};
use super::BLOCK_SIZE;
#[cfg(test)]
use super::cursor_counters::CursorCounters;

// MARK: — Posting cursor (internal)

#[derive(Debug, Clone)]
pub(crate) struct PostingCursor<'a> {
    pub(super) term_id: u32,
    pub(crate) scorer: Option<super::BM25TermScorer<'a>>,
    pub(super) term_ub: i32,
    pub(super) query_weight: i32,
    pub(super) postings: &'a [OrdinalPosting],
    pub(super) block_max: &'a [i32],
    pub(super) block_last_ordinal: &'a [ItemOrdinal],
    pub(super) position: usize,
    pub(super) block_index: usize,
    #[cfg(test)]
    pub(super) counters: Option<std::rc::Rc<CursorCounters>>,
}

impl<'a> PostingCursor<'a> {
    pub(crate) fn new(
        term_id: u32,
        term_ub: i32,
        query_weight: i32,
        postings: &'a [OrdinalPosting],
        block_max: &'a [i32],
        block_last_ordinal: &'a [ItemOrdinal],
    ) -> Self {
        Self {
            scorer: None,
            term_id,
            term_ub,
            query_weight,
            postings,
            block_max,
            block_last_ordinal,
            position: 0,
            block_index: 0,
            #[cfg(test)]
            counters: None,
        }
    }

    pub(crate) fn current_ordinal(&self) -> Option<ItemOrdinal> {
        self.postings.get(self.position).map(|p| p.ordinal)
    }

    pub(super) fn is_exhausted(&self) -> bool {
        self.position >= self.postings.len()
    }

    pub(crate) fn current_impact(&self) -> i32 {
        let posting = self.postings[self.position];
        let Some(scorer) = self.scorer else { return posting.impact };
        crate::BM25Weighting::impact(
            posting.impact as u32, scorer.lengths[posting.ordinal as usize].max(0) as u32,
            scorer.idf, scorer.avgdl, scorer.parameters,
        )
    }

    pub(crate) fn advance(&mut self) {
        self.move_to(self.position + 1);
    }

    pub(super) fn seek(&mut self, target: ItemOrdinal) {
        let count = self.postings.len();
        if self.position >= count || self.postings[self.position].ordinal >= target {
            return;
        }
        // postings[below] < target is known; `bound` is the first probe found
        // at or past target, or the end of the list.
        let mut below = self.position;
        let mut step = 1usize;
        let mut bound = count;
        while below + step < count {
            if self.postings[below + step].ordinal < target {
                below += step;
                step *= 2;
            } else {
                bound = below + step;
                break;
            }
        }
        let landing = below + 1
            + self.postings[below + 1..bound].partition_point(|p| p.ordinal < target);
        self.move_to(landing);
    }

    fn move_to(&mut self, position: usize) {
        #[cfg(test)]
        if let Some(c) = &self.counters {
            c.posting_steps.set(c.posting_steps.get() + 1);
        }
        self.position = position;
        self.block_index = position / BLOCK_SIZE;
    }
}
