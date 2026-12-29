//! `EstateCoordinator::hunt_contradictions`: Run one contradiction-hunt pass over `handle` — the
//! content-driven half of dreaming and the engine behind `moot_hunt_contradictions`.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    // MARK: - contradiction hunt

    /// Run one contradiction-hunt pass over `handle` — the content-driven
    /// half of dreaming and the engine behind `moot_hunt_contradictions`.
    /// Shape: sample up to `probe_limit` vector-indexed item IDs, then mine two base
    /// candidate lanes: kNN over drawer-keyed rows in the registered
    /// VectorStore under `model_id`, plus (when a Corpus is registered)
    /// BM25 over its inverted index, yielding source Drawer IDs. An optional
    /// preference-gated chest-mates lane shares the pass. Canonicalize +
    /// deduplicate all pairs, screen content with SubstrateML `conflict_cue`, then:
    ///   strong cue (score ≥ STRONG_THRESHOLD)  → capture a `contradicts`
    ///     tunnel with lifecycle `Proposed`, origin class `Derived`
    ///     (reviewable via `respond_to_tunnel`).
    ///   borderline                              → returned as candidate
    ///     pairs for the BYOAI client to adjudicate; never persisted.
    ///
    /// Dedup contract: a pair with ANY existing `contradicts` tunnel — any
    /// lifecycle, including `Withdrawn` (a rejected review) — is never
    /// proposed again. Sensitivity: `add_tunnel` stamps the tunnel with the
    /// MAX of its endpoints' sensitivities, so proposed edges touching
    /// restricted drawers stay gated automatically.
    ///
    /// `filed_after` (epoch ms) is the incremental watermark: when set, a
    /// pair is screened only if at least one side was filed after it.
    pub fn hunt_contradictions(
        &self,
        handle: &EstateHandle,
        model_id: &str,
        probe_limit: usize,
        filed_after: Option<i64>,
        proximity_threshold: i32,
        now: i64,
    ) -> Result<ContradictionHuntReport, VerbDispatchError> {
        use locus_kit::frames::TunnelCaptureFrame;
        use locus_kit::tunnel_operational::{
            TunnelKind, TunnelLifecycle, TunnelOriginClass,
        };
        use substrate_ml::conflict_cue;

        let estate = self.estate_for_verb(handle)?;
        let remap_err =
            |e: locus_kit::error::LocusKitError| VerbDispatchError::from(remap("huntContradictions", "", e));

        let vector_store = match self.vector_stores.get(handle) {
            Some(store) => store,
            None => {
                return Ok(ContradictionHuntReport {
                    vector_store_available: false,
                    probes_scanned: 0,
                    pairs_screened: 0,
                    proposed: vec![],
                    borderline: vec![],
                    deduplicated: 0,
                })
            }
        };

        // Probe sample: the NEWEST vector-indexed item IDs (filed_at
        // descending, distinct). Recency-first makes a bounded sweep converge:
        // new memories are the ones that need screening against the existing
        // estate, so a probe_limit window always contains the latest captures.
        // Neighbours may be ANY age (find_nearest searches the whole lane), so
        // new-vs-old conflicts are found from the new side. Vector rows are
        // DRAWER-keyed in every population: bespoke lanes and test-planted
        // vectors, and production corpus rows (the estate lifecycle registers
        // the corpus's shared vector store, and the drain writes item_id =
        // Drawer.id under the corpus's own model_id). Both base lanes are mined
        // below: lane 1 by kNN under `model_id`, lane 2 by BM25 over the corpus.
        // A failed probe-source scan degrades to an empty pass rather than
        // failing the verb — matches the signal-layer treatment of the same
        // read (VectorSimilaritySignal's diagnostic-and-return). A
        // CorpusKit-tombstoned drawer is neither a probe nor a lane 1
        // neighbour (`LiveContentFilter`); a failed tombstone read degrades the
        // same way.
        let live = self.live_content_filter(handle);
        let probe_ids = vector_store
            .recent_item_ids(probe_limit)
            .ok()
            .and_then(|ids| live.live_ids(ids).ok())
            .unwrap_or_default();
        if probe_ids.is_empty() {
            return Ok(ContradictionHuntReport {
                vector_store_available: true,
                probes_scanned: 0,
                pairs_screened: 0,
                proposed: vec![],
                borderline: vec![],
                deduplicated: 0,
            });
        }

        // Durable dedup set: every drawer pair already joined by a
        // contradicts tunnel, any lifecycle, tombstoned included.
        let pair_key = |a: &str, b: &str| -> String {
            if a < b { format!("{}||{}", a, b) } else { format!("{}||{}", b, a) }
        };
        let mut settled_pairs: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        for tunnel in estate.all_tunnels().map_err(remap_err)? {
            if tunnel.kind == TunnelKind::Contradicts {
                if let (Some(s), Some(t)) =
                    (tunnel.source_drawer_id.as_deref(), tunnel.target_drawer_id.as_deref())
                {
                    settled_pairs.insert(pair_key(s, t));
                }
            }
        }

        // Drawer contents + node names. Loaded before candidate generation
        // because the corpus lane needs probe-drawer content to build its
        // BM25 query; the screen below reuses the same map.
        let all_drawers: Vec<locus_kit::drawer::Drawer> =
            estate.all_drawers().map_err(remap_err)?;
        let node_names = build_node_name_map(self.node_stores.get(handle), &all_drawers);
        let drawers_by_id: std::collections::HashMap<&str, &locus_kit::drawer::Drawer> =
            all_drawers.iter().map(|d| (d.id.as_str(), d)).collect();

        // One shared retrieval pass: two base lanes plus the optional
        // preference-gated chest-mates lane. The tiered contradiction search
        // reuses this same `contradiction_candidate_pairs` pass below.
        let candidate_pairs = self.contradiction_candidate_pairs(
            estate,
            vector_store,
            &live,
            &probe_ids,
            &drawers_by_id,
            model_id,
            proximity_threshold,
            self.corpus_kits.get(handle),
            self.chest_mates_lane_on(handle),
        );

        let probes_scanned = probe_ids.len();
        let mut pairs_screened = 0usize;
        let mut deduplicated = 0usize;
        let mut proposed: Vec<ProposedContradiction> = Vec::new();
        let mut borderline: Vec<BorderlineContradiction> = Vec::new();

        for (a_id, b_id) in candidate_pairs {
            let (a, b) = match (drawers_by_id.get(a_id.as_str()), drawers_by_id.get(b_id.as_str())) {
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
            if a.adjective_sensitivity().raw_value()
                > locus_kit::adjectives::AdjectiveSensitivity::Elevated.raw_value()
                || b.adjective_sensitivity().raw_value()
                    > locus_kit::adjectives::AdjectiveSensitivity::Elevated.raw_value()
            {
                continue;
            }
            // Incremental watermark: at least one side must be new enough.
            if let Some(watermark) = filed_after {
                if a.filed_at <= watermark && b.filed_at <= watermark {
                    continue;
                }
            }
            if settled_pairs.contains(&pair_key(&a.id, &b.id)) {
                deduplicated += 1;
                continue;
            }
            pairs_screened += 1;

            let cue = conflict_cue::evaluate(&a.content, &b.content);
            if cue.kind == conflict_cue::ConflictCueKind::None {
                continue;
            }

            if cue.score >= conflict_cue::STRONG_THRESHOLD {
                // Endpoint wings/rooms come from the node tree; a pair whose
                // endpoints cannot be resolved is skipped rather than filed
                // with fabricated coordinates.
                let (a_wing, a_room) = match node_names.get(&a.parent_node_id) {
                    Some(names) => names.clone(),
                    None => continue,
                };
                let (b_wing, b_room) = match node_names.get(&b.parent_node_id) {
                    Some(names) => names.clone(),
                    None => continue,
                };
                let mut frame = TunnelCaptureFrame::new(
                    a_wing,
                    a_room,
                    b_wing,
                    b_room,
                    format!("hunter: {} score={}", cue.kind.as_str(), cue.score),
                    "contradiction-hunter",
                );
                frame.source_drawer_id = Some(a.id.clone());
                frame.target_drawer_id = Some(b.id.clone());
                frame.kind = TunnelKind::Contradicts;
                frame.origin_class = TunnelOriginClass::Derived;
                frame.lifecycle = TunnelLifecycle::Proposed;
                let tunnel = self.capture_tunnel(handle, frame, now)?;
                settled_pairs.insert(pair_key(&a.id, &b.id));
                proposed.push(ProposedContradiction {
                    tunnel_id: tunnel.id,
                    source_drawer_id: a.id.clone(),
                    target_drawer_id: b.id.clone(),
                    cue_kind: cue.kind.as_str().to_string(),
                    score: cue.score,
                });
            } else if cue.score >= conflict_cue::BORDERLINE_THRESHOLD {
                borderline.push(BorderlineContradiction {
                    source_drawer_id: a.id.clone(),
                    target_drawer_id: b.id.clone(),
                    cue_kind: cue.kind.as_str().to_string(),
                    score: cue.score,
                    source_snippet: a.content.chars().take(HUNT_SNIPPET_LIMIT).collect(),
                    target_snippet: b.content.chars().take(HUNT_SNIPPET_LIMIT).collect(),
                });
            }
        }

        Ok(ContradictionHuntReport {
            vector_store_available: true,
            probes_scanned,
            pairs_screened,
            proposed,
            borderline,
            deduplicated,
        })
    }
}
