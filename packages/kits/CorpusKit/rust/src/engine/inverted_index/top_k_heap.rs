// top_k_heap.rs: `TopKHeap`, the bounded min-heap the WAND loops collect into.

use super::item_ordinal::ItemOrdinal;

// MARK: — TopKHeap (internal)

/// Bounded min-heap for WAND top-k collection.
///
/// Keeps k best (score DESC, ordinal ASC) entries. Root = weakest candidate
/// (smallest score; on tie, largest ordinal). Ordinals order exactly as item
/// ids do, so this is the item_id tie-break.
pub(super) struct TopKHeap {
    pub(super) entries: Vec<(ItemOrdinal, i64)>,
    capacity: usize,
}

impl TopKHeap {
    pub(super) fn new(capacity: usize, population: usize) -> Self {
        // No query can collect more entries than indexed items. Bound the
        // reservation by that population so a caller's huge k cannot overflow
        // the extra slot or request an allocation proportional to k.
        TopKHeap {
            entries: Vec::with_capacity(capacity.min(population) + 1),
            capacity,
        }
    }

    fn min_score(&self) -> i64 {
        self.entries.first().map(|(_, s)| *s).unwrap_or(0)
    }

    /// True if (score, ordinal) would enter the top-k.
    fn would_enter(&self, score: i64, ordinal: ItemOrdinal, threshold: i64) -> bool {
        if self.entries.len() < self.capacity { return true; }
        if score > threshold { return true; }
        if score == threshold {
            // Replace if this ordinal is smaller than the weakest at that score.
            let worst = self.entries.iter().filter(|(_, s)| *s == score).map(|(o, _)| *o).max();
            return worst.map_or(false, |w| ordinal < w);
        }
        false
    }

    pub(super) fn offer(&mut self, ordinal: ItemOrdinal, score: i64, threshold: &mut i64) {
        if self.entries.len() < self.capacity {
            self.entries.push((ordinal, score));
            let last = self.entries.len() - 1;
            self.sift_up(last);
            if self.entries.len() == self.capacity {
                *threshold = self.min_score();
            }
        } else if self.would_enter(score, ordinal, *threshold) {
            self.entries[0] = (ordinal, score);
            self.sift_down(0);
            *threshold = self.min_score();
        }
    }

    /// Return entries sorted (score DESC, ordinal ASC).
    pub(super) fn sorted(mut self) -> Vec<(ItemOrdinal, i64)> {
        self.entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        self.entries
    }

    // Min-heap on (score ASC, ordinal DESC) → root = weakest.
    fn is_weaker(a: &(ItemOrdinal, i64), b: &(ItemOrdinal, i64)) -> bool {
        if a.1 != b.1 { return a.1 < b.1; }
        a.0 > b.0  // larger ordinal = weaker
    }

    fn sift_up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = (i - 1) / 2;
            if Self::is_weaker(&self.entries[i], &self.entries[parent]) {
                self.entries.swap(i, parent);
                i = parent;
            } else { break; }
        }
    }

    fn sift_down(&mut self, mut i: usize) {
        let n = self.entries.len();
        loop {
            let l = 2 * i + 1;
            let r = 2 * i + 2;
            let mut weakest = i;
            if l < n && Self::is_weaker(&self.entries[l], &self.entries[weakest]) { weakest = l; }
            if r < n && Self::is_weaker(&self.entries[r], &self.entries[weakest]) { weakest = r; }
            if weakest == i { break; }
            self.entries.swap(i, weakest);
            i = weakest;
        }
    }
}
