/// Structured `-32602` data required for malformed v2 arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2InvalidArgument {
    /// `data.code`: `invalid_argument` unless a check names its own code
    /// (`conflicting_arguments` for a mutually exclusive group).
    pub code: String,
    pub path: String,
    pub message: String,
    pub allowed: Option<Vec<String>>,
    pub correction: Option<String>,
}
