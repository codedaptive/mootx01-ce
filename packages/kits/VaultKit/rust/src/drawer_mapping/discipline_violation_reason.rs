use genius_locus_kit::{coordinator::VerbDispatchError, verbs::VerbError};

/// Return the typed discipline refusal's reason, never classifying display text.
pub(crate) fn discipline_violation_reason(error: &VerbDispatchError) -> Option<&str> {
    match error {
        VerbDispatchError::Verb(VerbError::DisciplineViolation { reason, .. }) => Some(reason),
        _ => None,
    }
}
