//! Why a recall-lens service call returned no result.
use crate::v2::codec::V2InvalidArgument;

use super::V2RecallLensOperation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2RecallLensError {
    Unavailable,
    OutcomeUnverified(V2RecallLensOperation),
    /// Validation failed in the lower runner after request decode and admission.
    /// The selected surface renders it as an invalid_argument tool refusal.
    InvalidArgument(V2InvalidArgument),
}
