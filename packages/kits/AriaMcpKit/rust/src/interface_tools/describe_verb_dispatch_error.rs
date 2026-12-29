//! `describe_verb_dispatch_error`: the ARIA-boundary text of a verb dispatch error.
use genius_locus_kit::VerbDispatchError;
use uuid::Uuid;

use super::describe_verb_error::describe_verb_error;

/// Produce a user-facing string for a `VerbDispatchError` at the ARIA boundary.
///
/// For illegal-state-transition gate rejections, returns an actionable message
/// from the per-state/verb message table in `describe_gate_rejection`.
/// An estate-format refusal returns GeniusLocusKit's `EstateFormatError` text
/// unchanged (the text Swift's `EstateFormatError.description` gives).
/// For all other errors, returns the `{verb} failed: {reason}` form. No
/// internal Rust type names (BasisViolation, IllegalTransition,
/// UnderlyingEstateFailure) appear in the output.
///
/// Called from `ReindexSweepError` (the reindex sweep's error) and the v2
/// contradiction proposal path (`v2/contradictions.rs`), each of which turns a
/// `VerbDispatchError` into caller-facing text.
pub(crate) fn describe_verb_dispatch_error(e: &VerbDispatchError) -> String {
    match e {
        VerbDispatchError::EstateNotOpen { estate_uuid } => {
            // estate_uuid is [u8; 16] — format via Uuid::from_bytes to produce a
            // canonical UUID string instead of a raw byte-array debug dump.
            format!("the addressed estate ({}) is not open; open it before issuing verbs",
                Uuid::from_bytes(*estate_uuid))
        }
        VerbDispatchError::EstateQuiesced { estate_uuid } => {
            // Quiesced estates reject all verb calls. The admin plane (moot_quiesce_estate)
            // must not be followed by additional verb calls on the same estate; the caller
            // should drain and close before issuing any further operations.
            format!("the addressed estate ({}) is quiesced and not accepting new work; drain and close it before reuse",
                Uuid::from_bytes(*estate_uuid))
        }
        // `RecallLaneUnavailable { lane }`: GLK raises it only for CorpusOnly +
        // FailClosed, with lane Corpus, when no Corpus is registered for the
        // estate (a VectorStore alone does not serve CorpusOnly). Its Display
        // is Swift's text `recall lane '<raw>' is not
        // available in this version`, passed through unchanged.
        e @ VerbDispatchError::RecallLaneUnavailable { .. } => e.to_string(),
        VerbDispatchError::SourceDrawerNotFound { drawer_id } => {
            // source_id must name a drawer that exists in this estate, because
            // the filed fact inherits that drawer's sensitivity. Naming a
            // missing drawer is rejected rather than filed at the Normal
            // default, which would over-disclose.
            format!(
                "source_id '{drawer_id}' names no drawer in this estate; \
                 omit source_id to file an unanchored fact"
            )
        }
        VerbDispatchError::FactNotProvisional { fact_id } => {
            // Only a provisional extracted fact has a review pending
            // (contract 2.0.0 C17); nothing was written.
            format!("fact '{fact_id}' is not provisional, so it has no review to accept or decline")
        }
        VerbDispatchError::EstateFormat(format_error) => format_error.to_string(),
        VerbDispatchError::Verb(ve) => describe_verb_error(ve),
    }
}

#[cfg(test)]
#[path = "describe_verb_dispatch_error_tests.rs"]
mod tests;
