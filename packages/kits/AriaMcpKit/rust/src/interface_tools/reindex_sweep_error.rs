//! `ReindexSweepError`: why the reindex sweep (`queue_unqueued_encode_owed`
//! and the runners behind it) failed, with a not-open error kept typed for
//! callers.
use genius_locus_kit::handle::EstateUuid;
use genius_locus_kit::{GeniusLocusKitError, VerbDispatchError};

use super::describe_verb_dispatch_error::describe_verb_dispatch_error;

/// The failure of one reindex sweep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReindexSweepError {
    /// The estate was not open (closed, never opened, or mid-close) when the
    /// sweep, the Merkle rollup or the fact pass reached it.
    EstateNotOpen { estate_uuid: EstateUuid },
    /// Every other failure, carrying the text the sweep reports for it.
    Failed(String),
}

impl ReindexSweepError {
    /// A verb error of the sweep: `EstateNotOpen` stays typed; anything else
    /// is `Failed` with its ARIA-boundary text.
    pub(super) fn from_verb(error: VerbDispatchError) -> Self {
        match error {
            VerbDispatchError::EstateNotOpen { estate_uuid } => Self::EstateNotOpen { estate_uuid },
            other => Self::Failed(describe_verb_dispatch_error(&other)),
        }
    }

    /// A GLK error of the sweep: `EstateNotOpen` stays typed; anything else
    /// is `Failed` with `context` and the error's `{:?}` text.
    pub(super) fn from_glk(context: &str, error: GeniusLocusKitError) -> Self {
        match error {
            GeniusLocusKitError::EstateNotOpen { estate_uuid } => Self::EstateNotOpen { estate_uuid },
            other => Self::Failed(format!("{context}: {other:?}")),
        }
    }

    /// A poisoned coordinator lock; the lock error itself is not reported.
    pub(super) fn lock_poisoned<E>(_: E) -> Self {
        Self::Failed("reindex: coordinator lock poisoned".to_string())
    }
}

impl std::fmt::Display for ReindexSweepError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // The ARIA-boundary text of the verb error it came from, so a
            // caller printing the error prints what it printed for the verb.
            Self::EstateNotOpen { estate_uuid } => f.write_str(&describe_verb_dispatch_error(
                &VerbDispatchError::EstateNotOpen { estate_uuid: *estate_uuid },
            )),
            Self::Failed(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for ReindexSweepError {}

#[cfg(test)]
#[path = "reindex_sweep_error_tests.rs"]
mod tests;
