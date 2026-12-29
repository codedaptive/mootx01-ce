use crate::RuntimeFailure;
use super::MootAIFailure;

impl MootAIFailure {
    /// The failure as a model runtime backend reports it: a `RuntimeFailure`
    /// as it is; a child's failure by its nearest case; an error answer by its
    /// wire code (`unavailable`, `waiting` and `modelOff` leave the backend
    /// unavailable; any code not listed, or none, is `InferenceFailed`).
    pub fn runtime_failure(&self) -> RuntimeFailure {
        match self {
            Self::Runtime(failure) => failure.clone(),
            Self::PreviousChildNotExited { .. } | Self::Unavailable(_) => RuntimeFailure::UnavailableBackend,
            Self::TimedOut(_) => RuntimeFailure::DeadlineExceeded,
            Self::MalformedResponse(_) => RuntimeFailure::MalformedOutput,
            Self::InferenceFailed(_) => RuntimeFailure::InferenceFailed,
            Self::Answered { code, .. } => match code.as_deref() {
                Some("unavailable" | "waiting" | "modelOff") => RuntimeFailure::UnavailableBackend,
                Some("malformedResponse") => RuntimeFailure::MalformedOutput,
                Some("needsSubdivision") => RuntimeFailure::RequestLimitExceeded,
                Some("timedOut") => RuntimeFailure::DeadlineExceeded,
                _ => RuntimeFailure::InferenceFailed,
            },
        }
    }
}
