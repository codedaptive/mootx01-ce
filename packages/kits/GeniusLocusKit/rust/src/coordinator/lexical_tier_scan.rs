//! `EstateCoordinator::lexical_tier_scan`: Run the shared lexical retrieval pass and classify
//! candidates into tier-2/3 findings.

use super::*;

impl EstateCoordinator {
    /// Run the shared lexical retrieval pass and classify candidates
    /// into tier-2/3 findings. Same retrieval the hunter runs: probe sampling,
    /// two base lanes (kNN + BM25 corpus), plus an optional preference-gated
    /// chest-mates lane. Executed ONCE; both lexical tiers share its candidate set.
    /// Proximity uses the hunter's same 64 default (the cue screen is
    /// the precision gate; proximity only bounds the candidate set).
    /// A failed probe-source scan degrades to an empty pass, matching
    /// the hunter. Ranked lists are UNCAPPED — each consumer applies
    /// its own fetch budget.
    pub(super) fn lexical_tier_scan(
        &self,
        handle: &EstateHandle,
        drawers_by_id: &std::collections::HashMap<&str, &locus_kit::drawer::Drawer>,
        model_id: &str,
        probe_limit: usize,
    ) -> LexicalLaneScan {
        use crate::brain::tiered_contradiction_search::{
            ordered_pair, rank_lexical, tiered_pair_key, ContradictionTier, TierFinding,
        };
        use substrate_ml::conflict_cue;

        let Some(vector_store) = self.vector_stores.get(handle) else {
            return LexicalLaneScan {
                vector_store_available: false,
                ..LexicalLaneScan::empty()
            };
        };
        // The estate behind the handle: lane 3 (ADR-027 D2) reads a probe's
        // container-mates from it. A handle with a vector store always has
        // its estate open; a miss degrades to the empty pass like the hunter.
        let Ok(estate) = self.estate_for(handle) else {
            return LexicalLaneScan::empty();
        };
        // A CorpusKit-tombstoned drawer is neither a probe nor a lane 1
        // neighbour (`LiveContentFilter`).
        let live = self.live_content_filter(handle);
        let probe_ids = vector_store
            .recent_item_ids(probe_limit)
            .ok()
            .and_then(|ids| live.live_ids(ids).ok())
            .unwrap_or_default();
        let probes_scanned = probe_ids.len();
        let candidate_pairs = self.contradiction_candidate_pairs(
            estate,
            vector_store,
            &live,
            &probe_ids,
            drawers_by_id,
            model_id,
            64,
            self.corpus_kits.get(handle),
            self.chest_mates_lane_on(handle),
        );

        let mut tier2: Vec<TierFinding> = Vec::new();
        let mut tier3: Vec<TierFinding> = Vec::new();
        for (a_id, b_id) in candidate_pairs {
            let (a, b) = match (
                drawers_by_id.get(a_id.as_str()),
                drawers_by_id.get(b_id.as_str()),
            ) {
                (Some(a), Some(b)) => (*a, *b),
                _ => continue,
            };
            if a.tombstoned_at.is_some() || b.tombstoned_at.is_some() {
                continue;
            }
            // Match BitmapEvaluator's default recall posture: callers
            // without an explicit sensitivity grant may only mine the Normal
            // tier (normal + elevated). Restricted/secret rows must not be
            // screened, proposed, or echoed as borderline snippets.
            let elevated = locus_kit::adjectives::AdjectiveSensitivity::Elevated.raw_value();
            if a.adjective_sensitivity().raw_value() > elevated
                || b.adjective_sensitivity().raw_value() > elevated
            {
                continue;
            }

            let cue = conflict_cue::evaluate(&a.content, &b.content);
            // Structural cues → tier 2, value divergence → tier 3, none → None.
            // The lexical screen never yields tier 1 (proof is the typed lane's
            // job), so an unexpected mapping is dropped rather than misfiled.
            let tier_class = match cue
                .kind
                .contradiction_tier()
                .and_then(ContradictionTier::from_raw)
            {
                Some(t) if t != ContradictionTier::TypedProven => t,
                _ => continue,
            };

            let (da, db) = ordered_pair(&a.id, &b.id);
            let first = drawers_by_id.get(da.as_str()).copied().unwrap_or(a);
            let second = drawers_by_id.get(db.as_str()).copied().unwrap_or(b);
            let finding = TierFinding {
                tier: tier_class,
                pair_key: tiered_pair_key(&a.id, &b.id),
                drawer_a: da,
                drawer_b: db,
                cue_kind: Some(cue.kind.as_str().to_string()),
                rule_id: None,
                rule_version: None,
                score: Some(cue.score),
                source_snippet: Some(first.content.chars().take(HUNT_SNIPPET_LIMIT).collect()),
                target_snippet: Some(second.content.chars().take(HUNT_SNIPPET_LIMIT).collect()),
                result_id: None,
                coordinate_digest: None,
                sensitivity_ceiling_raw: None,
            };
            match tier_class {
                ContradictionTier::LexicalStructural => tier2.push(finding),
                ContradictionTier::LexicalValue => tier3.push(finding),
                ContradictionTier::TypedProven => {} // unreachable per the guard
            }
        }
        LexicalLaneScan {
            vector_store_available: true,
            probes_scanned,
            tier2_candidates: tier2.len(),
            tier3_candidates: tier3.len(),
            tier2_ranked: rank_lexical(tier2),
            tier3_ranked: rank_lexical(tier3),
        }
    }
}
