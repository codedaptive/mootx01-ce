// posting_cursor_blocks.rs: `PostingCursor` block lookups, the Block-Max WAND bounds.

use super::item_ordinal::ItemOrdinal;
use super::posting_cursor::PostingCursor;

impl PostingCursor<'_> {
    /// Index of the block covering `ordinal`: the first block whose last
    /// ordinal is `>= ordinal`, or None when `ordinal` is past every block.
    /// Searches from `block_index`; valid for any `ordinal >= current_ordinal` (see the
    /// invariant).
    pub(super) fn covering_block(&self, ordinal: ItemOrdinal) -> Option<usize> {
        #[cfg(test)]
        if let Some(c) = &self.counters {
            c.block_lookups.set(c.block_lookups.get() + 1);
        }
        let from = self.block_index.min(self.block_last_ordinal.len());
        let idx = from
            + self.block_last_ordinal[from..].partition_point(|last| {
                #[cfg(test)]
                if let Some(c) = &self.counters {
                    c.boundary_comparisons.set(c.boundary_comparisons.get() + 1);
                }
                *last < ordinal
            });
        (idx < self.block_last_ordinal.len()).then_some(idx)
    }

    /// Block-max upper-bound contribution at the given ordinal
    /// (`ordinal >= current_ordinal`); 0 past the last block.
    pub(super) fn block_max_contribution(&self, ordinal: ItemOrdinal) -> i64 {
        let Some(block_idx) = self.covering_block(ordinal) else { return 0 };
        let bm = self.block_max.get(block_idx).copied().unwrap_or(0);
        let bound = self.scorer.map_or(bm, |s| s.bound(bm, s.block_min_dl[block_idx]));
        i64::from(bound) * i64::from(self.query_weight)
    }
}
