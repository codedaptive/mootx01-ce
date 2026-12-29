use super::CognitionCatalogFailure;

impl CognitionCatalogFailure {
    pub(super) fn estate_unavailable() -> Self {
        Self {
            code: "estate_unavailable",
            message: "The requested estate is not available to this caller.",
            retryable: false,
        }
    }
}
