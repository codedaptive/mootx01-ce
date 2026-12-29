// block_max_wand.rs: `InvertedIndex::run_bmw`, the Block-Max WAND traversal (§2.7).

use super::item_ordinal::ItemOrdinal;
use super::posting_cursor::PostingCursor;
use super::top_k_heap::TopKHeap;
use super::InvertedIndex;

impl InvertedIndex {
    // MARK: — Block-Max WAND (§2.7)

    pub(crate) fn run_bmw(
        population: usize, cursors: &mut Vec<PostingCursor<'_>>, k: usize,
        is_live: impl Fn(ItemOrdinal) -> bool,
    ) -> Vec<(ItemOrdinal, i64)> {
        let mut heap = TopKHeap::new(k, population);
        let mut threshold: i64 = 0;

        // Ordered, exhausted dropped, order kept incrementally (same as WAND).
        Self::order_cursors(cursors);

        while !cursors.is_empty() {

            let Some((pivot_idx, pivot_ordinal)) = Self::find_pivot(cursors, threshold) else { break };

            // BMW block-max refinement over the EXTENDED pivot prefix: every
            // list after the pivot that already sits on the pivot document
            // contributes to that document, so it belongs inside the block
            // bound; the first list after the extended prefix is then strictly
            // past the pivot, which keeps the skip target below strictly ahead
            // of the pivot (termination).
            let mut prefix_end = pivot_idx;
            while prefix_end + 1 < cursors.len()
                && cursors[prefix_end + 1].current_ordinal() == Some(pivot_ordinal)
            {
                prefix_end += 1;
            }
            let block_ub = Self::compute_block_ub(cursors, prefix_end, pivot_ordinal);
            if block_ub <= threshold {
                // No document in [pivot, min block boundary] can beat the
                // threshold from the prefix lists alone. The skip target is the
                // smaller of (min block boundary + 1) and the current document
                // of the first list past the prefix: documents from that
                // position on may draw on that list, so the prefix lists must
                // not jump over it (a list carried past a live candidate scores
                // it later WITHOUT its contribution, or misses it outright).
                // Every prefix list moves to the target; a list left behind
                // would re-derive the same bound on the next iteration.
                let mut next_target = Self::next_block_target(cursors, prefix_end, pivot_ordinal);
                if let Some(after) = cursors.get(prefix_end + 1).and_then(PostingCursor::current_ordinal) {
                    if after < next_target { next_target = after; }
                }
                for cursor in cursors.iter_mut().take(prefix_end + 1) {
                    if cursor.current_ordinal().map_or(false, |cid| cid < next_target) {
                        cursor.seek(next_target);
                    }
                }
                Self::reorder_prefix(cursors, prefix_end + 1);
                continue;
            }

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
