// hamming_nn/initial_heap_capacity.rs: the top-K heap reservation bound.

/// Reserve no more than the candidates' lower bound so huge k cannot overflow
/// capacity or over-reserve for fewer candidates.
pub(crate) fn initial_heap_capacity(k: usize, candidate_lower_bound: usize) -> usize {
    k.min(candidate_lower_bound)
}
