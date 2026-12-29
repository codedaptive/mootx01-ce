//! dream_run_error.rs — why one `mootx01 dream` run ended without a result.

use genius_locus_kit::handle::EstateUuid;
use genius_locus_kit::GeniusLocusKitError;

use super::dream_duty_refusal::DreamDutyRefusal;

/// The failure of `run_one_dreaming_cycle_with_after_open` and `pay_model_batches`.
///
/// `DutyRefused` is the HLC refusing a duty stamp, from the six-kind
/// duty pass, the lattice payment or the fact-extraction batch. A caller tells
/// a refusal apart by matching on this variant. `EstateNotOpen` is GeniusLocusKit's
/// `EstateNotOpen` (GENIUSLOCUSKIT_SPEC B-2) from the dreaming policy read, any
/// REM reader, the fact-extraction preference read or any of those three, kept typed with the
/// step that met it so the caller can print Swift's closed-estate line
/// (`✗ <step> failed: <cause>`). The after-open step runs first, then the
/// REM cycles; every error ends the run with no later step.
#[derive(Debug, Clone, PartialEq)]
pub enum DreamRunError {
    /// The estate could not be opened; carries the registry's error text.
    EstateOpen(String),
    /// The caller's after-open step failed; carries its error text. No REM
    /// step runs.
    AfterOpen(String),
    /// The dream's estate was not open (closed, never opened, or mid-close)
    /// when the dreaming policy read, a REM reader, a duty, the lattice scorer
    /// activation or a batch call reached it; no later step runs.
    /// `step` is Swift's stage label for the call that met the closed estate:
    /// "policy restore" (the dreaming policy read), "dreaming cycle", a duty
    /// pass label (`dream_duty_step`), "lattice score", "fact extraction cycle"
    /// or "fact-extraction preference read".
    EstateNotOpen { estate_uuid: EstateUuid, step: &'static str },
    /// The dreaming coordinator lock is poisoned; carries the lock error text.
    CoordinatorLockPoisoned(String),
    /// The fact-extraction preference read failed other than by a closed
    /// estate; carries its error text. No later step runs.
    FactExtractionPreferenceRead(String),
    /// A duty stamp was refused; no later step runs.
    DutyRefused(DreamDutyRefusal),
    /// The configured lattice scorer could not be activated, and the estate
    /// was still open (a closed estate is `EstateNotOpen`).
    LatticeScorerActivation(String),
    /// The lattice-score enqueue or drain failed other than by a refusal.
    LatticeDuty(GeniusLocusKitError),
}

impl std::fmt::Display for DreamRunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EstateOpen(text) => write!(f, "dream: estate open failed: {text}"),
            Self::AfterOpen(text) => write!(f, "dream: after-open step failed: {text}"),
            Self::EstateNotOpen { estate_uuid, step } => write!(
                f,
                "dream: {step} failed: estate not open: {}",
                uuid::Uuid::from_bytes(*estate_uuid).hyphenated()
            ),
            Self::CoordinatorLockPoisoned(text) => write!(f, "dream: coordinator lock poisoned: {text}"),
            Self::FactExtractionPreferenceRead(text) => {
                write!(f, "dream: fact-extraction preference read failed: {text}")
            }
            Self::DutyRefused(refusal) => write!(f, "{refusal}"),
            Self::LatticeScorerActivation(text) => write!(f, "dream: lattice scorer activation failed: {text}"),
            Self::LatticeDuty(error) => write!(f, "dream: lattice-score duty failed: {error}"),
        }
    }
}

impl std::error::Error for DreamRunError {}

#[cfg(test)]
#[path = "dream_run_error_tests.rs"]
mod tests;
