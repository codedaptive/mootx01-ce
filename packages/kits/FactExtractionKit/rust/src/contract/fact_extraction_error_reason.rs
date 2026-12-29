use super::FactExtractionError;

impl FactExtractionError {
    pub fn reason(&self) -> &str {
        match self {
            Self::Unavailable(reason)
            | Self::InvalidRequest(reason)
            | Self::InferenceFailed(reason)
            | Self::MalformedResponse(reason)
            | Self::NeedsSubdivision(reason)
            | Self::TimedOut(reason) => reason,
        }
    }
}

#[cfg(test)]
#[path = "fact_extraction_error_reason_tests.rs"]
mod tests;
