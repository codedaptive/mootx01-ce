// pivot.rs: pivot selection, scoring and the block bounds, shared by the WAND and Block-Max WAND loops.

use super::item_ordinal::ItemOrdinal;
use super::posting_cursor::PostingCursor;
use super::InvertedIndex;

impl InvertedIndex {
    /// Number of leading cursors sitting on `pivot_ordinal` (the lists
    /// `score_aligned` advances, contiguous at the front when cursors[0] is on
    /// the pivot).
    pub(super) fn aligned_count(cursors: &[PostingCursor<'_>], pivot_ordinal: ItemOrdinal) -> usize {
        cursors.iter().take_while(|c| c.current_ordinal() == Some(pivot_ordinal)).count()
    }

    /// Find the pivot: smallest prefix index where cumulative UB > threshold.
    pub(super) fn find_pivot(cursors: &[PostingCursor<'_>], threshold: i64) -> Option<(usize, ItemOrdinal)> {
        let mut acc: i64 = 0;
        for (i, cursor) in cursors.iter().enumerate() {
            let Some(cid) = cursor.current_ordinal() else { continue };
            acc += i64::from(cursor.term_ub);
            if acc > threshold {
                return Some((i, cid));
            }
        }
        None
    }

    /// Score pivot_ordinal: sum query_weight * impact for all lists at pivot_ordinal;
    /// advance those lists.
    pub(super) fn score_aligned(cursors: &mut [PostingCursor<'_>], pivot_ordinal: ItemOrdinal) -> i64 {
        let mut score: i64 = 0;
        for cursor in cursors.iter_mut() {
            if cursor.current_ordinal() == Some(pivot_ordinal) {
                score += i64::from(cursor.query_weight) * i64::from(cursor.current_impact());
                cursor.advance();
            }
        }
        score
    }

    /// Among lists before pivot with current_ordinal < pivot_ordinal, return the index
    /// with the smallest term_id (PIN: §2.4.3).
    pub(super) fn choose_advance(cursors: &[PostingCursor<'_>], pivot_idx: usize, pivot_ordinal: ItemOrdinal) -> usize {
        let mut best_idx = 0usize;
        let mut found = false;
        for i in 0..pivot_idx {
            let Some(cid) = cursors[i].current_ordinal() else { continue };
            if cid >= pivot_ordinal { continue; }
            if !found || cursors[i].term_id < cursors[best_idx].term_id {
                best_idx = i;
                found = true;
            }
        }
        if found { best_idx } else { 0 }
    }

    /// BMW: compute block-level upper bound at pivot_ordinal.
    pub(super) fn compute_block_ub(cursors: &[PostingCursor<'_>], pivot_idx: usize, pivot_ordinal: ItemOrdinal) -> i64 {
        let mut ub: i64 = 0;
        for i in 0..=pivot_idx {
            let Some(cid) = cursors[i].current_ordinal() else { continue };
            if cid > pivot_ordinal { continue; }
            ub += cursors[i].block_max_contribution(pivot_ordinal);
        }
        ub
    }

    /// BMW: 1 + min block-last ordinal among involved lists at pivot, the
    /// first item after the minimum block boundary covering the pivot (§2.7);
    /// the pivot + 1 when no involved list has a block covering it. Ordinals
    /// are below u32::MAX (`new`), so + 1 cannot overflow.
    pub(super) fn next_block_target(cursors: &[PostingCursor<'_>], pivot_idx: usize, pivot_ordinal: ItemOrdinal) -> ItemOrdinal {
        let mut min_last: Option<ItemOrdinal> = None;
        for i in 0..=pivot_idx {
            let Some(cid) = cursors[i].current_ordinal() else { continue };
            if cid > pivot_ordinal { continue; }
            let Some(block_idx) = cursors[i].covering_block(pivot_ordinal) else { continue };
            let last = cursors[i].block_last_ordinal[block_idx];
            if min_last.map_or(true, |m| last < m) {
                min_last = Some(last);
            }
        }
        min_last.unwrap_or(pivot_ordinal) + 1
    }
}
