// hamming_nn/partial_ord_for_hamming_nn_hit.rs: PartialOrd consistent with the Ord impl.

use super::HammingNNHit;

impl PartialOrd for HammingNNHit {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
