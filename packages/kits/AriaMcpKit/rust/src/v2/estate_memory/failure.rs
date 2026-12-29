use crate::v2::core_memory::V2MemoryFailure;

pub(super) fn failure(code: &str, message: &str) -> V2MemoryFailure { V2MemoryFailure { code: code.to_owned(), message: message.to_owned(), retryable: false, recovery: None } }
