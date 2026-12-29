//! `EstateCoordinator::propose_conflict_tunnels`: Run one typed sweep PLUS the shared lexical pass
//! and file PROPOSED `contradicts` tunnels at every tier that survives the decline matrix (DCP M5).
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// Run one typed sweep PLUS the shared lexical pass and file
    /// PROPOSED `contradicts` tunnels at every tier that survives the
    /// decline matrix (DCP M5).
    ///
    /// `model_id` / `probe_limit` parameterize the lexical retrieval
    /// (same contract as `tiered_contradiction_search`); `lexical_top_k`
    /// is the per-lane filing budget for tiers 2/3 (clamped by
    /// `effective_top_k`, expanded by the lane fetch budgets; 0 disables
    /// lexical filing). `now` is epoch milliseconds.
    ///
    /// Sensitivity ceiling: a proven finding whose endpoint sensitivity
    /// ceiling exceeds Elevated is never proposed — the same policy, the
    /// same raw-value comparison, and the same position ahead of the dedup
    /// check that the lexical hunter applies before it screens a pair.
    /// Ceiling skips are counted apart from dedup suppressions so the
    /// gate's activity is visible in the report. The lexical lanes apply
    /// the same ceiling per-endpoint inside `lexical_tier_scan`.
    pub fn propose_conflict_tunnels(
        &self,
        handle: &EstateHandle,
        model_id: &str,
        probe_limit: usize,
        lexical_top_k: usize,
        now: i64,
    ) -> Result<crate::brain::conflict_projection_sweep::ConflictTunnelProposalReport, VerbDispatchError>
    {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        use crate::brain::conflict_projection_sweep::{
            rejection_tier_of_label, ConflictTunnelProposalReport, CONFLICT_CUE_VERSION,
            CONFLICT_PROPOSAL_LABEL_PREFIX, TIER2_PROPOSAL_LABEL_PREFIX,
            TIER3_PROPOSAL_LABEL_PREFIX,
        };
        use crate::brain::tiered_contradiction_search::{
            effective_top_k, tiered_pair_key, ContradictionTier,
        };
        use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};

        let sweep = self.conflict_projection_sweep(handle)?;
        let estate = self.estate_for_verb(handle)?;
        let remap_err = |e: locus_kit::error::LocusKitError| {
            VerbDispatchError::from(remap("proposeConflictTunnels", "", e))
        };

        // Dedup state: live pairs (any label family — a live claim is a
        // live claim) and the withdrawn history per pair WITHIN the
        // matrix label families (`hunter:` labels classify None and stay
        // outside — the hunter's own dedup lives in the hunter).
        //
        // Pair keys use the LOWERCASE-CANONICAL `tiered_pair_key`: the
        // tier-1 keys (sweep source_drawer_ids) and tier-2/3 keys (hydrated
        // drawer ids) must collide regardless of how either surface cased a
        // UUID.
        let mut state = ConflictFilingState {
            live_pairs: std::collections::HashSet::new(),
            withdrawn_by_pair: std::collections::HashMap::new(),
            suppressed: 0,
        };
        for tunnel in estate.all_tunnels().map_err(remap_err)? {
            if tunnel.kind != TunnelKind::Contradicts {
                continue;
            }
            let (Some(s), Some(t)) =
                (tunnel.source_drawer_id.as_ref(), tunnel.target_drawer_id.as_ref())
            else {
                continue;
            };
            let pair = tiered_pair_key(s, t);
            match tunnel.lifecycle() {
                TunnelLifecycle::Active | TunnelLifecycle::Proposed => {
                    state.live_pairs.insert(pair);
                }
                TunnelLifecycle::Withdrawn | TunnelLifecycle::Superseded => {
                    if let Some(tier) = rejection_tier_of_label(&tunnel.label) {
                        state
                            .withdrawn_by_pair
                            .entry(pair)
                            .or_default()
                            .push((Some(tier), tunnel.label.clone()));
                    }
                }
            }
        }

        let all_drawers = estate.all_drawers().map_err(remap_err)?;
        let node_names = build_node_name_map(self.node_stores.get(handle), &all_drawers);
        let drawers_by_id: std::collections::HashMap<&str, &locus_kit::drawer::Drawer> =
            all_drawers.iter().map(|d| (d.id.as_str(), d)).collect();

        // ---- Tier 1: the typed proving sweep ----
        let mut proposed = Vec::new();
        let mut ceiling_skipped = 0usize;
        for finding in &sweep.proven {
            let outcome = &finding.outcome;
            if outcome.source_drawer_ids.len() != 2 {
                continue;
            }
            // Match BitmapEvaluator's default recall posture: callers
            // without an explicit sensitivity grant may only mine the Normal
            // tier (normal + elevated). Restricted/secret rows must not be
            // screened, proposed, or echoed as borderline snippets.
            //
            // Compare the RAW ceiling, never a decoded tier: `from_raw`
            // coerces every unrecognised raw — scale-gapped intermediates
            // and beyond-spec values alike — to Normal, so a decode-based
            // check would wave through exactly the rows this gate exists to
            // stop. The sweep already computed this ceiling as the MAX
            // endpoint sensitivity, and it fails closed on an unresolvable
            // endpoint.
            if finding.sensitivity_ceiling_raw
                > locus_kit::adjectives::AdjectiveSensitivity::Elevated.raw_value()
            {
                ceiling_skipped += 1;
                continue;
            }
            let (a, b) = (&outcome.source_drawer_ids[0], &outcome.source_drawer_ids[1]);
            let renewal_key = format!(
                "{CONFLICT_PROPOSAL_LABEL_PREFIX}{}@{}",
                outcome.rule_id, outcome.rule_version
            );
            let label = format!("{renewal_key} result={}", outcome.result_id);
            if let Some(id) = file_conflict_proposal(
                self,
                handle,
                &node_names,
                &drawers_by_id,
                &mut state,
                tiered_pair_key(a, b),
                a,
                b,
                1,
                &renewal_key,
                label,
                now,
            )? {
                proposed.push(id);
            }
        }

        // ---- Tiers 2/3: the shared lexical pass ----
        // Same retrieval + cue screen the tiered search reads; the
        // lanes' ranked findings become reviewable proposals, capped by
        // the same 2×/3× fetch budgets the search verb applies. Tier 2
        // files before tier 3: a pair claimed at tier 2 this pass must
        // not also file at tier 3 (`live_pairs` enforces).
        let mut proposed_tier2 = Vec::new();
        let mut proposed_tier3 = Vec::new();
        let effective_k = effective_top_k(lexical_top_k);
        if effective_k > 0 {
            let scan = self.lexical_tier_scan(handle, &drawers_by_id, model_id, probe_limit);
            let lanes = [
                (
                    2u8,
                    TIER2_PROPOSAL_LABEL_PREFIX,
                    scan.tier2_ranked
                        .iter()
                        .take(ContradictionTier::LexicalStructural.fetch_budget(effective_k))
                        .collect::<Vec<_>>(),
                ),
                (
                    3u8,
                    TIER3_PROPOSAL_LABEL_PREFIX,
                    scan.tier3_ranked
                        .iter()
                        .take(ContradictionTier::LexicalValue.fetch_budget(effective_k))
                        .collect::<Vec<_>>(),
                ),
            ];
            for (tier, prefix, findings) in lanes {
                for finding in findings {
                    let renewal_key = format!(
                        "{prefix}{}@{CONFLICT_CUE_VERSION}",
                        finding.cue_kind.as_deref().unwrap_or("")
                    );
                    let label =
                        format!("{renewal_key} score={}", finding.score.unwrap_or(0.0));
                    if let Some(id) = file_conflict_proposal(
                        self,
                        handle,
                        &node_names,
                        &drawers_by_id,
                        &mut state,
                        finding.pair_key.clone(),
                        &finding.drawer_a,
                        &finding.drawer_b,
                        tier,
                        &renewal_key,
                        label,
                        now,
                    )? {
                        if tier == 2 {
                            proposed_tier2.push(id);
                        } else {
                            proposed_tier3.push(id);
                        }
                    }
                }
            }
        }

        Ok(ConflictTunnelProposalReport {
            sweep,
            proposed_tunnel_ids: proposed,
            proposed_tier2_ids: proposed_tier2,
            proposed_tier3_ids: proposed_tier3,
            suppressed: state.suppressed,
            ceiling_skipped,
        })
    }
}
