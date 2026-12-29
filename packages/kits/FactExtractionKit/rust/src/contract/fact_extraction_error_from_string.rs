use super::FactExtractionError;

impl From<String> for FactExtractionError {
    fn from(message: String) -> Self { Self::InferenceFailed(message) }
}
