/// A failure of a substrate operation behind the `RecipeSubstrate` seam
/// (derive / capture / benchmark / recall). Substrate-agnostic: the live
/// adapter maps the underlying GLK / estate error into `operation` +
/// `detail`; the deterministic test fake never errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubstrateError {
    /// The seam operation that failed (e.g. "derive_branch", "capture",
    /// "benchmark", "recall").
    pub operation: String,
    /// Textual cause from the underlying substrate error.
    pub detail: String,
}

impl SubstrateError {
    /// Construct a substrate error from an operation name and any displayable
    /// underlying cause.
    pub fn new(operation: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            operation: operation.into(),
            detail: detail.into(),
        }
    }
}
