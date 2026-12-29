//! The § 12.5 gate verdict a dream-sink candidate carries.

/// Whether a candidate passed the § 12.5 gate (confidence, co-recall count,
/// duplicate check) in the dreaming daemon. Only `Passed` is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DreamGateVerdict {
    Passed,
    NotPassed,
}
