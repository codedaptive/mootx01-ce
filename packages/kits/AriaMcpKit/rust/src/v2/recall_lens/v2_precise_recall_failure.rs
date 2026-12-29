//! Why a direct recall runner returned no data.
use crate::v2::codec::V2InvalidArgument;

#[derive(Debug, Clone, PartialEq)]
pub enum V2PreciseRecallFailure {
    /// Runner validation is a non-retryable invalid_argument tool refusal.
    /// Malformed selected input returns a decoder error before this runner.
    Invalid(V2InvalidArgument),
    Unavailable,
}
