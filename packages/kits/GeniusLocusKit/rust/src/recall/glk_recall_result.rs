// GLKRecallResult: the complete output of a scored recall request.

use locus_kit::drawer::Drawer;

use crate::recall::{GLKRecallRequest, RecallHit, RecallPlan, RecallUnionProfile};

/// The complete output of a `GLKRecallRequest` routed through the scored
/// recall director.
#[derive(Debug, Clone)]
pub struct GLKRecallResult {
    /// The original request that produced this result.
    pub request: GLKRecallRequest,
    /// The plan the director computed before lane recall ran.
    pub plan: RecallPlan,
    /// Cross-lane union profile. Populated by `UnionBest` mode only.
    /// None for `LocusOnly`, `CorpusOnly`, and `Hybrid` results.
    pub union_profile: Option<RecallUnionProfile>,
    /// Hits in the order the active lane and scoring returned them.
    pub hits: Vec<RecallHit>,
    /// Primary rows excluded only by LocusKit's default-injected sensitivity
    /// ceiling. An explicit sensitivity filter disables that default, so the
    /// value is then zero. Excluded rows never leave LocusKit.
    pub withheld_by_sensitivity: usize,
    /// Dense float lane (Lane D) status for this query.
    ///
    /// Non-None when the lane was dark (did not contribute hits), carrying the
    /// observable reason as a short string. None when the lane ran and returned hits,
    /// or when no corpus was registered for the estate (lane was never attempted).
    ///
    /// Values follow the `dark:<reason>` convention:
    /// - `"dark:providerOptOut"` — the corpus's embedding provider has no float lane.
    /// - `"dark:noFloatRows"` — no float vectors are stored.
    /// - `"dark:storeError"` — the vector store threw; error already logged by CorpusKit.
    /// - `"dark:emptyQuery"` — query was empty (guard fired before lane was attempted).
    ///
    /// Only populated for `UnionBest` mode (the mode that attempts the dense lane).
    /// `LocusOnly`, `CorpusOnly`, `Hybrid`, and `NodeTreeNative` carry `None`.
    pub dense_lane_status: Option<String>,

    /// Per-stage degradation indicators for this query.
    ///
    /// Each element names a pipeline stage that encountered a recoverable error
    /// and was skipped. The query survived by operating on whatever signals
    /// remained. An empty vec means every attempted stage succeeded.
    ///
    /// Stage identifiers follow the `<lane>.<operation>` convention:
    /// - `"vectorHamming.findNearest"` — `VectorStore.find_nearest` threw; the
    ///   Hamming vector lane contributed no candidates. The query survives on
    ///   locus and BM25 signals; the vector column is absent from hit scores.
    /// - `"corpus.embed"` — the embedding call inside the query-sketch compilation
    ///   threw; the vector lane is dark for this query (same effect as above, but
    ///   the failure occurred one step earlier — before `find_nearest` was called).
    /// - `"corpus.tombstones"` — a CorpusKit tombstone read (`removed_among`,
    ///   `corpus_index_state`) failed in a lane: the frame scan, a candidate lane,
    ///   or the locusOnly / nodeTreeNative drain. That lane contributed no
    ///   candidates, so no tombstoned id is served. Named once per query, however
    ///   many lanes hit the failed read.
    ///
    /// A second class of identifiers names a SCORING FALLBACK — the caller
    /// requested a scoring strategy that is not a distinct implementation in
    /// that lane, so a simpler combiner was applied. The query succeeded; the
    /// entry names the fallback so the caller knows the requested scoring was
    /// not the one applied. Genuinely implemented combos (`UnionBest` +
    /// `MatrixAware`; `Hybrid` / `CorpusOnly` + `Rrf`) record nothing.
    /// - `"locusOnly.matrixAware"` — `MatrixAware` on `LocusOnly`, no matrix
    ///   pass; raw bitmap-evaluator ordering returned.
    /// - `"corpusOnly.matrixAware"` — `MatrixAware` on `CorpusOnly`, no matrix
    ///   pass; fell back to RRF fusion.
    /// - `"hybrid.matrixAware"` — `MatrixAware` on `Hybrid`, no matrix pass;
    ///   fell back to RRF fusion.
    /// - `"unionBest.rrf"` — `Rrf` on `UnionBest`, no distinct equal-weight RRF
    ///   fusion; fell back to the raw lane-normalised score.
    ///
    /// Scoring-stage failures always DEGRADE (query survives). Estate-unavailable
    /// failures surface as `VerbDispatchError::EstateNotOpen` before any stage runs.
    ///
    /// Counterpart telemetry: each degraded stage emits a counter named by the
    /// corresponding `metric_names::*_DEGRADED` constant, tagged with `estate_id`
    /// and `lane`. Consumers can correlate this field with the Intellectus counter
    /// stream for per-estate health dashboards.
    pub degraded_stages: Vec<String>,

    /// Per-lane 1-based rank of every candidate the active lane(s) surfaced,
    /// keyed by drawer id, then by lane key ("locus", "bm25", "hamming",
    /// "dense" — `recall_ranker::LANE_RANK_KEYS`). Rank is the candidate's
    /// position in that lane's final ranked candidate list BEFORE fusion.
    /// Consumed by `recall_scored`'s external-origin trace job (each queued
    /// row's packed `lane_ranks`).
    pub lane_ranks: std::collections::HashMap<String, std::collections::HashMap<String, i64>>,

    /// The query's §8.3 lattice anchor, derived exactly ONCE inside the
    /// recall director during sketch compilation (single-derivation doctrine).
    ///
    /// `Some((udc_code, qid))` when the query anchors — `udc_code` is the FDC
    /// code for noun-anchored queries (empty for phrase-anchored queries which
    /// carry a QID but no FDC code); `qid` is the Wikidata QID ("" if none).
    ///
    /// `None` when:
    ///   - The query was empty or unanchorable (no anchor found by `query_anchor`).
    ///   - The lane compiled no sketch (`LocusOnly`).
    ///
    /// Callers — including CognitionKit's PreciseRecall and TemporalRecall —
    /// MUST read the anchor here. Do NOT call `brain::enrichment_stage::query_anchor`
    /// on the same text a second time; the single-derivation doctrine means the
    /// director's result is the authoritative anchor for the whole recall pipeline.
    pub query_lattice_anchor: Option<(String, String)>,

    /// What the cross-encoder stage did for this request
    /// (`cross_encoder_stage`), or `None` when the request carried no
    /// `rerank_directive`. Bypass and degrade are reported here too; a
    /// degraded apply also pushes `recall.cross_encoder_degraded` onto
    /// `degraded_stages`.
    pub cross_encoder: Option<crate::cross_encoder_stage::CrossEncoderReport>,

    /// The preference key of the recall route that transformed this request,
    /// or `None` when no route fired. Currently `"cross_encoder_routing"` when
    /// Route 1 applied its degradable rerank directive; `None` for all other
    /// recalls.
    pub route: Option<String>,
}

impl GLKRecallResult {
    /// Convenience: the drawer for each hit that has one (non-None).
    pub fn drawers(&self) -> Vec<&Drawer> {
        self.hits.iter().filter_map(|h| h.drawer.as_ref()).collect()
    }
}
