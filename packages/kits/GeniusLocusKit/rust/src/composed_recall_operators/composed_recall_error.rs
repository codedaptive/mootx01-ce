// ComposedRecallError: a composed-recall operator refused its input.

use super::ScoreSignal;

/// A composed-recall operator refused its input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComposedRecallError {
    /// A threshold op named a score column at least one unit does not carry
    /// (the signal was not read, or its source is not registered).
    AbsentColumn { signal: ScoreSignal },
    /// A `TimeWindow` op ran with no `as_of`.
    TimeWindowWithoutAsOf,
}

impl std::fmt::Display for ComposedRecallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ComposedRecallError::AbsentColumn { signal } => {
                write!(f, "threshold names the score column `{}`, which a unit does not carry", signal.name())
            }
            ComposedRecallError::TimeWindowWithoutAsOf => write!(f, "a time-window threshold needs an as_of"),
        }
    }
}

impl std::error::Error for ComposedRecallError {}
