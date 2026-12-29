//! `V2StorageRefusal`: a storage failure that reaches the wire with its class's code.

/// A storage failure that reaches the wire with its class's code and a fixed
/// text, never its reason: write contention (`storage_busy`, retryable) or an
/// unavailable backend (`storage_unavailable`). Only classes that name no
/// path, id or row qualify; a missing row, a duplicate key or a malformed
/// query would tell the caller what the estate holds and stays
/// `mobility_unavailable`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2StorageRefusal { pub code: &'static str, pub message: String, pub retryable: bool }
