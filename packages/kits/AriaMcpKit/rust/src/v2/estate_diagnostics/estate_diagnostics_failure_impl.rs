use super::EstateDiagnosticsFailure;

impl EstateDiagnosticsFailure {
    pub fn operational(code: &'static str, message: impl Into<String>, retryable: bool) -> Self {
        Self { code, message: message.into(), retryable }
    }
}
