//! commands/models/fetch_error.rs — why a fetch stopped, and its conversion from a reason.

/// Why a fetch stopped: the reason line, and the HTTP status of an answer
/// other than 200 when the server gave one (nil for every other refusal).
/// The required-model step reads a 404 as a release tag (or its asset) the
/// repository does not carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchError {
    pub reason: String,
    pub http_status: Option<u16>,
}

impl From<String> for FetchError {
    fn from(reason: String) -> Self { Self { reason, http_status: None } }
}
