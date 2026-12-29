// verb_error_display.rs: the text of `VerbError`. Every variant renders exactly as
// Swift's `VerbError.description` (Sources/GeniusLocusKit/Verbs/VerbError.swift). Row ids
// are `String` in both ports, and Swift prints its `Int` belief states in decimal, as `{}` does.

use std::fmt;

use locus_kit::drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL;

use crate::VerbError;

impl fmt::Display for VerbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnderlyingEstateFailure { verb, reason } => {
                write!(f, "verb '{verb}' failed in underlying estate: {reason}")
            }
            Self::UnderlyingStorageFailure { verb, class: _, reason } => {
                write!(f, "verb '{verb}' failed in underlying estate: {reason}")
            }
            Self::DisciplineViolation { verb, from, to, reason } => write!(
                f,
                "verb '{verb}' failed in underlying estate: discipline violation ({from}\u{2192}{to}): {reason}"
            ),
            Self::NotSupportedByEstate { verb } => {
                write!(f, "verb '{verb}' is not yet supported by the underlying estate")
            }
            Self::RejectedByLexicon { verb, noun } => write!(
                f,
                "verb '{verb}' is not accepted on noun '{noun}' by the AriaLexiconLib §7.2 acceptance matrix"
            ),
            Self::EmptyReanchor { row_id } => {
                write!(f, "reanchor on row '{row_id}' supplied none of toRoom, toWing, or toLattice")
            }
            Self::ExpungeNotConfirmed { row_id } => {
                write!(f, "expunge on row '{row_id}' requires confirmation=true")
            }
            Self::CrossKitVectorDeleteFailed { row_id, reason } => write!(
                f,
                "expunge on row '{row_id}' succeeded in storage but cross-kit vector delete failed: {reason}"
            ),
            Self::EverAcceptedRefused { verb } => {
                write!(f, "verb '{verb}' refused by the estate: {EVER_ACCEPTED_EXPUNGE_REFUSAL}")
            }
        }
    }
}
