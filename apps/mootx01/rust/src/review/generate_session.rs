//! `generate_session`: the review engine's public entry point, the
//! parity-vector path over `generate_session_with_state`.

use std::collections::BTreeSet;

use super::{build_obj, generate_session_with_state, DrawerInput, ReviewKind};

/// Generate a deterministic review session as a canonical JSON Value.
///
/// Inputs must be provided explicitly — this function never calls time, random,
/// or any other non-deterministic source. The same inputs always produce the same
/// output, which is the foundation of Swift/Rust parity testing.
///
/// - `kind`: session kind (morning / endOfDay / weekly)
/// - `drawers`: ALL drawers from the estate (tombstoned ones are filtered here)
/// - `now`: explicit current timestamp as ISO8601 string (e.g. "2026-08-23T09:00:00.000Z")
///
/// Returns a `serde_json::Value` whose keys are sorted (BTreeMap-backed) for
/// byte-identical canonical output.
///
/// Delegates to `generate_session_with_state` with no applied or reversed
/// actions and `completionStatus` `{"state":"inProgress"}`: the parity-vector path.
pub fn generate_session(
    kind: ReviewKind,
    drawers: &[DrawerInput],
    now: &str,
) -> serde_json::Value {
    generate_session_with_state(
        kind,
        drawers,
        now,
        &BTreeSet::new(),
        &BTreeSet::new(),
        build_obj([("state", serde_json::Value::String("inProgress".to_string()))]),
    )
}

#[cfg(test)]
#[path = "generate_session_tests.rs"]
mod tests;
