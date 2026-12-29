//! `MemoryListError`: a refusal of the memory list service.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryListError {
    pub code: &'static str,
    pub path: Option<String>,
    pub message: String,
    pub retryable: bool,
}
