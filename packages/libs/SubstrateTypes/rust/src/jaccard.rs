//! Jaccard similarity over 256-bit fingerprints. Both-empty inputs
//! return 0.0 (empty-union convention), never 1.0. Results are
//! bit-identical across ports: the operands are integer popcounts and
//! the single f64 division of exact small integers is IEEE-exact.

#[cfg(test)]
use crate::fingerprint256::Fingerprint256;

mod similarity;
mod distance;

pub use distance::distance;
pub use similarity::similarity;

#[cfg(test)]
mod tests;
