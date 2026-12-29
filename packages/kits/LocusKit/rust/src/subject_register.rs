//! The AI-facing register contract as a testable artifact.
//! Every subject producer validates its output here before writing, so
//! the register is enforced by ONE shared gate. Checks are deliberately
//! DETERMINISTIC and shallow: length cap, single-line, trimmed, and a
//! small narrative-frame prefix lint — deeper register qualities are
//! producer guidance, not machine-checkable. Conformance vectors pin the
//! verdicts; model OUTPUT TEXT is never pinned (two models never match
//! bytes, so provenance labeling carries the truth of origin).

mod narrative_frame_prefixes;
mod subject_violation;
#[cfg(test)]
mod tests;
mod violations;

pub use self::narrative_frame_prefixes::NARRATIVE_FRAME_PREFIXES;
pub use self::subject_violation::SubjectViolation;
pub use self::violations::violations;
