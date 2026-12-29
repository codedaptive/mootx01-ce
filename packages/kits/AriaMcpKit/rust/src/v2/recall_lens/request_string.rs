//! A required string argument of a decoded request, or its missing-argument refusal.
use super::missing_recall_argument::missing_recall_argument;
use super::{V2PreciseRecallFailure, V2RecallLensRequest};

pub(super) fn request_string<'a>(
    request: &'a V2RecallLensRequest,
    key: &str,
) -> Result<&'a str, V2PreciseRecallFailure> {
    request.optional_string(key).ok_or_else(|| {
        V2PreciseRecallFailure::Invalid(missing_recall_argument(key))
    })
}
