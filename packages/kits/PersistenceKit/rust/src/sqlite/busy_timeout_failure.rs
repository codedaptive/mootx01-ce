use crate::StorageError;

pub(super) fn busy_timeout_failure(e: impl std::fmt::Display) -> StorageError {
    StorageError::BackendError {
        underlying: format!("sqlite open: busy timeout: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_timeout_failure_text() {
        assert_eq!(
            busy_timeout_failure("database is locked"),
            StorageError::BackendError {
                underlying: "sqlite open: busy timeout: database is locked".to_string(),
            }
        );
    }
}
