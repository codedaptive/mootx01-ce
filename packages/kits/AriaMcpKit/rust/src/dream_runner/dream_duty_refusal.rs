//! dream_duty_refusal.rs — the terminal refusal of a `mootx01 dream` duty stamp.
//!
//! Carries the duty kind whose stamp was refused with the GeniusLocusKit error
//! that refused it, so the run's error line names the duty.

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;

/// A dream run stopped because `kind`'s duty stamp was refused with `error`.
///
/// Its `Display` is the line mootx01's Swift `DreamDutyRefusal` prints after
/// its "mootx01 dream: " prefix: `"<wire name> duty refused: <error>"`.
#[derive(Debug, Clone, PartialEq)]
pub struct DreamDutyRefusal {
    pub kind: DutyKind,
    pub error: GeniusLocusKitError,
}

impl std::fmt::Display for DreamDutyRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} duty refused: {}", self.kind.wire_name(), self.error)
    }
}

#[cfg(test)]
#[path = "dream_duty_refusal_tests.rs"]
mod tests;
