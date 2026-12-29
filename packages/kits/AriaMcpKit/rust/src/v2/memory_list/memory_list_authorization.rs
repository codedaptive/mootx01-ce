//! `MemoryListAuthorization`: the binding a memory list cursor never crosses.

/// The caller and policy binding that a cursor may never cross.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryListAuthorization {
    pub caller_binding: String,
    pub context_id: String,
    pub policy_version: String,
}
