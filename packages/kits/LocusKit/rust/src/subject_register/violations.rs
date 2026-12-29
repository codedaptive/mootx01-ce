use super::{SubjectViolation, NARRATIVE_FRAME_PREFIXES};
use crate::drawer_store::{subject_length, SUBJECT_LENGTH_CONTRACT};

/// Validate a candidate subject against the register contract.
/// Empty vec = admissible.
pub fn violations(subject: &str) -> Vec<SubjectViolation> {
    let mut out = Vec::new();
    let trimmed = subject.trim();
    if trimmed.is_empty() {
        // Empty dominates: nothing else is meaningful on "".
        return vec![SubjectViolation::Empty];
    }
    if subject != trimmed {
        out.push(SubjectViolation::Untrimmed);
    }
    if subject.contains('\n') || subject.contains('\r') {
        out.push(SubjectViolation::Multiline);
    }
    let n = subject_length(subject);
    if n > SUBJECT_LENGTH_CONTRACT {
        out.push(SubjectViolation::TooLong(n));
    }
    let lowered = trimmed.to_lowercase();
    for prefix in NARRATIVE_FRAME_PREFIXES {
        if lowered.starts_with(prefix) {
            out.push(SubjectViolation::NarrativeFrame(prefix));
            break;
        }
    }
    out
}
