//! The typed fact-extraction cycle: the cycle the fact worker pays each batch
//! through, after signal 14 enqueues the duty. `dream` reads its error to tell
//! an HLC refusal or a closed estate (`EstateNotOpen`) from any other failure,
//! as Swift's `payModelBatches` does; the resident's fact worker and `drain`'s
//! settle cycle read it to tell a closed estate from a failure.

use std::sync::Arc;

use super::FactExtractionCycleError;

/// One call pays one fact-extraction batch and returns the sources settled.
pub type TypedFactExtractionCycle =
    Arc<dyn Fn() -> Result<i64, FactExtractionCycleError> + Send + Sync>;
