/// The shared reason text for a disqualified plan (C-13). Both ports build this
/// exact string from the same lost-concept list, so a disqualification reads the
/// same in either port.
pub fn disqualification_reason(lost_concepts: &[String]) -> String {
    format!(
        "silentConceptLoss: lost {} concept(s): {}",
        lost_concepts.len(),
        lost_concepts.join(", ")
    )
}
