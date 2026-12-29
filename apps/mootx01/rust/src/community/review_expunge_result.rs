//! `review_expunge_result`: a GeniusLocusKit expunge result as the review
//! reads it.

use genius_locus_kit::{ExpungeVerbOutcome, VerbDispatchError, VerbError};

use super::review::{ReviewExpungeError, ReviewExpungeOutcome};

/// Copies the outcome's four fields. The ever-accepted refusal is classified
/// by its typed case, never by its text; every other error keeps
/// GeniusLocusKit's `Display` text.
pub(crate) fn review_expunge_result(
    result: Result<ExpungeVerbOutcome, VerbDispatchError>,
) -> Result<ReviewExpungeOutcome, ReviewExpungeError> {
    match result {
        Ok(outcome) => Ok(ReviewExpungeOutcome {
            tombstoned_count: outcome.tombstoned_count,
            refused_sibling_ids: outcome.refused_sibling_ids,
            skipped_above_unlock: outcome.skipped_above_unlock,
            skipped_not_exportable: outcome.skipped_not_exportable,
        }),
        Err(VerbDispatchError::Verb(VerbError::EverAcceptedRefused { .. })) => {
            Err(ReviewExpungeError::EverAcceptedRefused)
        }
        Err(other) => Err(ReviewExpungeError::Other(other.to_string())),
    }
}

#[cfg(test)] #[path = "review_expunge_result_tests.rs"] mod tests;
