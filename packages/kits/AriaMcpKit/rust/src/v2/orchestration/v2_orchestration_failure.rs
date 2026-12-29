//! The failures an orchestration provider reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2OrchestrationFailure {
    EstateUnavailable,
    /// The CALLER's cue was unusable — every token a stopword or too short to
    /// ground on. Distinct from the unavailable variants because retrying the
    /// same call cannot help; the caller must send a different cue.
    InvalidCue,
    UnverifiedCleanup,
    LowerUnavailable,
    UnknownBranch,
    DisqualifiedBranch,
    TerminalBranch,
    /// CognitionKit refused a discard and named why. The text is CognitionKit's
    /// action string, and it is the only lower refusal whose text reaches the
    /// caller. It names only branch ids the caller supplied and their status.
    ConfirmationRefused(String),
    FederatedAccessUnavailable,
    FederatedAggregationRequired,
}
