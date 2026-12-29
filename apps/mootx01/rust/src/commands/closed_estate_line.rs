//! commands/closed_estate_line.rs — the line a command prints when a GLK step
//! fails because the estate's handle is no longer in the kit's registry (the
//! estate closed under the command). The Swift twin is
//! `Sources/mootx01/Commands/ClosedEstateLine.swift`, with identical text.

use genius_locus_kit::GeniusLocusKitError;

/// The closed-estate line for `error` raised by `step` of `mootx01 <command>`,
/// or `None` when `error` is anything but `EstateNotOpen`: those keep their
/// caller's own warning.
pub(crate) fn closed_estate_line(command: &str, step: &str, error: &GeniusLocusKitError) -> Option<String> {
    match error {
        GeniusLocusKitError::EstateNotOpen { .. } => Some(format!(
            "mootx01 {command}: \u{2717} {step} failed: {error} \u{2014} run `mootx01 {command}` to retry"
        )),
        _ => None,
    }
}

#[cfg(test)]
#[path = "closed_estate_line_tests.rs"]
mod tests;
