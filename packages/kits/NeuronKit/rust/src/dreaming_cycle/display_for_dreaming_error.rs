// dreaming_cycle/display_for_dreaming_error.rs
//
// `Display` for `DreamingError`.

use super::DreamingError;

impl std::fmt::Display for DreamingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OperationFailed(message) => f.write_str(message),
            Self::CoordinatorPoisoned => f.write_str("coordinator lock poisoned"),
        }
    }
}
