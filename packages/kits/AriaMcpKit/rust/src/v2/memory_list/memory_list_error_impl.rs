//! The constructors of `MemoryListError`.

use super::MemoryListError;

impl MemoryListError {
    pub fn invalid(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: "invalid_argument",
            path: Some(path.into()),
            message: message.into(),
            retryable: false,
        }
    }

    pub fn inventory_too_large(message: impl Into<String>) -> Self {
        Self {
            code: "inventory_too_large",
            path: None,
            message: message.into(),
            retryable: true,
        }
    }

    pub fn operational(code: &'static str, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code,
            path: None,
            message: message.into(),
            retryable,
        }
    }
}
