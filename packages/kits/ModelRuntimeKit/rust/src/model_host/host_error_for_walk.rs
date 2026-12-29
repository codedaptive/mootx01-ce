use super::{ModelHostError, WalkFailure};

pub fn host_error_for_walk<E: std::fmt::Display>(failure: WalkFailure<E>, refused: impl FnOnce(String) -> ModelHostError) -> ModelHostError {
    match failure {
        WalkFailure::Refused(reason) => refused(reason),
        WalkFailure::NoRung(reasons) => ModelHostError::Failed(reasons),
        WalkFailure::Failed(error) => ModelHostError::Failed(error.to_string()),
    }
}
