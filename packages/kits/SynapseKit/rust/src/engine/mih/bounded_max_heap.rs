//! `BoundedMaxHeap`: the k-best heap of the k-NN search.

use super::*;

// ── Bounded max-heap ─────────────────────────────────────────────────────────

/// Retains the best k (dist, vec_hash, key) triples by (dist ASC, vec_hash ASC, key ASC).
///
/// Internally a binary max-heap ordered by (dist DESC, vec_hash DESC, key DESC), so
/// the root is the WORST retained element — evicted when a strictly better
/// candidate arrives.
///
/// §1.8 rule 4 (SPEC B-6): among codes tied at the boundary distance,
/// those with the smaller vec_hash (FNV-1a content hash — stable across
/// estate provisionings, unlike item UUIDs) are kept; the full
/// VectorRecordKey — (item_id, vector_index, model_id, model_version) —
/// is the final backstop. Two records sharing the same item_id but
/// differing in vector_index or model_id are retained independently —
/// neither collapses the other.
///
/// Eviction key: (dist DESC, vec_hash DESC, key DESC).
///
/// `new` reserves `min(capacity, population) + 1` slots, since the heap never
/// holds more elements than the population offered to it; the min comes first
/// so `+ 1` cannot overflow when `capacity` (k) is `usize::MAX`.
#[derive(Debug)]
pub(super) struct BoundedMaxHeap {
    capacity: usize,
    elements: Vec<(u32, u64, VectorRecordKey)>,   // (dist, vec_hash, full key)
}

impl BoundedMaxHeap {
    pub(super) fn new(capacity: usize, population: usize) -> Self {
        BoundedMaxHeap {
            capacity,
            elements: Vec::with_capacity(capacity.min(population) + 1),
        }
    }

    pub(super) fn size(&self) -> usize { self.elements.len() }

    /// Distance of the worst element (root). Only valid when size > 0.
    pub(super) fn worst_dist(&self) -> u32 { self.elements[0].0 }

    /// Comparison: is element at index i "worse" (= higher priority in the
    /// max-heap = larger (dist, vec_hash, key)) than the element at j?
    fn is_worse(&self, i: usize, j: usize) -> bool {
        let (da, ha, ka) = &self.elements[i];
        let (db, hb, kb) = &self.elements[j];
        if da != db { return da > db; }
        if ha != hb { return ha > hb; }
        ka > kb
    }

    fn sift_up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = (i - 1) / 2;
            if self.is_worse(i, parent) {
                self.elements.swap(i, parent);
                i = parent;
            } else { break; }
        }
    }

    fn sift_down(&mut self, mut i: usize) {
        let n = self.elements.len();
        loop {
            let l = 2 * i + 1;
            let r = 2 * i + 2;
            let mut top = i;
            if l < n && self.is_worse(l, top) { top = l; }
            if r < n && self.is_worse(r, top) { top = r; }
            if top == i { break; }
            self.elements.swap(i, top);
            i = top;
        }
    }

    /// Offer (dist, vec_hash, key) to the heap.
    ///
    /// If not full: always insert.
    /// If full: replace the worst only if the triple is strictly better —
    /// lexicographically smaller by (dist, vec_hash, key).
    pub(super) fn offer(&mut self, dist: u32, vec_hash: u64, key: VectorRecordKey) {
        if self.elements.len() < self.capacity {
            self.elements.push((dist, vec_hash, key));
            let i = self.elements.len() - 1;
            self.sift_up(i);
        } else {
            let (wd, wh, wk) = self.elements[0].clone();
            let better = if dist != wd { dist < wd }
                else if vec_hash != wh { vec_hash < wh }
                else { key < wk };
            if !better { return; }
            self.elements[0] = (dist, vec_hash, key);
            self.sift_down(0);
        }
    }

    /// Return results sorted (dist ASC, vec_hash ASC, key ASC) — the
    /// oracle final order (SPEC B-6).
    pub(super) fn sorted_ascending(mut self) -> Vec<(u32, u64, VectorRecordKey)> {
        self.elements.sort_by(|a, b| {
            a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2))
        });
        self.elements
    }
}
