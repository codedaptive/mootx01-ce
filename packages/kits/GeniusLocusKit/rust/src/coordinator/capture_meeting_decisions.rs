//! `EstateCoordinator::capture_meeting_decisions`: Parse `transcript` under the v0.1 registry and
//! file each accepted decision as an ACTIVE KGFact anchored to `source_drawer_id` (DCP M6 filing
//! seam).

use super::*;

impl EstateCoordinator {
    /// Parse `transcript` under the v0.1 registry and file each accepted
    /// decision as an ACTIVE KGFact anchored to `source_drawer_id` (DCP
    /// M6 filing seam).
    ///
    /// Filing posture: extracted facts file ACTIVE — the controlled
    /// register is strict enough that an accepted line IS an assertion,
    /// and the M0 §2 proof floor requires both facts active; what stays
    /// PROPOSED downstream is the contradicts tunnel (M5), not the fact.
    /// Replay safety: deterministic ids + a pre-insert existence check,
    /// so re-extracting the same transcript skips already-filed ids.
    /// `now` is the filing instant in epoch milliseconds.
    pub fn capture_meeting_decisions(
        &self,
        handle: &EstateHandle,
        transcript: &str,
        source_drawer_id: &str,
        now: i64,
    ) -> Result<crate::brain::meeting_decision_capture::MeetingDecisionCaptureReport, VerbDispatchError>
    {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        use crate::brain::meeting_decision_capture::MeetingDecisionCaptureReport;
        use substrate_ml::conflict_projection::ConflictRuleRegistry;
        use substrate_ml::meeting_decision_extractor::extract;

        let estate = self.estate_for_verb(handle)?;
        let remap_err = |e: locus_kit::error::LocusKitError| {
            VerbDispatchError::from(remap("captureMeetingDecisions", "", e))
        };
        let extraction = extract(transcript, &ConflictRuleRegistry::v01());

        // Existing-id set for replay dedup (retired included — a
        // withdrawn decision must not silently refile).
        let existing: std::collections::HashSet<String> = estate
            .all_kg_facts_including_retired()
            .map_err(remap_err)?
            .into_iter()
            .map(|f| f.id)
            .collect();

        let mut filed = Vec::new();
        let mut skipped = Vec::new();
        let mut replaces = std::collections::HashMap::new();
        for decision in &extraction.decisions {
            let id = Self::meeting_decision_fact_id(
                source_drawer_id,
                &decision.entity,
                &decision.dimension,
                &decision.raw_value,
            );
            if let Some(replaced) = &decision.replaces_id {
                replaces.insert(id.clone(), replaced.clone());
            }
            if existing.contains(&id) {
                skipped.push(id);
                continue;
            }
            // Routed through the coordinator verb rather than writing the
            // store directly so a decision inherits its transcript drawer's
            // sensitivity and provenance on the same code path every other
            // fact uses — a decision extracted from a Secret transcript is
            // itself Secret. A source_drawer_id naming no drawer fails here.
            self.add_kg_fact_with_id_and_origin(
                handle,
                &id,
                &decision.entity,
                // The rule's canonical dimension spelling, so projection's
                // dimension_key(predicate) round-trips.
                &decision.dimension,
                &decision.raw_value,
                source_drawer_id,
                &locus_kit::kg_fact::KGFactOrigin::default(),
                now,
            )?;
            filed.push(id);
        }
        Ok(MeetingDecisionCaptureReport {
            extraction,
            filed_fact_ids: filed,
            skipped_existing_ids: skipped,
            replaces_by_fact_id: replaces,
        })
    }
}
