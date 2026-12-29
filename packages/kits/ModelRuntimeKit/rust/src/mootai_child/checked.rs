use crate::protocol::{runtime_failure_named, WorkerResponse};
use super::MootAIFailure;

/// A response's error as the caller's failure; the response when it has none.
/// A `RuntimeFailure` the child names is that failure (an unknown name is
/// `MalformedResponse`); every other error is `Answered` with its wire code
/// and text, for each kit's client to map.
pub(super) fn checked(response: WorkerResponse) -> Result<WorkerResponse, MootAIFailure> {
    let Some(error) = response.error.clone() else { return Ok(response) };
    if let Some(name) = &response.runtime_failure {
        return Err(match runtime_failure_named(name) {
            Some(failure) => MootAIFailure::Runtime(failure),
            None => MootAIFailure::MalformedResponse("mootai named an unknown runtime failure".into()),
        });
    }
    Err(MootAIFailure::Answered { code: response.error_code, message: error })
}
