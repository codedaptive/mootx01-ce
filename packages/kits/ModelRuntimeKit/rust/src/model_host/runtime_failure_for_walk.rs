use crate::RuntimeFailure;
use super::WalkFailure;

pub fn runtime_failure_for_walk<E>(failure: WalkFailure<E>, failed: impl FnOnce(E) -> RuntimeFailure) -> RuntimeFailure {
    match failure {
        WalkFailure::Refused(_) => RuntimeFailure::ResourceDenied,
        WalkFailure::NoRung(_) => RuntimeFailure::UnavailableBackend,
        WalkFailure::Failed(error) => failed(error),
    }
}
