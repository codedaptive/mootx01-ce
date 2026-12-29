//! `EstateCoordinator::recall_scored_locus_only`: LocusOnly lane: drain bitmap-index, drop
//! CorpusKit-tombstoned drawers before the frontier cut, wrap each drawer as a RecallHit with
//! locus(1.0) score.

use super::*;

impl EstateCoordinator {
    /// LocusOnly lane: drain bitmap-index, drop CorpusKit-tombstoned drawers
    /// before the frontier cut, wrap each drawer as a RecallHit with locus(1.0)
    /// score. All three scoring strategies produce the same ordering because no
    /// multi-lane combiner is active for a single lane. A failed tombstone read
    /// empties the lane and names `corpus.tombstones` (GENIUSLOCUSKIT_SPEC
    /// "Failure rule"); it never returns an unfiltered row.
    pub(super) fn recall_scored_locus_only(
        estate: &locus_kit::estate::Estate,
        request: GLKRecallRequest,
        plan: RecallPlan,
        now: i64,
        live: LiveContentFilter,
    ) -> Result<GLKRecallResult, VerbDispatchError> {
        // B-10a: trace rows are written by `recall_scored`'s central writer
        // AFTER the lane returns, covering the hits the caller actually
        // receives, with door/composition/lane_ranks attribution. The inner
        // locus frame therefore never sets trace_limit.
        let traced_frame = request.frame.clone();

        // Drain the RecallStream up to frontier_k, then apply the limit.
        // collect_all_with_degraded surfaces LocusKit recall internal-read
        // failures: a failed liveRows / room-fingerprints /
        // room-drawer / bitmap-eval read names a locus.* stage so a FAILED
        // locus recall is distinguishable from a GENUINE-EMPTY estate.
        let stream = estate.recall(traced_frame, now);
        let withheld_by_sensitivity = stream.withheld_by_sensitivity();
        let (mut all_rows, locus_degraded) = stream.collect_all_with_degraded();
        // Tombstones leave before the frontier cut, so the frontier holds live
        // drawers only: a tombstoned drawer inside the first frontier_k would hold
        // a slot a live drawer should fill. A failed read admits no row; the lane
        // is empty and the stage is named below.
        let scan_ids: HashSet<String> = all_rows.iter().map(|d| d.id.clone()).collect();
        let tombstone_failed = match live.removed_among(&scan_ids) {
            Ok(removed) => {
                if !removed.is_empty() {
                    all_rows.retain(|d| !removed.contains(&d.id));
                }
                false
            }
            Err(e) => {
                eprintln!("[GeniusLocusKit] recall_scored_locus_only: CorpusKit tombstone read degraded: {e:?}");
                all_rows.clear();
                true
            }
        };
        let rows: Vec<Drawer> = all_rows.into_iter().take(plan.frontier_k).collect();

        let limited: Vec<Drawer> = rows.into_iter().take(request.limit).collect();

        // Scoring-fallback disposition:
        // the locusOnly lane has no matrix scoring pass, so MatrixAware falls
        // back to raw bitmap-evaluator ordering. Surface that fallback as the
        // `locusOnly.matrixAware` degraded stage so the caller knows the
        // requested scoring was not the one applied. Raw and Rrf (rank-
        // preserving over the single locus cursor) are real and record nothing.
        // Seed from the locus stream's internal-read failures;
        // genuine-empty seeds none.
        let mut degraded_stages: Vec<String> = locus_degraded;
        if tombstone_failed && !degraded_stages.iter().any(|s| s == TOMBSTONE_STAGE) {
            degraded_stages.push(TOMBSTONE_STAGE.to_string());
        }
        if request.scoring == GLKRecallScoring::MatrixAware {
            degraded_stages.push("locusOnly.matrixAware".to_string());
            let estate_tag = estate.estate_uuid().to_string();
            glk_emit!(
                crate::telemetry::metric_names::LOCUS_ONLY_MATRIX_AWARE_FALLBACK,
                1.0,
                [("estate_id".to_string(), estate_tag)]
                    .into_iter().collect::<std::collections::HashMap<_, _>>()
            );
        } else if request.scoring == GLKRecallScoring::Discriminative {
            // Discriminative requires the dense-lane discrimination factor which
            // is only computed on the unionBest path. On locusOnly, fall back to
            // raw bitmap ordering and surface the degradation stage.
            degraded_stages.push("locusOnly.discriminative".to_string());
            let estate_tag = estate.estate_uuid().to_string();
            glk_emit!(
                crate::telemetry::metric_names::LOCUS_ONLY_DISCRIMINATIVE_FALLBACK,
                1.0,
                [("estate_id".to_string(), estate_tag)]
                    .into_iter().collect::<std::collections::HashMap<_, _>>()
            );
        }

        // Per-lane rank capture: the locusOnly lane has one
        // candidate list — rank is the row's position in the limited result.
        let mut lane_ranks: std::collections::HashMap<String, std::collections::HashMap<String, i64>> =
            std::collections::HashMap::new();
        for (idx, drawer) in limited.iter().enumerate() {
            lane_ranks.entry(drawer.id.clone()).or_default()
                .insert("locus".to_string(), (idx + 1) as i64);
        }

        // Each hit: sources=[LocusBitmap], score=locus(1.0).
        // locusOnly uses bitmap-evaluator ordering, not score-based ordering,
        // so 1.0 is a sentinel rather than a computed value.
        let hits: Vec<RecallHit> = limited
            .into_iter()
            .map(|drawer| RecallHit {
                id: drawer.id.clone(),
                drawer: Some(drawer),
                sources: vec![RecallEvidencePath::LocusBitmap],
                score: RecallScoreVector::locus(1.0),
                explanation: vec!["locusBitmap".to_string()],
                span_hit: None,
            })
            .collect();

        Ok(GLKRecallResult {
            request,
            plan,
            union_profile: None,
            // locusOnly does not attempt the dense float lane — None per contract.
            dense_lane_status: None,
            degraded_stages,
            hits,
            withheld_by_sensitivity,
            lane_ranks,
            // locusOnly compiles no sketch — the anchor derivation never runs.
            query_lattice_anchor: None,
            cross_encoder: None,
            route: None,
        })
    }
}
