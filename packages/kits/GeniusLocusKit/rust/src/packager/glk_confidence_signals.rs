// packager/glk_confidence_signals.rs — the four computed gate signals.

/// The four computed gate signals, exposed for diagnostics and the signals: line
/// in the ARIA response. All values are in `[0.0, 1.0]` except m4 which is bool.
#[derive(Debug, Clone, PartialEq)]
pub struct GLKConfidenceSignals {
    /// m1: top-margin = (score[0] - score[1]) / max(score[0], epsilon).
    pub m1: f64,
    /// m2: lane agreement = normalised Spearman footrule between the lexical
    /// order and the span rerank order of the span-scored top-10 hits.
    pub m2: f64,
    /// m3: span cosine spread = population stddev of span cosines over the
    /// span-scored top-10 hits. 0.0 when fewer than 2 span hits exist
    /// (multi-hit case); 1.0 for a single-total-hit result.
    pub m3: f64,
    /// m4: word-boundary containment — ≥60% of answer's distinctive words appear
    /// in the top citation's drawer content.
    pub m4: bool,
}
