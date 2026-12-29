//! `EstateCoordinator::vague_recall`: Two-hop vague recall (§4.4).

use super::*;

impl EstateCoordinator {
    /// Two-hop vague recall (§4.4). Hop 1 probes the lane and keeps ACTIVE
    /// vague items; hop 2 hydrates constituents bounded by D12 K/M.
    pub fn vague_recall(
        &self,
        handle: &EstateHandle,
        query: &str,
        hit_limit: usize,
        constituents_per_hit: usize,
        total_constituents: usize,
    ) -> Result<crate::brain::consolidation_cycle::VagueRecallResult, VerbDispatchError> {
        use crate::brain::consolidation_cycle::VagueRecallResult;
        use crate::brain::fingerprint_lane::DISTILLATION_LANE_MODEL_ID;
        use locus_kit::drawer_operational::DrawerFeatureFlags;
        use substrate_ml::distillation_pipeline::DistillationPipeline;

        let empty = VagueRecallResult {
            vague_hits: Vec::new(),
            withheld_by_sensitivity: 0,
            constituents: Vec::new(),
        };
        let estate = self.estate_for_verb(handle)?;
        let vector_store = match self.vector_store_for(handle) {
            Some(vs) => vs,
            None => return Ok(empty),
        };
        let trimmed = query.trim();
        if trimmed.is_empty() || hit_limit == 0 {
            return Ok(empty);
        }
        let probe = DistillationPipeline::query_fingerprint(
            trimmed,
            DistillationPipeline::default_extractor,
        );
        if probe == substrate_types::Fingerprint256::ZERO {
            return Ok(empty);
        }
        // A CorpusKit-tombstoned item leaves the lane before the over-fetch cut.
        let matches = self
            .live_content_filter(handle)
            .nearest(
                &vector_store,
                &probe,
                DISTILLATION_LANE_MODEL_ID,
                hit_limit.saturating_mul(4),
                synapsekit::engine::metric::DenseMetric::HAMMING,
            )
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "vagueRecall".to_string(),
                reason: format!("find_nearest: {e}"),
            }))?;
        if matches.is_empty() {
            return Ok(empty);
        }
        let match_ids: Vec<&str> = matches.iter().map(|m| m.item_id.as_str()).collect();
        let fetched = estate
            .get_drawers(&match_ids)
            .map_err(|e| remap("vagueRecall", "", e))?;
        let by_id: std::collections::BTreeMap<String, locus_kit::drawer::Drawer> =
            fetched.into_iter().map(|d| (d.id.clone(), d)).collect();
        let primary_candidates: Vec<_> = matches.iter().filter_map(|m| by_id.get(&m.item_id))
            .filter(|d| {
                (d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0
                    && d.is_currently_believed()
            })
            .cloned()
            .collect();
        let vague_frame = RecallFrame::new(vec![locus_kit::filter::Filter::Unconfirmed]);
        let withheld_by_sensitivity = self.sensitivity_withheld_count_for_drawers(
            handle, &vague_frame, &primary_candidates);
        // Lane order preserved; hop 1 admits Cluster A vague items (states
        // 0, 1, 2, 3). A superseded fold-in predecessor's lingering lane entry
        // must never surface.
        // Hop-1 sensitivity ceiling (§D.3): only vague items at ≤ .elevated
        // sensitivity are surfaced as hits. Restricted and Secret vague drawers
        // are silently excluded — their content must not ride a bulk-retrieval
        // path without an explicit elevated-privilege scope (cookbook §2.3).
        let mut vague_hits: Vec<locus_kit::drawer::Drawer> = Vec::new();
        for m in &matches {
            if vague_hits.len() >= hit_limit {
                break;
            }
            if let Some(d) = by_id.get(&m.item_id) {
                if (d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0
                    && d.is_currently_believed()
                    // Read up (LOCUSKIT_SPEC § B-8c): an off-tier vague item
                    // counts as the tier above it and is withheld.
                    && d.adjective_sensitivity_read_up().is_bulk_exportable()
                {
                    vague_hits.push(d.clone());
                }
            }
        }
        // Hop 2: bounded hydration.
        let mut constituent_ids: Vec<String> = Vec::new();
        let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        'hydration: for hit in &vague_hits {
            let ids = estate
                .constituent_ids_for_vague_item(&hit.id)
                .map_err(|e| remap("vagueRecall", "", e))?;
            for id in ids.into_iter().take(constituents_per_hit) {
                if constituent_ids.len() >= total_constituents {
                    break 'hydration;
                }
                if seen.insert(id.clone()) {
                    constituent_ids.push(id);
                }
            }
        }
        let cid_refs: Vec<&str> = constituent_ids.iter().map(|s| s.as_str()).collect();
        let fetched_constituents = estate
            .get_drawers(&cid_refs)
            .map_err(|e| remap("vagueRecall", "", e))?;
        let cby: std::collections::BTreeMap<String, locus_kit::drawer::Drawer> =
            fetched_constituents.into_iter().map(|d| (d.id.clone(), d)).collect();
        let constituents: Vec<locus_kit::drawer::Drawer> = constituent_ids
            .iter()
            .filter_map(|id| cby.get(id).cloned())
            .collect();
        Ok(VagueRecallResult {
            vague_hits,
            withheld_by_sensitivity,
            constituents,
        })
    }
}
