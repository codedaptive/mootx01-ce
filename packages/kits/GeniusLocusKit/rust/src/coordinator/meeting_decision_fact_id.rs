//! `EstateCoordinator::meeting_decision_fact_id`: Deterministic KGFact id for an extracted decision
//! (replay-safe).

use super::*;

impl EstateCoordinator {
    /// Deterministic KGFact id for an extracted decision (replay-safe).
    pub fn meeting_decision_fact_id(
        source_drawer_id: &str,
        subject: &str,
        predicate: &str,
        object: &str,
    ) -> String {
        use substrate_ml::meeting_decision_extractor::MEETING_DECISION_EXTRACTOR_ID;
        let input = format!(
            "{MEETING_DECISION_EXTRACTOR_ID}|{source_drawer_id}|{subject}|{predicate}|{object}"
        );
        substrate_kernel::sha256::hash(input.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
}
