// hamming_nn/ord_for_hamming_nn_hit.rs: the (distance, row_id) order the top-K heap uses.

use super::HammingNNHit;

// We want the heap to keep the K SMALLEST distances. BinaryHeap is a
// max-heap; the Ord impl below compares distance first, then row_id, so
// the heap's root is the largest (distance, row_id) pair in the current
// top-K set. That root is the next to be evicted when a closer candidate
// arrives. No Reverse wrapper.
impl Ord for HammingNNHit {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.distance.cmp(&other.distance)
            .then(self.row_id.cmp(&other.row_id))
    }
}
