//! Why one fact-extraction (signal 14) cycle call failed, typed so `dream`
//! can pass an HLC refusal up as its own error, as Swift's
//! `payModelBatches` does, and so `dream`, `drain` and the resident's fact
//! worker can tell a closed estate (and which one) from a failure.

use genius_locus_kit::handle::EstateUuid;
use genius_locus_kit::GeniusLocusKitError;

/// The failure of one call of a `TypedFactExtractionCycle`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactExtractionCycleError {
    /// GeniusLocusKit's HLC refused a fact-extraction duty stamp.
    /// Raised only by the duty-queue calls: `enqueue_duty`, `claim_duty`
    /// and `commit_duty`.
    CounterExhausted,
    /// The estate was not open: closed, never opened, or mid-close
    /// (GeniusLocusKit's `EstateNotOpen`, GENIUSLOCUSKIT_SPEC B-2), with the
    /// estate it names and Swift's step label: "fact extraction cycle" for
    /// every call of the cycle, its own preference read included, and
    /// "fact-extraction preference read" only when built for the dream's own
    /// preference read (`from_preference_read`).
    EstateNotOpen { estate_uuid: EstateUuid, step: &'static str },
    /// Every other failure, carrying the text its Display form reports for it.
    Failed(String),
}

impl FactExtractionCycleError {
    /// The error of a GeniusLocusKit call: an HLC refusal and a closed estate
    /// stay typed, the closed estate with the step "fact extraction cycle"
    /// (Swift DreamCommand+FactExtractionBatch.swift:37); anything else is
    /// `Failed` with its `{:?}` text.
    pub(crate) fn from_glk(error: GeniusLocusKitError) -> Self {
        match error {
            GeniusLocusKitError::CounterExhausted => Self::CounterExhausted,
            GeniusLocusKitError::EstateNotOpen { estate_uuid } => {
                Self::EstateNotOpen { estate_uuid, step: "fact extraction cycle" }
            }
            other => Self::failed(other),
        }
    }

    /// The error of the dream's own fact-extraction preference read, the verb
    /// call `pay_model_batches` makes before the batch: its `EstateNotOpen`
    /// stays typed with the same UUID and the step
    /// "fact-extraction preference read" (Swift
    /// DreamCommand+PayModelBatches.swift:61); anything else is `Failed`.
    pub(crate) fn from_preference_read(error: genius_locus_kit::VerbDispatchError) -> Self {
        match error {
            genius_locus_kit::VerbDispatchError::EstateNotOpen { estate_uuid } => {
                Self::EstateNotOpen { estate_uuid, step: "fact-extraction preference read" }
            }
            other => Self::failed(other),
        }
    }

    /// The error of the cycle's own per-call fact-extraction preference read:
    /// a closed estate gets the cycle's step, "fact extraction cycle", with the
    /// same UUID, as Swift's batch labels it
    /// (DreamCommand+FactExtractionBatch.swift:37); anything else is `Failed`.
    pub(crate) fn from_cycle_preference_read(error: genius_locus_kit::VerbDispatchError) -> Self {
        match error {
            genius_locus_kit::VerbDispatchError::EstateNotOpen { estate_uuid } => {
                Self::EstateNotOpen { estate_uuid, step: "fact extraction cycle" }
            }
            other => Self::failed(other),
        }
    }

    /// Any other cycle failure, as its `{:?}` text.
    pub(crate) fn failed(error: impl std::fmt::Debug) -> Self {
        Self::Failed(format!("{error:?}"))
    }

    /// A poisoned coordinator lock.
    pub(crate) fn lock_poisoned(error: impl std::fmt::Display) -> Self {
        Self::Failed(format!("coordinator lock poisoned: {error}"))
    }
}

impl std::fmt::Display for FactExtractionCycleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // The `{:?}` text of GeniusLocusKitError::CounterExhausted, so its
            // Display form reports a refusal as that text.
            Self::CounterExhausted => f.write_str("CounterExhausted"),
            // The `{:?}` text of GeniusLocusKit's EstateNotOpen for its UUID,
            // without the step, so its Display form reports a closed estate as
            // that text.
            Self::EstateNotOpen { estate_uuid, .. } => {
                write!(f, "{:?}", GeniusLocusKitError::EstateNotOpen { estate_uuid: *estate_uuid })
            }
            Self::Failed(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for FactExtractionCycleError {}
