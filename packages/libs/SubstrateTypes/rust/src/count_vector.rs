// Count-vector over the 256-bit fingerprint space, the stored object
// for the bundle algebra.
//
// For a set of member fingerprints, the count-vector holds, for each
// of the 256 bit positions, how many members have that bit set
// (counts[j] = c_j) together with the member count n. The normalized
// profile p_j = c_j / n is the probability a random member lights bit
// j, equivalently bit j's Bernoulli parameter.
//
// The count-vector composes losslessly up a node tree: counts add and
// n adds, and a parent's count-vector equals the direct accumulation
// of every leaf under it, exactly, regardless of fold order. Majority-
// vote does not compose, so the stored object is the count-vector and
// the majority-vote engram is a read-time threshold of 2*c_j > n. The
// existing OR-reduce is the degenerate case of this fold, saturating
// each count at one.

#[cfg(test)]
use crate::fingerprint256::Fingerprint256;

mod count_vector256;
mod count_vector256_impl;
mod add_for_count_vector256;

pub use count_vector256::CountVector256;

#[cfg(test)]
mod tests;
