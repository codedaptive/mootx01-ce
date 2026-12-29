#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CognitionCatalogFailure {
    pub code: &'static str,
    pub message: &'static str,
    pub retryable: bool,
}
