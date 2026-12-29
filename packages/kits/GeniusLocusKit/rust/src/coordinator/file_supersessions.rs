//! `EstateCoordinator::file_supersessions`: File the ACTIVE `supersedes` tunnels for a
//! meeting-capture report's `Replaces decision` references: the replaced fact's source drawer is
//! superseded by the replacing fact's source drawer.

use super::*;

impl EstateCoordinator {
    /// File the ACTIVE `supersedes` tunnels for a meeting-capture
    /// report's `Replaces decision` references: the replaced fact's source
    /// drawer is superseded by the replacing fact's source drawer.
    /// Returns (filed tunnel ids, unresolved replaced-fact ids).
    pub fn file_supersessions(
        &self,
        handle: &EstateHandle,
        report: &crate::brain::meeting_decision_capture::MeetingDecisionCaptureReport,
        now: i64,
    ) -> Result<(Vec<String>, Vec<String>), VerbDispatchError> {
        use locus_kit::frames::TunnelCaptureFrame;
        use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};
        use substrate_ml::meeting_decision_extractor::MEETING_DECISION_EXTRACTOR_ID;

        if report.replaces_by_fact_id.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }
        let estate = self.estate_for_verb(handle)?;
        let remap_err = |e: locus_kit::error::LocusKitError| {
            VerbDispatchError::from(remap("fileSupersessions", "", e))
        };
        let facts_by_id: std::collections::HashMap<String, locus_kit::kg_fact::KGFact> = estate
            .all_kg_facts_including_retired()
            .map_err(remap_err)?
            .into_iter()
            .map(|f| (f.id.clone(), f))
            .collect();
        let all_drawers = estate.all_drawers().map_err(remap_err)?;
        let node_names = build_node_name_map(self.node_stores.get(handle), &all_drawers);
        let drawers_by_id: std::collections::HashMap<&str, &locus_kit::drawer::Drawer> =
            all_drawers.iter().map(|d| (d.id.as_str(), d)).collect();

        let mut filed = Vec::new();
        let mut unresolved = Vec::new();
        let mut refs: Vec<(&String, &String)> = report.replaces_by_fact_id.iter().collect();
        refs.sort();
        for (fact_id, replaced_fact_id) in refs {
            let (Some(new_fact), Some(old_fact)) =
                (facts_by_id.get(fact_id), facts_by_id.get(replaced_fact_id))
            else {
                unresolved.push(replaced_fact_id.clone());
                continue;
            };
            let (Some(nd), Some(od)) = (
                drawers_by_id.get(new_fact.source_drawer_id.as_str()),
                drawers_by_id.get(old_fact.source_drawer_id.as_str()),
            ) else {
                unresolved.push(replaced_fact_id.clone());
                continue;
            };
            let (Some((n_wing, n_room)), Some((o_wing, o_room))) = (
                node_names.get(&nd.parent_node_id),
                node_names.get(&od.parent_node_id),
            ) else {
                unresolved.push(replaced_fact_id.clone());
                continue;
            };
            // Source = the SUPERSEDING drawer, target = the superseded
            // one. ACTIVE because the controlled grammar's Replaces line
            // IS the acceptance.
            let mut frame = TunnelCaptureFrame::new(
                n_wing.clone(),
                n_room.clone(),
                o_wing.clone(),
                o_room.clone(),
                format!("{MEETING_DECISION_EXTRACTOR_ID}: replaces {replaced_fact_id}"),
                "conflict-projection",
            );
            frame.source_drawer_id = Some(new_fact.source_drawer_id.clone());
            frame.target_drawer_id = Some(old_fact.source_drawer_id.clone());
            frame.kind = TunnelKind::Supersedes;
            frame.origin_class = TunnelOriginClass::Derived;
            frame.lifecycle = TunnelLifecycle::Active;
            let tunnel = self.capture_tunnel(handle, frame, now)?;
            filed.push(tunnel.id);
        }
        Ok((filed, unresolved))
    }
}
