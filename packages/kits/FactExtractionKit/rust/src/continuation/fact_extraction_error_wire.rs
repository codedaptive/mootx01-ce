use crate::FactExtractionError;

impl FactExtractionError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unavailable(_) => "unavailable",
            Self::InvalidRequest(_) => "invalidRequest",
            Self::InferenceFailed(_) => "inferenceFailed",
            Self::MalformedResponse(_) => "malformedResponse",
            Self::NeedsSubdivision(_) => "needsSubdivision",
            Self::TimedOut(_) => "timedOut",
        }
    }
    pub fn from_wire(code: Option<&str>, message: String) -> Self {
        match code {
            // mootai's waiting (the engine refused the model) and modelOff leave the work queued.
            Some("unavailable" | "waiting" | "modelOff") => Self::Unavailable(message),
            Some("invalidRequest") => Self::InvalidRequest(message),
            Some("malformedResponse") => Self::MalformedResponse(message),
            Some("needsSubdivision") => Self::NeedsSubdivision(message),
            Some("timedOut") => Self::TimedOut(message),
            _ => Self::InferenceFailed(message),
        }
    }
}
