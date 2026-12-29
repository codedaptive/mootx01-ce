//! commands/dream_error_line.rs — the stderr line `mootx01 dream` prints for an Err from the dreaming cycle.
//! A `DutyRefused` prints as itself (`mootx01 dream: <duty> duty refused: <cause>`), an `EstateNotOpen` prints
//! Swift's closed-estate line naming the step that met it, as Swift does; an `EstateOpen` (the open failed) or an
//! `AfterOpen` (the manifest refresh after the open failed) prints Swift's fatal open/wiring line
//! (DreamCommand.swift); any other `DreamRunError` prints as a cycle error.

use aria_mcp::dream_runner::DreamRunError;
use genius_locus_kit::GeniusLocusKitError;

use crate::commands::closed_estate_line::closed_estate_line;

/// The stderr line for the runner's `error`.
pub(crate) fn dream_error_line(error: &DreamRunError) -> String {
    match error {
        DreamRunError::DutyRefused(refusal) => format!("mootx01 dream: {refusal}"),
        DreamRunError::EstateNotOpen { estate_uuid, step } => {
            let closed = GeniusLocusKitError::EstateNotOpen { estate_uuid: *estate_uuid };
            // closed_estate_line answers `Some` for every `EstateNotOpen`; the
            // fallback is its error's own text, never reached.
            closed_estate_line("dream", step, &closed).unwrap_or_else(|| closed.to_string())
        }
        DreamRunError::EstateOpen(cause) | DreamRunError::AfterOpen(cause) => {
            format!("mootx01 dream fatal: estate open/wiring failed: {cause}")
        }
        _ => format!("mootx01 dream: cycle error: {error}"),
    }
}

#[cfg(test)]
#[path = "dream_error_line_tests.rs"]
mod tests;
