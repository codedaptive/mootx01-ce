/// Error variants the authority or service can produce.  `InvalidArgument`
/// maps to JSON-RPC -32602 (never a refusal envelope); `Unavailable` and
/// `OutcomeUnverified` map to operational refusal envelopes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2DreamAuthorityError {
    Unavailable,
    /// Caller-supplied argument is structurally valid but semantically out of
    /// range (e.g. `now` more than 24 hours in the future).  The service
    /// converts this to a thrown -32602 error so destructive paths are never
    /// reached with an out-of-range clock.
    InvalidArgument(String),
}
