//! `ReferenceExpansionError`: why a reference expansion was refused.

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ReferenceExpansionError {
    pub code: String,
    pub message: String,
    pub attempted_bytes: usize,
    pub max_bytes: usize,
    pub max_ratio: usize,
}
