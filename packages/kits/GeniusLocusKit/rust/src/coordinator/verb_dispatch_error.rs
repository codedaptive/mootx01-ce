//! `VerbDispatchError`: The outcome of a verb dispatch, over three error domains: the estate lookup
//! failing before the verb body runs, the estate format check refusing the estate, and the verb body
//! failing with `VerbError`.

use super::*;
use crate::estate_format::EstateFormatError;

/// The outcome of a verb dispatch, over three error domains: the estate lookup
/// failing before the verb body runs, the estate format check refusing the
/// estate, and the verb body failing with `VerbError`.
/// The union leaves the `VerbError` enum itself unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerbDispatchError {
    /// The addressed estate was not open.
    EstateNotOpen { estate_uuid: EstateUuid },
    /// The addressed estate is quiesced or draining and not accepting new work
    /// Raised by the
    /// `estate_for_verb` gate before any registry or row lookup.
    EstateQuiesced { estate_uuid: EstateUuid },
    /// A requested recall lane is not available and the caller forbade the
    /// degraded fallback. In this kit, raised only when a `CorpusOnly` recall
    /// under the `FailClosed` policy finds no Corpus registered
    /// for this estate, carrying `RecallLane::Corpus`, instead of silently
    /// degrading to locus-only hits the caller did not request. A failed
    /// storage read is `Verb(UnderlyingStorageFailure)`, never this.
    RecallLaneUnavailable { lane: crate::recall::RecallLane },
    /// A verb-surface failure (boundary guard, underlying estate failure,
    /// or not-supported).
    Verb(VerbError),
    /// `add_kg_fact` was given a non-empty `source_drawer_id` that names no
    /// drawer in the addressed estate. A fact inherits its source drawer's
    /// sensitivity and provenance, so an unresolvable anchor would file at
    /// the Normal default and silently disclose material the source drawer
    /// restricts.
    SourceDrawerNotFound { drawer_id: String },
    /// `accept_kg_fact` or `decline_kg_fact` named a fact that is not
    /// provisional (contract 2.0.0 C17): a manually filed fact, one already
    /// accepted, or one stored before review existed. Nothing was written.
    FactNotProvisional { fact_id: String },
    /// The estate's format stamp is not the current one, or could not be read.
    /// Raised by `end_of_day_tournament` before any trace drain or write.
    EstateFormat(EstateFormatError),
}

impl From<EstateFormatError> for VerbDispatchError {
    fn from(e: EstateFormatError) -> Self {
        VerbDispatchError::EstateFormat(e)
    }
}

impl From<VerbError> for VerbDispatchError {
    fn from(e: VerbError) -> Self {
        VerbDispatchError::Verb(e)
    }
}
