//! `EstateCoordinator::tiered_contradiction_search`: Run one tiered contradiction search over
//! `handle`.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// Run one tiered contradiction search over `handle`.
    ///
    /// `tier == None` runs synthesis (all three lanes + assembler); a
    /// specific tier runs ONLY that lane, with no cross-tier dedup —
    /// the purpose-run answers its own question. `top_k` is clamped to
    /// `TIERED_TOP_K_CEILING`; zero returns an empty report
    /// deterministically. `_now` is the caller's deterministic clock
    /// (fleet clock discipline): the search is a pure read and files
    /// nothing, so it is currently unconsumed — it is part of the
    /// signature so the ARIA seam and any future watermarking never
    /// need a signature break.
    pub fn tiered_contradiction_search(
        &self,
        handle: &EstateHandle,
        tier: Option<crate::brain::tiered_contradiction_search::ContradictionTier>,
        top_k: usize,
        model_id: &str,
        probe_limit: usize,
        _now: i64,
    ) -> Result<
        crate::brain::tiered_contradiction_search::TieredContradictionReport,
        VerbDispatchError,
    > {
        use crate::brain::tiered_contradiction_search::{
            assemble_synthesis, effective_top_k, rank_and_trim_tier1, ContradictionTier,
            TierFinding, TierLaneCounts, TieredContradictionReport, TieredSearchDiagnostics,
            TieredSearchMode,
        };

        let mode = tier
            .map(TieredSearchMode::Single)
            .unwrap_or(TieredSearchMode::Synthesis);
        let effective_k = effective_top_k(top_k);
        if effective_k == 0 {
            return Ok(TieredContradictionReport::empty(mode));
        }

        let run_tier1 = matches!(tier, None | Some(ContradictionTier::TypedProven));
        let run_lexical = matches!(
            tier,
            None | Some(ContradictionTier::LexicalStructural)
                | Some(ContradictionTier::LexicalValue)
        );

        let estate = self.estate_for_verb(handle)?;
        let remap_err = |e: locus_kit::error::LocusKitError| {
            VerbDispatchError::from(remap("tieredContradictionSearch", "", e))
        };

        // One drawer walk serves BOTH lanes: tier 1's endpoint event
        // times (epoch-millisecond clock → whole seconds at the seam,
        // KI-003: the same division the sweep seam performs) and
        // the lexical screen's content + eligibility reads. This is the
        // same gated read path the hunter and the sweep seam use — no
        // new parallel path to drawer content.
        let all_drawers: Vec<locus_kit::drawer::Drawer> =
            estate.all_drawers().map_err(remap_err)?;
        let drawers_by_id: std::collections::HashMap<&str, &locus_kit::drawer::Drawer> =
            all_drawers.iter().map(|d| (d.id.as_str(), d)).collect();

        // ---- Tier 1 lane: the typed proving sweep ----
        let mut tier1_fetched: Vec<TierFinding> = Vec::new();
        let mut tier1_candidates = 0usize;
        let mut tier1_ceiling_filtered = 0usize;
        let mut sweep_truncated_buckets = 0usize;
        if run_tier1 {
            let sweep = self.conflict_projection_sweep(handle)?;
            sweep_truncated_buckets = sweep.truncated_buckets;
            // Match BitmapEvaluator's default recall posture: callers
            // without an explicit sensitivity grant may only mine the Normal
            // tier (normal + elevated). Restricted/secret rows must not be
            // screened, proposed, or echoed as borderline snippets.
            // Applied here to the TYPED lane's output for the same reason
            // the typed proposal loop applies it: this verb is an
            // ungranted read surface, and even a content-free finding
            // (result id + coordinate digest + endpoint ids) discloses
            // more than the renderer's redacted line for a restricted
            // pair. The ceiling compares RAW values — never a decoded
            // tier, which coerces beyond-spec raws back to Normal — and
            // the sweep's ceiling already fails closed to Secret on any
            // unresolvable endpoint, so a hydration gap cannot pass this
            // gate. Findings that DO pass carry their ceiling through
            // unchanged for finer-grained rendering downstream.
            let elevated = locus_kit::adjectives::AdjectiveSensitivity::Elevated.raw_value();
            let proven_total = sweep.proven.len();
            let eligible: Vec<_> = sweep
                .proven
                .into_iter()
                .filter(|f| {
                    f.outcome.source_drawer_ids.len() == 2
                        && f.sensitivity_ceiling_raw <= elevated
                })
                .collect();
            tier1_ceiling_filtered = proven_total - eligible.len();
            tier1_candidates = eligible.len();

            let mut event_seconds: std::collections::HashMap<String, i64> =
                std::collections::HashMap::new();
            for finding in &eligible {
                for id in &finding.outcome.source_drawer_ids {
                    if let Some(d) = drawers_by_id.get(id.as_str()) {
                        event_seconds.insert(id.clone(), d.event_time.div_euclid(1000));
                    }
                }
            }
            tier1_fetched = rank_and_trim_tier1(
                &eligible,
                &event_seconds,
                ContradictionTier::TypedProven.fetch_budget(effective_k),
            );
        }

        // ---- Tiers 2/3: ONE shared lexical retrieval pass ----
        // Factored into `lexical_tier_scan` so the tier-2/3
        // proposal filing in `propose_conflict_tunnels` classifies out
        // of the IDENTICAL pass — one retrieval, one cue screen, two
        // consumers.
        let scan = if run_lexical {
            self.lexical_tier_scan(handle, &drawers_by_id, model_id, probe_limit)
        } else {
            LexicalLaneScan::empty()
        };
        let tier2_candidates = scan.tier2_candidates;
        let tier3_candidates = scan.tier3_candidates;
        let probes_scanned = scan.probes_scanned;
        let vector_store_available = scan.vector_store_available;
        let mut tier2_all = scan.tier2_ranked;
        let mut tier3_all = scan.tier3_ranked;
        tier2_all.truncate(ContradictionTier::LexicalStructural.fetch_budget(effective_k));
        tier3_all.truncate(ContradictionTier::LexicalValue.fetch_budget(effective_k));
        let tier2_fetched = tier2_all;
        let tier3_fetched = tier3_all;

        let diagnostics = TieredSearchDiagnostics {
            vector_store_available,
            probes_scanned,
            sweep_truncated_buckets,
            tier1_candidates,
            tier2_candidates,
            tier3_candidates,
            tier1_ceiling_filtered,
        };

        match mode {
            TieredSearchMode::Synthesis => {
                let assembly = assemble_synthesis(
                    tier1_fetched,
                    tier2_fetched,
                    tier3_fetched,
                    effective_k,
                );
                Ok(TieredContradictionReport {
                    mode,
                    tier1: assembly.tier1,
                    tier2: assembly.tier2,
                    tier3: assembly.tier3,
                    tier1_counts: assembly.tier1_counts,
                    tier2_counts: assembly.tier2_counts,
                    tier3_counts: assembly.tier3_counts,
                    diagnostics,
                })
            }
            TieredSearchMode::Single(requested) => {
                // Purpose-run: this lane's top `top_k`, NO cross-tier
                // dedup. A pair that is also a tier-1 proof still
                // appears in a tier-3 run — the caller asked "what
                // tier-3 signals exist", and hiding the pair because a
                // stronger class also holds it would answer a different
                // question.
                let lane = match requested {
                    ContradictionTier::TypedProven => tier1_fetched,
                    ContradictionTier::LexicalStructural => tier2_fetched,
                    ContradictionTier::LexicalValue => tier3_fetched,
                };
                let fetched = lane.len();
                let returned: Vec<TierFinding> =
                    lane.into_iter().take(effective_k).collect();
                let lane_counts = TierLaneCounts {
                    fetched,
                    returned: returned.len(),
                    promoted_away: 0,
                    backfilled: 0,
                };
                let (mut tier1, mut tier2, mut tier3) = (Vec::new(), Vec::new(), Vec::new());
                let (mut c1, mut c2, mut c3) = (
                    TierLaneCounts::default(),
                    TierLaneCounts::default(),
                    TierLaneCounts::default(),
                );
                match requested {
                    ContradictionTier::TypedProven => {
                        tier1 = returned;
                        c1 = lane_counts;
                    }
                    ContradictionTier::LexicalStructural => {
                        tier2 = returned;
                        c2 = lane_counts;
                    }
                    ContradictionTier::LexicalValue => {
                        tier3 = returned;
                        c3 = lane_counts;
                    }
                }
                Ok(TieredContradictionReport {
                    mode,
                    tier1,
                    tier2,
                    tier3,
                    tier1_counts: c1,
                    tier2_counts: c2,
                    tier3_counts: c3,
                    diagnostics,
                })
            }
        }
    }
}
