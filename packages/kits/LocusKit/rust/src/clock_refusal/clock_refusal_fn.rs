use persistence_kit::error::StorageError;
use substrate_types::hlc::HLCError;

use super::CLOCK_EXHAUSTED_REFUSAL;

/// The storage refusal for a clock that cannot draw a stamp: a
/// `StorageError::ConstraintViolation` carrying [`CLOCK_EXHAUSTED_REFUSAL`].
/// Per S-694 the refusal is a constraint violation for this milestone, and the
/// Swift CloudKit pull loop counts it as a conflict and does not retry it. A distinct
/// PersistenceKit variant replaces it in a later set; this helper is the one
/// line to change then.
pub(crate) fn clock_refusal(_: HLCError) -> StorageError {
    StorageError::ConstraintViolation { detail: CLOCK_EXHAUSTED_REFUSAL.to_string() }
}
