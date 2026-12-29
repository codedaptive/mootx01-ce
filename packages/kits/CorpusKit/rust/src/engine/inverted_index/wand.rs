// wand.rs: `InvertedIndex::run_wand`, the WAND traversal (§2.3).

use super::item_ordinal::ItemOrdinal;
use super::posting_cursor::PostingCursor;
use super::top_k_heap::TopKHeap;
use super::InvertedIndex;

impl InvertedIndex {
    // MARK: — WAND (§2.3)

    pub(crate) fn run_wand(
        population: usize, cursors: &mut Vec<PostingCursor<'_>>, k: usize,
        is_live: impl Fn(ItemOrdinal) -> bool,
    ) -> Vec<(ItemOrdinal, i64)> {
        let mut heap = TopKHeap::new(k, population);
        let mut threshold: i64 = 0;

        // 1. Cursors in (current_ordinal ASC, term_id ASC) order, exhausted ones
        // dropped; every move below restores the order incrementally.
        Self::order_cursors(cursors);

        while !cursors.is_empty() {

            // 2. Find pivot.
            let Some((pivot_idx, pivot_ordinal)) = Self::find_pivot(cursors, threshold) else { break };

            // 3. Alignment check.
            if cursors[0].current_ordinal() == Some(pivot_ordinal) {
                let aligned = Self::aligned_count(cursors, pivot_ordinal);
                let score = Self::score_aligned(cursors, pivot_ordinal);
                if is_live(pivot_ordinal) {
                    heap.offer(pivot_ordinal, score, &mut threshold);
                }
                Self::reorder_prefix(cursors, aligned);
            } else {
                let pick = Self::choose_advance(cursors, pivot_idx, pivot_ordinal);
                cursors[pick].seek(pivot_ordinal);
                Self::reinsert(cursors, pick);
            }
        }

        heap.sorted()
    }
}
