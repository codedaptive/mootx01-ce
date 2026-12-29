#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateDiagnosticsFailure {
    pub code: &'static str,
    pub message: String,
    pub retryable: bool,
}
