//! commands/drain_fact_settle_line.rs — the line `drain` prints for one call of
//! its fact-extraction settle cycle, and whether that call found the estate
//! closed. Swift's settle loop (DrainCommand+settle.swift) labels the step
//! "\(kind.rawValue) settle", so the closed-estate line here names the same step.

use aria_mcp::runtime::FactExtractionCycleError;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;

use crate::commands::closed_estate_line::closed_estate_line;

/// The stderr line for `outcome`, and `true` when the estate was not open:
/// then the line is the closed-estate line and drain skips the steps that
/// need the estate. Any other failure is a warning, and drain goes on.
pub(crate) fn drain_fact_settle_line(outcome: Result<i64, FactExtractionCycleError>) -> (String, bool) {
    match outcome {
        Ok(settled) => (format!("mootx01 drain: fact extraction — {settled} source(s) settled"), false),
        // The error's own `step` is dream's stage label; drain names its settle step as Swift's drain does.
        Err(FactExtractionCycleError::EstateNotOpen { estate_uuid, .. }) => {
            let step = format!("{} settle", DutyKind::FactExtraction.wire_name());
            let error = GeniusLocusKitError::EstateNotOpen { estate_uuid };
            // closed_estate_line answers `Some` for every `EstateNotOpen`; the
            // fallback is its error's own text, never reached.
            let line = closed_estate_line("drain", &step, &error).unwrap_or_else(|| error.to_string());
            (line, true)
        }
        Err(error) => (format!("mootx01 drain warning: fact extraction settle error: {error} — continuing"), false),
    }
}

#[cfg(test)]
#[path = "drain_fact_settle_line_tests.rs"]
mod tests;
