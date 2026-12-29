//! `DistilledRecallError`: why distilled recall returned no output.

use genius_locus_kit::coordinator::VerbDispatchError;

/// The failure of `run_distilled_recall` / `run_distilled_recall_with_compression`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DistilledRecallError {
    /// `LearnedRequired` compression returned an `Unavailable` receipt (provider
    /// absent or failed, or the work or token budget refused). Carries the
    /// compressor receipt's reason. Twin of Swift
    /// `DistilledRecallCompressionError.learnedProviderUnavailable(String)`.
    LearnedProviderUnavailable(String),
    /// The GLK recall failed; its error passes through unchanged.
    Recall(VerbDispatchError),
}
