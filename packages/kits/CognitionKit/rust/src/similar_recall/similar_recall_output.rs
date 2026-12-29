//! The similar-recall recipe's output type.

use crate::precise_recall::PreciseMatch;

/// Output of the similar-recall recipe.
#[derive(Debug, Clone, PartialEq)]
pub struct SimilarRecallOutput {
    /// Matches nearest-first; `score` is the raw cosine similarity in `[-1, 1]`.
    pub matches: Vec<PreciseMatch>,
}
