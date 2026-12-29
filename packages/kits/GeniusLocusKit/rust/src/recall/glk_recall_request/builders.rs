// GLKRecallRequest construction: `new` and the `with_*` builders.

use locus_kit::filter::RecallFrame;

use crate::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, GLKSubSpanScoring, RecallFallbackPolicy, RecallOrigin, RecallShape};

impl GLKRecallRequest {
    /// Create a request with all five control parameters required explicitly.
    ///
    /// Every caller names mode, scoring, limit, fallback, and origin at the
    /// call site — the signature enforces completeness at compile time.
    /// Optional fields (query_text, trace_limit, recall_shape) are set via
    /// the builders below.
    pub fn new(
        frame: RecallFrame,
        mode: GLKRecallMode,
        scoring: GLKRecallScoring,
        limit: usize,
        fallback: RecallFallbackPolicy,
        origin: RecallOrigin,
    ) -> Self {
        Self {
            frame,
            mode,
            scoring,
            limit,
            fallback,
            query_text: None,
            trace_limit: None,
            origin,
            recall_shape: None,
            door: None,
            composition: None,
            frontier_k: None,
            anomalous_filter: None,
            chest_diversity: None,
            sub_span_scoring: GLKSubSpanScoring::Off,
            rerank_directive: None,
        }
    }

    /// Builder: set the cross-encoder directive. `new()` sets `None`, which
    /// is bypass with no report.
    pub fn with_rerank_directive(mut self, directive: corpus_kit::encoder::RerankDirective) -> Self {
        self.rerank_directive = Some(directive);
        self
    }

    /// Builder: set an optional free-text query for BM25 and vector lanes.
    pub fn with_query_text(mut self, text: impl Into<String>) -> Self {
        self.query_text = Some(text.into());
        self
    }

    /// Builder: set an explicit trace-write budget for the reward cycle.
    ///
    /// When set, the coordinator caps its central trace write at this value
    /// instead of `limit`. Only applied when `origin == External` and the
    /// handle is not frozen (B-10a).
    pub fn with_trace_limit(mut self, limit: usize) -> Self {
        self.trace_limit = Some(limit);
        self
    }

    /// Builder: set the signed per-lane fusion steering.
    ///
    /// `None`-equivalent (an empty-map shape) leaves fusion uniform; a populated
    /// shape forwards/excludes/suppresses lanes per `RecallShape`.
    pub fn with_recall_shape(mut self, shape: RecallShape) -> Self {
        self.recall_shape = Some(shape);
        self
    }

    /// Builder: set the trace-row door identity.
    pub fn with_door(mut self, door: impl Into<String>) -> Self {
        self.door = Some(door.into());
        self
    }

    /// Builder: set the trace-row composition identity.
    pub fn with_composition(mut self, composition: impl Into<String>) -> Self {
        self.composition = Some(composition.into());
        self
    }

    /// Builder: set an optional per-call candidate-pool depth override.
    ///
    /// Takes precedence over `recall_shape.frontier_k` and the coordinator's
    /// computed default `min(max(limit * 4, 64), 256)`. Clamped to
    /// `[RecallShape::FRONTIER_K_FLOOR, RecallShape::FRONTIER_K_CEILING]` at
    /// the coordinator; setting an out-of-range value is not an error — the
    /// value is silently clamped so shapes degrade rather than fail (shape
    /// contract).
    pub fn with_frontier_k(mut self, frontier_k: usize) -> Self {
        self.frontier_k = Some(frontier_k);
        self
    }

    /// Builder: set the anomalous-flag admission gate (§11.18).
    ///
    /// `true`  = admit ONLY anomalous drawers (bit 26 set).
    /// `false` = EXCLUDE anomalous drawers (bit 26 clear).
    ///
    /// Not calling this builder (the default) leaves `anomalous_filter` as
    /// `None`, which is byte-identical to a request without any filter.
    pub fn with_anomalous_filter(mut self, filter: bool) -> Self {
        self.anomalous_filter = Some(filter);
        self
    }

    /// Builder: set the step 5.8 sub-span scoring switch.
    ///
    /// `new()` sets `Off`. Every internal caller calls this builder (or sets
    /// the field in a struct literal) so the choice is visible at the call
    /// site; the ARIA surface does not expose the switch.
    pub fn with_sub_span_scoring(mut self, sub_span_scoring: GLKSubSpanScoring) -> Self {
        self.sub_span_scoring = sub_span_scoring;
        self
    }
}
